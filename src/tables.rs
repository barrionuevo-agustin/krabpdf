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

        let border = elements(dom, rows[0]).next()?.final_layout.border.top;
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
                let layout = cell.final_layout;
                if [
                    layout.border.top,
                    layout.border.right,
                    layout.border.bottom,
                    layout.border.left,
                ]
                .into_iter()
                .any(|side| (side - border).abs() > 0.01)
                {
                    return None;
                }
                let shaped = element.inline_layout_data.as_ref()?;
                if !shaped.layout.inline_boxes().is_empty() {
                    return None;
                }
                let sizes = shaped.layout.calculate_content_widths();
                let min = if style.clone_text_wrap_mode() == TextWrapMode::Nowrap {
                    sizes.max
                } else {
                    sizes.min
                };
                let edges = layout.padding.left + layout.padding.right + border;
                minimum[index] = minimum[index].max(min + edges);
                preferred[index] = preferred[index].max(sizes.max + edges);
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
            let padding = cell.final_layout.padding;
            let available = (column - padding.left - padding.right - self.border).max(0.0);
            let mut shaped = cell
                .element_data()?
                .inline_layout_data
                .as_ref()?
                .layout
                .clone();
            let style = cell.primary_styles()?;
            let wrap = style.clone_text_wrap_mode() != TextWrapMode::Nowrap;
            shaped.break_all_lines(wrap.then_some(available));
            let text_height = if matches!(
                style.clone_line_height(),
                style::values::computed::LineHeight::Normal
            ) {
                shaped
                    .lines()
                    .map(|line| line.metrics().line_height.round())
                    .sum::<f32>()
            } else {
                shaped.height()
            };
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
            let padding = cell.final_layout.padding;
            // Blitz adds padding to a fixed first-row width when constructing its grid tracks.
            let content = (width - padding.left - padding.right).max(0.0);
            edits.push((cell.id, format!("width:{content:.4}px!important;")));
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

fn distribute_columns(minimum: &[f32], preferred: &[f32], available: f32) -> Vec<f32> {
    let min: f32 = minimum.iter().sum();
    let max: f32 = preferred.iter().sum();
    if available <= min {
        return minimum.to_vec();
    }
    if available <= max {
        let share = (available - min) / (max - min);
        return minimum
            .iter()
            .zip(preferred)
            .map(|(min, max)| min + (max - min) * share)
            .collect();
    }
    if max <= 0.0 {
        return vec![available / preferred.len() as f32; preferred.len()];
    }
    preferred
        .iter()
        .map(|width| width * available / max)
        .collect()
}

#[cfg(test)]
mod tests {
    use fulgur::units::F32Units;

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
