use std::{
    collections::BTreeMap,
    io::{self, Cursor},
};

use blitz_dom::{BaseDocument, NodeData, QualName, local_name, ns};
use data_url::DataUrl;
use fulgur::{AssetBundle, image::ImageRender};
use html5ever::serialize::{self, Serialize, Serializer, TraversalScope};
use image::{DynamicImage, ImageDecoder, ImageFormat, codecs::webp::WebPDecoder};

use crate::RenderError;

pub const MAX_NODES: usize = 50_000;
pub const MAX_DEPTH: usize = 128;
const MAX_IMAGE_PIXELS: u64 = 16_000_000;
const MAX_EMBEDDED_IMAGE_PIXELS: u64 = 64_000_000;

struct PrintImage {
    bytes: Vec<u8>,
    width: u32,
    height: u32,
}

pub fn embedded_images(document: &mut BaseDocument) -> Result<(AssetBundle, bool), RenderError> {
    let mut assets = AssetBundle::new();
    let mut intrinsic_sizes = BTreeMap::new();
    let mut edits = Vec::new();
    let mut remaining_pixels = MAX_EMBEDDED_IMAGE_PIXELS;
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
        let (width, height) = if let Some(size) = intrinsic_sizes.get(src) {
            *size
        } else {
            let Ok(url) = DataUrl::process(src) else {
                continue;
            };
            let Ok((data, _)) = url.decode_to_vec() else {
                continue;
            };
            let Some(PrintImage {
                bytes,
                width,
                height,
            }) = print_image(data, &mut remaining_pixels)?
            else {
                continue;
            };
            assets.add_image(src, bytes);
            intrinsic_sizes.insert(src, (width, height));
            (width, height)
        };
        // Fulgur's resource loader skips data URLs, so its layout engine sees an
        // empty replaced element unless author dimensions or hints provide its size.
        if node.attr(local_name!("width")).is_none() && node.attr(local_name!("height")).is_none() {
            edits.push((id, width, height));
        }
    }
    let changed = !edits.is_empty();
    for (id, width, height) in edits {
        let mut mutation = document.mutate();
        mutation.set_attribute(
            id,
            QualName::new(None, ns!(), local_name!("width")),
            &width.to_string(),
        );
        mutation.set_attribute(
            id,
            QualName::new(None, ns!(), local_name!("height")),
            &height.to_string(),
        );
    }
    Ok((assets, changed))
}

fn print_image(
    bytes: Vec<u8>,
    remaining_pixels: &mut u64,
) -> Result<Option<PrintImage>, RenderError> {
    if let Some((width, height)) = ImageRender::detect_format(&bytes)
        .and_then(|format| ImageRender::decode_dimensions(&bytes, format))
    {
        check_image_size(width, height, remaining_pixels)?;
        return Ok(Some(PrintImage {
            bytes,
            width,
            height,
        }));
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
    Ok(Some(PrintImage {
        bytes: png.into_inner(),
        width,
        height,
    }))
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

pub fn to_html(document: &BaseDocument) -> io::Result<String> {
    serialize_document(document, &[])
}

pub fn serialize_document(document: &BaseDocument, hidden: &[usize]) -> io::Result<String> {
    let mut bytes = b"<!doctype html>\n".to_vec();
    serialize::serialize(
        &mut bytes,
        &SerializableNode {
            document,
            id: document.root_node().id,
            hidden,
        },
        serialize::SerializeOpts {
            traversal_scope: TraversalScope::IncludeNode,
            ..Default::default()
        },
    )?;
    String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

struct SerializableNode<'a> {
    document: &'a BaseDocument,
    id: usize,
    hidden: &'a [usize],
}

impl Serialize for SerializableNode<'_> {
    fn serialize<S: Serializer>(
        &self,
        serializer: &mut S,
        scope: TraversalScope,
    ) -> io::Result<()> {
        let Some(node) = self.document.get_node(self.id) else {
            return Ok(());
        };
        let element = match (&node.data, scope) {
            (NodeData::Element(element), TraversalScope::IncludeNode) => {
                let hide_sheet = self.hidden.contains(&self.id);
                let style = QualName::new(None, ns!(), local_name!("style"));
                let hidden_style = hide_sheet.then(|| {
                    format!(
                        "{};display:none!important;",
                        node.attr(local_name!("style")).unwrap_or_default()
                    )
                });
                serializer.start_elem(
                    element.name.clone(),
                    element
                        .attrs()
                        .iter()
                        .filter(|attribute| !hide_sheet || attribute.name != style)
                        .map(|attribute| (&attribute.name, attribute.value.as_ref()))
                        .chain(hidden_style.as_deref().map(|value| (&style, value))),
                )?;
                Some(&element.name)
            }
            (NodeData::Text(text), TraversalScope::IncludeNode) => {
                return serializer.write_text(text.content.as_ref());
            }
            _ => None,
        };
        for id in &node.children {
            SerializableNode {
                document: self.document,
                id: *id,
                hidden: self.hidden,
            }
            .serialize(serializer, TraversalScope::IncludeNode)?;
        }
        if let Some(name) = element {
            serializer.end_elem(name.clone())?;
        }
        Ok(())
    }
}
