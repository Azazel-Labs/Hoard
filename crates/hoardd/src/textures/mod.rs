//! Texture formats `image` doesn't read: GPU containers (DDS, KTX and KTX2, PVR, Valve's VTF) with block-compressed
//! data, vector art (SVG, Illustrator), pixel-art sources (Aseprite), GIMP's layers and old paint formats (PCX). Each
//! decodes to an ordinary image (mip 0 of the first layer or face) for thumbnails, color analysis and "download as",
//! plus the container's own facts.

mod aseprite;
mod basis;
mod embedded;
mod newer;
mod raw;
mod smelt;
mod vector;
mod xcf;

use std::path::Path;

use anyhow::{Result, bail, ensure};
use image::DynamicImage;
use serde_json::{Map, Value};

use self::aseprite::aseprite;
pub(crate) use self::aseprite::aseprite_sheet;
use self::vector::{illustrator, svg};
pub(crate) use self::vector::{pdf_thumbnail, pdf_thumbnail_of, vector};

/// Refuse to allocate decode buffers past this (16k x 16k).
const MAX_PIXELS: usize = 268_435_456;

/// A decoded texture and what its container says about itself.
pub(crate) struct Decoded {
    pub(crate) image: DynamicImage,
    pub(crate) facts: Map<String, Value>,
}

/// GPU containers, vector art and the rest handled in this module.
const EXTS: &[&str] =
    &["dds", "ktx", "ktx2", "basis", "pvr", "vtf", "svg", "svgz", "ai", "aseprite", "ase", "pcx", "cur", "xcf"];

/// Vector art: drawn at whatever size it's asked for.
pub(crate) const VECTOR: &[&str] = &["svg", "svgz", "ai"];

/// Whether [`decode`] reads `.ext`.
pub(crate) fn handles(ext: &str) -> bool {
    [EXTS, embedded::EXTS, raw::EXTS, newer::EXTS].iter().any(|list| list.contains(&ext))
}

pub(crate) fn decode(path: &Path, ext: &str) -> Result<Decoded> {
    match ext {
        e if embedded::EXTS.contains(&e) => embedded::decode(path, e),
        e if raw::EXTS.contains(&e) => raw::decode(&std::fs::read(path)?),
        e if newer::EXTS.contains(&e) => newer::decode(path, e),
        "ktx2" | "basis" => {
            let bytes = std::fs::read(path)?;
            if ext == "basis" || basis::is_in(&bytes) { basis::decode(&bytes) } else { smelt::decode(&bytes, ext) }
        }
        "dds" | "ktx" | "pvr" | "vtf" | "pcx" | "cur" => smelt::decode(&std::fs::read(path)?, ext),
        "xcf" => xcf::decode(&std::fs::read(path)?),
        "svg" | "svgz" => svg(path, 1024),
        // Browsers can't show Illustrator files, so this drawing is their preview too.
        "ai" => illustrator(path, crate::previews::LITE_MAX),
        "aseprite" | "ase" => aseprite(path),
        _ => bail!("not a texture format handled here: .{ext}"),
    }
}

fn check_size(w: u32, h: u32) -> Result<(usize, usize)> {
    let (w, h) = (w as usize, h as usize);
    ensure!(w > 0 && h > 0 && w.saturating_mul(h) <= MAX_PIXELS, "texture is too large or empty ({w}x{h})");
    Ok((w, h))
}

#[cfg(test)]
mod tests {
    pub(super) fn write(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let p = dir.path().join(name);
        std::fs::write(&p, bytes).unwrap();
        p
    }

    /// One BC1 block: color0 pure red, color1 pure blue, every texel index 0 (red) except the first row (1, blue).
    pub(super) const BC1_BLOCK: [u8; 8] = [0x00, 0xF8, 0x1F, 0x00, 0b0101_0101, 0, 0, 0];
}
