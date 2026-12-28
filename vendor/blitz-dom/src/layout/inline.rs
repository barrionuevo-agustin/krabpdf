use parley::AlignmentOptions;
use style::{computed_values::text_wrap_mode::T as TextWrapMode, values::computed::CSSPixelLength};
use taffy::{
    AvailableSpace, LayoutPartialTree as _, MaybeMath as _, MaybeResolve as _, NodeId, Position,
    ResolveOrZero as _, Size, compute_leaf_layout,
};

use super::resolve_calc_value;
use crate::BaseDocument;

const INLINE_MARGIN: u64 = 1 << 63;

pub(super) fn inline_margin_id(node_id: usize, right: bool) -> u64 {
    INLINE_MARGIN | ((node_id as u64) << 1) | u64::from(right)
}

fn inline_margin_box(id: u64) -> Option<(usize, bool)> {
    (id & INLINE_MARGIN != 0).then(|| (((id & !INLINE_MARGIN) >> 1) as usize, id & 1 != 0))
}

fn round_intrinsic_width(width: f32, scale: f32) -> f32 {
    (width / scale * 64.0).ceil() / 64.0 * scale
}

impl BaseDocument {
    pub(crate) fn compute_inline_layout(
        &mut self,
        node_id: usize,
        inputs: taffy::tree::LayoutInput,
    ) -> taffy::LayoutOutput {
        let scale = self.viewport.scale();

        // Take inline layout to satisfy borrow checker
        let mut inline_layout = self.nodes[node_id]
            .data
            .downcast_element_mut()
            .unwrap()
            .take_inline_layout()
            .unwrap();

        // TODO: eliminate clone
        let style = self.nodes[node_id].style.clone();
        let wrap = self.nodes[node_id]
            .primary_styles()
            .is_none_or(|style| style.clone_text_wrap_mode() != TextWrapMode::Nowrap);

        let output = compute_leaf_layout(
            inputs,
            &style,
            resolve_calc_value,
            |_known_dimensions, available_space| {
                // Short circuit if inline context contains no text or inline boxes
                if inline_layout.text.is_empty() && inline_layout.layout.inline_boxes().is_empty() {
                    return Size::ZERO;
                }

                let padding = style.padding.resolve_or_zero(inputs.parent_size, resolve_calc_value);
                let border = style.border.resolve_or_zero(inputs.parent_size, resolve_calc_value);
                let container_pb = padding + border;
                let inline_basis = inputs.known_dimensions.width
                    .map(|w| w - container_pb.horizontal_components().sum())
                    .or_else(|| available_space.width.into_option())
                    .unwrap_or(0.0).max(0.0);

                // Compute size of inline boxes and the margins of text spans.
                let child_inputs = taffy::tree::LayoutInput {
                    known_dimensions: Size::NONE,
                    available_space,
                    parent_size: available_space.into_options(),
                    ..inputs
                };
                for ibox in inline_layout.layout.inline_boxes_mut() {
                    if let Some((id, right)) = inline_margin_box(ibox.id) {
                        use ::style::values::generics::length::GenericMargin;
                        ibox.width = self.nodes[id].primary_styles().map_or(0.0, |style| {
                            let margins = style.get_margin();
                            let margin = if right { &margins.margin_right } else { &margins.margin_left };
                            match margin {
                                GenericMargin::LengthPercentage(length) => length.resolve(CSSPixelLength::new(inline_basis)).px() * scale,
                                _ => 0.0,
                            }
                        });
                        continue;
                    }
                    let style = &self.nodes[ibox.id as usize].style;
                    let margin = style
                        .margin
                        .resolve_or_zero(inputs.parent_size, resolve_calc_value);

                    if style.position == Position::Absolute {
                        ibox.width = 0.0;
                        ibox.height = 0.0;
                    } else {
                        let output = self.compute_child_layout(NodeId::from(ibox.id), child_inputs);
                        ibox.width = (margin.left + margin.right + output.size.width) * scale;
                        ibox.height = (margin.top + margin.bottom + output.size.height) * scale;
                    }
                }

                // Determine width
                let pbw = container_pb.horizontal_components().sum() * scale;

                let width = inputs
                    .known_dimensions
                    .width
                    .map(|w| (w * scale) - pbw)
                    .unwrap_or_else(|| {
                        // TODO: Cache content widths.
                        //
                        // This is a little tricky as the size of the inline boxes may depend on whether we are sizing under
                        // and a min-content or max-content constraint. So if we want to compute both widths in one pass then
                        // we need to store both a min-content and max-content size on each box.
                        let content_sizes = inline_layout.layout.calculate_content_widths();
                        let min_content = if wrap {
                            content_sizes.min
                        } else {
                            content_sizes.max
                        };
                        let computed_width = match available_space.width {
                            AvailableSpace::MinContent => min_content,
                            AvailableSpace::MaxContent => content_sizes.max,
                            AvailableSpace::Definite(limit) => {
                                (limit * scale).min(content_sizes.max).max(min_content)
                            }
                        };
                        let computed_width = round_intrinsic_width(computed_width, scale);
                        let style_width = style
                            .size
                            .width
                            .maybe_resolve(inputs.parent_size.width, resolve_calc_value)
                            .map(|w| w * scale);
                        let min_width = style
                            .min_size
                            .width
                            .maybe_resolve(inputs.parent_size.width, resolve_calc_value)
                            .map(|w| w * scale);
                        let max_width = style
                            .max_size
                            .width
                            .maybe_resolve(inputs.parent_size.width, resolve_calc_value)
                            .map(|w| w * scale);

                        (style_width)
                            .unwrap_or(computed_width + pbw)
                            .max(computed_width)
                            .maybe_clamp(min_width, max_width)
                            - pbw
                    });

                // Use the same soft-wrap policy when measuring and painting the text.
                // Parley still honors explicit line breaks with an unconstrained line width.
                let line_width = wrap.then_some(width);
                if inputs.run_mode == taffy::RunMode::ComputeSize {
                    // Height SHOULD be ignored if RequestedAxis is Horizontal, but currently that doesn't
                    // always seem to be the case. So we perform layout to obtain a height every time. We
                    // perform layout on a clone of the Layout to avoid clobbering the actual layout which
                    // was causing https://github.com/DioxusLabs/blitz/pull/247#issuecomment-3235111617
                    //
                    // Doing this does seem to be as slow as one might expect, and if it enables correct
                    // incremental layout then that is overall a big performance win.
                    //
                    // FIXME: avoid the need to clone the layout each time
                    let mut layout = inline_layout.clone();
                    layout.layout.break_all_lines(line_width);

                    return taffy::Size {
                        width: round_intrinsic_width(width, scale) / scale,
                        height: layout.height_for(&layout.layout) / scale,
                    };
                }

                // Perform inline layout
                inline_layout.layout.break_all_lines(line_width);

                let alignment = self.nodes[node_id]
                    .primary_styles()
                    .map(|s| {
                        use parley::layout::Alignment;
                        use style::values::specified::TextAlignKeyword;

                        match s.clone_text_align() {
                            TextAlignKeyword::Start => Alignment::Start,
                            TextAlignKeyword::Left => Alignment::Left,
                            TextAlignKeyword::Right => Alignment::Right,
                            TextAlignKeyword::Center => Alignment::Center,
                            TextAlignKeyword::Justify => Alignment::Justify,
                            TextAlignKeyword::End => Alignment::End,
                            TextAlignKeyword::MozCenter => Alignment::Center,
                            TextAlignKeyword::MozLeft => Alignment::Left,
                            TextAlignKeyword::MozRight => Alignment::Right,
                        }
                    })
                    .unwrap_or(parley::layout::Alignment::Start);

                inline_layout.layout.align(
                    Some(width),
                    alignment,
                    AlignmentOptions {
                        align_when_overflowing: false,
                    },
                );

                // Store sizes and positions of inline boxes
                for (line, metrics) in inline_layout.layout.lines().zip(inline_layout.line_metrics(&inline_layout.layout)) {
                    let baseline_shift = (metrics.baseline - line.metrics().baseline) / scale;
                    for item in line.items() {
                        if let parley::layout::PositionedLayoutItem::InlineBox(ibox) = item
                            && inline_margin_box(ibox.id).is_none()
                        {
                            let node = &mut self.nodes[ibox.id as usize];
                            let padding = node
                                .style
                                .padding
                                .resolve_or_zero(child_inputs.parent_size, resolve_calc_value);
                            let border = node
                                .style
                                .border
                                .resolve_or_zero(child_inputs.parent_size, resolve_calc_value);
                            let margin = node
                                .style
                                .margin
                                .resolve_or_zero(child_inputs.parent_size, resolve_calc_value);

                            // Resolve inset
                            let left = node
                                .style
                                .inset
                                .left
                                .maybe_resolve(child_inputs.parent_size.width, resolve_calc_value);
                            let right = node
                                .style
                                .inset
                                .right
                                .maybe_resolve(child_inputs.parent_size.width, resolve_calc_value);
                            let top = node
                                .style
                                .inset
                                .top
                                .maybe_resolve(child_inputs.parent_size.height, resolve_calc_value);
                            let bottom = node
                                .style
                                .inset
                                .bottom
                                .maybe_resolve(child_inputs.parent_size.height, resolve_calc_value);

                            if node.style.position == Position::Absolute {
                                let output =
                                    self.compute_child_layout(NodeId::from(ibox.id), child_inputs);

                                let layout = &mut self.nodes[ibox.id as usize].unrounded_layout;
                                layout.size = output.size;

                                // TODO: Implement absolute positioning
                                layout.location.x = left
                                    .or_else(|| {
                                        child_inputs
                                            .parent_size
                                            .width
                                            .zip(right)
                                            .map(|(w, r)| w - r)
                                    })
                                    .unwrap_or((ibox.x / scale) + margin.left + container_pb.left);
                                layout.location.y = top
                                    .or_else(|| {
                                        child_inputs
                                            .parent_size
                                            .height
                                            .zip(bottom)
                                            .map(|(w, r)| w - r)
                                    })
                                    .unwrap_or((ibox.y / scale) + margin.top + container_pb.top);

                                layout.padding = padding; //.map(|p| p / scale);
                                layout.border = border; //.map(|p| p / scale);
                            } else {
                                let layout = &mut node.unrounded_layout;
                                layout.size.width =
                                    (ibox.width / scale) - margin.left - margin.right;
                                layout.size.height =
                                    (ibox.height / scale) - margin.top - margin.bottom;
                                layout.location.x =
                                    (ibox.x / scale) + margin.left + container_pb.left;
                                layout.location.y =
                                    (ibox.y / scale) + baseline_shift + margin.top + container_pb.top;
                                layout.padding = padding; //.map(|p| p / scale);
                                layout.border = border; //.map(|p| p / scale);
                            }
                        }
                    }
                }

                // println!("INLINE LAYOUT FOR {:?}. max_advance: {:?}", node_id, max_advance);
                // dbg!(&inline_layout.text);
                // println!("Computed: w: {} h: {}", inline_layout.layout.width(), inline_layout.layout.height());
                // println!("known_dimensions: w: {:?} h: {:?}", inputs.known_dimensions.width, inputs.known_dimensions.height);
                // println!("\n");

                inputs.known_dimensions.unwrap_or(taffy::Size {
                    width: round_intrinsic_width(inline_layout.layout.width(), scale) / scale,
                    height: inline_layout.height_for(&inline_layout.layout) / scale,
                })
            },
        );

        // Put layout back
        self.nodes[node_id]
            .data
            .downcast_element_mut()
            .unwrap()
            .inline_layout_data = Some(inline_layout);

        output
    }
}
