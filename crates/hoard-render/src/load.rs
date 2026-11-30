//! A glTF read for drawing: its buffers as the `gltf` crate reads them, and its images decoded here, one at a time.
//! That crate decodes only PNG and JPEG and gives up on the whole file at the first image it can't, so a model whose
//! textures are WebP (`EXT_texture_webp`, even with a JPEG fallback beside each) got no thumbnail at all. Here a WebP
//! decodes too, and an image that still won't is drawn without (`None`), costing the model that picture alone.

use std::path::Path;

use anyhow::{Context as _, Result};
use gltf::image::Source;

use crate::bake::gltf_image;

/// A glTF's document, its buffers, and each of its images in order, `None` where one couldn't be read.
pub(crate) type Loaded = (gltf::Document, Vec<gltf::buffer::Data>, Vec<Option<image::RgbaImage>>);

/// A .gltf or .glb file, its external buffers and images found beside it.
pub(crate) fn file(path: &Path) -> Result<Loaded> {
    let g = gltf::Gltf::open(path).with_context(|| format!("load {}", path.display()))?;
    let base = path.parent().unwrap_or_else(|| Path::new("./"));
    read(g, Some(base)).with_context(|| format!("load {}", path.display()))
}

/// A self-contained GLB (or glTF with its data in data URIs) in memory.
pub(crate) fn slice(bytes: &[u8]) -> Result<Loaded> {
    read(gltf::Gltf::from_slice(bytes).context("parse glTF")?, None).context("parse glTF")
}

fn read(g: gltf::Gltf, base: Option<&Path>) -> Result<Loaded> {
    let buffers = gltf::import_buffers(&g.document, base, g.blob).context("read glTF buffers")?;
    let images = g.document.images().map(|i| image(i.source(), base, &buffers)).collect();
    Ok((g.document, buffers, images))
}

/// One image: as the `gltf` crate decodes it when it can, or else from its bytes in whatever format they are.
fn image(source: Source<'_>, base: Option<&Path>, buffers: &[gltf::buffer::Data]) -> Option<image::RgbaImage> {
    if let Ok(data) = gltf::image::Data::from_source(source.clone(), base, buffers) {
        return gltf_image(&data);
    }
    let decoded = match source {
        Source::View { view, .. } => {
            let bytes = buffers.get(view.buffer().index())?.0.get(view.offset()..view.offset() + view.length())?;
            image::load_from_memory(bytes)
        }
        // A data URI the crate couldn't decode was in a format it doesn't know, which is said in the URI and not
        // worth decoding base64 for again here; a file is read wherever it is.
        Source::Uri { uri, .. } if !uri.starts_with("data:") => {
            image::load_from_memory(&std::fs::read(base?.join(unescape(uri)?)).ok()?)
        }
        Source::Uri { .. } => return None,
    };
    decoded.ok().map(|i| i.to_rgba8())
}

/// A URI's `%XX` escapes undone (`my%20texture.webp` names `my texture.webp`).
fn unescape(uri: &str) -> Option<String> {
    let mut out = Vec::with_capacity(uri.len());
    let mut bytes = uri.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let hex = [bytes.next()?, bytes.next()?];
            out.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
        } else {
            out.push(b);
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A GLB of no meshes holding `images` (encoded bytes and their MIME type) in its binary chunk.
    fn glb(images: &[(&[u8], &str)]) -> Vec<u8> {
        let mut bin = Vec::new();
        let (mut views, mut list) = (Vec::new(), Vec::new());
        for (i, (bytes, mime)) in images.iter().enumerate() {
            views.push(format!(r#"{{"buffer":0,"byteOffset":{},"byteLength":{}}}"#, bin.len(), bytes.len()));
            list.push(format!(r#"{{"bufferView":{i},"mimeType":"{mime}"}}"#));
            bin.extend_from_slice(bytes);
            bin.resize(bin.len().next_multiple_of(4), 0);
        }
        let mut json = format!(
            r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"images":[{}]}}"#,
            bin.len(),
            views.join(","),
            list.join(",")
        )
        .into_bytes();
        json.resize(json.len().next_multiple_of(4), b' ');
        let mut out = Vec::new();
        let total = 12 + 8 + json.len() + 8 + bin.len();
        for word in [0x4654_6C67, 2, total as u32, json.len() as u32, 0x4E4F_534A] {
            out.extend_from_slice(&u32::to_le_bytes(word));
        }
        out.extend_from_slice(&json);
        out.extend_from_slice(&u32::to_le_bytes(bin.len() as u32));
        out.extend_from_slice(&u32::to_le_bytes(0x004E_4942));
        out.extend_from_slice(&bin);
        out
    }

    fn encoded(format: image::ImageFormat) -> Vec<u8> {
        let img = image::RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 255]).unwrap();
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    #[test]
    fn a_webp_decodes_and_an_unreadable_image_is_left_out() {
        let webp = encoded(image::ImageFormat::WebP);
        let png = encoded(image::ImageFormat::Png);
        let (_, _, images) =
            slice(&glb(&[(&webp, "image/webp"), (&png, "image/png"), (b"not a picture", "image/webp")])).unwrap();
        let pixels = |i: &Option<image::RgbaImage>| i.as_ref().map(|i| i.as_raw().clone());
        let want = Some(vec![255, 0, 0, 255, 0, 0, 255, 255]);
        assert_eq!(pixels(&images[0]), want, "the WebP");
        assert_eq!(pixels(&images[1]), want, "the PNG");
        assert_eq!(pixels(&images[2]), None, "what isn't a picture");
    }

    #[test]
    fn escapes_are_undone() {
        assert_eq!(unescape("my%20texture.webp").as_deref(), Some("my texture.webp"));
        assert_eq!(unescape("plain.png").as_deref(), Some("plain.png"));
        assert_eq!(unescape("bad%2"), None);
    }
}
