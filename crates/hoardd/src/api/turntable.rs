//! A model or a material turning in place, for spinning its tile in the library without a 3D viewer: one turn about
//! its up axis as a sheet of frames (see [`hoard_render::turntable`]; a material's is its sphere turning, see
//! [`hoard_render::sphere::render_sphere_turntable`]), drawn the first time it's asked for and kept as a conversion.

use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::Response;
use rusqlite::OptionalExtension as _;

use super::measured::{Ready, SLOTS, keep, kept_or, look_of, ready};
use crate::error::{ApiResult, AppError};
use crate::i18n::tr;
use crate::{AppState, db};

/// The derivative a model's sheet is kept as: a conversion, so the conversion cache trims and remakes it like the
/// others. Kept per way of drawing it, like the measured strip (see `measured::Look::kind`). Its number goes up when
/// what's drawn changes.
const KIND: &str = "as:turntable.1";
/// The same for a material's sphere.
const SPHERE_KIND: &str = "as:turntable-sphere.3";

/// A model turning once (WebP): [`hoard_render::turntable::FRAMES`] square frames, [`hoard_render::turntable::ACROSS`]
/// to a row, from its thumbnail's view round to the left; or a material's sphere turning the same way. Checked with
/// the server each time, like the measured strip, since a model's is drawn again when its front is set.
pub(super) async fn asset_turntable(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let id2 = id.clone();
    let material = db::call(&state.pool, move |c| {
        Ok(c.query_row(
            &format!("SELECT {} FROM assets a WHERE a.id = ?1", crate::materials::IS_MATERIAL),
            [id2],
            |r| r.get::<_, bool>(0),
        )
        .optional()?)
    })
    .await?
    .unwrap_or(false);
    let (kind, hash) = if material {
        let kind = SPHERE_KIND.to_owned();
        let hash = kept_or(&state, &id, &kind, false, || draw_sphere(&state, &id, &kind)).await?;
        (kind, hash)
    } else {
        let look = look_of(&state, &id, "turntable").await?;
        let kind = look.kind(KIND, None);
        let hash = kept_or(&state, &id, &kind, false, || draw(&state, &id, look, &kind)).await?;
        (kind, hash)
    };
    crate::formats::touch_conversion(&state, &id, &kind);
    let mut resp = super::files::serve_blob(&state, &hash, &headers, "image/webp", None).await?;
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    Ok(resp)
}

/// Draw model `id`'s turntable as `look` says (its front brought round, at its import options' scale), and keep it
/// as `kind`.
async fn draw(state: &AppState, id: &str, look: super::measured::Look, kind: &str) -> ApiResult<String> {
    let _slot = SLOTS.acquire().await.map_err(anyhow::Error::from)?;
    let Ready { dir, model, ext, facing, outfit, .. } = ready(state, id, "turntable").await?;
    let root = dir.path().to_owned();
    let turn = crate::physical::turn_for(look.front);
    let cell = crate::analyze::thumb_size();
    let drawn = crate::heavy::run("turntable", move || {
        crate::kiwicat::scaled(look.scale, || {
            crate::meshes::facing(facing, || {
                crate::analyze::turntable_sheet(&model, &ext, &root, cell, turn, outfit.as_ref())
            })
        })
    })
    .await??;
    drop(dir);
    let Some(bytes) = drawn else {
        return Err(AppError::not_found(tr!("error-derivative-not-found", kind = "turntable", id = id.to_owned())));
    };
    keep(state, id, kind, bytes, "api::turntable::draw").await
}

/// Draw material `id`'s sphere turning, from its maps, and keep it as `kind`.
async fn draw_sphere(state: &AppState, id: &str, kind: &str) -> ApiResult<String> {
    let _slot = SLOTS.acquire().await.map_err(anyhow::Error::from)?;
    let id2 = id.to_owned();
    let (look, maps) = db::call(&state.pool, move |c| {
        let meta: Option<String> = c.query_row("SELECT meta FROM assets WHERE id = ?1", [&id2], |r| r.get(0))?;
        let look = meta
            .and_then(|m| serde_json::from_str::<serde_json::Value>(&m).ok())
            .and_then(|m| serde_json::from_value::<hoard_core::MaterialLook>(m["look"].clone()).ok());
        // Each role's largest map first, as the thumbnail takes them.
        let mut stmt = c.prepare(
            "SELECT m.role, a.thumb_hash, json_extract(a.meta, '$.ue_srgb'), a.blob_hash, a.ext,
                    MAX(COALESCE(json_extract(a.meta, '$.width'), 0), COALESCE(json_extract(a.meta, '$.height'), 0))
               FROM material_maps m JOIN assets a ON a.id = m.texture_id
              WHERE m.material_id = ?1 AND a.thumb_hash IS NOT NULL
              ORDER BY m.role, json_extract(a.meta, '$.width') DESC",
        )?;
        let maps = stmt
            .query_map([&id2], |r| {
                let role: String = r.get(0)?;
                let px = r.get::<_, i64>(5)?.try_into().ok().filter(|&px: &u32| px > 0);
                let whole = crate::materials::Role::parse(&role)
                    .is_some_and(|k| crate::materials::reads_whole(k, &r.get::<_, String>(4).unwrap_or_default(), px));
                Ok((role, r.get::<_, String>(if whole { 3 } else { 1 })?, r.get::<_, Option<bool>>(2)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let painted = crate::materials::painted(c, &id2)?;
        let painted = painted.into_iter().map(|(role, hash)| (role.as_str().to_owned(), hash, None));
        let maps: Vec<_> = painted.chain(maps).collect();
        Ok((look, maps))
    })
    .await?;
    let mut read = Vec::new();
    for (role, hash, srgb) in maps {
        read.push((role, state.blobs.read_all(&hash).await?.to_vec(), srgb));
    }
    let cell = crate::analyze::thumb_size();
    let drawn =
        crate::heavy::run("turntable", move || crate::materials::turntable_sheet(&read, look.as_ref(), cell)).await??;
    let Some(bytes) = drawn else {
        return Err(AppError::not_found(tr!("error-derivative-not-found", kind = "turntable", id = id.to_owned())));
    };
    keep(state, id, kind, bytes, "api::turntable::draw_sphere").await
}
