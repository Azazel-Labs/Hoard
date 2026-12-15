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
/// the others. Its number goes up when what's drawn or measured changes (the material guess, the volume), so strips
/// and facts made before are made again when next asked for.
pub(crate) const KIND: &str = "as:measured.3";

/// Strips and front views drawn at once; more wait their turn. Each lays a model's files out and holds the renderer
/// while it draws, so a page of front views asked for together is drawn a few at a time.
pub(super) static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);

/// How a model is drawn: the side a person set as its front, and how its pack's models are turned (see
/// `hoard_core::Facing`). A strip or front view drawn either way is a different picture, kept under its own kind.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub(super) front: &'static str,
    pub(super) facing: hoard_core::Facing,
    /// The scale it's used at, which its import options set (see `kiwicat`): it's measured at that size.
    pub(super) scale: Option<[f64; 3]>,
}

impl Look {
    /// The derivative kind of a picture of `base` drawn this way: `<base>~<turn>~<tilt>`, then `*<scale>` when its
    /// import options scale it, then `:<object>` for one object's, then `@<side>` when a side other than +Z is the
    /// front.
    pub(super) fn kind(self, base: &str, object: Option<&str>) -> String {
        let mut k = format!("{base}~{}~{}", self.facing.turn, self.facing.tilt);
        k.push_str(&crate::kiwicat::kind_suffix(self.scale));
        if let Some(o) = object {
            k.push(':');
            k.push_str(o);
        }
        if self.front != "+z" {
            k.push('@');
            k.push_str(self.front);
        }
        k
    }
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
    outfit: Option<crate::materials::Outfit>,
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
///
/// The whole file's strip is drawn again when the asset's `measured` facts didn't come from it: reading the file
/// again (a retag) writes its facts afresh and leaves the strip, so a strip alone isn't enough.
pub(crate) async fn strip(state: &AppState, id: &str, object: Option<&str>) -> ApiResult<String> {
    let look = look_of(state, id, "measured").await?;
    let kind = look.kind(KIND, object);
    let hash = kept_or(state, id, &kind, object.is_none(), || draw(state, id, object, look, &kind)).await?;
    crate::formats::touch_conversion(state, id, &kind);
    Ok(hash)
}

/// The blob of model `id`'s picture kept as `kind` (see [`kept`]), or else what `draw` makes of it. Whoever asks for
/// one being drawn waits for that drawing and is given it.
pub(super) async fn kept_or<F: Future<Output = ApiResult<String>>>(
    state: &AppState,
    id: &str,
    kind: &str,
    facts: bool,
    draw: impl FnOnce() -> F,
) -> ApiResult<String> {
    if let Some(hash) = kept(state, id, kind, facts).await? {
        return Ok(hash);
    }
    let _turn = InFlight::wait(id, kind).await;
    if let Some(hash) = kept(state, id, kind, facts).await? {
        return Ok(hash);
    }
    draw().await
}

/// The blob of model `id`'s picture kept as `kind`, if there is one; with `facts`, only if the asset's `measured`
/// facts came from drawing it.
async fn kept(state: &AppState, id: &str, kind: &str, facts: bool) -> ApiResult<Option<String>> {
    let (id, kind) = (id.to_owned(), kind.to_owned());
    Ok(db::call(&state.pool, move |c| {
        let Some(hash) = db::derivative(c, &id, &kind)? else { return Ok(None) };
        if facts {
            let from: Option<String> = c
                .query_row("SELECT json_extract(meta, '$.measured.drawn_as') FROM assets WHERE id = ?1", [&id], |r| {
                    r.get(0)
                })
                .optional()?
                .flatten();
            if from.as_deref() != Some(kind.as_str()) {
                return Ok(None);
            }
        }
        Ok(Some(hash))
    })
    .await?)
}

/// How model `id` is drawn now (see [`Look`]); not found, naming `what` was asked for, when it isn't a model.
pub(super) async fn look_of(state: &AppState, id: &str, what: &'static str) -> ApiResult<Look> {
    let id2 = id.to_owned();
    let found = db::call(&state.pool, move |c| {
        let row: Option<(String, String)> = c
            .query_row("SELECT kind, pack_id FROM assets WHERE id = ?1", [&id2], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        let Some((_, pack)) = row.filter(|(kind, _)| kind == "model") else { return Ok(None) };
        let front: Option<String> = c
            .query_row(
                "SELECT value FROM asset_fields WHERE asset_id = ?1 AND key = ?2",
                [id2.as_str(), crate::physical::FRONT_FIELD],
                |r| r.get(0),
            )
            .optional()?;
        Ok(Some((front, db::asset_facing(c, &id2, &pack)?, crate::kiwicat::scale_of(c, &id2)?)))
    })
    .await?;
    let Some((front, facing, scale)) = found else {
        return Err(AppError::not_found(tr!("error-derivative-not-found", kind = what, id = id.to_owned())));
    };
    Ok(Look { front: front.as_deref().and_then(crate::physical::front_side).unwrap_or("+z"), facing, scale })
}

/// One drawing of a picture at a time: whoever asks for one being drawn waits for it, then finds it kept.
pub(super) struct InFlight {
    key: String,
    held: tokio::sync::OwnedMutexGuard<()>,
}

type Drawing = std::collections::HashMap<String, std::sync::Arc<tokio::sync::Mutex<()>>>;
static DRAWING: std::sync::LazyLock<std::sync::Mutex<Drawing>> = std::sync::LazyLock::new(Default::default);

impl InFlight {
    /// Wait until nobody else is drawing model `id`'s `kind`, and hold it.
    pub(super) async fn wait(id: &str, kind: &str) -> Self {
        let key = format!("{id}/{kind}");
        let lock = std::sync::Arc::clone(
            DRAWING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).entry(key.clone()).or_default(),
        );
        Self { key, held: lock.lock_owned().await }
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        let mut drawing = DRAWING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // Only the map's and this one's: nobody else is waiting for it.
        if std::sync::Arc::strong_count(tokio::sync::OwnedMutexGuard::mutex(&self.held)) <= 2 {
            drawing.remove(&self.key);
        }
    }
}

/// The derivative a model's front view alone is kept as: the strip's front panel drawn on its own, with nothing behind
/// the model.
const FRONT_KIND: &str = "as:front.1";

/// A model's flat front view alone (WebP, clear behind the model), as its measured strip shows it: the side a person set as its front, or
/// glTF's +Z. For a grid of models seen from the front, where one turned the wrong way stands out. It changes when
/// the front is set, so it's checked with the server each time it's shown rather than kept for good.
pub(super) async fn asset_front(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let look = look_of(&state, &id, "front").await?;
    let kind = look.kind(FRONT_KIND, None);
    let hash = kept_or(&state, &id, &kind, false, || draw_front(&state, &id, look, &kind)).await?;
    crate::formats::touch_conversion(&state, &id, &kind);
    let mut resp = super::files::serve_blob(&state, &hash, &headers, "image/webp", None).await?;
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    Ok(resp)
}

/// Draw model `id`'s front view alone, as `look` has it (its front brought round to the front), and keep it as `kind`.
async fn draw_front(state: &AppState, id: &str, look: Look, kind: &str) -> ApiResult<String> {
    let _slot = SLOTS.acquire().await.map_err(anyhow::Error::from)?;
    let Ready { dir, model, ext, facing, outfit, .. } = ready(state, id, "front").await?;
    let root = dir.path().to_owned();
    let turn = crate::physical::turn_for(look.front);
    let drawn = crate::heavy::run("measured", move || {
        crate::kiwicat::scaled(look.scale, || {
            crate::meshes::facing(facing, || crate::analyze::front_view(&model, &ext, &root, turn, outfit.as_ref()))
        })
    })
    .await??;
    drop(dir);
    let Some(bytes) = drawn else {
        return Err(AppError::not_found(tr!("error-derivative-not-found", kind = "front", id = id.to_owned())));
    };
    keep(state, id, kind, bytes, "api::measured::draw_front").await
}

/// Keep a picture drawn of asset `id` as its conversion `kind`, writing it as `op`; answers with its blob's hash.
pub(super) async fn keep(
    state: &AppState,
    id: &str,
    kind: &str,
    bytes: Vec<u8>,
    op: &'static str,
) -> ApiResult<String> {
    let blob = state.blobs.put_cache_bytes(bytes).await?;
    let (id2, hash, kind) = (id.to_owned(), blob.hash.clone(), kind.to_owned());
    db::call(&state.pool, move |c| {
        let now = db::now();
        let tx = db::transaction(c, op)?;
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
    /// The Unreal materials it wears.
    pub(super) outfit: Option<crate::materials::Outfit>,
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
        // A converted GLB is drawn as it is.
        let outfit = if glb.is_none() { crate::materials::outfit(c, &id2)? } else { None };
        // What its material might be guessed from: its name and path and its tags (and below, its materials' names).
        // Not its textures' names: their map kinds (`_Metallic`, `_Metal`) aren't what it's made of.
        let (name, path): (String, String) =
            c.query_row("SELECT name, path FROM assets WHERE id = ?1", [&id2], |r| Ok((r.get(0)?, r.get(1)?)))?;
        let mut words = vec![name, path];
        let mut tags = c.prepare("SELECT tag FROM asset_tags WHERE asset_id = ?1")?;
        words.extend(tags.query_map([&id2], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?);
        Ok(Some(Plan { ext: ext.to_lowercase(), facing, files, glb, outfit, words }))
    })
    .await?;
    let not_drawn = || AppError::not_found(tr!("error-derivative-not-found", kind = what, id = id.to_owned()));
    let Some(mut plan) = plan else { return Err(not_drawn()) };
    if let Some(outfit) = &mut plan.outfit {
        outfit.fetch(state).await?;
    }

    // The files laid out as in the pack, so a glTF finds its buffers and an OBJ its MTL and textures.
    let tmp = state.cfg.tmp_dir();
    let dir = tokio::task::spawn_blocking(move || {
        std::fs::create_dir_all(&tmp)?;
        tempfile::Builder::new().prefix("measured-").tempdir_in(&tmp)
    })
    .await
    .map_err(anyhow::Error::from)?
    .map_err(anyhow::Error::from)?;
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
                tokio::fs::create_dir_all(parent).await.map_err(anyhow::Error::from)?;
            }
            state.blobs.download_to(&f.hash, &at).await?;
            if f.id == id {
                model = Some(at);
            }
        }
        (model.ok_or_else(not_drawn)?, plan.ext.clone())
    };
    Ok(Ready { dir, model, ext, facing: plan.facing, outfit: plan.outfit, words: plan.words })
}

/// Draw model `id`'s strip (or one object's) turned to `front`, keep it as `kind`, and record the whole file's facts.
async fn draw(state: &AppState, id: &str, object: Option<&str>, look: Look, kind: &str) -> ApiResult<String> {
    let _slot = SLOTS.acquire().await.map_err(anyhow::Error::from)?;
    let Ready { dir, model, ext, facing, outfit, mut words } = ready(state, id, "measured").await?;
    let root = dir.path().to_owned();
    let wanted = object.map(str::to_owned);
    let front = look.front;
    let turn = crate::physical::turn_for(front);
    let drawn = crate::heavy::run("measured", move || {
        // Its materials' names say what it's made of too (`MI_Oak`, `Steel_Frame`).
        words.extend(material_names(&model, &ext));
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        let guess = crate::physical::guess(&refs);
        // At the size it's used at, which its import options set.
        let drawn = crate::kiwicat::scaled(look.scale, || {
            crate::meshes::facing(facing, || {
                crate::analyze::measured_strip(&model, &ext, &root, wanted.as_deref(), turn, outfit.as_ref())
            })
        });
        drawn.map(|d| d.map(|(bytes, m)| (bytes, m, guess)))
    })
    .await?;
    drop(dir);
    let drawn = match drawn {
        Ok(d) => d,
        Err(e) => {
            // An object the file doesn't have: say which it has.
            if let Some(no) = e.downcast_ref::<hoard_render::NoSuchObject>() {
                return Err(AppError::bad_request(tr!(
                    "error-measured-no-object",
                    name = no.wanted.clone(),
                    names = no.names.join(", ")
                )));
            }
            return Err(e.into());
        }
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
            // Which drawing these came from, so a strip kept after its facts were written over is drawn again.
            "drawn_as": kind,
            "area_m2": (f64::from(m.area_m2) * 1000.0).round() / 1000.0,
        });
        if let Some(v) = m.volume_m3 {
            f["volume_m3"] = serde_json::json!((f64::from(v) * 1e6).round() / 1e6);
        }
        if let Some((material, word)) = &guess {
            f["material_guess"] = serde_json::json!({
                "material": material,
                "word": word,
                "how": format!("the word \"{word}\" in its name, tags or materials"),
            });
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

/// Millimeters are as fine as a size is worth giving.
fn round(v: [f32; 3]) -> [f64; 3] {
    v.map(|x| (f64::from(x) * 1000.0).round() / 1000.0)
}
