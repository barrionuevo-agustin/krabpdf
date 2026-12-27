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
const MAX_TIMEOUT_MS: u64 = 120_000;
const DEFAULT_PAGE_CSS: &str = "@page { margin: 0; }";

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaperSize {
    pub width_mm: f32,
    pub height_mm: f32,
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
    pub margins: Option<PageMargins>,
    pub footer: Option<PageFooter>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            java_script: true,
            ready_selector: None,
            timeout_ms: 30_000,
            paper_size: None,
            margins: None,
            footer: None,
        }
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
    if html.len() > MAX_HTML_BYTES {
        return Err(RenderError::Limit("HTML exceeds the input size limit"));
    }
    if options.timeout_ms == 0 || options.timeout_ms > MAX_TIMEOUT_MS {
        return Err(RenderError::InvalidInput(
            "timeoutMs must be between 1 and 120000",
        ));
    }
    if options
        .ready_selector
        .as_ref()
        .is_some_and(|selector| selector.trim().is_empty())
    {
        return Err(RenderError::InvalidInput("readySelector cannot be empty"));
    }

    let budget = RenderBudget {
        deadline: Instant::now() + Duration::from_millis(options.timeout_ms),
        cancellation: cancellation.clone(),
    };
    budget.check()?;
    let footer_css = options
        .footer
        .as_ref()
        .map(PageFooter::stylesheet)
        .transpose()?;
    let page_size = if let Some(size) = options.paper_size {
        if [size.width_mm, size.height_mm]
            .iter()
            .any(|value| !(1.0..=2000.0).contains(value))
        {
            return Err(RenderError::InvalidInput(
                "paper dimensions must be between 1 and 2000 mm",
            ));
        }
        Some(PageSize::custom(size.width_mm, size.height_mm))
    } else {
        None
    };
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
        let mut builder = Engine::builder();
        if let Some(size) = page_size {
            builder = builder.page_size(size);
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
