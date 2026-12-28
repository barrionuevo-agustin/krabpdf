use blitz_html::HtmlDocument;
use fulgur::Engine;
#[cfg(not(feature = "single-sheet-writer"))]
use lopdf::{Document, Object, dictionary};

use crate::{RenderBudget, RenderError, document::SheetTag};

const MAX_COLLECTED_PDF_BYTES: usize = 64 * 1024 * 1024;

/// A stack of explicit page-sized boxes produced by document JavaScript.
///
/// Giving each box its own page viewport preserves its absolute descendants and repeats fixed
/// body siblings. Ordinary flow documents still use the renderer's CSS fragmenter.
pub struct PageSheets {
    dom: HtmlDocument,
    markup: SheetMarkup,
}

struct SheetMarkup {
    tags: Vec<SheetTag>,
    full_html: String,
}

impl PageSheets {
    pub fn new(dom: HtmlDocument, tags: Vec<SheetTag>, full_html: String) -> Self {
        Self {
            dom,
            markup: SheetMarkup { tags, full_html },
        }
    }

    pub fn render(self, engine: &Engine, budget: &RenderBudget) -> Result<Vec<u8>, RenderError> {
        budget.check()?;
        let Self { dom, markup } = self;
        if let Some(pdf) =
            engine.render_presized_inline(&markup.full_html, markup.tags.len(), dom)?
        {
            return check_pdf_size(pdf);
        }
        markup.render(engine, budget)
    }
}

impl SheetMarkup {
    fn render(self, engine: &Engine, budget: &RenderBudget) -> Result<Vec<u8>, RenderError> {
        #[cfg(feature = "single-sheet-writer")]
        return render_sheets(engine, budget, &self);
        #[cfg(not(feature = "single-sheet-writer"))]
        self.render_individual_pdfs(engine, budget)
    }

    fn write_sheet_html(&self, keep: usize, html: &mut String) {
        html.clear();
        let mut cursor = 0;
        for (index, tag) in self.tags.iter().enumerate() {
            if index != keep {
                html.push_str(&self.full_html[cursor..tag.range.start]);
                html.push_str(&tag.hidden);
                cursor = tag.range.end;
            }
        }
        html.push_str(&self.full_html[cursor..]);
    }

    #[cfg(not(feature = "single-sheet-writer"))]
    fn render_individual_pdfs(
        &self,
        engine: &Engine,
        budget: &RenderBudget,
    ) -> Result<Vec<u8>, RenderError> {
        let mut assembler = PdfAssembler::new();
        let mut total_bytes = 0;
        let mut html = String::with_capacity(self.full_html.len());
        for keep in 0..self.tags.len() {
            budget.check()?;
            self.write_sheet_html(keep, &mut html);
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
                drop(html);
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
    markup: &SheetMarkup,
) -> Result<Vec<u8>, RenderError> {
    let Some(mut writer) = engine.sheet_pdf_writer() else {
        return Ok(engine.render(&markup.full_html)?);
    };
    let mut html = String::with_capacity(markup.full_html.len());
    for keep in 0..markup.tags.len() {
        budget.check()?;
        markup.write_sheet_html(keep, &mut html);
        if !writer.append(&html)? {
            // A box that overflows the sheet still needs the ordinary fragmenter.
            drop(writer);
            drop(html);
            budget.check()?;
            return Ok(engine.render(&markup.full_html)?);
        }
    }
    drop(html);
    check_pdf_size(writer.finish()?)
}

fn check_pdf_size(pdf: Vec<u8>) -> Result<Vec<u8>, RenderError> {
    if pdf.len() > MAX_COLLECTED_PDF_BYTES {
        return Err(RenderError::Limit(
            "generated PDF exceeds the sheet assembly limit",
        ));
    }
    Ok(pdf)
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
    fn sheet_writer_reuses_markup_without_carrying_over_other_sheets() {
        let html = r#"<!doctype html>
            <style>
                @page { size: 100mm 100mm; margin: 0 }
                body { margin: 0 }
                article { height: 95mm }
            </style>
            <article id="first">First sheet</article>
            <article id="next">Next sheet</article>
            <article id="last">Last sheet</article>"#;
        let (dom, _, _) =
            fulgur::blitz_adapter::parse_html_with_local_resources(html, 378.0, 378, &[], true, None);
        let ids = ["#first", "#next", "#last"].map(|id| dom.query_selector(id).unwrap().unwrap());
        let (full_html, tags) = crate::document::serialize_with_sheets(&dom, &ids).unwrap();
        let markup = super::SheetMarkup { tags, full_html };
        let budget = crate::RenderBudget {
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
            cancellation: crate::CancellationToken::default(),
        };
        let bytes = markup.render(&fulgur::Engine::builder().build(), &budget).unwrap();
        let pdf = Document::load_mem(&bytes).unwrap();
        assert_eq!(pdf.get_pages().len(), 3);
        for (page, label) in ["First sheet", "Next sheet", "Last sheet"].into_iter().enumerate() {
            assert_eq!(pdf.extract_text(&[page as u32 + 1]).unwrap().trim(), label);
        }
    }

    #[test]
    fn measured_sheets_keep_positioned_labels_and_repeat_fixed_content() {
        let html = r#"<!doctype html>
            <style>
                @page { size: 100mm 100mm; margin: 0 }
                body { margin: 0 }
                header { position: fixed; top: 0; width: 100mm }
                header span { position: absolute; left: 40mm }
                article { position: relative; width: 100mm; height: 100mm }
                article span { position: absolute; top: 20mm }
            </style>
            <header>Common heading<span>Fixed badge</span></header>
            <main></main>
            <script>
                const container = document.querySelector('main');
                for (const label of ['First sheet', 'Second sheet']) {
                    const sheet = document.createElement('article');
                    sheet.innerHTML = '<span>' + label + '</span>';
                    container.appendChild(sheet);
                }
            </script>"#;
        for parent_style in ["", " style=\"position: relative\""] {
            let source = html.replace("<main>", &format!("<main{parent_style}>"));
            let bytes = crate::render(&source, &Default::default()).unwrap();
            let pdf = Document::load_mem(&bytes).unwrap();
            assert_eq!(pdf.get_pages().len(), 2);
            for (page, label) in [(1, "First sheet"), (2, "Second sheet")] {
                let text = pdf.extract_text(&[page]).unwrap();
                assert!(text.contains(label), "{text}");
                assert!(text.contains("Common heading"), "{text}");
                assert!(text.contains("Fixed badge"), "{text}");
                let other = if page == 1 {
                    "Second sheet"
                } else {
                    "First sheet"
                };
                assert!(!text.contains(other), "{text}");
            }
        }
    }
}
