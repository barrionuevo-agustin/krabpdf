use super::*;

/// Dispatcher entry for `<table>` elements. Returns `true` when an entry
/// was inserted into `out.tables` (and any cell descendants registered).
pub(super) fn try_convert(
    doc: &BaseDocument,
    node_id: usize,
    ctx: &mut super::ConvertContext<'_>,
    depth: usize,
    out: &mut crate::drawables::Drawables,
) -> bool {
    let Some(node) = doc.get_node(node_id) else {
        return false;
    };
    let Some(elem_data) = node.element_data() else {
        return false;
    };
    if elem_data.name.local.as_ref() != "table" {
        return false;
    }
    convert_table(doc, node, ctx, depth, out);
    true
}

fn convert_table(
    doc: &BaseDocument,
    node: &Node,
    ctx: &mut ConvertContext<'_>,
    depth: usize,
    out: &mut crate::drawables::Drawables,
) {
    let (width, height) = size_in_pt(node.final_layout.size);
    let style = extract_block_style(node, ctx.assets);
    let clipping = style.has_overflow_clip();
    let (opacity, visible) = extract_opacity_visible(node);

    out.tables.insert(
        node.id,
        crate::drawables::TableEntry {
            style,
            opacity,
            visible,
            id: extract_block_id(node),
            layout_size: Some(Size { width, height }),
            width,
            cached_height: height,
            clip_descendants: Vec::new(),
        },
    );

    let mark = clipping.then(|| out.draw_mark());

    // Walk table children to recurse cells.
    for &child_id in &node.children {
        let Some(child_node) = doc.get_node(child_id) else {
            continue;
        };
        let is_thead = is_table_section(child_node, "thead");
        collect_table_cells(doc, child_id, is_thead, ctx, depth, out);
    }

    if !clipping {
        mark_uniform_collapsed_grid(doc, node, ctx, out);
    }

    if let Some(mark) = mark {
        let descendants: Vec<usize> = out
            .drawn_since(mark)
            .into_iter()
            .filter(|&id| id != node.id)
            .collect();
        if let Some(entry) = out.tables.get_mut(&node.id) {
            entry.clip_descendants = descendants;
        }
    }
}

fn mark_uniform_collapsed_grid(
    doc: &BaseDocument,
    table: &Node,
    ctx: &ConvertContext<'_>,
    out: &mut crate::drawables::Drawables,
) {
    use ::style::computed_values::border_collapse::T as BorderCollapse;
    use crate::draw_primitives::{BorderStyleValue, CollapsedCellEdges};

    if !table.primary_styles().is_some_and(|style| {
        style.clone_border_collapse() == BorderCollapse::Collapse
    }) || !ctx.pagination_geometry.get(&table.id).is_some_and(|geometry| {
        geometry.fragments.len() == 1 && !geometry.is_repeat
    }) {
        return;
    }
    let guard = table.layout_children.borrow();
    let Some(cells) = guard.as_deref() else { return };
    let Some(first) = cells.first().and_then(|id| out.block_styles.get(id)) else { return };
    let [border, ..] = first.style.border_widths;
    let color = first.style.border_color;
    if border <= Pt::ZERO || color[3] == 0 {
        return;
    }

    let half = border.in_px().to_f32();
    let size = table.unrounded_layout.size;
    let near = |a: f32, b: f32| (a - b).abs() < 0.02;
    let (mut x, mut y, mut row_bottom) = (half, half, half);
    let mut placements = Vec::with_capacity(cells.len());
    for &id in cells {
        let Some(node) = doc.get_node(id) else { return };
        let Some(cell) = out.block_styles.get(&id) else { return };
        if !cell.visible || cell.opacity != 1.0
            || cell.style.border_widths != [border; 4]
            || cell.style.border_styles != [BorderStyleValue::Solid; 4]
            || cell.style.border_colors.is_some() || cell.style.border_color != color
            || cell.style.has_radius() || cell.style.has_overflow_clip()
            || out.transforms.contains_key(&id)
            || node.element_data().is_none_or(|el| {
                get_attr(el, "rowspan").is_some() || get_attr(el, "colspan").is_some()
            })
        {
            return;
        }
        let layout = node.final_layout;
        let right = layout.location.x + layout.size.width;
        let bottom = layout.location.y + layout.size.height;
        if near(x, half) {
            row_bottom = bottom;
        }
        if !near(x, layout.location.x) || !near(y, layout.location.y) || !near(row_bottom, bottom) {
            return;
        }
        let last_column = near(right + half, size.width);
        placements.push((id, CollapsedCellEdges {
            right: last_column,
            bottom: near(bottom + half, size.height),
        }));
        if last_column {
            x = half;
            y = bottom;
        } else {
            x = right;
        }
    }
    if near(x, half) && near(y + half, size.height) {
        for (id, edges) in placements {
            out.block_styles.get_mut(&id).unwrap().style.collapsed_cell_edges = Some(edges);
        }
    }
}

fn is_table_section(node: &Node, section_name: &str) -> bool {
    if let Some(elem) = node.element_data() {
        elem.name.local.as_ref() == section_name
    } else {
        false
    }
}

fn collect_table_cells(
    doc: &BaseDocument,
    node_id: usize,
    is_header: bool,
    ctx: &mut ConvertContext<'_>,
    depth: usize,
    out: &mut crate::drawables::Drawables,
) {
    if depth >= MAX_DOM_DEPTH {
        return;
    }
    let Some(node) = doc.get_node(node_id) else {
        return;
    };

    let layout_children_guard = node.layout_children.borrow();
    let effective_children = layout_children_guard.as_deref().unwrap_or(&node.children);
    for &child_id in effective_children {
        let Some(child_node) = doc.get_node(child_id) else {
            continue;
        };
        if matches!(&child_node.data, NodeData::Comment) {
            continue;
        }
        if is_non_visual_element(child_node) {
            continue;
        }

        let cw = child_node.final_layout.size.width.as_px().in_pt();
        let ch = child_node.final_layout.size.height.as_px().in_pt();

        let child_effective_is_empty = child_node
            .layout_children
            .borrow()
            .as_deref()
            .unwrap_or(&child_node.children)
            .is_empty();
        if ch == Pt::ZERO && cw == Pt::ZERO && !child_effective_is_empty {
            let child_is_header = is_header || is_table_section(child_node, "thead");
            collect_table_cells(doc, child_id, child_is_header, ctx, depth + 1, out);
            continue;
        }

        if ch == Pt::ZERO && cw == Pt::ZERO {
            continue;
        }

        // Actual cell — recurse via convert_node so its block / paragraph
        // entries land in the standard maps.
        convert_node(doc, child_id, ctx, depth + 1, out);
    }
}

#[cfg(test)]
mod tests {
    // --- overflow: hidden on <table> — clip_descendants path ---
    //
    // A table with `overflow: hidden` (or any non-Visible overflow) triggers
    // `has_overflow_clip()` → `clipping = true` → `draw_mark()` fires →
    // the `if let Some(mark) = mark { ... entry.clip_descendants = ... }` block
    // executes (lines 62–70 of table.rs). Without this test that entire block
    // is dead from the test runner's perspective.
    #[test]
    fn table_overflow_hidden_produces_valid_pdf() {
        let html = "<!DOCTYPE html><html><body>\
            <table style=\"overflow: hidden; width: 200px;\">\
                <tr><td style=\"width: 100px; height: 20px;\">Cell</td></tr>\
            </table>\
            </body></html>";
        let pdf = crate::engine::Engine::builder()
            .build()
            .render(html)
            .expect("render");
        assert!(pdf.starts_with(b"%PDF"));
    }

    // Targeted assertion: `clip_descendants` must be non-empty for a table
    // with `overflow: hidden` that contains real cell content.  This verifies
    // the assignment `entry.clip_descendants = descendants` (table.rs:70)
    // rather than just confirming the engine doesn't panic.
    #[test]
    fn table_overflow_hidden_populates_clip_descendants() {
        use crate::units::F32Units;
        use std::ops::DerefMut;

        let html = "<!DOCTYPE html><html><body>\
            <table style=\"overflow: hidden; width: 200px;\">\
                <tr><td style=\"width: 100px; height: 20px;\">A</td></tr>\
            </table>\
            </body></html>";

        let mut doc = crate::blitz_adapter::parse_and_layout(
            html,
            595.0_f32.as_px(),
            842.0_f32.as_px(),
            &[],
            true,
        );
        let column_styles = crate::blitz_adapter::extract_column_style_table(&doc, &[]);
        let multicol_geometry = crate::multicol_layout::run_pass(doc.deref_mut(), &column_styles);
        let pagination_geometry = crate::pagination_layout::run_pass(doc.deref_mut(), 842.0);
        let running_store = crate::gcpm::running::RunningElementStore::new();
        let mut ctx = crate::convert::ConvertContext {
            running_store: &running_store,
            assets: None,
            font_cache: Default::default(),
            string_set_by_node: Default::default(),
            counter_ops_by_node: Default::default(),
            bookmark_by_node: Default::default(),
            column_styles,
            multicol_geometry,
            pagination_geometry,
            link_cache: Default::default(),
            viewport_size_px: Some((595.0, 842.0)),
        };
        let d = crate::convert::dom_to_drawables(&doc, &mut ctx);

        assert!(!d.tables.is_empty(), "table entry must exist");
        let has_clipped = d.tables.values().any(|t| !t.clip_descendants.is_empty());
        assert!(
            has_clipped,
            "a table with overflow: hidden must have non-empty clip_descendants"
        );
    }

    // --- comment node inside <tbody> ---
    //
    // HTML5 keeps comment nodes inside their table-section parent rather than
    // foster-parenting them. `collect_table_cells` must skip them via the
    // `NodeData::Comment` guard (table.rs:104) rather than trying to lay them
    // out, so the real cell content still reaches the drawable maps.
    #[test]
    fn table_comment_in_tbody_produces_valid_pdf() {
        let html = "<!DOCTYPE html><html><body>\
            <table>\
                <tbody>\
                    <!-- comment node exercises NodeData::Comment guard -->\
                    <tr><td>Cell</td></tr>\
                </tbody>\
            </table>\
            </body></html>";
        let pdf = crate::engine::Engine::builder()
            .build()
            .render(html)
            .expect("render");
        assert!(pdf.starts_with(b"%PDF"));
    }

    // Regression: a table entry must be created even when the only content
    // before the first real row is an HTML comment.
    #[test]
    fn table_comment_before_rows_still_registers_table_entry() {
        use crate::units::F32Units;
        use std::ops::DerefMut;

        let html = "<!DOCTYPE html><html><body>\
            <table>\
                <tbody>\
                    <!-- comment before rows -->\
                    <tr><td style=\"width:50px;height:20px\">A</td></tr>\
                </tbody>\
            </table>\
            </body></html>";

        let mut doc = crate::blitz_adapter::parse_and_layout(
            html,
            595.0_f32.as_px(),
            842.0_f32.as_px(),
            &[],
            true,
        );
        let column_styles = crate::blitz_adapter::extract_column_style_table(&doc, &[]);
        let multicol_geometry = crate::multicol_layout::run_pass(doc.deref_mut(), &column_styles);
        let pagination_geometry = crate::pagination_layout::run_pass(doc.deref_mut(), 842.0);
        let running_store = crate::gcpm::running::RunningElementStore::new();
        let mut ctx = crate::convert::ConvertContext {
            running_store: &running_store,
            assets: None,
            font_cache: Default::default(),
            string_set_by_node: Default::default(),
            counter_ops_by_node: Default::default(),
            bookmark_by_node: Default::default(),
            column_styles,
            multicol_geometry,
            pagination_geometry,
            link_cache: Default::default(),
            viewport_size_px: Some((595.0, 842.0)),
        };
        let d = crate::convert::dom_to_drawables(&doc, &mut ctx);

        assert!(
            !d.tables.is_empty(),
            "table entry must be present in drawables even when tbody has a leading comment"
        );
        // Stronger assertion: the cell content must also have been converted.
        // `collect_table_cells` inserts `<td>` content via `convert_node`, which
        // produces paragraph entries for inline text. A non-empty `paragraphs`
        // map proves `collect_table_cells` walked past the comment and processed
        // the real `<tr><td>` — something `!d.tables.is_empty()` alone cannot
        // verify, since `TableEntry` is inserted before the child walk.
        assert!(
            !d.paragraphs.is_empty(),
            "cell content must be converted to paragraph drawables, \
             proving collect_table_cells walked past the comment node"
        );
    }
}
