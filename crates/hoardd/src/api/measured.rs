//! A model's measured view strip: a 3/4 view, then flat front, right, back, left and top views over one metric grid, with
//! the model's size written on it (see `hoard_render::measured`). One picture an agent can read a model's size and
//! shape from without opening it. Drawn the first time it's asked for and kept with the conversions, so it's made
//! again when they are (a new renderer, the model's file replaced); its numbers go in the asset's `measured` facts.
//!
//! A file that holds several separate things (a kit, a dumpster with its lids as pieces of their own) is drawn whole,
//! with each thing listed by name and size in `measured.objects`; `?object=<name>` draws one of them alone.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::Response;
use rusqlite::{OptionalExtension as _, params};
use serde::Deserialize;

use crate::AppState;
use crate::db;
use crate::error::{ApiResult, AppError};
use crate::i18n::tr;

/// The derivative the whole file's strip is kept as: a conversion, so the conversion cache trims and remakes it like
/// the others. One object's is kept as `as:measured.7:<name>`, and a strip turned to another front ends in `@<side>`.
/// Its number goes up when what's drawn or measured changes (the material guess, the volume), so strips and facts
/// made before are made again when next asked for.
pub(crate) const KIND: &str = "as:measured.7";

/// The derivative kind of the strip of `object` (or the whole file) with `front` (`+x`…) turned to the front. A
/// strip turned another way is a different picture, so a new front draws anew and the old one ages out of the
/// cache.
fn kind_for(object: Option<&str>, front: &str) -> String {
    let turned = if front == "+z" { String::new() } else { format!("@{front}") };
    object.map_or_else(|| format!("{KIND}{turned}"), |o| format!("{KIND}:{o}{turned}"))
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub(super) struct MeasuredParams {
    /// Draw only this one of the separate things the file holds, by the name `measured.objects` lists.
    #[serde(default)]
    object: Option<String>,
}

/// What drawing it needs from the database: the model's own file, everything it needs beside it, how its pack is
/// turned, and a GLB made from it if it's in a format only a converter reads (a `.blend`).
struct Plan {
    ext: String,
    facing: hoard_core::Facing,
    files: Vec<db::BundleFile>,
    glb: Option<String>,
    /// Its name, path and tags, for guessing its material.
    words: Vec<String>,
}

pub(super) async fn asset_measured(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(p): Query<MeasuredParams>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let object = p.object.as_deref().map(str::trim).filter(|o| !o.is_empty());
    let hash = strip(&state, &id, object).await?;
    let mut resp = super::files::serve_blob(&state, &hash, &headers, "image/webp", None).await?;
    // The address stays the same when the strip is drawn again (a fix to the drawing, a new front's measurements), so
    // a browser asks each time: the same strip costs it a "not modified" (the blob's hash is its ETag).
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    Ok(resp)
}

/// The stored strip of model `id`, or of one `object` in it (drawn now if it hasn't been), as its blob hash.
pub(crate) async fn strip(state: &AppState, id: &str, object: Option<&str>) -> ApiResult<String> {
    let front = front_of(state, id).await?;
    let kind = kind_for(object, front);
    let (id2, k2) = (id.to_owned(), kind.clone());
    let hash = match db::call(&state.pool, move |c| db::derivative(c, &id2, &k2)).await? {
        Some(hash) => hash,
        None => draw(state, id, object, front, &kind).await?,
    };
    crate::formats::touch_conversion(state, id, &kind);
    Ok(hash)
}

/// The side of model `id`'s file a person set as its front, or glTF's own.
async fn front_of(state: &AppState, id: &str) -> ApiResult<&'static str> {
    let id2 = id.to_owned();
    let front: Option<String> = db::call(&state.pool, move |c| {
        Ok(c.query_row(
            "SELECT value FROM asset_fields WHERE asset_id = ?1 AND key = ?2",
            [id2.as_str(), crate::physical::FRONT_FIELD],
            |r| r.get(0),
        )
        .optional()?)
    })
    .await?;
    Ok(front.as_deref().and_then(crate::physical::front_side).unwrap_or("+z"))
}

/// The derivative a model's front view alone is kept as: the strip's front panel drawn on its own, with nothing behind
/// the model. Ends in `@<side>` when another side was set as the front, like the strip's.
const FRONT_KIND: &str = "as:front.6";

/// A model's flat front view alone (WebP, clear behind the model), as its measured strip shows it: the side a person set as its front, or
/// glTF's +Z. For a grid of models seen from the front, where one turned the wrong way stands out. It changes when
/// the front is set, so it's checked with the server each time it's shown rather than kept for good.
pub(super) async fn asset_front(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let front = front_of(&state, &id).await?;
    let kind = if front == "+z" { FRONT_KIND.to_owned() } else { format!("{FRONT_KIND}@{front}") };
    let (id2, k2) = (id.clone(), kind.clone());
    let hash = if let Some(hash) = db::call(&state.pool, move |c| db::derivative(c, &id2, &k2)).await? {
        hash
    } else {
        draw_front(&state, &id, front, &kind).await?
    };
    crate::formats::touch_conversion(&state, &id, &kind);
    let mut resp = super::files::serve_blob(&state, &hash, &headers, "image/webp", None).await?;
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    Ok(resp)
}

/// Draw model `id`'s front view alone, with `front` brought round to the front, and keep it as `kind`.
async fn draw_front(state: &AppState, id: &str, front: &str, kind: &str) -> ApiResult<String> {
    let Ready { dir, model, ext, facing, .. } = ready(state, id, "front").await?;
    let root = dir.path().to_owned();
    let turn = crate::physical::turn_for(front);
    let drawn = crate::heavy::run("measured", move || {
        crate::meshes::facing(facing, || crate::analyze::front_view(&model, &ext, &root, turn))
    })
    .await??;
    drop(dir);
    let Some(bytes) = drawn else {
        return Err(AppError::not_found(tr!("error-derivative-not-found", kind = "front", id = id.to_owned())));
    };
    let blob = state.blobs.put_cache_bytes(bytes).await?;
    let (id2, hash, kind) = (id.to_owned(), blob.hash.clone(), kind.to_owned());
    db::call(&state.pool, move |c| {
        let now = db::now();
        let tx = db::transaction(c, "api::measured::draw_front")?;
        tx.execute(
            "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING",
            params![blob.hash, blob.size as i64, now],
        )?;
        tx.execute(
            "INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (asset_id, kind) DO UPDATE SET blob_hash = excluded.blob_hash, created_at = excluded.created_at",
            params![id2, kind, blob.hash, now],
        )?;
        tx.commit()?;
        Ok(())
    })
    .await?;
    crate::formats::log_trim(state).await;
    Ok(hash)
}

/// A model's file laid out in a folder of its own, ready to draw.
pub(super) struct Ready {
    pub(super) dir: tempfile::TempDir,
    pub(super) model: std::path::PathBuf,
    pub(super) ext: String,
    pub(super) facing: hoard_core::Facing,
    /// Its name, path and tags, for guessing its material.
    pub(super) words: Vec<String>,
}

/// Lay model `id`'s file out to draw it as `what` (named in the error when it isn't a model).
pub(super) async fn ready(state: &AppState, id: &str, what: &'static str) -> ApiResult<Ready> {
    let id2 = id.to_owned();
    let plan = db::call(&state.pool, move |c| {
        let row: Option<(String, String, String)> = c
            .query_row("SELECT kind, ext, pack_id FROM assets WHERE id = ?1", [&id2], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .optional()?;
        let Some((kind, ext, pack)) = row else { return Ok(None) };
        if kind != "model" {
            return Ok(None);
        }
        let facing = db::asset_facing(c, &id2, &pack)?;
        let files = db::bundle_files(c, &db::dependency_closure(c, &id2, false)?)?;
        let glb = db::derivative(c, &id2, "glb")?;
        // What its material might be guessed from: its name and path and its tags (and below, its materials' names).
        // Not its textures' names: their map kinds (`_Metallic`, `_Metal`) aren't what it's made of.
        let (name, path): (String, String) =
            c.query_row("SELECT name, path FROM assets WHERE id = ?1", [&id2], |r| Ok((r.get(0)?, r.get(1)?)))?;
        let mut words = vec![name, path];
        let mut tags = c.prepare("SELECT tag FROM asset_tags WHERE asset_id = ?1")?;
        words.extend(tags.query_map([&id2], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?);
        Ok(Some(Plan { ext: ext.to_lowercase(), facing, files, glb, words }))
    })
    .await?;
    let not_drawn = || AppError::not_found(tr!("error-derivative-not-found", kind = what, id = id.to_owned()));
    let Some(plan) = plan else { return Err(not_drawn()) };

    // The files laid out as in the pack, so a glTF finds its buffers and an OBJ its MTL and textures.
    std::fs::create_dir_all(state.cfg.tmp_dir()).map_err(anyhow::Error::from)?;
    let dir =
        tempfile::Builder::new().prefix("measured-").tempdir_in(state.cfg.tmp_dir()).map_err(anyhow::Error::from)?;
    let (model, ext) = if let Some(glb) = &plan.glb {
        let at = dir.path().join("model.glb");
        state.blobs.download_to(glb, &at).await?;
        (at, "glb".to_owned())
    } else {
        let mut model = None;
        for f in &plan.files {
            let Some(rel) = crate::ingest::safe_rel_path(&f.path) else { continue };
            let at = dir.path().join(rel);
            if let Some(parent) = at.parent() {
                std::fs::create_dir_all(parent).map_err(anyhow::Error::from)?;
            }
            state.blobs.download_to(&f.hash, &at).await?;
            if f.id == id {
                model = Some(at);
            }
        }
        (model.ok_or_else(not_drawn)?, plan.ext.clone())
    };
    Ok(Ready { dir, model, ext, facing: plan.facing, words: plan.words })
}

/// Draw model `id`'s strip (or one object's) turned to `front`, keep it as `kind`, and record the whole file's facts.
async fn draw(state: &AppState, id: &str, object: Option<&str>, front: &str, kind: &str) -> ApiResult<String> {
    let Ready { dir, model, ext, facing, mut words } = ready(state, id, "measured").await?;
    let root = dir.path().to_owned();
    let wanted = object.map(str::to_owned);
    let turn = crate::physical::turn_for(front);
    let drawn = crate::heavy::run("measured", move || {
        // Its materials' names say what it's made of too (`MI_Oak`, `Steel_Frame`).
        words.extend(material_names(&model, &ext));
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        let guess = crate::physical::guess(&refs);
        let drawn = crate::meshes::facing(facing, || {
            crate::analyze::measured_strip(&model, &ext, &root, wanted.as_deref(), turn)
        });
        drawn.map(|d| d.map(|(bytes, m)| (bytes, m, guess)))
    })
    .await?;
    drop(dir);
    let drawn = match drawn {
        Ok(d) => d,
        // An object the file doesn't have: say which it has.
        Err(e) if object.is_some() => return Err(AppError::bad_request(format!("{e:#}"))),
        Err(e) => return Err(e.into()),
    };
    let Some((bytes, m, guess)) = drawn else {
        return Err(AppError::not_found(tr!("error-derivative-not-found", kind = "measured", id = id.to_owned())));
    };

    let blob = state.blobs.put_cache_bytes(bytes).await?;
    // The file's facts come from drawing it whole; one object's size is written on its strip and listed there.
    let facts = object.is_none().then(|| {
        let mut f = serde_json::json!({
            "size_m": round(m.size),
            "min_m": round(m.min),
            "max_m": round(m.max),
            "grid_m": (f64::from(m.grid_m) * 1000.0).round() / 1000.0,
            "views": ["3/4", "front", "right", "back", "left", "top"],
            "front": front,
            "area_m2": (f64::from(m.area_m2) * 1000.0).round() / 1000.0,
        });
        if let Some(v) = m.volume_m3 {
            f["volume_m3"] = serde_json::json!((f64::from(v) * 1e6).round() / 1e6);
        }
        if let Some((material, word)) = &guess {
            f["material_guess"] = serde_json::json!({ "material": material, "how": format!("the word \"{word}\" in its name, tags or materials") });
        }
        if !m.objects.is_empty() {
            f["objects"] =
                m.objects.iter().map(|o| serde_json::json!({ "name": o.name, "size_m": round(o.size) })).collect();
        }
        f.to_string()
    });
    let (id2, hash, kind) = (id.to_owned(), blob.hash.clone(), kind.to_owned());
    db::call(&state.pool, move |c| {
        let now = db::now();
        let tx = db::transaction(c, "api::measured::draw")?;
        tx.execute(
            "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING",
            params![blob.hash, blob.size as i64, now],
        )?;
        tx.execute(
            "INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (asset_id, kind) DO UPDATE SET blob_hash = excluded.blob_hash, created_at = excluded.created_at",
            params![id2, kind, blob.hash, now],
        )?;
        if let Some(facts) = facts {
            tx.execute(
                "UPDATE assets SET meta = json_set(meta, '$.measured', json(?2)) WHERE id = ?1",
                params![id2, facts],
            )?;
        }
        tx.commit()?;
        Ok(())
    })
    .await?;
    crate::formats::log_trim(state).await;
    Ok(hash)
}

/// The names of a model file's materials: a glTF's from its JSON, others' as Hoard reads them.
fn material_names(path: &std::path::Path, ext: &str) -> Vec<String> {
    let json = match ext {
        "glb" => crate::analyze::glb_json(path).ok(),
        "gltf" => std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()),
        _ => return crate::meshes::material_names(path, ext).unwrap_or_default(),
    };
    json.and_then(|j| {
        j.get("materials")?
            .as_array()
            .map(|ms| ms.iter().filter_map(|m| m.get("name")?.as_str().map(str::to_owned)).collect())
    })
    .unwrap_or_default()
}

/// Millimetres are as fine as a size is worth giving.
fn round(v: [f32; 3]) -> [f64; 3] {
    v.map(|x| (f64::from(x) * 1000.0).round() / 1000.0)
}
