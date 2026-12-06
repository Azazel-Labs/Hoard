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
    let bytes = std::fs::read(path).with_context(|| format!("load {}", path.display()))?;
    let g = gltf::Gltf::from_slice(&webp_as_source(&bytes)).with_context(|| format!("load {}", path.display()))?;
    let base = path.parent().unwrap_or_else(|| Path::new("./"));
    read(g, Some(base)).with_context(|| format!("load {}", path.display()))
}

/// A self-contained GLB (or glTF with its data in data URIs) in memory.
pub(crate) fn slice(bytes: &[u8]) -> Result<Loaded> {
    read(gltf::Gltf::from_slice(&webp_as_source(bytes)).context("parse glTF")?, None).context("parse glTF")
}

/// A self-contained GLB's document and buffers alone, for a clip's later frames, which share the first's images.
pub(crate) fn geometry(bytes: &[u8]) -> Result<(gltf::Document, Vec<gltf::buffer::Data>)> {
    let g = gltf::Gltf::from_slice(&webp_as_source(bytes)).context("parse glTF")?;
    let buffers = gltf::import_buffers(&g.document, None, g.blob).context("read glTF buffers")?;
    Ok((g.document, buffers))
}

/// The `gltf` crate refuses a file that requires `EXT_texture_webp` (Godot and gltfpack write such files), and reads
/// a texture whose only image is the WebP one as having none. So a texture without its own `source` takes the
/// WebP's, and the extension is no longer marked required; [`image`] decodes the WebP. Anything else, or anything
/// that doesn't parse, is returned as it was.
fn webp_as_source(bytes: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    use serde_json::Value;
    const EXT: &str = "EXT_texture_webp";
    let glb = bytes.starts_with(b"glTF");
    let (json, rest) = if glb {
        let Some(len) = bytes.get(12..16).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize) else {
            return bytes.into();
        };
        match (bytes.get(20..20 + len), bytes.get(20 + len..)) {
            (Some(json), Some(rest)) => (json, rest),
            _ => return bytes.into(),
        }
    } else {
        (bytes, &[][..])
    };
    // Cheap test before parsing: most files never mention it.
    if !json.windows(EXT.len()).any(|w| w == EXT.as_bytes()) {
        return bytes.into();
    }
    let Ok(mut doc) = serde_json::from_slice::<Value>(json) else { return bytes.into() };
    if let Some(textures) = doc.get_mut("textures").and_then(Value::as_array_mut) {
        for t in textures {
            let webp = t.pointer(&format!("/extensions/{EXT}/source")).cloned();
            if let (Some(source), None) = (webp, t.get("source")) {
                t["source"] = source;
            }
        }
    }
    if let Some(required) = doc.get_mut("extensionsRequired").and_then(Value::as_array_mut) {
        required.retain(|e| e != EXT);
    }
    let Ok(mut json) = serde_json::to_vec(&doc) else { return bytes.into() };
    if !glb {
        return json.into();
    }
    json.resize(json.len().next_multiple_of(4), b' ');
    let mut out = Vec::with_capacity(20 + json.len() + rest.len());
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&bytes[4..8]);
    out.extend_from_slice(&u32::to_le_bytes((20 + json.len() + rest.len()) as u32));
    out.extend_from_slice(&u32::to_le_bytes(json.len() as u32));
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&json);
    out.extend_from_slice(rest);
    out.into()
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
        // A data URI (a .gltf with a WebP written into it) is decoded here; a file is read wherever it is.
        Source::Uri { uri, .. } => match uri.strip_prefix("data:") {
            Some(data) => image::load_from_memory(&data_uri(data)?),
            None => image::load_from_memory(&std::fs::read(base?.join(unescape(uri)?)).ok()?),
        },
    };
    decoded.ok().map(|i| i.to_rgba8())
}

/// The bytes of a `data:` URI, given what follows `data:` (`image/webp;base64,UklG…`). Only base64 carries an image.
fn data_uri(data: &str) -> Option<Vec<u8>> {
    use base64::Engine as _;
    let (_, encoded) = data.split_once(";base64,")?;
    base64::engine::general_purpose::STANDARD.decode(encoded.trim()).ok()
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
    fn a_texture_that_requires_webp_is_read() {
        // Godot's way: the texture's only image is in the extension, which is marked required.
        let webp = encoded(image::ImageFormat::WebP);
        let plain = glb(&[(&webp, "image/webp")]);
        let len = u32::from_le_bytes(plain[12..16].try_into().unwrap()) as usize;
        let mut doc: serde_json::Value = serde_json::from_slice(&plain[20..20 + len]).unwrap();
        doc["textures"] = serde_json::json!([{"extensions": {"EXT_texture_webp": {"source": 0}}}]);
        doc["extensionsUsed"] = serde_json::json!(["EXT_texture_webp"]);
        doc["extensionsRequired"] = serde_json::json!(["EXT_texture_webp"]);
        let mut json = serde_json::to_vec(&doc).unwrap();
        json.resize(json.len().next_multiple_of(4), b' ');
        let rest = &plain[20 + len..];
        let mut file = b"glTF".to_vec();
        for word in [2, (20 + json.len() + rest.len()) as u32, json.len() as u32, 0x4E4F_534A] {
            file.extend_from_slice(&u32::to_le_bytes(word));
        }
        file.extend_from_slice(&json);
        file.extend_from_slice(rest);
        assert!(gltf::Gltf::from_slice(&file).is_err(), "the crate alone refuses it");

        let (doc, _, images) = slice(&file).unwrap();
        assert_eq!(doc.textures().next().unwrap().source().index(), 0);
        assert!(images[0].is_some());
        // A clip's later frames are read the same way.
        assert!(geometry(&file).is_ok());
    }

    #[test]
    fn a_webp_written_into_a_gltf_decodes() {
        use base64::Engine as _;
        let webp = base64::engine::general_purpose::STANDARD.encode(encoded(image::ImageFormat::WebP));
        let gltf = format!(
            r#"{{"asset":{{"version":"2.0"}},"images":[{{"uri":"data:image/webp;base64,{webp}"}},
            {{"uri":"data:text/plain,not a picture"}}]}}"#
        );
        let (_, _, images) = slice(gltf.as_bytes()).unwrap();
        assert_eq!(images[0].as_ref().map(|i| i.as_raw().clone()), Some(vec![255, 0, 0, 255, 0, 0, 255, 255]));
        assert!(images[1].is_none());
    }

    #[test]
    fn escapes_are_undone() {
        assert_eq!(unescape("my%20texture.webp").as_deref(), Some("my texture.webp"));
        assert_eq!(unescape("plain.png").as_deref(), Some("plain.png"));
        assert_eq!(unescape("bad%2"), None);
    }
}
