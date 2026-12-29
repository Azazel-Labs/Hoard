//! Moving thumbnails a browser draws. The server draws 3D animations moving itself (see `motion`), but 2D ones (Spine
//! and DragonBones skeletons, Lottie animations, Aseprite files and sprite sheets) only a browser plays. A signed-in
//! person's browser records a short loop with the player it shows the animation in and sends its frames as one sheet,
//! with how long each shows; the server makes the looping animated WebP of them that the animation's tile plays when
//! pointed at, as it does a 3D animation's. Kept only while Settings → Thumbnails has moving thumbnails on, and
//! forgotten with the rest when they're turned off.

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use image::GenericImageView as _;
use rusqlite::{OptionalExtension as _, params};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::db;
use crate::error::{ApiResult, AppError};
use crate::i18n::tr;

/// The biggest sheet of frames a browser may send.
pub(crate) const MAX_SHEET_BYTES: usize = 24 << 20;
/// The most frames a loop may have, and the longest it may play.
const MAX_FRAMES: usize = 240;
const MAX_MS: u32 = 10_000;
/// A frame's longer side: at most this, as a 3D animation's moving thumbnail. A bigger one is scaled down to it.
const SIZE: u32 = 256;

/// The assets a browser plays in 2D, and so may send a moving thumbnail of, as an SQL condition on `a`.
const PLAYS_IN_2D: &str = "(json_extract(a.meta, '$.spine') IS NOT NULL
    OR json_extract(a.meta, '$.dragonbones') IS NOT NULL
    OR json_extract(a.meta, '$.lottie') IS NOT NULL
    OR (lower(a.ext) IN ('aseprite', 'ase') AND json_extract(a.meta, '$.frames') > 1)
    OR (a.kind = 'texture' AND EXISTS (SELECT 1 FROM asset_tags t
          WHERE t.asset_id = a.id AND t.tag IN ('spritesheet', 'frames'))))";

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct MotionParams {
    /// How many frames across the sheet holds, in reading order; each frame is the sheet's width over this.
    cols: u32,
    /// How long each frame shows, in milliseconds, comma-separated: one for each frame, which is how many there are.
    ms: String,
    /// Keep every pixel (`1`), for pixel art, rather than the smaller lossy encoding.
    #[serde(default)]
    lossless: Option<u8>,
}

/// `PUT /api/assets/{id}/motion`: a 2D animation's moving thumbnail as a signed-in person's browser recorded it,
/// its frames laid out in a sheet (the body, a PNG). Replaces the one it had.
pub(crate) async fn put_motion(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(p): Query<MotionParams>,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    if body.len() > MAX_SHEET_BYTES {
        return Err(AppError::bad_request(tr!("error-thumbnail-too-big")));
    }
    if !state.settings.get().motion_thumbs {
        return Ok(Json(json!({ "made": false })));
    }
    let ms = timing(&p.ms).map_err(|e| AppError::bad_request(tr!("error-not-a-picture", reason = e)))?;
    let id2 = id.clone();
    let plays = db::call(&state.pool, move |c| {
        Ok(c.query_row(&format!("SELECT {PLAYS_IN_2D} FROM assets a WHERE a.id = ?1"), [&id2], |r| r.get::<_, bool>(0))
            .optional()?)
    })
    .await?
    .ok_or_else(|| AppError::not_found(tr!("error-asset-not-found", id = id)))?;
    if !plays {
        return Err(AppError::bad_request(tr!("error-motion-2d-only")));
    }
    let (cols, lossless) = (p.cols, p.lossless == Some(1));
    let webp = crate::heavy::run("drawn motion", move || -> anyhow::Result<Vec<u8>> {
        let frames = cut(&image::load_from_memory(&body)?, cols, ms.len())?;
        crate::motion::encode_timed(&frames, &ms, lossless)
    })
    .await?
    .map_err(|e| AppError::bad_request(tr!("error-not-a-picture", reason = format!("{e:#}"))))?;
    let blob = state.blobs.put_cache_bytes(webp).await?;
    let (hash, size) = (blob.hash.clone(), i64::try_from(blob.size).unwrap_or(i64::MAX));
    let id2 = id.clone();
    let old = db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "browser_motion::put_motion")?;
        let now = db::now();
        tx.execute(
            "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT (hash) DO NOTHING",
            params![hash, size, now],
        )?;
        let old: Option<(String, i64)> = tx
            .query_row(
                "SELECT b.hash, b.size FROM derivatives d JOIN blobs b ON b.hash = d.blob_hash
                 WHERE d.asset_id = ?1 AND d.kind = 'motion' AND d.blob_hash <> ?2",
                params![id2, hash],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        tx.execute(
            "INSERT INTO derivatives (asset_id, kind, blob_hash, created_at, rev) VALUES (?1, 'motion', ?2, ?3, ?4)
             ON CONFLICT (asset_id, kind) DO UPDATE SET blob_hash = excluded.blob_hash,
               created_at = excluded.created_at, rev = excluded.rev",
            params![id2, hash, now, crate::motion::DRAWN],
        )?;
        tx.commit()?;
        Ok(old)
    })
    .await?;
    if let Some(old) = old {
        crate::jobs::delete_unused(&state, vec![old]).await.ok();
    }
    Ok(Json(json!({ "made": true, "motion_rev": blob.hash.get(..12) })))
}

/// Each frame's time from `ms`: whole milliseconds, comma-separated, at least two frames and not too many or too long.
fn timing(ms: &str) -> Result<Vec<u32>, String> {
    let ms: Vec<u32> = ms
        .split(',')
        .map(|t| t.trim().parse::<u32>().ok().filter(|t| (1..=MAX_MS).contains(t)))
        .collect::<Option<_>>()
        .ok_or_else(|| "each frame's time is a whole number of milliseconds".to_owned())?;
    if !(2..=MAX_FRAMES).contains(&ms.len()) {
        return Err(format!("a loop is 2 to {MAX_FRAMES} frames, not {}", ms.len()));
    }
    if ms.iter().sum::<u32>() > MAX_MS {
        return Err(format!("a loop plays for at most {} seconds", MAX_MS / 1000));
    }
    Ok(ms)
}

/// The `count` frames of a sheet `cols` frames across, in reading order, each at most [`SIZE`] on its longer side.
fn cut(sheet: &image::DynamicImage, cols: u32, count: usize) -> anyhow::Result<Vec<image::RgbaImage>> {
    let count = u32::try_from(count)?;
    anyhow::ensure!((1..=count).contains(&cols), "a sheet of {count} frames can't be {cols} across");
    let rows = count.div_ceil(cols);
    let (w, h) = sheet.dimensions();
    anyhow::ensure!(w % cols == 0 && h % rows == 0, "a {w}×{h} sheet doesn't split into {cols}×{rows} frames");
    let (fw, fh) = (w / cols, h / rows);
    anyhow::ensure!(fw.min(fh) >= 1 && fw.max(fh) <= 4 * SIZE, "{fw}×{fh} frames aren't a thumbnail's");
    let scale = f64::from(SIZE) / f64::from(fw.max(fh));
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a frame's side, at most SIZE")]
    let (tw, th) = if scale < 1.0 {
        ((f64::from(fw) * scale).round().max(1.0) as u32, (f64::from(fh) * scale).round().max(1.0) as u32)
    } else {
        (fw, fh)
    };
    Ok((0..count)
        .map(|i| {
            let frame = sheet.crop_imm((i % cols) * fw, (i / cols) * fh, fw, fh);
            if (tw, th) == (fw, fh) {
                frame.to_rgba8()
            } else {
                frame.resize_exact(tw, th, image::imageops::FilterType::Lanczos3).to_rgba8()
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_whole_milliseconds_for_a_short_loop() {
        assert_eq!(timing("100, 100,200").unwrap(), vec![100, 100, 200]);
        assert!(timing("100").is_err(), "one frame doesn't move");
        assert!(timing("100,0").is_err());
        assert!(timing("100,x").is_err());
        assert!(timing("6000,6000").is_err(), "too long");
        assert!(timing(&vec!["10"; MAX_FRAMES + 1].join(",")).is_err(), "too many");
    }

    #[test]
    fn a_sheet_is_cut_into_its_frames_in_reading_order() {
        // Three 4×2 frames two across: red, green, then blue on the second row.
        let mut sheet = image::RgbaImage::new(8, 4);
        for (x, y, px) in sheet.enumerate_pixels_mut() {
            *px = match (x / 4, y / 2) {
                (0, 0) => image::Rgba([255, 0, 0, 255]),
                (1, 0) => image::Rgba([0, 255, 0, 255]),
                _ => image::Rgba([0, 0, 255, 255]),
            };
        }
        let frames = cut(&image::DynamicImage::ImageRgba8(sheet), 2, 3).unwrap();
        let firsts: Vec<_> = frames.iter().map(|f| (f.dimensions(), f.get_pixel(0, 0).0)).collect();
        assert_eq!(firsts, [((4, 2), [255, 0, 0, 255]), ((4, 2), [0, 255, 0, 255]), ((4, 2), [0, 0, 255, 255])]);
        let sheet = image::DynamicImage::new_rgba8(9, 4);
        assert!(cut(&sheet, 2, 3).is_err(), "doesn't split evenly");
    }

    #[test]
    fn big_frames_are_scaled_to_a_thumbnail() {
        let frames = cut(&image::DynamicImage::new_rgba8(1024, 256), 2, 2).unwrap();
        assert_eq!(frames[0].dimensions(), (256, 128));
    }

    #[test]
    fn frames_of_their_own_times_play_for_as_long_as_they_say() {
        use image::AnimationDecoder as _;
        let frames: Vec<image::RgbaImage> =
            (0..3u8).map(|k| image::RgbaImage::from_pixel(16, 16, image::Rgba([k * 80, 40, 200, 255]))).collect();
        let webp = crate::motion::encode_timed(&frames, &[100, 300, 150], true).unwrap();
        let decoded = image::codecs::webp::WebPDecoder::new(std::io::Cursor::new(webp)).unwrap();
        let times: Vec<u32> = decoded
            .into_frames()
            .map(|f| {
                let (n, d) = f.unwrap().delay().numer_denom_ms();
                n / d
            })
            .collect();
        assert_eq!(times, [100, 300, 150], "each frame once, for its own time");
    }

    #[test]
    fn only_animations_a_browser_plays_in_2d_take_one() {
        let dir = tempfile::tempdir().unwrap();
        let pool = db::open(&dir.path().join("test.db"), &dir.path().join("backups")).unwrap();
        let c = pool.get().unwrap();
        c.execute_batch(
            "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
             INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'P', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at, meta) VALUES
               ('spine', 'p', 'h', 'a.json', 'a', 'json', 'animation', 'x', 'x', '{\"spine\":{}}'),
               ('bones', 'p', 'h', 'b_ske.json', 'b', 'json', 'animation', 'x', 'x', '{\"dragonbones\":{}}'),
               ('ase', 'p', 'h', 'c.aseprite', 'c', 'aseprite', 'texture', 'x', 'x', '{\"frames\":4}'),
               ('still', 'p', 'h', 'd.aseprite', 'd', 'aseprite', 'texture', 'x', 'x', '{\"frames\":1}'),
               ('sheet', 'p', 'h', 'e.png', 'e', 'png', 'texture', 'x', 'x', '{}'),
               ('run', 'p', 'h', 'run.fbx', 'run', 'fbx', 'animation', 'x', 'x', '{}');
             INSERT INTO asset_tags (asset_id, tag, source) VALUES ('sheet', 'spritesheet', 'rule');",
        )
        .unwrap();
        let mut found: Vec<String> = c
            .prepare(&format!("SELECT a.id FROM assets a WHERE {PLAYS_IN_2D}"))
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        found.sort();
        assert_eq!(found, ["ase", "bones", "sheet", "spine"]);
    }
}
