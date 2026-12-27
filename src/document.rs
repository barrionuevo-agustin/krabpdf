use std::io;

use blitz_dom::{BaseDocument, NodeData, local_name};
use data_url::DataUrl;
use fulgur::{AssetBundle, image::ImageRender};
use html5ever::serialize::{self, Serialize, Serializer, TraversalScope};

use crate::RenderError;

pub const MAX_NODES: usize = 50_000;
pub const MAX_DEPTH: usize = 128;
const MAX_IMAGE_PIXELS: u64 = 16_000_000;

pub fn embedded_images(document: &BaseDocument) -> Result<AssetBundle, RenderError> {
    let mut assets = AssetBundle::new();
    for id in document
        .query_selector_all("img[src]")
        .expect("valid built-in selector")
    {
        let Some(src) = document
            .get_node(id)
            .and_then(|node| node.attr(local_name!("src")))
        else {
            continue;
        };
        if assets.get_image(src).is_some() {
            continue;
        }
        let Ok(url) = DataUrl::process(src) else {
            continue;
        };
        let Ok((data, _)) = url.decode_to_vec() else {
            continue;
        };
        let Some((width, height)) = ImageRender::detect_format(&data)
            .and_then(|format| ImageRender::decode_dimensions(&data, format))
        else {
            continue;
        };
        if u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS {
            return Err(RenderError::Limit("embedded image exceeds the pixel limit"));
        }
        assets.add_image(src, data);
    }
    Ok(assets)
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
    let mut bytes = b"<!doctype html>\n".to_vec();
    serialize::serialize(
        &mut bytes,
        &SerializableNode {
            document,
            id: document.root_node().id,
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
                serializer.start_elem(
                    element.name.clone(),
                    element
                        .attrs()
                        .iter()
                        .map(|attribute| (&attribute.name, attribute.value.as_ref())),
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
            }
            .serialize(serializer, TraversalScope::IncludeNode)?;
        }
        if let Some(name) = element {
            serializer.end_elem(name.clone())?;
        }
        Ok(())
    }
}
