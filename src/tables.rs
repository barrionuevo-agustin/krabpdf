use blitz_dom::{BaseDocument, Node, NodeData, QualName, local_name, ns};
use style::computed_values::{
    border_collapse::T as BorderCollapse, table_layout::T as TableLayout,
    text_wrap_mode::T as TextWrapMode,
};

/// A rectangular auto-layout table with collapsed, uniform borders and text cells.
/// Complex tables continue to use Blitz. A table represented as a grid there has correct cell
/// glyph metrics, but allocates columns differently from the CSS automatic table algorithm.
pub struct AutoTable {
    id: usize,
    columns: Vec<f32>,
    rows: Vec<usize>,
    border: f32,
}

impl AutoTable {
    pub fn containing_table(dom: &BaseDocument, id: usize) -> Option<usize> {
        let node = dom.get_node(id)?;
        match node.element_data()?.name.local.as_ref() {
            "table" => Some(id),
            "tr" => {
                let group = dom.get_node(node.parent?)?;
                let table = dom.get_node(group.parent?)?;
                (table.element_data()?.name.local == local_name!("table")).then_some(table.id)
            }
            _ => None,
        }
    }

    pub fn from_layout(dom: &BaseDocument, id: usize) -> Option<Self> {
        let table = dom.get_node(id)?;
        let style = table.primary_styles()?;
        if style.clone_table_layout() != TableLayout::Auto
            || style.clone_border_collapse() != BorderCollapse::Collapse
        {
            return None;
        }

        let mut rows = Vec::new();
        for group in elements(dom, table) {
            if group
                .element_data()
                .is_some_and(|el| matches!(el.name.local.as_ref(), "thead" | "tbody" | "tfoot"))
            {
                rows.extend(elements(dom, group));
            } else {
                return None;
            }
        }
        let count = elements(dom, rows.first()?).count();
        if count == 0 || count > 64 || rows.len() > 2048 {
            return None;
        }

        // Grid rounding may turn the two halves of a shared edge into
        // different integers. Use the authored border for column sizing.
        let border = elements(dom, rows[0])
            .next()?
            .primary_styles()?
            .clone_border_top_width()
            .to_f32_px();
        let mut minimum = vec![0.0_f32; count];
        let mut preferred = vec![0.0_f32; count];
        for row in &rows {
            if row.element_data()?.name.local != local_name!("tr")
                || elements(dom, row).count() != count
            {
                return None;
            }
            for (index, cell) in elements(dom, row).enumerate() {
                let element = cell.element_data()?;
                if !matches!(element.name.local.as_ref(), "th" | "td")
                    || cell.attr(local_name!("colspan")).is_some()
                    || cell.attr(local_name!("rowspan")).is_some()
                {
                    return None;
                }
                let style = cell.primary_styles()?;
                if !style.clone_width().is_auto() || !style.clone_height().is_auto() {
                    return None;
                }
                if [
                    style.clone_border_top_width(),
                    style.clone_border_right_width(),
                    style.clone_border_bottom_width(),
                    style.clone_border_left_width(),
                ]
                .into_iter()
                .any(|side| side.to_f32_px() != border)
                {
                    return None;
                }
                let shaped = element.inline_layout_data.as_ref()?;
                if shaped.layout.has_atomic_inline_boxes() {
                    return None;
                }
                let sizes = shaped.layout.calculate_content_widths();
                let min = if style.clone_text_wrap_mode() == TextWrapMode::Nowrap {
                    sizes.max
                } else {
                    sizes.min
                };
                let padding = cell.unrounded_layout.padding;
                let edges = padding.left + padding.right + border;
                minimum[index] = minimum[index].max(round_up_intrinsic_width(min + edges));
                preferred[index] =
                    preferred[index].max(round_up_intrinsic_width(sizes.max + edges));
            }
        }

        // The outside halves of the collapsed edges are outside the column widths.
        let available = (table.unrounded_layout.size.width - border).max(0.0);
        let columns = distribute_columns(&minimum, &preferred, available);
        Some(Self {
            id,
            columns,
            rows: rows.iter().map(|row| row.id).collect(),
            border,
        })
    }

    pub fn offset_height(&self, dom: &BaseDocument, id: usize) -> Option<f32> {
        if self.id == id {
            return self.rows.iter().try_fold(self.border, |total, id| {
                Some(total + self.row_height(dom, *id)?)
            });
        }
        self.rows
            .contains(&id)
            .then(|| self.row_height(dom, id))
            .flatten()
    }

    fn row_height(&self, dom: &BaseDocument, id: usize) -> Option<f32> {
        let row = dom.get_node(id)?;
        let mut height = 0.0_f32;
        for (cell, column) in elements(dom, row).zip(&self.columns) {
            let padding = cell.unrounded_layout.padding;
            let available = (column - padding.left - padding.right - self.border).max(0.0);
            let text = cell.element_data()?.inline_layout_data.as_ref()?;
            let mut shaped = text.layout.clone();
            let style = cell.primary_styles()?;
            let wrap = style.clone_text_wrap_mode() != TextWrapMode::Nowrap;
            shaped.break_all_lines(wrap.then_some(available));
            let text_height = text.height_for(&shaped);
            height = height.max(text_height + padding.top + padding.bottom + self.border);
        }
        Some(height)
    }

    pub fn preserve_column_widths(&self, dom: &mut BaseDocument) {
        let first = dom
            .get_node(self.rows[0])
            .expect("first table row is still present");
        let mut edits = Vec::with_capacity(self.columns.len() + 1);
        for (cell, width) in elements(dom, first).zip(&self.columns) {
            edits.push((
                cell.id,
                format!("box-sizing:border-box!important;width:{width}px!important;"),
            ));
        }
        edits.push((self.id, "table-layout:fixed!important;".into()));
        for (id, css) in edits {
            let original = dom
                .get_node(id)
                .and_then(|node| node.attr(local_name!("style")))
                .unwrap_or_default();
            let declaration = format!("{original};{css}");
            dom.mutate().set_attribute(
                id,
                QualName::new(None, ns!(), local_name!("style")),
                &declaration,
            );
        }
    }
}

fn elements<'a>(dom: &'a BaseDocument, parent: &'a Node) -> impl Iterator<Item = &'a Node> {
    parent
        .children
        .iter()
        .filter_map(|id| dom.get_node(*id))
        .filter(|child| matches!(&child.data, NodeData::Element(_)))
}

fn round_up_intrinsic_width(width: f32) -> f32 {
    (width * 64.0).ceil() / 64.0
}

fn distribute_columns(minimum: &[f32], preferred: &[f32], available: f32) -> Vec<f32> {
    let min: f32 = minimum.iter().sum();
    let max: f32 = preferred.iter().sum();
    if available <= min {
        return minimum.to_vec();
    }
    let mut widths: Vec<f32> = if available <= max {
        let share = (available - min) / (max - min);
        minimum
            .iter()
            .zip(preferred)
            .map(|(min, max)| min + (max - min) * share)
            .collect()
    } else if max <= 0.0 {
        vec![available / preferred.len() as f32; preferred.len()]
    } else {
        preferred
            .iter()
            .map(|width| width * available / max)
            .collect()
    };
    // Fractional shares stay within their column. The final track absorbs
    // the rounding remainder so the collapsed outer edges keep their width.
    if let Some((last, first)) = widths.split_last_mut() {
        for width in first.iter_mut() {
            *width = (*width * 64.0).floor() / 64.0;
        }
        *last = (available - first.iter().sum::<f32>()).max(0.0);
    }
    widths
}

#[cfg(test)]
mod tests {
    use super::*;
    use fulgur::units::F32Units;

    #[test]
    fn proportional_columns_keep_the_allocated_width() {
        let columns = distribute_columns(&[1.0, 1.0, 1.0], &[2.0, 3.0, 7.0], 13.0);
        assert_eq!(columns, [2.15625, 3.25, 7.59375]);
        assert_eq!(columns.iter().sum::<f32>(), 13.0);
    }

    #[test]
    fn collapsed_table_uses_the_same_tracks_for_script_and_render_layout() {
        let html = r#"<!doctype html>
            <style>
                table { border-collapse: collapse; width: 240px; }
                td { padding: 8px; border: 1px solid; font: 12px Arial, sans-serif; }
            </style>
            <table><tr><td>A</td><td>Description</td></tr>
            <tr><td>B</td><td>Another description</td></tr></table>"#;
        let doc = fulgur::blitz_adapter::parse_and_layout(
            html,
            300.0_f32.as_px(),
            400.0_f32.as_px(),
            &[],
            true,
        );
        let id = doc.query_selector("table").unwrap().unwrap();
        let table = AutoTable::from_layout(&doc, id).expect("uniform collapsed edges");
        let row_id = table.rows[0];
        let first = elements(&doc, doc.get_node(row_id).unwrap())
            .next()
            .unwrap();
        assert_eq!(first.final_layout.location.x, 0.5);
        assert_eq!(
            table.offset_height(&doc, row_id),
            Some(first.final_layout.size.height)
        );
        assert_eq!(
            table.offset_height(&doc, id),
            Some(doc.get_node(id).unwrap().final_layout.size.height)
        );
    }

    #[test]
    fn narrow_table_cells_respect_nowrap_and_explicit_breaks() {
        let html = r#"<!doctype html>
            <style>
                table { table-layout: fixed; width: 48px; }
                td { width: 48px; font: 16px Arial, sans-serif; }
                .nowrap { white-space: nowrap; }
            </style>
            <table>
                <tr><td id="wrapped">USD 100.00</td></tr>
                <tr><td id="amount" class="nowrap">USD 100.00</td></tr>
                <tr><td id="explicit" class="nowrap">USD<br>100.00</td></tr>
            </table>"#;
        let doc = fulgur::blitz_adapter::parse_and_layout(
            html,
            300.0_f32.as_px(),
            400.0_f32.as_px(),
            &[],
            true,
        );
        let line_count = |selector| {
            let id = doc.query_selector(selector).unwrap().unwrap();
            doc.get_node(id)
                .unwrap()
                .element_data()
                .unwrap()
                .inline_layout_data
                .as_ref()
                .unwrap()
                .layout
                .lines()
                .count()
        };
        assert_eq!(line_count("#wrapped"), 2);
        assert_eq!(line_count("#amount"), 1);
        assert_eq!(line_count("#explicit"), 2);
    }
}
