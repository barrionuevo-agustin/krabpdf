use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use blitz_dom::{BaseDocument, LocalName, QualName, local_name, ns};
use blitz_html::{DocumentHtmlParser, HtmlDocument};
use fulgur::units::F32Units;
use fulgur::{blitz_adapter, config::Config, gcpm::page_settings::resolve_page_settings};
use rquickjs::{CatchResultExt, Context, Ctx, Exception, Function, IntoJs, Runtime, Value};

use crate::sheets::PageSheets;
use crate::tables::AutoTable;
use crate::{DEFAULT_PAGE_CSS, MAX_HTML_BYTES, RenderBudget, RenderError, RenderOptions, document};

const MAX_SCRIPT_MEMORY: usize = 32 * 1024 * 1024;
const MAX_SCRIPT_STACK: usize = 512 * 1024;
const MAX_DOM_CALLS: usize = 100_000;
const MAX_DOM_WRITE_BYTES: usize = 8 * 1024 * 1024;

pub enum Prepared<'a> {
    InlineDocument(&'a str, Box<HtmlDocument>),
    Html(String),
    Sheets(Box<PageSheets>),
}

pub fn prepare<'a>(
    html: &'a str,
    options: &RenderOptions,
    config: &Config,
    budget: &RenderBudget,
) -> Result<(Prepared<'a>, fulgur::AssetBundle), RenderError> {
    let (mut dom, _, _) = blitz_adapter::parse_html_with_local_resources(
        html,
        config.content_width().as_pt().in_px().to_f32(),
        config.page_height().as_pt().in_px().to_f32() as u32,
        &[],
        true,
        None,
    );
    let (count, _) = document::inspect_subtree(&dom, dom.root_node().id)?;
    let scripts = if options.java_script {
        collect_scripts(&dom)?
    } else {
        Vec::new()
    };
    if scripts.is_empty() {
        require_selector(&dom, options.ready_selector.as_deref())?;
        let assets = document::embedded_images(&dom)?;
        return Ok((Prepared::InlineDocument(html, Box::new(dom)), assets));
    }

    let mut settings = fulgur::gcpm::parser::parse_gcpm(DEFAULT_PAGE_CSS);
    settings.extend_from(blitz_adapter::extract_gcpm_rules_from_inline_styles(&dom));
    if options.snap_css_page_margins {
        fulgur::gcpm::page_settings::snap_css_page_margins(&mut settings.page_settings);
    }
    let (size, margin, landscape) =
        resolve_page_settings(&settings.page_settings, 1, 1, config, false);
    let size = if landscape { size.landscape() } else { size };
    let width = (size.width - margin.left - margin.right) * (4.0 / 3.0);
    let height = (size.height - margin.top - margin.bottom) * (4.0 / 3.0);
    if !width.is_finite()
        || !height.is_finite()
        || !(1.0..=10_000.0).contains(&width)
        || !(1.0..=10_000.0).contains(&height)
    {
        return Err(RenderError::InvalidInput(
            "CSS page geometry leaves no supported printable area",
        ));
    }
    blitz_adapter::set_viewport_size_px(&mut dom, width, height);
    #[cfg(feature = "incremental-layout")]
    dom.enable_incremental_layout();

    let document = Rc::new(RefCell::new(ScriptDocument {
        dom,
        width,
        height,
        budget: budget.clone(),
        nodes: count,
        calls: 0,
        write_bytes: 0,
        dirty: true,
        fixed_layout_dirty: true,
        measured_tables: BTreeSet::new(),
        tables: BTreeMap::new(),
    }));
    execute(&document, scripts, budget)?;
    let mut document = Rc::try_unwrap(document)
        .ok()
        .expect("script runtime releases the document")
        .into_inner();
    require_selector(&document.dom, options.ready_selector.as_deref())?;
    let mut settings = fulgur::gcpm::parser::parse_gcpm(DEFAULT_PAGE_CSS);
    settings.extend_from(blitz_adapter::extract_gcpm_rules_from_inline_styles(
        &document.dom,
    ));
    // Independent sheets cannot re-evaluate document-wide CSS page counters or anchor targets.
    let can_use_sheets = options.footer.is_none()
        && settings.margin_boxes.is_empty()
        && settings.running_mappings.is_empty()
        && settings.counter_mappings.is_empty()
        && !settings.has_target_references()
        && settings
            .page_settings
            .iter()
            .all(|rule| rule.page_selector.is_none());
    if can_use_sheets || !document.measured_tables.is_empty() {
        document.resolve_layout()?;
    } else if document.dirty {
        // Fulgur will lay out this ordinary-flow document after serialization.
        // Keep the post-script limits even though we can skip the layout here.
        document.check_layout_input()?;
    }
    let sheets = if can_use_sheets {
        fulgur::pagination_layout::find_presized_sheets(&document.dom, width, height)
    } else {
        None
    };
    let tables: Vec<_> = document
        .measured_tables
        .iter()
        .filter_map(|id| AutoTable::from_layout(&document.dom, *id))
        .collect();
    for table in tables {
        table.preserve_column_widths(&mut document.dom);
    }
    let assets = document::embedded_images(&document.dom)?;
    let (html, sheet_tags) =
        document::serialize_with_sheets(&document.dom, sheets.as_deref().unwrap_or(&[]))?;
    if html.len() > MAX_HTML_BYTES + MAX_DOM_WRITE_BYTES {
        return Err(RenderError::Limit("generated HTML is too large"));
    }
    if sheets.is_some() {
        return Ok((
            Prepared::Sheets(Box::new(PageSheets::new(document.dom, sheet_tags, html))),
            assets,
        ));
    }
    Ok((Prepared::Html(html), assets))
}

fn require_selector(dom: &BaseDocument, selector: Option<&str>) -> Result<(), RenderError> {
    if let Some(selector) = selector {
        let found = dom
            .query_selector(selector)
            .map_err(|_| RenderError::InvalidInput("readySelector is not valid CSS"))?;
        if found.is_none() {
            return Err(RenderError::NotReady);
        }
    }
    Ok(())
}

fn collect_scripts(dom: &BaseDocument) -> Result<Vec<String>, RenderError> {
    let mut scripts = Vec::new();
    for id in dom
        .query_selector_all("script")
        .expect("valid built-in selector")
    {
        let node = dom.get_node(id).expect("selector returned a live node");
        let kind = node
            .attr(local_name!("type"))
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if kind == "module" {
            return Err(RenderError::Script("module scripts are unavailable".into()));
        }
        if !matches!(
            kind.as_str(),
            "" | "text/javascript"
                | "application/javascript"
                | "text/ecmascript"
                | "application/ecmascript"
        ) {
            continue;
        }
        if node.attr(local_name!("src")).is_some() {
            return Err(RenderError::Script(
                "external scripts are unavailable".into(),
            ));
        }
        scripts.push(node.text_content());
    }
    Ok(scripts)
}

fn execute(
    document: &Rc<RefCell<ScriptDocument>>,
    scripts: Vec<String>,
    budget: &RenderBudget,
) -> Result<(), RenderError> {
    budget.check()?;
    let runtime = Runtime::new().map_err(script_error)?;
    runtime.set_memory_limit(MAX_SCRIPT_MEMORY);
    runtime.set_max_stack_size(MAX_SCRIPT_STACK);
    let watchdog = budget.clone();
    runtime.set_interrupt_handler(Some(Box::new(move || watchdog.check().is_err())));
    let context = Context::full(&runtime).map_err(script_error)?;
    let document = Rc::clone(document);

    let result = context.with(|ctx| {
        let host = host_function(&ctx, document).map_err(script_error)?;
        let start = ctx
            .eval::<Function, _>(include_str!("web_api.js"))
            .catch(&ctx)
            .map_err(script_error)?;
        let loaded: Function = start.call((host,)).catch(&ctx).map_err(script_error)?;
        for script in scripts {
            ctx.eval::<(), _>(script)
                .catch(&ctx)
                .map_err(script_error)?;
        }
        while ctx.execute_pending_job() {
            budget.check()?;
        }
        loaded.call::<_, ()>(()).catch(&ctx).map_err(script_error)?;
        while ctx.execute_pending_job() {
            budget.check()?;
        }
        Ok(())
    });
    budget.check()?;
    result
}

fn script_error(error: impl std::fmt::Display) -> RenderError {
    RenderError::Script(error.to_string().chars().take(500).collect())
}

fn host_function<'js>(
    ctx: &Ctx<'js>,
    document: Rc<RefCell<ScriptDocument>>,
) -> rquickjs::Result<Function<'js>> {
    Function::new(
        ctx.clone(),
        move |ctx: Ctx<'js>, operation: String, id: u32, arg: String, extra: String| {
            document
                .borrow_mut()
                .call(&ctx, &operation, id as usize, &arg, &extra)
        },
    )
}

struct ScriptDocument {
    dom: HtmlDocument,
    width: f32,
    height: f32,
    budget: RenderBudget,
    nodes: usize,
    calls: usize,
    write_bytes: usize,
    dirty: bool,
    fixed_layout_dirty: bool,
    measured_tables: BTreeSet<usize>,
    tables: BTreeMap<usize, Option<AutoTable>>,
}

impl ScriptDocument {
    fn check_layout_input(&self) -> Result<(), RenderError> {
        self.budget.check()?;
        document::inspect_subtree(&self.dom, self.dom.root_node().id)?;
        Ok(())
    }

    fn resolve_layout(&mut self) -> Result<(), RenderError> {
        if self.dirty {
            self.check_layout_input()?;
            blitz_adapter::resolve(&mut self.dom);
            self.dirty = false;
            self.fixed_layout_dirty = true;
            self.tables.clear();
        }
        Ok(())
    }

    fn resolve_fixed_layout_for(&mut self, id: usize) {
        use style::properties::longhands::position::computed_value::T as Position;

        if !self.fixed_layout_dirty {
            return;
        }
        let mut ancestor = self.dom.get_node(id);
        while let Some(node) = ancestor {
            if node
                .primary_styles()
                .is_some_and(|style| style.clone_position() == Position::Fixed)
            {
                blitz_adapter::relayout_position_fixed(&mut self.dom, self.width, self.height);
                self.fixed_layout_dirty = false;
                return;
            }
            ancestor = node.parent.and_then(|id| self.dom.get_node(id));
        }
    }

    fn call<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        operation: &str,
        id: usize,
        arg: &str,
        extra: &str,
    ) -> rquickjs::Result<Value<'js>> {
        self.calls += 1;
        if self.calls > MAX_DOM_CALLS || self.budget.check().is_err() {
            return Err(Exception::throw_range(ctx, "DOM work budget exhausted"));
        }
        match operation {
            "byId" => {
                // CSS escaping also handles punctuation, leading digits, and whitespace in IDs.
                let mut selector = String::from("[id=\"");
                for char in arg.chars() {
                    use std::fmt::Write;
                    write!(&mut selector, "\\{:x} ", char as u32).unwrap();
                }
                selector.push_str("\"]");
                return self.select(ctx, &selector);
            }
            "query" => return self.select(ctx, arg),
            "create" => {
                if arg.is_empty()
                    || !arg.as_bytes()[0].is_ascii_alphabetic()
                    || !arg
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
                {
                    return Err(Exception::throw_type(ctx, "invalid HTML element name"));
                }
                self.charge(ctx, 1, arg.len())?;
                return (self.dom.mutate().create_element(name(arg), Vec::new()) as u32)
                    .into_js(ctx);
            }
            _ => {}
        }

        let node = self
            .dom
            .get_node(id)
            .filter(|node| node.element_data().is_some())
            .ok_or_else(|| Exception::throw_type(ctx, "invalid element"))?;
        let mut affects_document = node.flags.is_in_document();
        match operation {
            "get" => return node.attr(LocalName::from(arg)).into_js(ctx),
            "text" => return node.text_content().into_js(ctx),
            "height" | "width" => {
                if !node.flags.is_in_document() {
                    return 0.into_js(ctx);
                }
                self.resolve_layout()
                    .map_err(|error| Exception::throw_range(ctx, &error.to_string()))?;
                self.resolve_fixed_layout_for(id);
                if operation == "height"
                    && let Some(table_id) = AutoTable::containing_table(&self.dom, id)
                {
                    let table = self
                        .tables
                        .entry(table_id)
                        .or_insert_with(|| AutoTable::from_layout(&self.dom, table_id));
                    if let Some(height) = table
                        .as_ref()
                        .and_then(|table| table.offset_height(&self.dom, id))
                    {
                        self.measured_tables.insert(table_id);
                        return height.round().into_js(ctx);
                    }
                }
                let node = self.dom.get_node(id).expect("layout preserves element IDs");
                let size = node.final_layout.size;
                let mut dimensions = (size.width, size.height);
                if size.height == 0.0
                    && size.width == 0.0
                    && node
                        .element_data()
                        .is_some_and(|element| element.name.local == local_name!("tr"))
                {
                    // Blitz represents a table as a grid of cells. Row nodes have no own box.
                    let mut left = f32::INFINITY;
                    let mut right = f32::NEG_INFINITY;
                    let mut height = 0.0_f32;
                    for cell in node.children.iter().filter_map(|id| self.dom.get_node(*id)) {
                        if cell.element_data().is_none() {
                            continue;
                        }
                        let layout = &cell.final_layout;
                        left = left.min(layout.location.x);
                        right = right.max(layout.location.x + layout.size.width);
                        height = height.max(layout.size.height);
                    }
                    dimensions = ((right - left).max(0.0), height);
                }
                return (if operation == "height" {
                    dimensions.1
                } else {
                    dimensions.0
                })
                .round()
                .into_js(ctx);
            }
            "set" => {
                if arg.is_empty()
                    || arg.chars().any(|character| {
                        character.is_ascii_whitespace()
                            || matches!(character, '\0' | '"' | '\'' | '>' | '<' | '/' | '=')
                    })
                {
                    return Err(Exception::throw_type(ctx, "invalid attribute name"));
                }
                self.charge(ctx, 0, arg.len() + extra.len())?;
                self.dom.mutate().set_attribute(id, attribute(arg), extra);
            }
            "style" => {
                if arg.is_empty()
                    || !arg
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                {
                    return Err(Exception::throw_type(ctx, "invalid CSS property name"));
                }
                self.charge(ctx, 0, arg.len() + extra.len())?;
                let old = self
                    .dom
                    .get_node(id)
                    .and_then(|node| node.attr(local_name!("style")))
                    .unwrap_or_default();
                let declaration = format!("{old}; {arg}: {extra};");
                self.dom
                    .mutate()
                    .set_attribute(id, attribute("style"), &declaration);
            }
            "setText" | "setHtml" => {
                let children = node.children.clone();
                let count = if operation == "setHtml" {
                    arg.bytes().filter(|byte| *byte == b'<').count() * 2 + 1
                } else {
                    1
                };
                self.charge(ctx, count, arg.len())?;
                let mut mutation = self.dom.mutate();
                for child in children {
                    mutation.remove_node(child);
                }
                if operation == "setHtml" {
                    DocumentHtmlParser::parse_inner_html_into_mutator(&mut mutation, id, arg);
                } else if !arg.is_empty() {
                    let text = mutation.create_text_node(arg);
                    mutation.append_children(id, &[text]);
                }
            }
            "append" | "remove" => {
                let child = arg
                    .parse::<usize>()
                    .ok()
                    .and_then(|id| self.dom.get_node(id))
                    .filter(|node| node.element_data().is_some())
                    .ok_or_else(|| Exception::throw_type(ctx, "invalid child element"))?;
                let child_id = child.id;
                affects_document |= child.flags.is_in_document();
                if operation == "remove" {
                    if child.parent != Some(id) {
                        return Err(Exception::throw_type(ctx, "element is not a child"));
                    }
                    self.dom.mutate().remove_node(child_id);
                } else {
                    let mut ancestor = Some(id);
                    let mut depth = 1;
                    while let Some(node_id) = ancestor {
                        if node_id == child_id {
                            return Err(Exception::throw_type(ctx, "cyclic element tree"));
                        }
                        depth += 1;
                        ancestor = self.dom.get_node(node_id).and_then(|node| node.parent);
                    }
                    let (_, child_depth) = document::inspect_subtree(&self.dom, child_id)
                        .map_err(|error| Exception::throw_range(ctx, &error.to_string()))?;
                    if depth + child_depth > document::MAX_DEPTH {
                        return Err(Exception::throw_range(ctx, "DOM tree is too deep"));
                    }
                    let mut mutation = self.dom.mutate();
                    mutation.remove_node(child_id);
                    mutation.append_children(id, &[child_id]);
                }
            }
            "clone" => {
                let (count, _) = document::inspect_subtree(&self.dom, id)
                    .map_err(|error| Exception::throw_range(ctx, &error.to_string()))?;
                let element_name = node.element_data().expect("verified element").name.clone();
                let attributes = node.attrs().unwrap_or_default().to_vec();
                self.charge(ctx, if arg == "deep" { count } else { 1 }, 0)?;
                let mut mutation = self.dom.mutate();
                let clone = if arg == "deep" {
                    mutation.deep_clone_node(id)
                } else {
                    mutation.create_element(element_name, attributes)
                };
                return (clone as u32).into_js(ctx);
            }
            _ => return Err(Exception::throw_type(ctx, "unsupported DOM operation")),
        }
        // Building a detached subtree cannot change the measured document
        // until it is attached. Moving a connected child can affect either tree.
        self.dirty |= affects_document;
        ().into_js(ctx)
    }

    fn charge(&mut self, ctx: &Ctx<'_>, nodes: usize, bytes: usize) -> rquickjs::Result<()> {
        if self.nodes + nodes > document::MAX_NODES
            || self.write_bytes + bytes > MAX_DOM_WRITE_BYTES
        {
            return Err(Exception::throw_range(
                ctx,
                "DOM allocation budget exhausted",
            ));
        }
        self.nodes += nodes;
        self.write_bytes += bytes;
        Ok(())
    }

    fn select<'js>(&self, ctx: &Ctx<'js>, selector: &str) -> rquickjs::Result<Value<'js>> {
        let id = self
            .dom
            .query_selector(selector)
            .map_err(|_| Exception::throw_syntax(ctx, "invalid CSS selector"))?;
        id.map(|id| id as u32).into_js(ctx)
    }
}

fn name(value: &str) -> QualName {
    QualName::new(None, ns!(html), LocalName::from(value.to_ascii_lowercase()))
}

fn attribute(value: &str) -> QualName {
    QualName::new(None, ns!(), LocalName::from(value.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use fulgur::Engine;

    use super::*;

    #[test]
    fn inline_script_measures_rows_and_serializes_text_as_text() {
        let html = r#"<!DOCTYPE html><style>td { padding: 8px; }</style><table id="table"></table>
            <script>
            window.onload = () => {
                const table = document.getElementById('table');
                const body = document.createElement('tbody');
                const row = document.createElement('tr');
                const cell = document.createElement('td');
                cell.textContent = '<b>literal</b> & café';
                row.appendChild(cell);
                body.appendChild(row);
                table.appendChild(body);
                if (row.offsetHeight < 16) throw new Error('row has no box');
                row.classList.add('sample');
                row.id = 'ready';
            };
            </script>"#;
        let options = RenderOptions {
            ready_selector: Some("#ready.sample".into()),
            ..Default::default()
        };
        let budget = RenderBudget {
            deadline: Instant::now() + Duration::from_secs(5),
            cancellation: Default::default(),
        };
        let (output, _) =
            prepare(html, &options, Engine::builder().build().config(), &budget).unwrap();
        let Prepared::Html(output) = output else {
            panic!("expected flow layout");
        };
        assert!(output.contains("<td>&lt;b&gt;literal&lt;/b&gt; &amp; café</td>"));
    }

    #[test]
    fn script_measures_the_snapped_page_content_width_when_requested() {
        let html = r#"<!doctype html>
            <style>@page { size: 200px 250px; margin: 10.4px } body { margin: 0 }</style>
            <div id="width"></div><script>
                const block = document.getElementById('width');
                block.textContent = block.offsetWidth;
            </script>"#;
        let budget = RenderBudget {
            deadline: Instant::now() + Duration::from_secs(5),
            cancellation: Default::default(),
        };
        let engine = Engine::builder().build();
        for (snap, expected) in [(false, "179"), (true, "180")] {
            let options = RenderOptions {
                snap_css_page_margins: snap,
                ..Default::default()
            };
            let (output, _) = prepare(html, &options, engine.config(), &budget).unwrap();
            let Prepared::Html(output) = output else {
                panic!("expected flow layout")
            };
            assert!(output.contains(&format!(">{expected}</div>")), "{output}");
        }
    }

    #[test]
    fn unbounded_inline_script_times_out() {
        let options = RenderOptions {
            timeout_ms: 100,
            ..Default::default()
        };
        let result = crate::render("<script>while (true) {}</script>", &options);
        assert!(matches!(result, Err(RenderError::Timeout)));
    }
}
