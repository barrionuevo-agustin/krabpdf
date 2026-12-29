//! HTML-to-PDF rendering shared by the KrabPdf frontends.

mod document;
mod footer;
mod scripting;
mod sheets;
mod tables;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

use fulgur::{Engine, Margin, PageSize};
use serde::{Deserialize, Serialize};

pub use footer::PageFooter;

pub const MAX_HTML_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_STATIC_HTML_BYTES: usize = 16 * 1024 * 1024;
const MAX_TIMEOUT_MS: u64 = 120_000;
const DEFAULT_PAGE_CSS: &str = "@page { margin: 0; }";

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaperSize {
    pub width_mm: f32,
    pub height_mm: f32,
}

impl PaperSize {
    fn validated(self, message: &'static str) -> Result<PageSize, RenderError> {
        if [self.width_mm, self.height_mm]
            .iter()
            .any(|value| !(1.0..=2000.0).contains(value))
        {
            return Err(RenderError::InvalidInput(message));
        }
        Ok(PageSize::custom(self.width_mm, self.height_mm))
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageMargins {
    pub top_mm: f32,
    pub right_mm: f32,
    pub bottom_mm: f32,
    pub left_mm: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct RenderOptions {
    pub java_script: bool,
    pub ready_selector: Option<String>,
    pub timeout_ms: u64,
    pub paper_size: Option<PaperSize>,
    /// Physical PDF page size with layout and pagination still based on the paper size.
    pub media_box_size: Option<PaperSize>,
    /// Uniform scale for PDF painting measured from the top-left page corner.
    pub content_scale: f32,
    pub margins: Option<PageMargins>,
    /// Align author CSS page margins to the CSS pixel grid.
    pub snap_css_page_margins: bool,
    /// Optional input limit for static documents with embedded assets.
    pub max_html_bytes: Option<usize>,
    pub footer: Option<PageFooter>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            java_script: true,
            ready_selector: None,
            timeout_ms: 30_000,
            paper_size: None,
            media_box_size: None,
            content_scale: 1.0,
            margins: None,
            snap_css_page_margins: false,
            max_html_bytes: None,
            footer: None,
        }
    }
}

impl RenderOptions {
    /// Validated time limit for a render.
    pub fn render_timeout(&self) -> Result<Duration, RenderError> {
        if !(1..=MAX_TIMEOUT_MS).contains(&self.timeout_ms) {
            return Err(RenderError::InvalidInput(
                "timeoutMs must be between 1 and 120000",
            ));
        }
        Ok(Duration::from_millis(self.timeout_ms))
    }

    /// Maximum number of UTF-8 bytes accepted for the HTML input.
    pub fn html_byte_limit(&self) -> Result<usize, RenderError> {
        let maximum = if self.java_script {
            MAX_HTML_BYTES
        } else {
            MAX_STATIC_HTML_BYTES
        };
        let limit = self.max_html_bytes.unwrap_or(MAX_HTML_BYTES);
        if limit == 0 || limit > maximum {
            return Err(RenderError::InvalidInput(
                "maxHtmlBytes exceeds the limit for this rendering mode",
            ));
        }
        Ok(limit)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("{0}")]
    InvalidInput(&'static str),
    #[error("{0}")]
    Limit(&'static str),
    #[error("render deadline exceeded")]
    Timeout,
    #[error("render was cancelled")]
    Cancelled,
    #[error("JavaScript failed: {0}")]
    Script(String),
    #[error("the document did not match the requested readiness selector")]
    NotReady,
    #[error("PDF rendering failed: {0}")]
    Pdf(#[from] fulgur::Error),
    #[error("unable to serialize the document: {0}")]
    Html(#[from] std::io::Error),
    #[error("unable to assemble PDF pages: {0}")]
    PdfAssembly(#[from] lopdf::Error),
}

/// Render HTML with inline CSS and embedded resources. Network and file loading are disabled.
pub fn render(html: &str, options: &RenderOptions) -> Result<Vec<u8>, RenderError> {
    render_cancellable(html, options, &CancellationToken::default())
}

#[derive(Clone, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub fn render_cancellable(
    html: &str,
    options: &RenderOptions,
    cancellation: &CancellationToken,
) -> Result<Vec<u8>, RenderError> {
    if html.trim().is_empty() {
        return Err(RenderError::InvalidInput("HTML cannot be empty"));
    }
    if html.len() > options.html_byte_limit()? {
        return Err(RenderError::Limit("HTML exceeds the input size limit"));
    }
    let timeout = options.render_timeout()?;
    if options
        .ready_selector
        .as_ref()
        .is_some_and(|selector| selector.trim().is_empty())
    {
        return Err(RenderError::InvalidInput("readySelector cannot be empty"));
    }

    let budget = RenderBudget {
        deadline: Instant::now() + timeout,
        cancellation: cancellation.clone(),
    };
    budget.check()?;
    let footer_css = options
        .footer
        .as_ref()
        .map(PageFooter::stylesheet)
        .transpose()?;
    let page_size = options
        .paper_size
        .map(|size| size.validated("paper dimensions must be between 1 and 2000 mm"))
        .transpose()?;
    let media_box_size = options
        .media_box_size
        .map(|size| size.validated("media box dimensions must be between 1 and 2000 mm"))
        .transpose()?;
    let content_scale = options.content_scale;
    if !content_scale.is_finite() || content_scale <= 0.0 {
        return Err(RenderError::InvalidInput(
            "content scale must be finite and positive",
        ));
    }
    let margins = if let Some(margins) = options.margins {
        let [top, right, bottom, left] = [
            margins.top_mm,
            margins.right_mm,
            margins.bottom_mm,
            margins.left_mm,
        ];
        let size = options.paper_size.unwrap_or(PaperSize {
            width_mm: 210.0,
            height_mm: 297.0,
        });
        if [top, right, bottom, left]
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
            || left + right >= size.width_mm
            || top + bottom >= size.height_mm
        {
            return Err(RenderError::InvalidInput(
                "margins must leave a printable area",
            ));
        }
        Some(Margin {
            top: top * 72.0 / 25.4,
            right: right * 72.0 / 25.4,
            bottom: bottom * 72.0 / 25.4,
            left: left * 72.0 / 25.4,
        })
    } else {
        None
    };
    let builder = || {
        let mut builder = Engine::builder()
            .snap_css_page_margins(options.snap_css_page_margins)
            .content_scale(content_scale);
        if let Some(size) = page_size {
            builder = builder.page_size(size);
        }
        if let Some(size) = media_box_size {
            builder = builder.media_box_size(size);
        }
        if let Some(margin) = margins {
            builder = builder.margin(margin);
        }
        builder
    };
    let engine = builder().build();
    let (prepared, mut assets) = scripting::prepare(html, options, engine.config(), &budget)?;
    assets.add_css(DEFAULT_PAGE_CSS);
    if let Some(css) = footer_css {
        assets.add_css(css);
    }
    budget.check()?;
    let engine = builder().assets(assets).build();
    let pdf = match prepared {
        scripting::Prepared::InlineDocument(html, document) => {
            engine.render_parsed_inline(html, *document)?
        }
        scripting::Prepared::Html(html) => engine.render(&html)?,
        scripting::Prepared::Sheets(sheets) => sheets.render(&engine, &budget)?,
    };
    budget.check()?;
    Ok(pdf)
}

#[derive(Clone)]
struct RenderBudget {
    deadline: Instant,
    cancellation: CancellationToken,
}

impl RenderBudget {
    fn check(&self) -> Result<(), RenderError> {
        if self.cancellation.is_cancelled() {
            return Err(RenderError::Cancelled);
        }
        if Instant::now() >= self.deadline {
            return Err(RenderError::Timeout);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrink_to_fit_text_keeps_fractional_width_and_rounded_font_metrics() {
        use fulgur::units::F32Units;

        let doc = fulgur::blitz_adapter::parse_and_layout(
            r#"<!doctype html><div id="label" style="display:inline-block;font:13.5px Arial,sans-serif">x<br>x</div>"#,
            300.0_f32.as_px(),
            400.0_f32.as_px(),
            &[],
            true,
        );
        let id = doc.query_selector("#label").unwrap().unwrap();
        let node = doc.get_node(id).unwrap();
        let layout = &node
            .element_data()
            .unwrap()
            .inline_layout_data
            .as_ref()
            .unwrap()
            .layout;
        let run = layout.get(0).unwrap().runs().next().unwrap();
        let metrics = run.metrics();
        let expected_height =
            2.0 * (metrics.ascent.round() + metrics.descent.round() + metrics.leading.round());
        let expected_width = (layout.width() * 64.0).ceil() / 64.0;
        assert!((node.unrounded_layout.size.height - expected_height).abs() < 0.001);
        assert!((node.unrounded_layout.size.width - expected_width).abs() < 0.001);
    }

    #[test]
    fn embedded_logos_with_a_max_width_are_painted() {
        const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAACgAAAAKCAIAAABJ+IsHAAAAJElEQVR4nGMM11jMMBCAaUBsZRi1mI6AiZ6WIYNRi+kGBsxiAIxtATaLKn4hAAAAAElFTkSuQmCC";
        const WEBP: &str = "UklGRh4AAABXRUJQVlA4TBEAAAAvJ0ACAAdQlF51tP+BiOh/AAA=";
        // Whitespace in a base64 data URI is valid and makes this source longer
        // than the asset library's ordinary filename limit.
        let padded_png = format!("{}{}{rest}", &PNG[..4], " ".repeat(4096), rest = &PNG[4..]);
        let html = format!(
            r#"<!doctype html><style>img {{ max-width: 20px; }}</style>
            <header><img src="data:image/webp;base64,{WEBP}"></header>
            <main><img src="data:image/png;base64,{padded_png}"></main>"#,
        );
        let pdf =
            lopdf::Document::load_mem(&render(&html, &RenderOptions::default()).unwrap()).unwrap();
        let images = pdf
            .objects
            .values()
            .filter_map(|obj| obj.as_stream().ok())
            .filter(|stream| {
                stream.dict.get(b"Subtype").and_then(|v| v.as_name()).ok() == Some(b"Image")
                    && stream.dict.get(b"Width").and_then(|v| v.as_i64()).ok() == Some(40)
                    && stream.dict.get(b"Height").and_then(|v| v.as_i64()).ok() == Some(10)
            });
        assert!(images.count() >= 1);
        let page_id = pdf.get_pages()[&1];
        let content = pdf.get_and_decode_page_content(page_id).unwrap();
        assert_eq!(
            content
                .operations
                .iter()
                .filter(|operation| operation.operator == "Do")
                .count(),
            2
        );
    }

    #[test]
    fn a_baseline_image_keeps_the_parent_line_descent() {
        let html = r#"<!doctype html>
            <style>
                div { font: 16px/28px Arial, sans-serif; }
                img { width: 20px; height: 40px; }
                #block img { display: block; }
                #fractional img { height: 40.25px; }
            </style>
            <div id="inline"><img></div><div id="block"><img></div>
            <div id="fractional"><img></div>"#;
        use fulgur::units::F32Units;
        let doc = fulgur::blitz_adapter::parse_and_layout(
            html,
            300.0_f32.as_px(),
            400.0_f32.as_px(),
            &[],
            true,
        );
        let height = |selector| {
            let id = doc.query_selector(selector).unwrap().unwrap();
            doc.get_node(id).unwrap().final_layout.size.height
        };
        assert_eq!(height("#inline img"), height("#block img"));
        assert!(height("#inline") > height("#block"));
        let raw_height = |selector| {
            let id = doc.query_selector(selector).unwrap().unwrap();
            doc.get_node(id).unwrap().unrounded_layout.size.height
        };
        assert!((raw_height("#fractional") - raw_height("#inline") - 0.25).abs() < 0.001);
    }

    #[test]
    fn relative_line_height_resolves_against_fixed_font_size() {
        use fulgur::units::F32Units;

        let doc = fulgur::blitz_adapter::parse_and_layout(
            r#"<!doctype html><style>body { line-height: 1.4 }</style>
                <div id="small" style="font-size: 10.8px">Small</div>
                <div id="label" style="font-size: 13.2px">Label</div>
                <div id="large" style="font-size: 110pt">Large</div>"#,
            300.0_f32.as_px(),
            400.0_f32.as_px(),
            &[],
            true,
        );
        for (selector, height) in [
            ("#small", 15.109375),
            ("#label", 18.484375),
            ("#large", 205.328125),
        ] {
            let id = doc.query_selector(selector).unwrap().unwrap();
            let layout = doc.get_node(id).unwrap().unrounded_layout;
            assert!((layout.size.height - height).abs() < 0.001, "{selector}");
        }
    }

    #[test]
    fn translate_calc_resolves_absolute_and_percentage_terms_in_css_pixels() {
        let html = r#"<!doctype html><div style="width: 100px; transform: translateX(calc(50% + 10px))">Text</div>"#;
        let pdf =
            lopdf::Document::load_mem(&render(html, &RenderOptions::default()).unwrap()).unwrap();
        let content = pdf
            .get_and_decode_page_content(pdf.get_pages()[&1])
            .unwrap();
        assert!(content.operations.iter().any(|op| {
            op.operator == "cm" && (op.operands[4].as_float().unwrap() - 45.0).abs() < 0.001
        }));
    }

    #[test]
    fn static_page_reference_reparses_for_the_second_pass() {
        let html = r##"<!doctype html>
            <style>
                @page { margin: 0 }
                a::after { content: " page " target-counter(attr(href), page); }
                #target { break-before: page; }
            </style>
            <a href="#target">Destination</a>
            <p id="target">Second page</p>"##;
        let bytes = render(html, &RenderOptions::default()).unwrap();
        let pdf = lopdf::Document::load_mem(&bytes).unwrap();
        assert_eq!(pdf.get_pages().len(), 2);
        assert!(pdf.extract_text(&[1]).unwrap().contains("page 2"));

        let layout = Engine::builder().build().page_layout(html).unwrap();
        assert_eq!(layout.pages.len(), pdf.get_pages().len());
    }

    #[test]
    fn a_margin_box_uses_inline_styles_on_both_sides_of_its_page_rule() {
        let html = r#"<!doctype html>
            <style>.masthead { position: running(masthead); font: 20px Arial, sans-serif; }</style>
            <style>@page { margin: 25mm; @top-center { content: element(masthead); } }</style>
            <style>.masthead { font-size: 32px; }</style>
            <header class="masthead">Margin heading</header>
            <main>Body text</main>"#;
        let bytes = render(html, &RenderOptions::default()).unwrap();
        let pdf = lopdf::Document::load_mem(&bytes).unwrap();
        let content = pdf
            .get_and_decode_page_content(pdf.get_pages()[&1])
            .unwrap();
        assert!(pdf.extract_text(&[1]).unwrap().contains("Margin heading"));
        assert!(content.operations.iter().any(|op| {
            op.operator == "Tf" && (op.operands[1].as_float().unwrap() - 24.0).abs() < 0.1
        }));
    }

    #[test]
    fn resizing_a_resolved_document_preserves_rem_units() {
        use fulgur::{blitz_adapter, units::F32Units};

        let mut doc = blitz_adapter::parse_and_layout(
            r#"<!doctype html><style>
                html { font-size: 12px }
                @media (min-width: 400px) { p { font-size: 2rem } }
            </style><p id="sample">Sample</p>"#,
            300.0_f32.as_px(),
            400.0_f32.as_px(),
            &[],
            true,
        );
        blitz_adapter::set_viewport_size_px(&mut doc, 500.0, 400.0);
        blitz_adapter::resolve(&mut doc);
        let id = doc.query_selector("#sample").unwrap().unwrap();
        let node = doc.get_node(id).unwrap();
        let style = node.primary_styles().unwrap();
        assert_eq!(style.clone_font_size().used_size().px(), 24.0);
    }

    #[test]
    fn fractional_font_size_uses_print_glyph_precision() {
        let html = r#"<!doctype html><p style="font:11pt/1.5 Arial,sans-serif">Texto</p>"#;
        let bytes = render(html, &RenderOptions::default()).unwrap();
        let pdf = lopdf::Document::load_mem(&bytes).unwrap();
        let content = pdf
            .get_and_decode_page_content(pdf.get_pages()[&1])
            .unwrap();
        let font_size = content
            .operations
            .iter()
            .find(|op| op.operator == "Tf")
            .unwrap()
            .operands[1]
            .as_float()
            .unwrap();
        assert!((font_size - 10.995).abs() < 0.001);
    }

    #[test]
    fn nested_fractional_offsets_round_in_page_coordinates() {
        let html = r#"<!doctype html><style>
            body { margin: 0; }
            #outer, #inner { padding-top: 0.6px; }
            </style><div id="outer"><div id="inner"><div id="target">Text</div></div></div>"#;
        use fulgur::units::F32Units;
        let doc = fulgur::blitz_adapter::parse_and_layout(
            html,
            300.0_f32.as_px(),
            400.0_f32.as_px(),
            &[],
            true,
        );
        let top = ["#outer", "#inner", "#target"].map(|selector| {
            let id = doc.query_selector(selector).unwrap().unwrap();
            doc.get_node(id).unwrap().final_layout.location.y
        });
        assert_eq!(top.iter().sum::<f32>(), 1.0, "{top:?}");
    }

    #[test]
    fn inline_margins_move_text_without_inserting_a_break() {
        use fulgur::units::F32Units;
        let html = r#"<!doctype html><style>
            div { font: 16px monospace; }
            .inset { margin-left: 6px; margin-right: 12px; }
            #unbreakable { width: 20px; }
            #wrap { width: 55px; }
            #next { margin-inline-start: 12px; }
            #trailing { width: 90px; }
            #last { margin-inline-end: 24px; }
            #percentage { width: 200px; }
            #percentage-name { margin-right: 10%; }
            </style>
            <div id="plain"><span id="plain-name">A:</span><span id="plain-value">BB</span></div>
            <div id="inset"><span id="inset-name" class="inset">A:</span><span id="inset-value">BB</span></div>
            <div id="unbreakable"><span class="inset">XX</span>YY</div>
            <div id="wrap">wide <span id="next">word</span></div>
            <div id="trailing">wide <span id="last">word</span></div>
            <div id="percentage"><span id="percentage-name">A:</span><span id="percentage-value">BB</span></div>"#;
        let doc = fulgur::blitz_adapter::parse_and_layout(
            html,
            300.0_f32.as_px(),
            400.0_f32.as_px(),
            &[],
            true,
        );
        let id = |selector| doc.query_selector(selector).unwrap().unwrap();
        let text = |selector| {
            doc.get_node(id(selector))
                .unwrap()
                .element_data()
                .unwrap()
                .inline_layout_data
                .as_ref()
                .unwrap()
        };
        let offset = |root, child| {
            let child = id(child);
            text(root)
                .layout
                .lines()
                .enumerate()
                .find_map(|(index, line)| {
                    line.items().find_map(|item| {
                        if let parley::PositionedLayoutItem::GlyphRun(run) = item
                            && run.style().brush.id == child
                        {
                            Some((index, run.offset()))
                        } else {
                            None
                        }
                    })
                })
                .unwrap()
        };
        assert_eq!(
            offset("#inset", "#inset-name").1 - offset("#plain", "#plain-name").1,
            6.0
        );
        assert_eq!(
            offset("#inset", "#inset-value").1 - offset("#plain", "#plain-value").1,
            18.0
        );
        assert_eq!(text("#unbreakable").text, "XXYY");
        assert_eq!(text("#unbreakable").layout.len(), 1);
        assert_eq!(offset("#wrap", "#next"), (1, 12.0));
        assert_eq!(offset("#trailing", "#last"), (1, 0.0));
        assert_eq!(
            offset("#percentage", "#percentage-value").1 - offset("#plain", "#plain-value").1,
            20.0
        );
    }

    #[test]
    fn css_text_case_is_applied_to_the_printed_text() {
        let html = r#"<!doctype html>
            <p style="text-transform: uppercase">descripción</p>
            <p style="text-transform: lowercase">IMPORTE</p>
            <p style="text-transform: capitalize">cuenta co<b>rriente</b></p>"#;
        let pdf =
            lopdf::Document::load_mem(&render(html, &RenderOptions::default()).unwrap()).unwrap();
        let text = pdf.extract_text(&[1]).unwrap();
        assert!(text.contains("DESCRIPCIÓN"), "{text}");
        assert!(text.contains("importe"), "{text}");
        assert!(
            text.split_whitespace()
                .collect::<String>()
                .contains("CuentaCorriente"),
            "{text}"
        );
    }

    #[test]
    fn break_after_avoid_keeps_the_heading_with_the_next_block() {
        let previous = r#"<div style="height: 342px">Previous</div>"#;
        let heading_and_paragraph = r#"<h2 style="height: 20px">Heading</h2>
            <p style="height: 37px">Next block</p>"#;
        let body = format!("{previous}{heading_and_paragraph}");
        let options = RenderOptions {
            paper_size: Some(PaperSize {
                width_mm: 100.0,
                height_mm: 100.0,
            }),
            ..RenderOptions::default()
        };
        for content in [
            format!("<main>{body}</main>"),
            format!("<main>{previous}<section>{heading_and_paragraph}</section></main>"),
            body,
        ] {
            let html = format!(
                "<!doctype html><style>body, h2, p {{ margin: 0 }} h2 {{ break-after: avoid }}</style>{content}"
            );
            let bytes = render(&html, &options).unwrap();
            let pdf = lopdf::Document::load_mem(&bytes).unwrap();
            assert_eq!(pdf.get_pages().len(), 2);
            let first = pdf.extract_text(&[1]).unwrap();
            let second = pdf.extract_text(&[2]).unwrap();
            assert!(
                first.contains("Previous") && !first.contains("Heading"),
                "{first}"
            );
            assert!(
                second.contains("Heading") && second.contains("Next block"),
                "{second}"
            );
        }
    }

    #[test]
    fn fixed_percent_tracks_include_content_box_insets() {
        let html = r#"<!doctype html>
            <style>
                body { margin: 0 }
                table { width: 760px; table-layout: fixed; border-collapse: collapse }
                td { padding: 5px 8px; font: 12px Arial, sans-serif }
            </style>
            <table><tr>
                <td style="width: 18%">First</td>
                <td style="width: 52%">Second</td>
                <td style="width: 30%">Third</td>
            </tr></table>"#;
        let bytes = render(html, &RenderOptions::default()).unwrap();
        let pdf = lopdf::Document::load_mem(&bytes).unwrap();
        let content = pdf.get_page_content(pdf.get_pages()[&1]);
        let positions: Vec<_> = lopdf::content::Content::decode(&content)
            .unwrap()
            .operations
            .into_iter()
            .filter(|op| op.operator == "Tm")
            .map(|op| op.operands[4].as_float().unwrap())
            .collect();
        assert_eq!(positions.len(), 3);
        assert!((positions[1] - positions[0] - 107.79).abs() < 0.02);
        assert!((positions[2] - positions[1] - 290.07).abs() < 0.02);
    }

    #[test]
    fn media_box_size_changes_physical_page_size_without_reflow() {
        let html = r#"<p style="text-align: right">Right-aligned</p>"#;
        let layout = RenderOptions {
            paper_size: Some(PaperSize {
                width_mm: 210.0,
                height_mm: 297.0,
            }),
            ..RenderOptions::default()
        };
        let normal = render(html, &layout).unwrap();
        let resized = render(
            html,
            &RenderOptions {
                media_box_size: Some(PaperSize {
                    width_mm: 209.0,
                    height_mm: 297.0,
                }),
                ..layout
            },
        )
        .unwrap();
        let normal = lopdf::Document::load_mem(&normal).unwrap();
        let resized = lopdf::Document::load_mem(&resized).unwrap();
        let normal_id = normal.get_pages()[&1];
        let resized_id = resized.get_pages()[&1];
        let bounds = resized
            .get_dictionary(resized_id)
            .unwrap()
            .get(b"MediaBox")
            .unwrap()
            .as_array()
            .unwrap();
        let expected_width_pt = 209.0 * 72.0 / 25.4;
        assert!((bounds[2].as_float().unwrap() - expected_width_pt).abs() < 0.01);
        assert_eq!(
            normal.get_page_content(normal_id),
            resized.get_page_content(resized_id)
        );
    }

    #[test]
    fn content_scale_applies_to_paint_after_pagination() {
        let html = r#"<!doctype html>
            <style>
                @page { size: 200px 100px; margin: 0 }
                body { margin: 0 }
            </style>
            <p>First</p><p style="break-before: page">Second</p>"#;
        let bytes = render(
            html,
            &RenderOptions {
                content_scale: 0.5,
                ..RenderOptions::default()
            },
        )
        .unwrap();
        let pdf = lopdf::Document::load_mem(&bytes).unwrap();
        let pages = pdf.get_pages();
        assert_eq!(pages.len(), 2);
        for id in pages.into_values() {
            let page = pdf.get_dictionary(id).unwrap();
            let bounds = page.get(b"MediaBox").unwrap().as_array().unwrap();
            assert!((bounds[2].as_float().unwrap() - 150.0).abs() < 0.01);
            assert!(
                pdf.get_and_decode_page_content(id)
                    .unwrap()
                    .operations
                    .iter()
                    .any(|op| {
                        op.operator == "cm"
                            && (op.operands[0].as_float().unwrap() - 0.5).abs() < 0.001
                            && (op.operands[3].as_float().unwrap().abs() - 0.5).abs() < 0.001
                    })
            );
        }
    }

    #[test]
    fn nested_blocks_snap_positions_after_the_page_break() {
        let css = r#"<!doctype html>
            <style>
                @page { size: 200px 100px; margin: 0 }
                body, p { margin: 0 }
                p { font: 12px/10.6px Arial, sans-serif }
            </style>"#;
        for body in [
            r#"<main><div style="height: 50.6px"></div><p style="break-before: page">First</p><p>Second</p></main>"#,
            r#"<div style="height: 50.6px"></div><article style="break-before: page"><p>First</p><p>Second</p></article>"#,
        ] {
            let bytes = render(&format!("{css}{body}"), &RenderOptions::default()).unwrap();
            let pdf = lopdf::Document::load_mem(&bytes).unwrap();
            let pages = pdf.get_pages();
            assert_eq!(pages.len(), 2);
            let content = pdf.get_and_decode_page_content(pages[&2]).unwrap();
            let baselines: Vec<_> = content
                .operations
                .into_iter()
                .filter(|op| op.operator == "Tm")
                .map(|op| op.operands[5].as_float().unwrap())
                .collect();
            assert_eq!(baselines.len(), 2);
            let expected_distance_pt = 11.0 * 0.75;
            assert!((baselines[1] - baselines[0] - expected_distance_pt).abs() < 0.01);
        }
    }

    #[test]
    fn pdf_ligatures_map_to_all_source_characters() {
        let mut assets = fulgur::AssetBundle::new();
        assets
            .add_font_bytes(
                include_bytes!(
                    "../vendor/fulgur-blitz/tests/fixtures/fonts/NotoSans-Regular.woff2"
                )
                .to_vec(),
            )
            .unwrap();
        let bytes = Engine::builder()
            .assets(assets)
            .system_fonts(false)
            .build()
            .render(r#"<p style="font-family: 'Noto Sans'">financiero, oficina, eficaz</p>"#)
            .unwrap();
        let pdf = lopdf::Document::load_mem(&bytes).unwrap();
        let text = pdf.extract_text(&[1]).unwrap();
        assert!(text.contains("financiero, oficina, eficaz"), "{text}");
        assert!(
            pdf.objects.values().any(|object| {
                object.as_stream().is_ok_and(|stream| {
                    stream.get_plain_content().is_ok_and(|bytes| {
                        bytes
                            .windows(10)
                            .any(|entry| entry.eq_ignore_ascii_case(b"<00660069>"))
                    })
                })
            }),
            "expected a single glyph to map to both f and i"
        );
    }
}
