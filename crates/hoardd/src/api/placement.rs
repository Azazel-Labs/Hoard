//! A model's placement: where it stands and what can stand on it (see `hoard_render::placement`), for an agent laying
//! out a scene. Worked out the first time it's asked for, on the CPU (no renderer needed), and kept in
//! `asset_placement` until the model's file, its front or its pack's facing changes.
//!
//! What Hoard can't measure, and what it gets wrong, comes from observations (see `observations.rs`) written under
//! the keys this reads, all starting `hoard.placement.` so the free keys agents already use (`clearance_m`,
//! `placement.needs_wall`) keep meaning only what they say:
//!
//! - `hoard.placement.clearance_m.front` (and `.back`, `.left`, `.right`, `.top`): the room it needs on that side, in
//!   meters. Hoard never guesses this.
//! - `hoard.placement.surface.<id>`: `false` when that surface can't hold anything, or an object with any of
//!   `height_m`, `width_m`, `depth_m` and `clear_m` when it's another size.
//! - `hoard.placement.surface.added`: a surface Hoard missed, with `height_m`, `width_m`, `depth_m` and optionally
//!   `clear_m` and where its middle is in the file (`x_m`, `z_m`).
//!
//! As everywhere in observations, nobody has to review them: the latest value given applies, marked `contested` when
//! others said otherwise. An asset field of the same name (typed in, or an observation promoted) is a person's and
//! wins, as `front`, `material` and `weight_kg` do in `physical.rs`. The computed value is kept beside a corrected one.

use std::collections::BTreeMap;

use axum::Json;
use axum::extract::{Path, Query, State};
use rusqlite::{OptionalExtension as _, params};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::AppState;
use crate::db;
use crate::error::{ApiResult, AppError};
use crate::i18n::tr;
use crate::observations::Summary;
use hoard_render::placement as geometry;

/// The observation keys (and asset fields) placement reads start with this.
pub(crate) const PREFIX: &str = "hoard.placement.";
/// The sides a clearance is given for.
const SIDES: [&str; 5] = ["front", "back", "left", "right", "top"];
/// The fields of a surface a correction may give.
const SURFACE_FIELDS: [&str; 4] = ["height_m", "width_m", "depth_m", "clear_m"];
/// How near, in meters, a corrected surface's place (from its id) must be to one worked out now to be taken as it.
const SAME_SURFACE_WITHIN: f32 = 0.2;

/// Placements worked out at once; more wait their turn. Each lays a model's files out and reads every triangle.
static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);

pub(super) fn operations() -> Vec<crate::catalog::Operation> {
    use crate::catalog::Access::{Editor, Reader};
    vec![
        Editor.post("/api/placement/work-out", work_out).named(
            "work_out_placement",
            "Work out the placement of every model in a pack (`{\"pack_id\": \"…\"}`) or, with none, the whole library, \
             in the background, so a search by surface (`surface_min_width_m` and the rest) finds them: only models \
             whose placement is missing or out of date are worked out. Nothing does this unless asked.",
        ),
        Reader.get("/api/assets/{id}/placement", get).named(
        "get_placement",
        "Where a model stands and what can stand on it, for laying out a scene: its footprint and where it touches \
         the floor, and its support surfaces (flat places facing up that could hold smaller things), each with its \
         height, the biggest rectangle that fits on it and the room above it, worked out from its triangles. The room \
         it needs around it comes only from observations. Corrections written as observations under \
         `hoard.placement.` keys (see the docs) are applied, the computed value kept beside them. With `scope`, what \
         holds everywhere and in that project or engine.",
        ),
    ]
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub(crate) struct PlacementParams {
    /// Apply what holds everywhere and in this scope (a project or engine), not other scopes' corrections.
    #[serde(default)]
    scope: Option<String>,
}

async fn get(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(p): Query<PlacementParams>,
) -> ApiResult<Json<Value>> {
    Ok(Json(placement(&state, &id, p.scope.as_deref()).await?))
}

/// Model `id`'s placement with its corrections applied (worked out now if it hasn't been, or is out of date).
pub(crate) async fn placement(state: &AppState, id: &str, scope: Option<&str>) -> ApiResult<Value> {
    let computed = computed(state, id).await?;
    let scope = scope.map(str::trim).filter(|s| !s.is_empty()).map(str::to_lowercase);
    let (id2, asked) = (id.to_owned(), scope.clone());
    let (observed, fields) = db::call(&state.pool, move |c| {
        let observed = crate::observations::of_asset(c, &id2, asked.as_deref(), None, false)?;
        let observed: Vec<_> = observed.into_iter().filter(|o| o.key.starts_with(PREFIX)).collect();
        let fields: BTreeMap<String, String> = c
            .prepare_cached("SELECT key, value FROM asset_fields WHERE asset_id = ?1 AND substr(key, 1, ?2) = ?3")?
            .query_map(params![id2, PREFIX.len() as i64, PREFIX], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok((crate::observations::summarize(&observed), fields))
    })
    .await?;
    Ok(overlay(computed, &observed, scope.as_deref(), &fields))
}

/// What placement is worked out from now: how it's turned, and every file it's read from.
struct Current {
    computed_as: String,
    source_hash: String,
    facing: hoard_core::Facing,
    front: &'static str,
    /// The scale it's used at, which its import options set (see `kiwicat`).
    scale: Option<[f64; 3]>,
}

async fn current(state: &AppState, id: &str) -> ApiResult<Current> {
    let look = super::measured::look_of(state, id, "placement").await?;
    let id2 = id.to_owned();
    let source_hash = db::call(&state.pool, move |c| {
        let mut hashes: Vec<String> =
            db::bundle_files(c, &db::dependency_closure(c, &id2, false)?)?.into_iter().map(|f| f.hash).collect();
        // A model only a converter reads (a `.blend`) is placed from the GLB made of it.
        hashes.extend(db::derivative(c, &id2, "glb")?);
        hashes.sort();
        Ok(blake3::hash(hashes.join("\n").as_bytes()).to_hex().to_string())
    })
    .await?;
    Ok(Current {
        computed_as: format!(
            "{}~{}~{}{}@{}",
            geometry::VERSION,
            look.facing.turn,
            look.facing.tilt,
            crate::kiwicat::kind_suffix(look.scale),
            look.front
        ),
        source_hash,
        facing: look.facing,
        front: look.front,
        scale: look.scale,
    })
}

/// Model `id`'s placement as worked out, kept or made now.
async fn computed(state: &AppState, id: &str) -> ApiResult<Value> {
    let now = current(state, id).await?;
    if let Some(kept) = kept(state, id, &now).await? {
        return Ok(kept);
    }
    let _turn = super::measured::InFlight::wait(id, "placement").await;
    if let Some(kept) = kept(state, id, &now).await? {
        return Ok(kept);
    }
    let _slot = SLOTS.acquire().await.map_err(anyhow::Error::from)?;
    let super::measured::Ready { dir, model, ext, .. } = super::measured::ready(state, id, "placement").await?;
    let root = dir.path().to_owned();
    let facing = now.facing.quaternion().map(|v| v as f32);
    let turn = crate::physical::turn_for(now.front);
    let scale = now.scale;
    let worked = crate::heavy::run("placement", move || {
        let mut bytes = crate::analyze::geometry_glb(&model, &ext, &root)?;
        // Placed at the size it's used at, which its import options set; `placement_glb` turns it after.
        if let Some(s) = scale {
            bytes = crate::kiwicat::scale_glb(&bytes, s, hoard_core::Facing::default())?;
        }
        geometry::placement_glb(&bytes, facing, turn)
    })
    .await??;
    drop(dir);
    let Some(mut p) = worked else {
        return Err(AppError::not_found(tr!("error-derivative-not-found", kind = "placement", id = id.to_owned())));
    };
    if let Some(s) = now.scale {
        unscale_file_coordinates(&mut p, s);
    }
    let mut value = to_json(&p, now.front, now.facing);
    if let Some(s) = now.scale {
        value["frame"]["import_scale"] = json!(s);
        value["frame"]["how"] = json!(format!("{} {SCALED}", value["frame"]["how"].as_str().unwrap_or_default()));
    }
    let at = db::now();
    value["computed_at"] = json!(at);
    let (id2, text) = (id.to_owned(), value.to_string());
    db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "api::placement::store")?;
        tx.prepare_cached(
            "INSERT INTO asset_placement (asset_id, computed_as, source_hash, json, computed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (asset_id) DO UPDATE SET computed_as = excluded.computed_as,
               source_hash = excluded.source_hash, json = excluded.json, computed_at = excluded.computed_at",
        )?
        .execute(params![id2, now.computed_as, now.source_hash, text, at])?;
        refresh_rows(&tx, &id2)?;
        tx.commit()?;
        Ok(())
    })
    .await?;
    Ok(value)
}

/// The placement kept for model `id`, if it was worked out the way it would be now.
async fn kept(state: &AppState, id: &str, now: &Current) -> ApiResult<Option<Value>> {
    let (id, computed_as, source_hash) = (id.to_owned(), now.computed_as.clone(), now.source_hash.clone());
    Ok(db::call(&state.pool, move |c| {
        let text: Option<String> = c
            .prepare_cached(
                "SELECT json FROM asset_placement WHERE asset_id = ?1 AND computed_as = ?2 AND source_hash = ?3",
            )?
            .query_row(params![id, computed_as, source_hash], |r| r.get(0))
            .optional()?;
        Ok(text.and_then(|t| serde_json::from_str(&t).ok()))
    })
    .await?)
}

/// The job that works out the placement of every model in pack `pack` (or the whole library) that has none, or one
/// out of date. A model that can't be read is left without and logged.
pub(crate) const JOB: &str = "placement";

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub(crate) struct WorkOut {
    /// Only this pack's models; the whole library's when left out.
    #[serde(default)]
    pack_id: Option<String>,
}

async fn work_out(State(state): State<AppState>, body: Option<Json<WorkOut>>) -> ApiResult<Json<Value>> {
    let pack = body.and_then(|Json(w)| w.pack_id).map(|p| p.trim().to_owned()).filter(|p| !p.is_empty());
    let asked = pack.clone().unwrap_or_default();
    let queued = db::call(&state.pool, move |c| {
        if let Some(p) = &pack
            && db::get_pack(c, p)?.is_none()
        {
            return Ok(false);
        }
        let tx = db::transaction(c, "api::placement::work_out")?;
        if !db::job_pending(&tx, JOB, pack.as_deref(), None)? {
            db::enqueue(&tx, JOB, pack.as_deref(), &json!({}))?;
        }
        tx.commit()?;
        Ok(true)
    })
    .await?;
    if !queued {
        return Err(AppError::not_found(tr!("error-pack-not-found", id = asked.as_str())));
    }
    state.wake.notify_one();
    Ok(Json(json!({ "queued": true })))
}

/// The [`JOB`]: every model of `pack` (or the library) worked out where its placement is missing or out of date.
pub(crate) async fn run_job(state: &AppState, pack: Option<&str>) -> anyhow::Result<()> {
    let pack2 = pack.map(str::to_owned);
    let ids: Vec<String> = db::call(&state.pool, move |c| {
        Ok(c.prepare_cached("SELECT id FROM assets WHERE kind = 'model' AND (?1 IS NULL OR pack_id = ?1) ORDER BY id")?
            .query_map([pack2], |r| r.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?)
    })
    .await?;
    let (total, mut placed) = (ids.len(), 0usize);
    for (done, id) in ids.iter().enumerate() {
        crate::activity::job_progress(JOB, pack, done, total, "models");
        match computed(state, id).await {
            Ok(_) => placed += 1,
            Err(e) => tracing::debug!(asset = %id, error = %format!("{:#}", e.err), "model not placed"),
        }
    }
    tracing::info!(pack = ?pack, placed, of = total, "worked out where models stand");
    Ok(())
}

/// Whether `q` asks for a support surface.
pub(crate) fn surface_search(q: &hoard_core::SearchQuery) -> bool {
    [
        q.surface_min_width_m,
        q.surface_min_depth_m,
        q.surface_height_min_m,
        q.surface_height_max_m,
        q.surface_min_clear_m,
    ]
    .iter()
    .any(Option::is_some)
}

/// The search clause for `q`'s `surface_` limits, all for one surface, added to `clauses` and `params`.
pub(crate) fn surface_filter(
    q: &hoard_core::SearchQuery,
    clauses: &mut Vec<String>,
    params: &mut Vec<rusqlite::types::Value>,
) {
    if !surface_search(q) {
        return;
    }
    let mut on = Vec::new();
    let mut limit = |v: Option<f32>, sql: &str| {
        if let Some(v) = v.filter(|v| v.is_finite()) {
            on.push(sql.to_owned());
            params.push(rusqlite::types::Value::Real(f64::from(v)));
        }
    };
    let (long, short) = asked_sides(q);
    limit(long, "s.width_m >= ?");
    limit(short, "s.depth_m >= ?");
    limit(q.surface_height_min_m, "s.height_m >= ?");
    limit(q.surface_height_max_m, "s.height_m <= ?");
    limit(q.surface_min_clear_m, "(s.clear_m IS NULL OR s.clear_m >= ?)");
    if on.is_empty() {
        on.push("1".to_owned());
    }
    clauses.push(format!("a.id IN (SELECT s.asset_id FROM asset_surfaces s WHERE {})", on.join(" AND ")));
}

/// The longer and shorter side `q` asks a surface for, whichever way round it gives them: a surface's width is its
/// longer side.
fn asked_sides(q: &hoard_core::SearchQuery) -> (Option<f32>, Option<f32>) {
    match (q.surface_min_width_m, q.surface_min_depth_m) {
        (Some(a), Some(b)) => (Some(a.max(b)), Some(a.min(b))),
        (one, None) | (None, one) => (one, None),
    }
}

/// The surfaces of each of `ids` that meet `q`'s `surface_` limits, as search results give them.
pub(crate) fn matching_surfaces(
    c: &rusqlite::Connection,
    ids: &[String],
    q: &hoard_core::SearchQuery,
) -> rusqlite::Result<std::collections::HashMap<String, Vec<Value>>> {
    let mut out: std::collections::HashMap<String, Vec<Value>> = std::collections::HashMap::new();
    if ids.is_empty() || !surface_search(q) {
        return Ok(out);
    }
    let mut stmt = c.prepare_cached(
        "SELECT asset_id, surface_id, height_m, width_m, depth_m, clear_m, source FROM asset_surfaces
          WHERE asset_id IN (SELECT value FROM json_each(?1)) ORDER BY asset_id, width_m * depth_m DESC",
    )?;
    let list = serde_json::to_string(ids).unwrap_or_default();
    let fits = |v: f64, lo: Option<f32>, hi: Option<f32>| {
        lo.is_none_or(|lo| v >= f64::from(lo)) && hi.is_none_or(|hi| v <= f64::from(hi))
    };
    let rows = stmt.query_map([list], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, f64>(2)?,
            r.get::<_, f64>(3)?,
            r.get::<_, f64>(4)?,
            r.get::<_, Option<f64>>(5)?,
            r.get::<_, String>(6)?,
        ))
    })?;
    for row in rows {
        let (asset, id, height, width, depth, clear, source) = row?;
        let (long, short) = asked_sides(q);
        let ok = fits(width, long, None)
            && fits(depth, short, None)
            && fits(height, q.surface_height_min_m, q.surface_height_max_m)
            && clear.is_none_or(|c| fits(c, q.surface_min_clear_m, None));
        if ok {
            out.entry(asset).or_default().push(json!({
                "id": id, "height_m": height, "width_m": width, "depth_m": depth, "clear_m": clear, "source": source,
            }));
        }
    }
    Ok(out)
}

/// How many models have their placement worked out, and how many there are: a search by surface only finds the first.
pub(crate) fn worked_out(c: &rusqlite::Connection) -> rusqlite::Result<(u64, u64)> {
    c.query_row(
        "SELECT (SELECT COUNT(*) FROM asset_placement), (SELECT COUNT(*) FROM assets WHERE kind = 'model')",
        [],
        |r| Ok((r.get::<_, i64>(0)?.unsigned_abs(), r.get::<_, i64>(1)?.unsigned_abs())),
    )
}

/// Rebuild asset `id`'s rows in `asset_surfaces`, what a search by surface reads, from its kept placement with the
/// corrections that hold everywhere applied (another scope's are left to `get_placement`): surfaces said to hold
/// nothing are left out, and an added one put in. Called in a write already open: when a placement is kept, and
/// after an observation under [`PREFIX`] is written or taken back.
pub(crate) fn refresh_rows(c: &rusqlite::Connection, id: &str) -> rusqlite::Result<()> {
    c.prepare_cached("DELETE FROM asset_surfaces WHERE asset_id = ?1")?.execute([id])?;
    let text: Option<String> = c
        .prepare_cached("SELECT json FROM asset_placement WHERE asset_id = ?1")?
        .query_row([id], |r| r.get(0))
        .optional()?;
    let Some(computed) = text.and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return Ok(()) };
    let observed: Vec<_> = crate::observations::of_asset(c, id, None, None, false)?
        .into_iter()
        .filter(|o| o.key.starts_with(PREFIX) && o.scope.is_empty())
        .collect();
    let fields: BTreeMap<String, String> = c
        .prepare_cached("SELECT key, value FROM asset_fields WHERE asset_id = ?1 AND substr(key, 1, ?2) = ?3")?
        .query_map(params![id, PREFIX.len() as i64, PREFIX], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let placed = overlay(computed, &crate::observations::summarize(&observed), None, &fields);
    let mut insert = c.prepare_cached(
        "INSERT INTO asset_surfaces (asset_id, n, surface_id, height_m, width_m, depth_m, area_m2, clear_m, source)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?;
    let surfaces = placed["surfaces"].as_array().cloned().unwrap_or_default();
    for (n, s) in surfaces.iter().enumerate().filter(|(_, s)| s["usable"] != false) {
        let num = |k: &str| s[k].as_f64();
        let (Some(height), Some(a), Some(b)) = (num("height_m"), num("width_m"), num("depth_m")) else {
            continue;
        };
        // A correction may give the sides either way round.
        let (width, depth) = (a.max(b), a.min(b));
        insert.execute(params![
            id,
            n as i64,
            s["id"].as_str().unwrap_or_default(),
            height,
            width,
            depth,
            num("area_m2").unwrap_or(width * depth),
            num("clear_m"),
            s["source"].as_str().unwrap_or("computed"),
        ])?;
    }
    Ok(())
}

/// [`refresh_rows`], in the write that just added or took back observation `key` on asset `id` (nothing when it isn't
/// one of placement's).
pub(crate) fn observed(tx: &rusqlite::Connection, id: &str, key: &str) -> rusqlite::Result<()> {
    if key.starts_with(PREFIX) { refresh_rows(tx, id) } else { Ok(()) }
}

/// Millimeters are as fine as a placement is worth giving.
fn mm(v: f32) -> f64 {
    // Plus zero, so a model standing on its origin isn't -0 above it.
    (f64::from(v) * 1000.0).round() / 1000.0 + 0.0
}

/// What a placement worked out at its import options' scale says about its frame, after the usual words.
const SCALED: &str = "It is worked out at the size its import options set (import_scale, along the file's own axes): \
                      sizes, heights, center_m and pivot_above_floor_m are at that size. center_file_m and the \
                      surfaces' ids are in the file's own coordinates, unscaled, as an engine that doesn't read the \
                      options places it.";

/// A placement worked out at an import scale puts its surfaces back in the file's own coordinates, so where they are
/// in the file, and the ids that say so, are the same with or without the options (the scale is along the file's
/// axes, so undoing it is one division each).
fn unscale_file_coordinates(p: &mut geometry::Placement, scale: [f64; 3]) {
    for s in &mut p.surfaces {
        for (v, by) in s.center_file.iter_mut().zip(scale) {
            *v /= by as f32;
        }
        s.id = geometry::surface_id(s.center_file);
    }
}

/// A worked-out placement as it's kept and given.
pub(crate) fn to_json(p: &geometry::Placement, front: &str, facing: hoard_core::Facing) -> Value {
    let surfaces: Vec<Value> = p
        .surfaces
        .iter()
        .map(|s| {
            let (width, depth, along) = s.width_depth();
            json!({
                "id": s.id,
                "height_m": mm(s.height),
                "width_m": mm(width),
                "depth_m": mm(depth),
                "along": along,
                "area_m2": mm(s.area),
                "clear_m": s.clear.map(mm),
                "center_m": s.center.map(mm),
                "center_file_m": s.center_file.map(mm),
                "source": "computed",
            })
        })
        .collect();
    let contact: Vec<Value> =
        p.contact.iter().map(|r| json!({ "center_m": r.center.map(mm), "size_m": r.size.map(mm) })).collect();
    json!({
        "version": geometry::VERSION,
        "frame": {
            "front": front,
            "facing": { "turn": facing.turn, "tilt": facing.tilt },
            "how": "Sizes, heights and center_m are in Hoard's frame, as the measured views draw it: Y up, meters, the \
                    pack's facing applied and the model turned so its front is +Z. center_file_m is in the file's own \
                    coordinates, as an engine importing it places it. Heights are above the model's lowest point; \
                    pivot_above_floor_m is how far the file's origin is above that.",
        },
        "size_m": p.size.map(mm),
        "pivot_above_floor_m": mm(p.pivot_above_floor),
        "triangles": p.triangles,
        "too_dense": p.too_dense,
        "footprint": {
            "min_m": p.footprint_min.map(mm),
            "max_m": p.footprint_max.map(mm),
            "width_m": mm(p.footprint_max[0] - p.footprint_min[0]),
            "depth_m": mm(p.footprint_max[1] - p.footprint_min[1]),
            "contact": contact,
            "contact_area_m2": mm(p.contact.iter().map(geometry::Rect::area).sum()),
        },
        "surfaces": surfaces,
    })
}

/// One correction: the value, and who said it how surely.
struct Said {
    value: Value,
    source: &'static str,
    detail: Value,
}

/// The corrections to apply by key: the observations' that hold everywhere, those of `scope` over them, then the
/// asset fields over both. Other scopes' are left out.
fn corrections(observed: &[Summary], scope: Option<&str>, fields: &BTreeMap<String, String>) -> BTreeMap<String, Said> {
    let mut out: BTreeMap<String, Said> = BTreeMap::new();
    let holds = |s: &&Summary| s.key.starts_with(PREFIX) && (s.scope.is_empty() || Some(s.scope.as_str()) == scope);
    for s in observed.iter().filter(holds) {
        let detail = json!({
            "agree": s.agree,
            "disagree": s.disagree,
            "contested": s.disagree > 0,
            "scope": s.scope,
            "at": s.at,
        });
        if s.scope.is_empty() && out.contains_key(&s.key) {
            continue;
        }
        out.insert(s.key.clone(), Said { value: s.value.clone(), source: "observed", detail });
    }
    for (key, text) in fields {
        // A field holds text: a promoted observation's JSON, or what a person typed.
        let value = serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.trim().to_owned()));
        out.insert(key.clone(), Said { value, source: "set", detail: json!({}) });
    }
    out
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().trim_end_matches('m').trim().replace(',', ".").parse().ok(),
        _ => None,
    }
    .filter(|n: &f64| n.is_finite() && *n >= 0.0)
}

/// `computed` with the corrections from `observed` (summaries of `hoard.placement.` observations; those of another
/// scope than `scope` are left out) and `fields` (asset fields of those names) applied: a corrected value replaces the computed one, which is kept under `computed`.
/// Corrections of the wrong shape are listed under `invalid`, and those of surfaces not found under `unmatched`.
pub(crate) fn overlay(
    mut computed: Value,
    observed: &[Summary],
    scope: Option<&str>,
    fields: &BTreeMap<String, String>,
) -> Value {
    let mut clearance = Map::new();
    let mut invalid = Vec::new();
    let mut unmatched = Vec::new();
    let mut added = Vec::new();
    let mut surfaces: Vec<Value> = computed["surfaces"].as_array().cloned().unwrap_or_default();
    for (key, said) in corrections(observed, scope, fields) {
        let rest = &key[PREFIX.len()..];
        let tag = |v: &mut Value| {
            v["source"] = json!(said.source);
            if let (Some(o), Some(d)) = (v.as_object_mut(), said.detail.as_object()) {
                o.extend(d.clone());
            }
        };
        let bad = || json!({ "key": key, "value": said.value, "source": said.source });
        if let Some(side) = rest.strip_prefix("clearance_m.") {
            match (SIDES.contains(&side), number(&said.value)) {
                (true, Some(meters)) => {
                    let mut v = json!({ "value_m": meters });
                    tag(&mut v);
                    clearance.insert(side.to_owned(), v);
                }
                _ => invalid.push(bad()),
            }
        } else if rest == "surface.added" {
            let o = said.value.as_object();
            let need = |f: &str| o.and_then(|o| o.get(f)).and_then(number);
            match (need("height_m"), need("width_m"), need("depth_m")) {
                (Some(height), Some(width), Some(depth)) => {
                    let mut v = json!({
                        "id": "added", "height_m": height, "width_m": width.max(depth), "depth_m": width.min(depth),
                    });
                    for f in ["clear_m", "x_m", "z_m"] {
                        if let Some(n) = o.and_then(|o| o.get(f)).and_then(Value::as_f64) {
                            v[f] = json!(n);
                        }
                    }
                    tag(&mut v);
                    added.push(v);
                }
                _ => invalid.push(bad()),
            }
        } else if let Some(sid) = rest.strip_prefix("surface.") {
            let fix = match &said.value {
                Value::Bool(false) => Some(None),
                Value::Object(o)
                    if !o.is_empty()
                        && o.iter().all(|(k, v)| {
                            SURFACE_FIELDS.contains(&k.as_str())
                                && (number(v).is_some() || (k == "clear_m" && v.is_null()))
                        }) =>
                {
                    Some(Some(o.clone()))
                }
                _ => None,
            };
            let Some(fix) = fix else {
                invalid.push(bad());
                continue;
            };
            let Some(s) = find_surface(&mut surfaces, sid) else {
                unmatched.push(json!({ "key": key, "value": said.value, "source": said.source }));
                continue;
            };
            let mut was = Map::new();
            match fix {
                None => {
                    s["usable"] = json!(false);
                }
                Some(o) => {
                    for (k, v) in o {
                        was.insert(k.clone(), s[&k].clone());
                        s[&k] = if v.is_null() { Value::Null } else { json!(number(&v)) };
                    }
                    was.insert("source".into(), json!("computed"));
                    s["computed"] = Value::Object(was);
                }
            }
            tag(s);
        }
        // Any other `hoard.placement.` key is left to the observations' own summary.
    }
    surfaces.extend(added);
    computed["surfaces"] = json!(surfaces);
    computed["clearance"] = Value::Object(clearance);
    if !invalid.is_empty() {
        computed["invalid"] = json!(invalid);
    }
    if !unmatched.is_empty() {
        computed["unmatched"] = json!(unmatched);
    }
    computed
}

/// The surface `id` names: the one with that id, or else the one nearest the place it says (in the file), when near
/// enough. A model turned or measured again keeps its surfaces' ids; one changed a little finds the nearest.
fn find_surface<'a>(surfaces: &'a mut [Value], id: &str) -> Option<&'a mut Value> {
    if let Some(i) = surfaces.iter().position(|s| s["id"] == id) {
        return surfaces.get_mut(i);
    }
    let want = geometry::surface_at(id)?;
    let at = |s: &Value| -> Option<[f32; 3]> {
        let c = s["center_file_m"].as_array()?;
        Some([c.first()?.as_f64()? as f32, c.get(1)?.as_f64()? as f32, c.get(2)?.as_f64()? as f32])
    };
    // In the file's frame, which way is up depends on the pack's facing, so all three axes count alike.
    let distance = |p: [f32; 3]| {
        let d = [p[0] - want[0], p[1] - want[1], p[2] - want[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    };
    let best = surfaces
        .iter()
        .enumerate()
        .filter_map(|(i, s)| at(s).map(|p| (i, distance(p))))
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    (best.1 <= SAME_SURFACE_WITHIN).then(|| &mut surfaces[best.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box from `min` to `max` as a GLB, each face wound to face out.
    fn box_glb(min: [f32; 3], max: [f32; 3]) -> Vec<u8> {
        let [a, b] = [min, max];
        let c = |x: bool, y: bool, z: bool| {
            [[a[0], b[0]][usize::from(x)], [a[1], b[1]][usize::from(y)], [a[2], b[2]][usize::from(z)]]
        };
        // Each face's corners counterclockwise seen from outside.
        let faces = [
            [c(false, true, false), c(false, true, true), c(true, true, true), c(true, true, false)], // top
            [c(false, false, false), c(true, false, false), c(true, false, true), c(false, false, true)], // bottom
            [c(false, false, true), c(true, false, true), c(true, true, true), c(false, true, true)], // +z
            [c(true, false, false), c(false, false, false), c(false, true, false), c(true, true, false)], // -z
            [c(true, false, true), c(true, false, false), c(true, true, false), c(true, true, true)], // +x
            [c(false, false, false), c(false, false, true), c(false, true, true), c(false, true, false)], // -x
        ];
        let points: Vec<[f32; 3]> = faces.iter().flat_map(|f| [f[0], f[1], f[2], f[0], f[2], f[3]]).collect();
        let bin: Vec<u8> = points.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
        let doc = json!({
            "asset": { "version": "2.0" },
            "buffers": [{ "byteLength": bin.len() }],
            "bufferViews": [{ "buffer": 0, "byteOffset": 0, "byteLength": bin.len() }],
            "accessors": [{ "bufferView": 0, "componentType": 5126, "count": points.len(), "type": "VEC3",
                            "min": min, "max": max }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "nodes": [{ "mesh": 0 }], "scenes": [{ "nodes": [0] }], "scene": 0
        });
        crate::glbfiles::write_glb(doc.as_object().unwrap(), &bin).unwrap()
    }

    /// A model worked out at its import options' scale is sized at it, but says where its surfaces are in the file as
    /// the file has it, so their ids, and what was written down under them, are the same with the options or without.
    #[test]
    fn a_scaled_placement_keeps_its_surfaces_ids() {
        let glb = box_glb([0.2, 0.0, 0.0], [1.2, 1.0, 1.0]);
        let upright = [0.0, 0.0, 0.0, 1.0];
        let plain = geometry::placement_glb(&glb, upright, 0.0).unwrap().unwrap();
        let half = crate::kiwicat::scale_glb(&glb, [0.5; 3], hoard_core::Facing::default()).unwrap();
        let mut scaled = geometry::placement_glb(&half, upright, 0.0).unwrap().unwrap();
        unscale_file_coordinates(&mut scaled, [0.5; 3]);
        let top = |p: &geometry::Placement| p.surfaces.first().cloned().expect("the box's top holds things");
        let (plain, scaled_top) = (top(&plain), top(&scaled));
        assert_eq!(plain.id, "x70y100z50");
        assert_eq!(scaled_top.id, plain.id, "the same surface of the same file");
        assert!((scaled_top.height - 0.5).abs() < 1e-4, "at half the height: {}", scaled_top.height);
        assert!((scaled.size[1] - 0.5).abs() < 1e-4, "and half the size: {:?}", scaled.size);
    }

    fn computed() -> Value {
        json!({
            "version": "placement.1",
            "surfaces": [
                { "id": "x0y75z0", "height_m": 0.75, "width_m": 1.2, "depth_m": 0.6, "clear_m": null,
                  "center_file_m": [0.0, 0.75, 0.0], "source": "computed" },
                { "id": "x0y40z0", "height_m": 0.4, "width_m": 1.1, "depth_m": 0.5, "clear_m": 0.32,
                  "center_file_m": [0.0, 0.40, 0.0], "source": "computed" },
            ],
        })
    }

    fn said(key: &str, scope: &str, value: Value, agree: u32, disagree: u32) -> Summary {
        Summary {
            key: key.into(),
            scope: scope.into(),
            value,
            at: "2026-12-06T00:00:00Z".into(),
            agree,
            disagree,
            others: Vec::new(),
        }
    }

    #[test]
    fn a_clearance_comes_only_from_what_was_said() {
        let out = overlay(computed(), &[], None, &BTreeMap::new());
        assert_eq!(out["clearance"], json!({}));
        let out = overlay(
            computed(),
            &[said("hoard.placement.clearance_m.front", "", json!(0.6), 2, 1)],
            None,
            &BTreeMap::new(),
        );
        let front = &out["clearance"]["front"];
        assert_eq!(front["value_m"], json!(0.6));
        assert_eq!(front["source"], "observed");
        assert_eq!(front["contested"], true);
    }

    #[test]
    fn a_scope_wins_over_everywhere_and_a_field_over_both() {
        let key = "hoard.placement.clearance_m.front";
        let observed = [said(key, "", json!(0.6), 1, 0), said(key, "godot", json!(0.8), 1, 0)];
        let out = overlay(computed(), &observed, None, &BTreeMap::new());
        assert_eq!(out["clearance"]["front"]["value_m"], json!(0.6), "another project's isn't applied");
        let out = overlay(computed(), &observed, Some("godot"), &BTreeMap::new());
        assert_eq!(out["clearance"]["front"]["value_m"], json!(0.8));
        let fields = BTreeMap::from([(key.to_owned(), "0.5".to_owned())]);
        let out = overlay(computed(), &observed, Some("godot"), &fields);
        assert_eq!(out["clearance"]["front"]["value_m"], json!(0.5));
        assert_eq!(out["clearance"]["front"]["source"], "set");
    }

    #[test]
    fn a_surface_is_corrected_or_ruled_out_and_the_computed_value_kept() {
        let observed = [
            said("hoard.placement.surface.x0y75z0", "", json!({ "width_m": 1.0 }), 1, 0),
            said("hoard.placement.surface.x0y40z0", "", json!(false), 1, 0),
        ];
        let out = overlay(computed(), &observed, None, &BTreeMap::new());
        let s = out["surfaces"].as_array().unwrap();
        assert_eq!(s[0]["width_m"], json!(1.0));
        assert_eq!(s[0]["computed"]["width_m"], json!(1.2));
        assert_eq!(s[0]["source"], "observed");
        assert_eq!(s[1]["usable"], false);
    }

    #[test]
    fn a_surface_moved_a_little_is_still_found_and_one_gone_is_listed() {
        let observed = [
            said("hoard.placement.surface.x2y76z1", "", json!(false), 1, 0),
            said("hoard.placement.surface.x300y10z0", "", json!(false), 1, 0),
        ];
        let out = overlay(computed(), &observed, None, &BTreeMap::new());
        assert_eq!(out["surfaces"][0]["usable"], false);
        assert_eq!(out["unmatched"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn a_missed_surface_can_be_added() {
        let observed = [said(
            "hoard.placement.surface.added",
            "",
            json!({ "height_m": 1.8, "width_m": 0.3, "depth_m": 0.9 }),
            1,
            0,
        )];
        let out = overlay(computed(), &observed, None, &BTreeMap::new());
        let added = &out["surfaces"][2];
        assert_eq!(
            (added["id"].as_str(), &added["width_m"], &added["depth_m"]),
            (Some("added"), &json!(0.9), &json!(0.3))
        );
    }

    #[test]
    fn the_wrong_shape_is_shown_not_applied_and_free_keys_are_left_alone() {
        let observed = [
            said("hoard.placement.clearance_m.front", "", json!({ "front": 0.6 }), 1, 0),
            said("hoard.placement.clearance_m.sideways", "", json!(0.6), 1, 0),
            said("hoard.placement.surface.x0y75z0", "", json!({ "color": "red" }), 1, 0),
            // Not read at all: placement's keys start `hoard.placement.`.
            said("clearance_m", "", json!(0.6), 1, 0),
            said("placement.clearance_m", "", json!(0.6), 1, 0),
        ];
        let out = overlay(computed(), &observed, None, &BTreeMap::new());
        assert_eq!(out["clearance"], json!({}));
        assert_eq!(out["invalid"].as_array().unwrap().len(), 3);
        assert_eq!(out["surfaces"][0]["source"], "computed");
    }

    /// A library of a table (top 0.75 m, shelf 0.4 m) and a stool (seat 0.45 m, 0.3 m across), both worked out.
    fn library() -> rusqlite::Connection {
        let c = db::test_library();
        c.execute_batch(
            "INSERT INTO blobs (hash, size, created_at) VALUES ('t', 1, 'x'), ('s', 2, 'x');
             INSERT INTO packs (id, name, status, created_at) VALUES ('p1', 'Kit', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('table', 'p1', 't', 'table.glb', 'Table', 'glb', 'model', 'x', 'x'),
               ('stool', 'p1', 's', 'stool.glb', 'Stool', 'glb', 'model', 'x', 'x');",
        )
        .unwrap();
        let stool = json!({ "version": "placement.1", "surfaces": [
            { "id": "x0y45z0", "height_m": 0.45, "width_m": 0.3, "depth_m": 0.3, "clear_m": null,
              "center_file_m": [0.0, 0.45, 0.0], "source": "computed" },
        ] });
        for (id, json) in [("table", computed()), ("stool", stool)] {
            c.execute(
                "INSERT INTO asset_placement (asset_id, computed_as, source_hash, json, computed_at)
                 VALUES (?1, 'placement.1~0~0@', 'h', ?2, 'x')",
                params![id, json.to_string()],
            )
            .unwrap();
            refresh_rows(&c, id).unwrap();
        }
        c
    }

    fn found(c: &rusqlite::Connection, q: &hoard_core::SearchQuery) -> Vec<String> {
        let mut ids: Vec<String> = db::search(c, q, false).unwrap().items.into_iter().map(|a| a.id).collect();
        ids.sort();
        ids
    }

    fn surface(height: (f32, f32), long: f32, short: f32) -> hoard_core::SearchQuery {
        hoard_core::SearchQuery {
            surface_height_min_m: Some(height.0),
            surface_height_max_m: Some(height.1),
            surface_min_width_m: Some(long),
            surface_min_depth_m: Some(short),
            ..Default::default()
        }
    }

    #[test]
    fn a_search_by_surface_finds_models_with_one_that_fits_on_its_own() {
        let c = library();
        assert_eq!(found(&c, &surface((0.3, 1.0), 0.25, 0.25)), ["stool", "table"]);
        // The table's shelf is low enough and its top big enough, but no one surface is both.
        assert_eq!(found(&c, &surface((0.3, 0.5), 1.15, 0.55)), Vec::<String>::new());
        // The sides can be asked either way round.
        assert_eq!(found(&c, &surface((0.6, 1.0), 0.55, 1.15)), ["table"]);
        let low_and_roomy = hoard_core::SearchQuery { surface_min_clear_m: Some(0.5), ..surface((0.3, 0.5), 0.2, 0.2) };
        // The shelf has 0.32 m above it; the stool's seat is open above.
        assert_eq!(found(&c, &low_and_roomy), ["stool"]);
        let matched = matching_surfaces(&c, &["table".into(), "stool".into()], &low_and_roomy).unwrap();
        assert_eq!(matched.len(), 1);
        assert_eq!(matched["stool"][0]["id"], "x0y45z0");
        assert_eq!(worked_out(&c).unwrap(), (2, 2));
        // Without a surface asked for, nothing changes.
        assert_eq!(found(&c, &hoard_core::SearchQuery::default()), ["stool", "table"]);
    }

    #[test]
    fn corrections_change_what_a_search_by_surface_finds() {
        let c = library();
        let me = db::Actor { who: Some("sam".into()), source: "human" };
        let say = |key: &str, value: Value, scope: Option<&str>| {
            let new = crate::observations::NewObservation {
                key: key.into(),
                value,
                scope: scope.map(Into::into),
                note: None,
                evidence: None,
            };
            crate::observations::write(&c, "stool", &new, &me).unwrap().unwrap()
        };
        let seat = || surface((0.4, 0.5), 0.2, 0.2);
        // Said of one project only, it doesn't change the library's search.
        say("hoard.placement.surface.x0y45z0", json!(false), Some("my-game"));
        assert_eq!(found(&c, &seat()), ["stool"]);
        let o = say("hoard.placement.surface.x0y45z0", json!(false), None);
        assert_eq!(found(&c, &seat()), Vec::<String>::new());
        // Taken back, the seat is found again.
        c.execute("UPDATE asset_observations SET retracted_at = 'x' WHERE id = ?1", [o.id]).unwrap();
        observed(&c, "stool", &o.key).unwrap();
        assert_eq!(found(&c, &seat()), ["stool"]);
        // An asset field of the same name wins, and a correction can make a surface bigger.
        let mut patch = hoard_core::AssetPatch::default();
        patch
            .fields
            .insert("hoard.placement.surface.x0y45z0".into(), json!({ "width_m": 0.5, "depth_m": 0.4 }).to_string());
        assert!(db::apply(&c, "stool", &patch, &me).unwrap());
        assert_eq!(found(&c, &surface((0.4, 0.5), 0.45, 0.35)), ["stool"]);
    }
}
