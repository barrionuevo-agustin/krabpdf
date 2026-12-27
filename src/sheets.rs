use blitz_dom::{BaseDocument, Node, NodeData};
use blitz_html::HtmlDocument;
use fulgur::Engine;
#[cfg(not(feature = "single-sheet-writer"))]
use lopdf::{Document, Object, dictionary};
use style::{
    properties::longhands::position::computed_value::T as Position,
    values::specified::box_::DisplayOutside,
};

use crate::{RenderBudget, RenderError, document};

const BOX_TOLERANCE_PX: f32 = 1.5;
const MAX_SHEETS: usize = 64;
const MAX_COLLECTED_PDF_BYTES: usize = 64 * 1024 * 1024;
#[cfg(feature = "prepare-sheets")]
const MAX_PREPARED_SHEET_BYTES: usize = 8 * 1024 * 1024;

/// A stack of explicit page-sized boxes produced by document JavaScript.
///
/// Giving each box its own page viewport preserves its absolute descendants and repeats fixed
/// body siblings. Ordinary flow documents still use the renderer's CSS fragmenter.
pub struct PageSheets {
    dom: HtmlDocument,
    ids: Vec<usize>,
    full_html: String,
}

impl PageSheets {
    pub fn new(dom: HtmlDocument, ids: Vec<usize>, full_html: String) -> Self {
        Self {
            dom,
            ids,
            full_html,
        }
    }

    pub fn find(dom: &BaseDocument, width: f32, height: f32) -> Option<Vec<usize>> {
        if dom.query_selector("a[href^='#']").ok()?.is_some() {
            return None;
        }
        let body = dom.get_node(dom.query_selector("body").ok()??)?;
        let mut flow = flow_children(dom, body)?;
        if let [container] = flow.as_slice() {
            flow = flow_children(dom, dom.get_node(*container)?)?;
        }
        if !(2..=MAX_SHEETS).contains(&flow.len()) {
            return None;
        }
        let mut previous_bottom = None;
        for id in &flow {
            let node = dom.get_node(*id)?;
            let style = node.primary_styles()?;
            let layout = node.final_layout;
            if style.clone_position() != Position::Relative
                || style.clone_height().is_auto()
                || !within_pixel(layout.size.width, width)
                || !within_pixel(layout.size.height, height)
                || !within_pixel(layout.location.x, 0.0)
                || !within_pixel(layout.location.y, previous_bottom.unwrap_or(0.0))
            {
                return None;
            }
            previous_bottom = Some(layout.location.y + layout.size.height);
        }
        let fixed_inside_flow = dom.query_selector_all("*").ok()?.into_iter().any(|id| {
            dom.get_node(id).is_some_and(|node| {
                node.parent != Some(body.id)
                    && node
                        .primary_styles()
                        .is_some_and(|style| style.clone_position() == Position::Fixed)
            })
        });
        if fixed_inside_flow {
            return None;
        }
        Some(flow)
    }

    pub fn render(self, engine: &Engine, budget: &RenderBudget) -> Result<Vec<u8>, RenderError> {
        #[cfg(feature = "single-sheet-writer")]
        {
            #[cfg(feature = "prepare-sheets")]
            if let Some(sheets) = self.prepare_html(budget)? {
                let Self { dom, full_html, .. } = self;
                drop(dom);
                return render_sheets(engine, budget, &full_html, sheets.into_iter().map(Ok));
            }
            let sheets = self.ids.iter().map(|keep| Ok(self.sheet_html(*keep)?));
            render_sheets(engine, budget, &self.full_html, sheets)
        }
        #[cfg(not(feature = "single-sheet-writer"))]
        self.render_individual_pdfs(engine, budget)
    }

    fn sheet_html(&self, keep: usize) -> Result<String, std::io::Error> {
        let hidden: Vec<_> = self.ids.iter().copied().filter(|id| *id != keep).collect();
        document::serialize_document(&self.dom, &hidden)
    }

    #[cfg(feature = "prepare-sheets")]
    fn prepare_html(&self, budget: &RenderBudget) -> Result<Option<Vec<String>>, RenderError> {
        // Each sheet retains the full document with its siblings hidden. The original size is
        // a lower bound, since the renderer inserts a hiding declaration on those siblings.
        if self.full_html.len() * self.ids.len() > MAX_PREPARED_SHEET_BYTES {
            return Ok(None);
        }

        let mut sheets = Vec::with_capacity(self.ids.len());
        let mut total_capacity = 0;
        for keep in &self.ids {
            budget.check()?;
            let html = self.sheet_html(*keep)?;
            total_capacity += html.capacity();
            if total_capacity > MAX_PREPARED_SHEET_BYTES {
                return Ok(None);
            }
            sheets.push(html);
        }
        Ok(Some(sheets))
    }

    #[cfg(not(feature = "single-sheet-writer"))]
    fn render_individual_pdfs(
        &self,
        engine: &Engine,
        budget: &RenderBudget,
    ) -> Result<Vec<u8>, RenderError> {
        let mut assembler = PdfAssembler::new();
        let mut total_bytes = 0;
        for keep in &self.ids {
            budget.check()?;
            let html = self.sheet_html(*keep)?;
            let pdf = engine.render(&html)?;
            total_bytes += pdf.len();
            if total_bytes > MAX_COLLECTED_PDF_BYTES {
                return Err(RenderError::Limit(
                    "generated PDF exceeds the sheet assembly limit",
                ));
            }
            let part = Document::load_mem(&pdf)?;
            if part.get_pages().len() != 1 {
                // A box that overflows the sheet still needs the ordinary fragmenter.
                budget.check()?;
                return Ok(engine.render(&self.full_html)?);
            }
            assembler.append(part)?;
        }
        budget.check()?;
        Ok(assembler.finish()?)
    }
}

#[cfg(feature = "single-sheet-writer")]
fn render_sheets(
    engine: &Engine,
    budget: &RenderBudget,
    full_html: &str,
    sheets: impl IntoIterator<Item = Result<String, RenderError>>,
) -> Result<Vec<u8>, RenderError> {
    let Some(mut writer) = engine.sheet_pdf_writer() else {
        return Ok(engine.render(full_html)?);
    };
    let mut sheets = sheets.into_iter();
    loop {
        budget.check()?;
        let Some(html) = sheets.next() else { break };
        if !writer.append(&html?)? {
            // A box that overflows the sheet still needs the ordinary fragmenter.
            drop(writer);
            drop(sheets);
            budget.check()?;
            return Ok(engine.render(full_html)?);
        }
    }
    let pdf = writer.finish()?;
    if pdf.len() > MAX_COLLECTED_PDF_BYTES {
        return Err(RenderError::Limit(
            "generated PDF exceeds the sheet assembly limit",
        ));
    }
    Ok(pdf)
}

fn within_pixel(first: f32, second: f32) -> bool {
    (first - second).abs() <= BOX_TOLERANCE_PX
}

fn flow_children(dom: &BaseDocument, parent: &Node) -> Option<Vec<usize>> {
    let mut ids = Vec::new();
    for id in &parent.children {
        let child = dom.get_node(*id)?;
        match &child.data {
            NodeData::Text(text) if !text.content.trim().is_empty() => return None,
            NodeData::Element(_) => {
                let Some(style) = child.primary_styles() else {
                    continue;
                };
                if style.clone_display().outside() == DisplayOutside::None {
                    continue;
                }
                match style.clone_position() {
                    Position::Fixed => continue,
                    Position::Absolute => return None,
                    _ => ids.push(*id),
                }
            }
            _ => {}
        }
    }
    Some(ids)
}

#[cfg(not(feature = "single-sheet-writer"))]
struct PdfAssembler {
    document: Document,
    pages_root: lopdf::ObjectId,
    parts: Vec<Object>,
}

#[cfg(not(feature = "single-sheet-writer"))]
impl PdfAssembler {
    fn new() -> Self {
        let mut document = Document::with_version("1.7");
        let pages_root = document.new_object_id();
        Self {
            document,
            pages_root,
            parts: Vec::new(),
        }
    }

    fn append(&mut self, mut part: Document) -> lopdf::Result<()> {
        part.renumber_objects_with(self.document.max_id + 1);
        let original_catalog = part.catalog()?;
        let part_root = original_catalog.get(b"Pages")?.as_reference()?;
        if self.parts.is_empty() {
            let mut catalog = dictionary! { "Type" => "Catalog", "Pages" => self.pages_root };
            if let Ok(lang) = original_catalog.get(b"Lang") {
                catalog.set("Lang", lang.clone());
            }
            if let Ok(info) = part.trailer.get(b"Info") {
                self.document.trailer.set("Info", info.clone());
            }
            let catalog_id = (part.max_id + 1, 0);
            self.document.trailer.set("Root", catalog_id);
            self.document.set_object(catalog_id, catalog);
            self.document.max_id = catalog_id.0;
        } else {
            self.document.max_id = part.max_id;
        }
        part.get_object_mut(part_root)?
            .as_dict_mut()?
            .set("Parent", self.pages_root);
        self.document.objects.append(&mut part.objects);
        self.parts.push(Object::Reference(part_root));
        Ok(())
    }

    fn finish(mut self) -> lopdf::Result<Vec<u8>> {
        self.document.set_object(
            self.pages_root,
            dictionary! {
                "Type" => "Pages",
                "Count" => self.parts.len() as i64,
                "Kids" => self.parts,
            },
        );
        self.document.prune_objects();
        let mut pdf = Vec::new();
        self.document.save_to(&mut pdf)?;
        Ok(pdf)
    }
}

#[cfg(test)]
mod tests {
    use lopdf::Document;

    #[test]
    fn measured_sheets_keep_positioned_labels_and_repeat_fixed_content() {
        let html = r#"<!doctype html>
            <style>
                @page { size: 100mm 100mm; margin: 0 }
                body { margin: 0 }
                header { position: fixed; top: 0 }
                article { position: relative; width: 100mm; height: 100mm }
                article span { position: absolute; top: 20mm }
            </style>
            <header>Common heading</header>
            <main></main>
            <script>
                const container = document.querySelector('main');
                for (const label of ['First sheet', 'Second sheet']) {
                    const sheet = document.createElement('article');
                    sheet.innerHTML = '<span>' + label + '</span>';
                    container.appendChild(sheet);
                }
            </script>"#;
        let bytes = crate::render(html, &Default::default()).unwrap();
        let pdf = Document::load_mem(&bytes).unwrap();
        assert_eq!(pdf.get_pages().len(), 2);
        for (page, label) in [(1, "First sheet"), (2, "Second sheet")] {
            let text = pdf.extract_text(&[page]).unwrap();
            assert!(text.contains(label), "{text}");
            assert!(text.contains("Common heading"), "{text}");
        }
    }
}
