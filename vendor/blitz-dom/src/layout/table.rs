use std::{ops::Range, sync::Arc};

use markup5ever::local_name;
use style::values::specified::box_::{DisplayInside, DisplayOutside};
use style::{
    Atom,
    computed_values::{border_collapse::T as BorderCollapse, table_layout::T as TableLayout},
};
use taffy::{
    AvailableSpace, Dimension, LayoutPartialTree as _, MaybeResolve, ResolveOrZero,
    TrackSizingFunction, compute_grid_layout, compute_leaf_layout, style_helpers,
};

use crate::BaseDocument;

use super::damage::{CONSTRUCT_BOX, CONSTRUCT_DESCENDENT, CONSTRUCT_FC, quantize_box_spacing};
use super::{css_layout_length, resolve_calc_value};

pub struct TableTreeWrapper<'doc> {
    pub(crate) doc: &'doc mut BaseDocument,
    pub(crate) ctx: Arc<TableContext>,
    pub(crate) resolved_style: Option<taffy::Style<Atom>>,
}

#[derive(Debug, Clone)]
pub struct TableContext {
    style: taffy::Style<Atom>,
    items: Vec<TableItem>,
    fixed_percent_columns: Option<Vec<TableColumn>>,
    pub(crate) uniform_cell_border: Option<taffy::LengthPercentage>,
}

#[derive(Debug, Clone, Copy)]
struct TableColumn {
    size: Dimension,
    percent_inset: f32,
}

impl TableTreeWrapper<'_> {
    pub(crate) fn compute_table_layout(
        &mut self,
        node_id: taffy::NodeId,
        mut inputs: taffy::tree::LayoutInput,
    ) -> taffy::LayoutOutput {
        let parent = self.doc.nodes[usize::from(node_id)]
            .layout_parent
            .get()
            .map(|id| &self.doc.nodes[id]);
        if parent.is_some_and(|parent| parent.style.display == taffy::Display::Block)
            && let AvailableSpace::Definite(available) = inputs.available_space.width
            && inputs.known_dimensions.width.is_none()
        {
            // Taffy passes the parent's border-box width as parent_size for
            // block children. A table's percentage width uses the content box.
            let margins = self
                .ctx
                .style
                .margin
                .resolve_or_zero(inputs.parent_size.width, resolve_calc_value);
            inputs.parent_size.width = Some(available + margins.left + margins.right);
        }
        self.resolved_style = self.ctx.resolve_percent_grid(&inputs);
        compute_grid_layout(self, node_id, inputs)
    }
}

impl TableContext {
    fn resolve_percent_grid(
        &self,
        inputs: &taffy::tree::LayoutInput,
    ) -> Option<taffy::Style<Atom>> {
        let columns = self.fixed_percent_columns.as_deref()?;
        let style = &self.style;
        // A declared but unresolved percentage width can occur during
        // intrinsic measurement. Resolve the tracks once the width is known.
        let parent_width = inputs.parent_size.width;
        let preferred_width = style
            .size
            .width
            .maybe_resolve(parent_width, resolve_calc_value)?;
        let padding = style
            .padding
            .resolve_or_zero(parent_width, resolve_calc_value);
        let border = style
            .border
            .resolve_or_zero(parent_width, resolve_calc_value);
        let border_padding = padding.left + padding.right + border.left + border.right;
        let sizing_adjustment = if style.box_sizing == taffy::BoxSizing::ContentBox {
            border_padding
        } else {
            0.0
        };
        let mut width = inputs
            .known_dimensions
            .width
            .unwrap_or(preferred_width + sizing_adjustment);
        if let Some(max_width) = style
            .max_size
            .width
            .maybe_resolve(parent_width, resolve_calc_value)
        {
            width = width.min(max_width + sizing_adjustment);
        }
        if let Some(min_width) = style
            .min_size
            .width
            .maybe_resolve(parent_width, resolve_calc_value)
        {
            width = width.max(min_width + sizing_adjustment);
        }
        let inner_width = (width - border_padding).max(0.0);
        let spacing = style
            .gap
            .width
            .resolve_or_zero(Some(inner_width), resolve_calc_value);
        let track_space = (inner_width - spacing * columns.len().saturating_sub(1) as f32).max(0.0);
        let mut resolved = style.clone();
        resolved.grid_template_columns = resolve_percent_tracks(columns, track_space);
        Some(resolved)
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum TableItemKind {
    Row,
    Cell,
}

#[derive(Debug, Clone)]
pub struct TableItem {
    kind: TableItemKind,
    node_id: usize,
    style: taffy::Style<Atom>,
}

pub(crate) fn build_table_context(
    doc: &mut BaseDocument,
    table_root_node_id: usize,
) -> (TableContext, Vec<usize>) {
    let mut items: Vec<TableItem> = Vec::new();
    let mut row = 0u16;
    let mut col = 0u16;

    let root_node = &mut doc.nodes[table_root_node_id];

    let children = std::mem::take(&mut root_node.children);

    let Some(stylo_styles) = root_node.primary_styles() else {
        panic!("Ignoring table because it has no styles");
    };

    let mut style = stylo_taffy::to_taffy_style(&stylo_styles);
    style.grid_auto_columns = Vec::new();
    style.grid_auto_rows = Vec::new();

    let is_fixed = match stylo_styles.clone_table_layout() {
        TableLayout::Fixed => true,
        TableLayout::Auto => false,
    };
    let collapsed = stylo_styles.clone_border_collapse() == BorderCollapse::Collapse;

    drop(stylo_styles);

    let mut columns = Vec::new();
    for child_id in children.iter().copied() {
        collect_table_cells(
            doc,
            child_id,
            is_fixed,
            collapsed,
            &mut row,
            &mut col,
            &mut items,
            &mut columns,
        );
    }
    if is_fixed {
        apply_column_widths(doc, &children, &mut columns);
    }

    // Adjacent cells in a uniform collapsed grid share one border.
    // Mixed-width borders require conflict resolution.
    let uniform_cell_border = collapsed.then(|| uniform_half_border(&items)).flatten();
    if let Some(border) = uniform_cell_border {
        if style.border.resolve_or_zero(None, resolve_calc_value) == taffy::Rect::ZERO {
            // The outside halves belong to the table's border box. Keep
            // the tracks between the centers of the outer edges.
            style.padding = taffy::Rect {
                top: border,
                right: border,
                bottom: border,
                left: border,
            };
        }
        for item in &mut items {
            if item.kind == TableItemKind::Cell {
                item.style.border = taffy::Rect {
                    top: border,
                    right: border,
                    bottom: border,
                    left: border,
                };
            }
        }
    }

    style.grid_template_columns = columns
        .iter()
        .map(|column| TrackSizingFunction::from(column.size).into())
        .collect();
    let fixed_percent_columns = (is_fixed
        && !style.size.width.is_auto()
        && columns
            .iter()
            .any(|column| column.size.tag() == taffy::CompactLength::PERCENT_TAG))
    .then_some(columns);
    style.grid_template_rows = vec![style_helpers::auto(); row as usize];

    let layout_children = items
        .iter()
        .filter(|item| item.kind == TableItemKind::Cell)
        .map(|cell| cell.node_id)
        .collect();
    let root_node = &mut doc.nodes[table_root_node_id];
    root_node.children = children;

    (
        TableContext {
            style,
            items,
            fixed_percent_columns,
            uniform_cell_border,
        },
        layout_children,
    )
}

fn uniform_half_border(items: &[TableItem]) -> Option<taffy::LengthPercentage> {
    let mut edges = items
        .iter()
        .filter(|item| item.kind == TableItemKind::Cell)
        .flat_map(|item| {
            let border = item.style.border;
            [border.top, border.right, border.bottom, border.left]
        });
    let edge = edges.next()?;
    let width = edge.resolve_or_zero(None, resolve_calc_value);
    (width > 0.0 && edges.all(|other| other == edge)).then(|| style_helpers::length(width / 2.0))
}

fn resolve_percent_tracks(
    columns: &[TableColumn],
    width: f32,
) -> Vec<taffy::GridTemplateComponent<Atom>> {
    use taffy::CompactLength as Length;

    if let Some((last, others)) = columns.split_last()
        && columns.iter().all(|column| column.size.tag() == Length::PERCENT_TAG)
    {
        let width = css_layout_length(width);
        let preferred = |column: &TableColumn| {
            css_layout_length(column.size.value() * width) + column.percent_inset
        };
        let total = others.iter().map(preferred).sum::<f32>() + preferred(last);
        if total > 0.0 {
            // Resolve percentage lengths before rescaling, then assign the
            // leftover layout units to the final column.
            let scale = width / total;
            let mut remainder = width;
            let mut tracks = Vec::with_capacity(columns.len());
            for column in others {
                let track = css_layout_length(preferred(column) * scale).min(remainder);
                remainder -= track;
                tracks.push(style_helpers::length(track));
            }
            tracks.push(style_helpers::length(remainder));
            return tracks;
        }
    }

    let mut fixed_width = 0.0;
    let mut percent_total = 0.0_f32;
    let mut percent_insets = 0.0;
    let mut auto_count = 0;
    for column in columns {
        match column.size.tag() {
            Length::LENGTH_TAG => fixed_width += column.size.value(),
            Length::PERCENT_TAG => {
                percent_total += column.size.value();
                percent_insets += column.percent_inset;
            }
            _ => auto_count += 1,
        }
    }
    // Percentages address the grid width. Content-box cells contribute
    // their horizontal insets before proportional distribution.
    let percent_basis = width / percent_total.max(1.0);
    let desired_percent = percent_basis * percent_total + percent_insets;
    let remaining = (width - fixed_width).max(0.0);
    let percent_width = if auto_count == 0 && fixed_width == 0.0 {
        remaining
    } else {
        remaining.min(desired_percent)
    };
    let percent_scale = if desired_percent > 0.0 {
        percent_width / desired_percent
    } else {
        0.0
    };
    let free_width = remaining - percent_width;

    columns
        .iter()
        .map(|column| {
            let track = match column.size.tag() {
                Length::PERCENT_TAG => {
                    (column.size.value() * percent_basis + column.percent_inset) * percent_scale
                }
                Length::LENGTH_TAG if auto_count == 0 && fixed_width > 0.0 => {
                    column.size.value() * (1.0 + free_width / fixed_width)
                }
                Length::LENGTH_TAG => column.size.value(),
                _ => free_width / auto_count as f32,
            };
            style_helpers::length(track)
        })
        .collect()
}

fn apply_column_widths(doc: &BaseDocument, children: &[usize], widths: &mut [TableColumn]) {
    let mut tracks = widths.iter_mut();
    for group in children.iter().map(|id| &doc.nodes[*id]) {
        let Some(style) = group.primary_styles() else {
            continue;
        };
        if style.clone_display().inside() != DisplayInside::TableColumnGroup {
            continue;
        }
        let group_width = stylo_taffy::to_taffy_style(&style).size.width;
        let columns = group.children.iter().filter_map(|id| {
            let column = &doc.nodes[*id];
            let style = column.primary_styles()?;
            (style.clone_display().inside() == DisplayInside::TableColumn).then(|| {
                let width = stylo_taffy::to_taffy_style(&style).size.width;
                let width = if width.is_auto() { group_width } else { width };
                (column.attr(local_name!("span")), width)
            })
        });
        let mut columns = columns.peekable();
        let implicit_group = columns.peek().is_none();
        for (span, width) in
            columns.chain(implicit_group.then(|| (group.attr(local_name!("span")), group_width)))
        {
            let span = span
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 1000);
            for _ in 0..span {
                let Some(track) = tracks.next() else {
                    return;
                };
                if !width.is_auto() {
                    let width = if width.tag() == taffy::CompactLength::LENGTH_TAG {
                        Dimension::length(css_layout_length(width.value()))
                    } else {
                        width
                    };
                    *track = TableColumn {
                        size: width,
                        percent_inset: 0.0,
                    };
                }
            }
        }
    }
}

fn collect_table_cells(
    doc: &mut BaseDocument,
    node_id: usize,
    is_fixed: bool,
    collapsed: bool,
    row: &mut u16,
    col: &mut u16,
    cells: &mut Vec<TableItem>,
    columns: &mut Vec<TableColumn>,
) {
    let node = &doc.nodes[node_id];

    if !node.is_element() {
        return;
    }

    let Some(display) = node.primary_styles().map(|s| s.clone_display()) else {
        println!("Ignoring table descendent because it has no styles");
        return;
    };

    if display.outside() == DisplayOutside::None {
        node.remove_damage(CONSTRUCT_DESCENDENT | CONSTRUCT_FC | CONSTRUCT_BOX);
        return;
    }

    match display.inside() {
        DisplayInside::TableRowGroup
        | DisplayInside::TableHeaderGroup
        | DisplayInside::TableFooterGroup
        | DisplayInside::Contents => {
            let children = std::mem::take(&mut doc.nodes[node_id].children);
            for child_id in children.iter().copied() {
                doc.nodes[child_id]
                    .remove_damage(CONSTRUCT_DESCENDENT | CONSTRUCT_FC | CONSTRUCT_BOX);
                collect_table_cells(doc, child_id, is_fixed, collapsed, row, col, cells, columns);
            }
            doc.nodes[node_id].children = children;
        }
        DisplayInside::TableRow => {
            node.remove_damage(CONSTRUCT_DESCENDENT | CONSTRUCT_FC | CONSTRUCT_BOX);
            *row += 1;
            *col = 0;

            {
                let stylo_style = &node.primary_styles().unwrap();
                let mut style = stylo_taffy::to_taffy_style(stylo_style);
                style.grid_column = taffy::Line {
                    start: style_helpers::line(0),
                    end: style_helpers::line(-1),
                };
                style.grid_row = taffy::Line {
                    start: style_helpers::line(*row as i16),
                    end: style_helpers::span(1),
                };
                cells.push(TableItem {
                    kind: TableItemKind::Row,
                    node_id,
                    style,
                });
            }

            let children = std::mem::take(&mut doc.nodes[node_id].children);
            for child_id in children.iter().copied() {
                collect_table_cells(doc, child_id, is_fixed, collapsed, row, col, cells, columns);
            }
            doc.nodes[node_id].children = children;
        }
        DisplayInside::TableCell => {
            // node.remove_damage(CONSTRUCT_DESCENDENT | CONSTRUCT_FC | CONSTRUCT_BOX);
            let stylo_style = &node.primary_styles().unwrap();
            let colspan: u16 = node
                .attr(local_name!("colspan"))
                .and_then(|val| val.parse().ok())
                .unwrap_or(1)
                .clamp(1, 1000);
            let mut style = stylo_taffy::to_taffy_style(stylo_style);
            quantize_box_spacing(&mut style);
            let start = usize::from(*col);
            let end = start + usize::from(colspan);
            if end > columns.len() {
                columns.resize(
                    end,
                    TableColumn {
                        size: style_helpers::auto(),
                        percent_inset: 0.0,
                    },
                );
            }

            if *row == 1 {
                let span = f32::from(colspan);
                let mut percent_inset = 0.0;
                let size = match style.size.width.tag() {
                    taffy::CompactLength::LENGTH_TAG => {
                        let len = style.size.width.value();
                        let outer_width = if style.box_sizing == taffy::BoxSizing::ContentBox {
                            let padding = style.padding.resolve_or_zero(None, resolve_calc_value);
                            len + padding.left + padding.right
                        } else {
                            len
                        };
                        style_helpers::length(outer_width / span)
                    }
                    taffy::CompactLength::PERCENT_TAG => {
                        if is_fixed
                            && colspan == 1
                            && style.box_sizing == taffy::BoxSizing::ContentBox
                        {
                            let padding = style.padding.resolve_or_zero(None, resolve_calc_value);
                            let border = style.border.resolve_or_zero(None, resolve_calc_value);
                            let border_width = border.left + border.right;
                            percent_inset = padding.left + padding.right
                                + if collapsed {
                                    border_width / 2.0
                                } else {
                                    border_width
                                };
                        }
                        style_helpers::percent(style.size.width.value() / span)
                    }
                    _ => style_helpers::auto(),
                };
                columns[start..end].fill(TableColumn {
                    size,
                    percent_inset,
                });
            } else if !is_fixed
                && (*col as usize) < columns.len()
                && taffy::CompactLength::LENGTH_TAG == style.size.width.tag()
            {
                let new_len = style.size.width.value();
                let column = &mut columns[*col as usize];
                let tag = column.size.tag();
                let value = column.size.value();
                column.size = match tag {
                    taffy::CompactLength::LENGTH_TAG => style_helpers::length(value.max(new_len)),
                    taffy::CompactLength::AUTO_TAG => style_helpers::length(new_len),
                    taffy::CompactLength::PERCENT_TAG => style_helpers::percent(value),
                    _ => unreachable!(),
                }
            }

            style.grid_column = taffy::Line {
                start: style_helpers::line((*col + 1) as i16),
                end: style_helpers::span(colspan),
            };
            style.grid_row = taffy::Line {
                start: style_helpers::line(*row as i16),
                end: style_helpers::span(1),
            };
            style.size.width = style_helpers::auto();
            cells.push(TableItem {
                kind: TableItemKind::Cell,
                node_id,
                style,
            });

            *col += colspan;
        }
        DisplayInside::Flow
        | DisplayInside::FlowRoot
        | DisplayInside::Flex
        | DisplayInside::Grid => {
            node.remove_damage(CONSTRUCT_DESCENDENT | CONSTRUCT_FC | CONSTRUCT_BOX);
            // Probably a table caption: ignore
            // println!(
            //     "Warning: ignoring non-table typed descendent of table ({:?})",
            //     display.inside()
            // );
        }
        DisplayInside::TableColumnGroup | DisplayInside::TableColumn | DisplayInside::Table => {
            node.remove_damage(CONSTRUCT_DESCENDENT | CONSTRUCT_FC | CONSTRUCT_BOX);
            //Ignore
        }
        DisplayInside::None => {
            node.remove_damage(CONSTRUCT_DESCENDENT | CONSTRUCT_FC | CONSTRUCT_BOX);
            // Ignore
        }
    }
}

pub struct RangeIter(Range<usize>);

impl Iterator for RangeIter {
    type Item = taffy::NodeId;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(taffy::NodeId::from)
    }
}

impl taffy::TraversePartialTree for TableTreeWrapper<'_> {
    type ChildIter<'a>
        = RangeIter
    where
        Self: 'a;

    #[inline(always)]
    fn child_ids(&self, _node_id: taffy::NodeId) -> Self::ChildIter<'_> {
        RangeIter(0..self.ctx.items.len())
    }

    #[inline(always)]
    fn child_count(&self, node_id: taffy::NodeId) -> usize {
        self.doc.child_count(node_id)
    }

    #[inline(always)]
    fn get_child_id(&self, _node_id: taffy::NodeId, index: usize) -> taffy::NodeId {
        index.into()
    }
}
impl taffy::TraverseTree for TableTreeWrapper<'_> {}

impl taffy::LayoutPartialTree for TableTreeWrapper<'_> {
    type CoreContainerStyle<'a>
        = &'a taffy::Style<Atom>
    where
        Self: 'a;

    type CustomIdent = Atom;

    fn get_core_container_style(&self, _node_id: taffy::NodeId) -> &taffy::Style<Atom> {
        self.resolved_style.as_ref().unwrap_or(&self.ctx.style)
    }

    fn resolve_calc_value(&self, calc_ptr: *const (), parent_size: f32) -> f32 {
        resolve_calc_value(calc_ptr, parent_size)
    }

    fn set_unrounded_layout(&mut self, node_id: taffy::NodeId, layout: &taffy::Layout) {
        let node_id = taffy::NodeId::from(self.ctx.items[usize::from(node_id)].node_id);
        self.doc.set_unrounded_layout(node_id, layout)
    }

    fn compute_child_layout(
        &mut self,
        node_id: taffy::NodeId,
        inputs: taffy::tree::LayoutInput,
    ) -> taffy::LayoutOutput {
        let cell = &self.ctx.items[usize::from(node_id)];
        match cell.kind {
            TableItemKind::Row => {
                compute_leaf_layout(inputs, &cell.style, resolve_calc_value, |_, _| {
                    taffy::Size::ZERO
                })
            }
            TableItemKind::Cell => {
                let node_id = taffy::NodeId::from(cell.node_id);
                self.doc.compute_child_layout(node_id, inputs)
            }
        }
    }
}

impl taffy::LayoutGridContainer for TableTreeWrapper<'_> {
    type GridContainerStyle<'a>
        = &'a taffy::Style<Atom>
    where
        Self: 'a;

    type GridItemStyle<'a>
        = &'a taffy::Style<Atom>
    where
        Self: 'a;

    fn get_grid_container_style(&self, node_id: taffy::NodeId) -> Self::GridContainerStyle<'_> {
        self.get_core_container_style(node_id)
    }

    fn get_grid_child_style(&self, child_node_id: taffy::NodeId) -> Self::GridItemStyle<'_> {
        &self.ctx.items[usize::from(child_node_id)].style
    }
}
