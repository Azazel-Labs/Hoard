//! Basis Universal, in a `.basis` file or a KTX2: transcoded to RGBA. Every other KTX2 is pixelsmelt's to read.

use anyhow::{Context, Result};
use image::{DynamicImage, RgbaImage};
use serde_json::{Map, json};

use super::{Decoded, check_size};

/// Whether a KTX2 holds Basis Universal: a Vulkan format of none, or levels compressed as `BasisLZ`.
pub(super) fn is_in(ktx2: &[u8]) -> bool {
    ktx2.get(12..16) == Some(&[0; 4]) || ktx2.get(44..48) == Some(&[1, 0, 0, 0])
}

fn half(h: u16) -> f32 {
    let sign = u32::from(h >> 15) << 31;
    let exp = u32::from((h >> 10) & 0x1f);
    let frac = u32::from(h & 0x3ff);
    let bits = match (exp, frac) {
        (0, 0) => sign,
        (0, mut f) => {
            let mut e = 127 - 15 + 1;
            while f & 0x400 == 0 {
                f <<= 1;
                e -= 1;
            }
            sign | (e << 23) | ((f & 0x3ff) << 13)
        }
        (0x1f, f) => sign | 0x7f80_0000 | (f << 13),
        (e, f) => sign | ((e + 127 - 15) << 23) | (f << 13),
    };
    f32::from_bits(bits)
}

/// Basis Universal (`.basis`, or KTX2 holding ETC1S/UASTC): transcoded with the pure-Rust `basisu` to RGBA8, or to
/// half floats for the HDR formats.
pub(super) fn decode(bytes: &[u8]) -> Result<Decoded> {
    use basisu::{DecodeFlags, SourceFormat, TargetFormat, Transcoder};
    let tex = Transcoder::new(bytes).map_err(|e| anyhow::anyhow!("not a readable Basis Universal texture: {e:?}"))?;
    let (w, h) = tex.base_dimensions();
    check_size(w, h)?;
    let source = tex.source_format();
    let hdr = matches!(source, SourceFormat::UastcHdr4x4 | SourceFormat::AstcHdr6x6 | SourceFormat::UastcHdr6x6);
    let target = if hdr { TargetFormat::RgbaHalf } else { TargetFormat::Rgba32 };
    let data =
        tex.transcode(0, target, DecodeFlags::NONE).map_err(|e| anyhow::anyhow!("Basis transcoding failed: {e:?}"))?;
    let image = if hdr {
        let v: Vec<f32> = data.as_chunks::<2>().0.iter().map(|c| half(u16::from_le_bytes(*c))).collect();
        DynamicImage::ImageRgba32F(image::Rgba32FImage::from_raw(w, h, v).context("Basis output size")?)
    } else {
        DynamicImage::ImageRgba8(RgbaImage::from_raw(w, h, data).context("Basis output size")?)
    };
    let mut facts = Map::new();
    let name = match source {
        SourceFormat::Etc1s => "Basis ETC1S".to_owned(),
        SourceFormat::UastcLdr => "Basis UASTC".to_owned(),
        SourceFormat::UastcHdr4x4 | SourceFormat::UastcHdr6x6 => "Basis UASTC HDR".to_owned(),
        other => format!("Basis {other:?}"),
    };
    facts.insert("gpu_format".into(), json!(name));
    facts.insert("mip_levels".into(), json!(tex.level_count().max(1)));
    if tex.face_count() == 6 {
        facts.insert("cubemap".into(), json!(true));
    }
    if tex.layer_count() > 1 {
        facts.insert("array_layers".into(), json!(tex.layer_count()));
    }
    Ok(Decoded { image, facts })
}

#[cfg(test)]
mod tests {
    use crate::textures::decode;
    use crate::textures::tests::write;

    /// A minimal KTX2 container around one level.
    fn ktx2(vk_format: u32, w: u32, h: u32, scheme: u32, level: &[u8], raw_len: usize) -> Vec<u8> {
        let mut b = vec![0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A];
        for v in [vk_format, 1, w, h, 0, 0, 1, 1, scheme] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        // Header (80 bytes), one level index entry (24), a DFD holding only its length field (4), then the level.
        let dfd_at = 80 + 24u32;
        let data_at = dfd_at + 4;
        for v in [dfd_at, 4, data_at, 0] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&[0; 16]); // no supercompression global data
        for v in [u64::from(data_at), level.len() as u64, raw_len as u64] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&4u32.to_le_bytes());
        b.extend_from_slice(level);
        b
    }

    #[test]
    fn ktx2_of_both_kinds() {
        let dir = tempfile::tempdir().unwrap();
        let big: Vec<u8> = (0..64 * 64).flat_map(|i| [(i % 64) as u8, 0, 0, 255]).collect();
        let z = zstd::bulk::compress(&big, 3).unwrap();
        let d = decode(&write(&dir, "a.ktx2", &ktx2(37, 64, 64, 2, &z, big.len())), "ktx2").unwrap();
        assert_eq!(d.image.to_rgba8().get_pixel(5, 9).0, [5, 0, 0, 255]);
        assert_eq!(d.facts["gpu_format"], "8-bit RGBA");

        // One claiming Basis Universal with garbage inside goes to the transcoder, which refuses it cleanly.
        let err = decode(&write(&dir, "b.ktx2", &ktx2(0, 4, 4, 1, &[0; 16], 0)), "ktx2").err().unwrap();
        assert!(format!("{err}").contains("Basis"), "{err}");
        assert!(decode(&write(&dir, "c.basis", b"sB not really"), "basis").is_err());
    }
}
