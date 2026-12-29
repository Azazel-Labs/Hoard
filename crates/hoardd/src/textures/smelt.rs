//! The formats pixelsmelt reads for Hoard: GPU containers (DDS, KTX and KTX2, PVR, Valve's VTF), and PCX and cursors.
//! Each is shown by the first of its pictures, at full size and the right way up.

use anyhow::{Context, Result, ensure};
use image::{DynamicImage, ImageBuffer};
use pixelsmelt::{Alpha, Channels, Format, Image, Info, Keep, Kind, Loader, Sample, Shape, Transfer};
use serde_json::{Map, Value, json};

use super::{Decoded, MAX_PIXELS, check_size};

/// Formats read here, and what pixelsmelt calls them. KTX2 is too, unless what's in it is Basis Universal.
fn kind(ext: &str) -> Option<Kind> {
    Some(match ext {
        "dds" => Kind::Dds,
        "ktx" => Kind::Ktx,
        "ktx2" => Kind::Ktx2,
        "pvr" => Kind::Pvr,
        "vtf" => Kind::Vtf,
        "pcx" => Kind::Pcx,
        "cur" => Kind::Ico,
        _ => return None,
    })
}

pub(super) fn decode(bytes: &[u8], ext: &str) -> Result<Decoded> {
    let kind = kind(ext).with_context(|| format!("pixelsmelt isn't asked for .{ext}"))?;
    // Everything the file has, by its header alone.
    let all = Loader::new().kind(kind).max_bytes(u64::MAX).probe(bytes, "")?;
    check_size(all.shape.width, all.shape.height)?;
    let first = Loader::new().kind(kind).keep(Keep::FIRST).max_bytes(MAX_PIXELS as u64 * 16).read(bytes, "")?;
    ensure!(first.is_whole(), "{kind} data is cut short");
    let facts = if matches!(kind, Kind::Pcx | Kind::Ico) { Map::new() } else { facts(&all) };
    Ok(Decoded { image: picture(first)?, facts })
}

/// What a GPU container says about itself.
fn facts(info: &Info) -> Map<String, Value> {
    let s = info.shape;
    let mut facts = Map::new();
    let curve = if info.color.declared && info.color.transfer == Transfer::Srgb { " sRGB" } else { "" };
    facts.insert("gpu_format".into(), json!(format!("{}{curve}", info.format)));
    facts.insert("mip_levels".into(), json!(s.levels));
    for (name, n) in [("array_layers", s.layers), ("depth", s.depth), ("frames", s.frames)] {
        if n > 1 {
            facts.insert(name.into(), json!(n));
        }
    }
    if info.is_cube() {
        facts.insert("cubemap".into(), json!(true));
    }
    facts
}

/// The image as one the rest of Hoard works on. A volume is shown by its first slice, floats stay floats to be tone
/// mapped, and two channels (normal maps) are shown the way engines sample them, blue at zero.
fn picture(image: Image) -> Result<DynamicImage> {
    let (mut info, mut data) = image.into_parts();
    info.shape = Shape::flat(info.shape.width, info.shape.height);
    data.truncate(usize::try_from(info.bytes())?);
    let image = Image::new(info, data)?.unpremultiply().decompress();
    let opaque = image.info().alpha == Alpha::Opaque;
    let Format::Plain(channels, sample) = image.format() else { unreachable!("it was decompressed") };
    let (w, h) = (image.width(), image.height());
    let sized = "pixels don't fill the image";
    if sample.is_float() {
        let image = if opaque { image.convert(Format::RGB32F)? } else { image };
        let data = image.convert(Format::RGBA32F)?.into_parts().1;
        let v = data.as_chunks::<4>().0.iter().map(|c| f32::from_ne_bytes(*c)).collect();
        return Ok(DynamicImage::ImageRgba32F(ImageBuffer::from_raw(w, h, v).context(sized)?));
    }
    let channels = match channels {
        Channels::GrayAlpha if opaque => Channels::Gray,
        Channels::Rgba if opaque => Channels::Rgb,
        Channels::Rg => Channels::Rgba,
        c => c,
    };
    if sample == Sample::U16 {
        let data = image.convert(Format::Plain(channels, Sample::U16))?.into_parts().1;
        let v = data.as_chunks::<2>().0.iter().map(|c| u16::from_ne_bytes(*c)).collect();
        return Ok(match channels {
            Channels::Gray => DynamicImage::ImageLuma16(ImageBuffer::from_raw(w, h, v).context(sized)?),
            Channels::GrayAlpha => DynamicImage::ImageLumaA16(ImageBuffer::from_raw(w, h, v).context(sized)?),
            Channels::Rgb => DynamicImage::ImageRgb16(ImageBuffer::from_raw(w, h, v).context(sized)?),
            _ => DynamicImage::ImageRgba16(ImageBuffer::from_raw(w, h, v).context(sized)?),
        });
    }
    // Signed values, -1 to 1, are shown from black to white.
    let image = if sample == Sample::U8 { image } else { image.to_rgba8() };
    let v = image.convert(Format::Plain(channels, Sample::U8))?.into_parts().1;
    Ok(match channels {
        Channels::Gray => DynamicImage::ImageLuma8(ImageBuffer::from_raw(w, h, v).context(sized)?),
        Channels::GrayAlpha => DynamicImage::ImageLumaA8(ImageBuffer::from_raw(w, h, v).context(sized)?),
        Channels::Rgb => DynamicImage::ImageRgb8(ImageBuffer::from_raw(w, h, v).context(sized)?),
        _ => DynamicImage::ImageRgba8(ImageBuffer::from_raw(w, h, v).context(sized)?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::textures::tests::BC1_BLOCK;

    fn words(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    /// A DDS with a DX10 header, `format` being a `DXGI_FORMAT`.
    fn dds(format: u32, w: u32, h: u32, data: &[u8]) -> Vec<u8> {
        let mut head = [0u32; 37];
        head[0] = u32::from_le_bytes(*b"DDS ");
        head[1] = 124;
        (head[3], head[4], head[7]) = (h, w, 1);
        (head[19], head[20], head[21]) = (32, 4, u32::from_le_bytes(*b"DX10"));
        (head[32], head[33], head[35]) = (format, 3, 1);
        [words(&head), data.to_vec()].concat()
    }

    fn ktx(gl_type: u32, gl_format: u32, internal: u32, (w, h): (u32, u32), data: &[u8]) -> Vec<u8> {
        let head = [0x0403_0201, gl_type, 1, gl_format, internal, gl_format, w, h, 0, 0, 1, 1, 0, data.len() as u32];
        [b"\xABKTX 11\xBB\r\n\x1A\n", &words(&head)[..], data].concat()
    }

    fn pixel(d: &Decoded, x: u32, y: u32) -> [u8; 4] {
        d.image.to_rgba8().get_pixel(x, y).0
    }

    #[test]
    fn dds_blocks_and_bytes() {
        let d = decode(&dds(71, 4, 4, &BC1_BLOCK), "dds").unwrap();
        assert_eq!(pixel(&d, 0, 0), [0, 0, 255, 255], "first row is color1 (blue)");
        assert_eq!(pixel(&d, 2, 3), [255, 0, 0, 255], "the rest is color0 (red)");
        assert_eq!(d.facts["gpu_format"], "BC1");
        assert_eq!(decode(&dds(72, 4, 4, &BC1_BLOCK), "dds").unwrap().facts["gpu_format"], "BC1 sRGB");
        let d = decode(&dds(87, 2, 1, &[1, 2, 3, 4, 5, 6, 7, 8]), "dds").unwrap();
        assert_eq!(pixel(&d, 1, 0), [7, 6, 5, 8]);
        // One channel is gray, two are red and green.
        let d = decode(&dds(80, 4, 4, &[200, 200, 0, 0, 0, 0, 0, 0]), "dds").unwrap();
        assert_eq!(pixel(&d, 1, 1), [200, 200, 200, 255]);
        let d = decode(&dds(49, 1, 1, &[128, 127]), "dds").unwrap();
        assert_eq!(pixel(&d, 0, 0), [128, 127, 0, 255]);
        // Signed values: 0 is halfway.
        let d = decode(&dds(51, 1, 1, &[0, 127]), "dds").unwrap();
        assert_eq!(pixel(&d, 0, 0), [128, 255, 0, 255]);
        assert!(decode(&dds(98, 8, 8, &[0; 48]), "dds").is_err(), "a block short");
        assert!(decode(&dds(87, 65535, 65535, &[0; 64]), "dds").is_err(), "too large");
    }

    #[test]
    fn light_stays_light() {
        // Half floats: 4, 1, 0 and opaque.
        let half: Vec<u8> = [0x4400u16, 0x3C00, 0, 0x3C00].iter().flat_map(|v| v.to_le_bytes()).collect();
        let d = decode(&dds(10, 1, 1, &half), "dds").unwrap();
        assert!(matches!(d.image, DynamicImage::ImageRgba32F(_)));
        assert_eq!(d.image.to_rgba32f().get_pixel(0, 0).0, [4.0, 1.0, 0.0, 1.0]);
        // BC6H is light too.
        let d = decode(&dds(95, 4, 4, &[3; 16]), "dds").unwrap();
        assert!(matches!(d.image, DynamicImage::ImageRgba32F(_)));
    }

    #[test]
    fn ktx_rows_are_padded() {
        let d = decode(&ktx(0, 0, 0x83F0, (4, 4), &BC1_BLOCK), "ktx").unwrap();
        assert_eq!((pixel(&d, 0, 0), pixel(&d, 0, 1)), ([0, 0, 255, 255], [255, 0, 0, 255]));
        // A 3x2 RGB image: each nine-byte row is padded to twelve.
        let mut rows = Vec::new();
        for y in 0..2u8 {
            for x in 0..3u8 {
                rows.extend([x * 10, y * 10, 7]);
            }
            rows.extend([0, 0, 0]);
        }
        let d = decode(&ktx(0x1401, 0x1907, 0x8051, (3, 2), &rows), "ktx").unwrap();
        assert_eq!(pixel(&d, 2, 1), [20, 10, 7, 255]);
        assert!(decode(b"\xABKTX 20\xBB\r\n\x1A\n", "ktx").is_err());
    }

    #[test]
    fn pvr_of_both_versions() {
        let v3 = [words(&[0x0352_5650, 0, 7, 0, 0, 0, 4, 4, 1, 1, 1, 1, 0]), BC1_BLOCK.to_vec()].concat();
        let d = decode(&v3, "pvr").unwrap();
        assert_eq!(pixel(&d, 0, 0), [0, 0, 255, 255]);
        assert_eq!(d.facts["gpu_format"], "BC1");
        // Version 2: a 2x1 RGBA image.
        let head = words(&[52, 1, 2, 0, 0x12, 8, 32, 0, 0, 0, 0, u32::from_le_bytes(*b"PVR!"), 1]);
        let d = decode(&[head, vec![1, 2, 3, 4, 5, 6, 7, 8]].concat(), "pvr").unwrap();
        assert_eq!(pixel(&d, 1, 0), [5, 6, 7, 8]);
        // PVRTC, all of one color.
        let block = [0, 0, 0, 0, 0, 0xFC, 0, 0xFC];
        let v3 = [words(&[0x0352_5650, 0, 2, 0, 0, 0, 8, 8, 1, 1, 1, 1, 0]), block.repeat(4)].concat();
        let d = decode(&v3, "pvr").unwrap();
        assert_eq!((pixel(&d, 5, 5), &d.facts["gpu_format"]), ([255, 0, 0, 255], &json!("PVRTC 4bpp")));
    }

    #[test]
    fn vtf_has_its_largest_level_last() {
        // Version 7.2: 2x2 BGRA in two levels, after a 1x1 BC1 thumbnail.
        let mut b = [&b"VTF\0"[..], &words(&[7, 2, 80])].concat();
        b.extend([2, 0, 2, 0, 0, 0, 0, 0, 1, 0]);
        b.resize(52, 0);
        b.extend(words(&[12]));
        b.push(2);
        b.extend(words(&[13]));
        b.extend([1, 1, 1, 0]);
        b.resize(80, 0);
        b.extend([0xAA; 8]);
        b.extend([9, 9, 9, 9]);
        b.extend([10, 20, 30, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255]);
        let d = decode(&b, "vtf").unwrap();
        assert_eq!(pixel(&d, 0, 0), [30, 20, 10, 255]);
        assert_eq!((&d.facts["mip_levels"], &d.facts["gpu_format"]), (&json!(2), &json!("8-bit RGBA")));
    }

    #[test]
    fn pcx_palettes() {
        // 4x1, 256 colors, a run of three index-1 pixels then index 2.
        let mut b = vec![0u8; 128];
        b[..4].copy_from_slice(&[0x0A, 5, 1, 8]);
        (b[8], b[65], b[66]) = (3, 1, 4);
        b.extend([0xC3, 1, 2, 0x0C]);
        let mut palette = vec![0u8; 768];
        palette[3..9].copy_from_slice(&[200, 100, 50, 1, 2, 3]);
        b.extend(palette);
        let d = decode(&b, "pcx").unwrap();
        assert_eq!((pixel(&d, 2, 0), pixel(&d, 3, 0)), ([200, 100, 50, 255], [1, 2, 3, 255]));
        assert!(d.facts.is_empty());
        assert!(decode(&b[..100], "pcx").is_err());
    }
}
