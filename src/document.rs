use std::{
    io::{self, Cursor},
    ops::Range,
    sync::Arc,
};

use blitz_dom::{BaseDocument, NodeData, QualName, local_name, ns};
use data_url::DataUrl;
use fulgur::{AssetBundle, image::ImageRender};
use html5ever::serialize::{HtmlSerializer, SerializeOpts, Serializer, TraversalScope};
use image::{DynamicImage, ImageDecoder, ImageFormat, codecs::webp::WebPDecoder};

use crate::RenderError;

pub const MAX_NODES: usize = 50_000;
pub const MAX_DEPTH: usize = 128;
const MAX_IMAGE_PIXELS: u64 = 16_000_000;
const MAX_EMBEDDED_IMAGE_PIXELS: u64 = 64_000_000;
const MAX_IMAGE_BYTES: usize = 64 * 1024 * 1024;
const MAX_EMBEDDED_IMAGE_BYTES: usize = 256 * 1024 * 1024;

pub fn embedded_images(document: &BaseDocument) -> Result<AssetBundle, RenderError> {
    let mut assets = AssetBundle::new();
    let mut remaining_pixels = MAX_EMBEDDED_IMAGE_PIXELS;
    let mut remaining_bytes = MAX_EMBEDDED_IMAGE_BYTES;
    for id in document
        .query_selector_all("img[src]")
        .expect("valid built-in selector")
    {
        let Some(node) = document.get_node(id) else {
            continue;
        };
        let Some(src) = node.attr(local_name!("src")) else {
            continue;
        };
        if assets.images.contains_key(src) {
            continue;
        }
        let Ok(url) = DataUrl::process(src) else {
            continue;
        };
        let Ok((data, _)) = url.decode_to_vec() else {
            continue;
        };
        let Some(bytes) = print_image(data, &mut remaining_pixels)? else {
            continue;
        };
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(RenderError::Limit("embedded image exceeds the byte limit"));
        }
        remaining_bytes =
            remaining_bytes
                .checked_sub(bytes.len() + src.len())
                .ok_or(RenderError::Limit(
                    "embedded images exceed the total byte limit",
                ))?;
        // AssetBundle's short filename limit is unsuitable for data URIs. The
        // document input and the decoded image limits above bound these entries.
        assets.images.insert(src.to_owned(), Arc::new(bytes));
    }
    Ok(assets)
}

fn print_image(bytes: Vec<u8>, remaining_pixels: &mut u64) -> Result<Option<Vec<u8>>, RenderError> {
    if let Some((width, height)) = ImageRender::detect_format(&bytes)
        .and_then(|format| ImageRender::decode_dimensions(&bytes, format))
    {
        check_image_size(width, height, remaining_pixels)?;
        return Ok(Some(bytes));
    }
    if !bytes.starts_with(b"RIFF") || bytes.get(8..12) != Some(b"WEBP") {
        return Ok(None);
    }
    let decoder = WebPDecoder::new(Cursor::new(bytes))
        .map_err(|_| RenderError::InvalidInput("embedded WebP header is invalid"))?;
    let (width, height) = decoder.dimensions();
    check_image_size(width, height, remaining_pixels)?;
    let image = DynamicImage::from_decoder(decoder)
        .map_err(|_| RenderError::InvalidInput("embedded WebP could not be decoded"))?;
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|_| RenderError::InvalidInput("embedded WebP could not be converted to PNG"))?;
    Ok(Some(png.into_inner()))
}

fn check_image_size(
    width: u32,
    height: u32,
    remaining_pixels: &mut u64,
) -> Result<(), RenderError> {
    if width == 0 || height == 0 {
        return Err(RenderError::InvalidInput(
            "embedded image has no drawable area",
        ));
    }
    let pixels = u64::from(width) * u64::from(height);
    if pixels > MAX_IMAGE_PIXELS {
        return Err(RenderError::Limit("embedded image exceeds the pixel limit"));
    }
    *remaining_pixels = remaining_pixels
        .checked_sub(pixels)
        .ok_or(RenderError::Limit(
            "embedded images exceed the total pixel limit",
        ))?;
    Ok(())
}

pub fn inspect_subtree(
    document: &BaseDocument,
    root: usize,
) -> Result<(usize, usize), RenderError> {
    let mut pending = vec![(root, 0)];
    let mut count = 0;
    let mut max_depth = 0;
    while let Some((id, depth)) = pending.pop() {
        count += 1;
        if count > MAX_NODES || depth > MAX_DEPTH {
            return Err(RenderError::Limit(
                "document exceeds the node or depth limit",
            ));
        }
        max_depth = max_depth.max(depth);
        if let Some(node) = document.get_node(id) {
            pending.extend(node.children.iter().map(|id| (*id, depth + 1)));
        }
    }
    Ok((count, max_depth))
}

/// The byte range of a sheet's opening tag and the tag used to hide it.
pub struct SheetTag {
    pub range: Range<usize>,
    pub hidden: String,
}

pub fn serialize_with_sheets(
    document: &BaseDocument,
    sheet_ids: &[usize],
) -> io::Result<(String, Vec<SheetTag>)> {
    let mut serializer = HtmlSerializer::new(b"<!doctype html>\n".to_vec(), serialize_options());
    let mut tags = Vec::with_capacity(sheet_ids.len());
    serialize_node(
        document,
        document.root_node().id,
        &mut serializer,
        sheet_ids,
        &mut tags,
    )?;
    Ok((into_html(serializer.writer)?, tags))
}

fn serialize_node(
    document: &BaseDocument,
    id: usize,
    serializer: &mut HtmlSerializer<Vec<u8>>,
    sheet_ids: &[usize],
    tags: &mut Vec<SheetTag>,
) -> io::Result<()> {
    let Some(node) = document.get_node(id) else {
        return Ok(());
    };
    let element = match &node.data {
        NodeData::Element(element) => {
            let start = serializer.writer.len();
            serializer.start_elem(
                element.name.clone(),
                element
                    .attrs()
                    .iter()
                    .map(|attr| (&attr.name, attr.value.as_ref())),
            )?;
            let end = serializer.writer.len();
            if sheet_ids.contains(&id) {
                let mut hidden = HtmlSerializer::new(Vec::new(), serialize_options());
                if start != end {
                    let style = QualName::new(None, ns!(), local_name!("style"));
                    let hidden_style = format!(
                        "{};display:none!important;",
                        node.attr(local_name!("style")).unwrap_or_default()
                    );
                    hidden.start_elem(
                        element.name.clone(),
                        element
                            .attrs()
                            .iter()
                            .filter(|attr| attr.name != style)
                            .map(|attr| (&attr.name, attr.value.as_ref()))
                            .chain(std::iter::once((&style, hidden_style.as_str()))),
                    )?;
                }
                tags.push(SheetTag {
                    range: start..end,
                    hidden: into_html(hidden.writer)?,
                });
            }
            Some(&element.name)
        }
        NodeData::Text(text) => return serializer.write_text(text.content.as_ref()),
        _ => None,
    };
    for &child in &node.children {
        serialize_node(document, child, serializer, sheet_ids, tags)?;
    }
    if let Some(name) = element {
        serializer.end_elem(name.clone())?;
    }
    Ok(())
}

fn serialize_options() -> SerializeOpts {
    SerializeOpts {
        traversal_scope: TraversalScope::IncludeNode,
        ..Default::default()
    }
}

fn into_html(bytes: Vec<u8>) -> io::Result<String> {
    String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}
