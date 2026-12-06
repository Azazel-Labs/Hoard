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
    use crate::catalog::Access::Reader;
    vec![Reader.get("/api/assets/{id}/placement", get).named(
        "get_placement",
        "Where a model stands and what can stand on it, for laying out a scene: its footprint and where it touches \
         the floor, and its support surfaces (flat places facing up that could hold smaller things), each with its \
         height, the biggest rectangle that fits on it and the room above it, worked out from its triangles. The room \
         it needs around it comes only from observations. Corrections written as observations under \
         `hoard.placement.` keys (see the docs) are applied, the computed value kept beside them. With `scope`, what \
         holds everywhere and in that project or engine.",
    )]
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
        computed_as: format!("{}~{}~{}@{}", geometry::VERSION, look.facing.turn, look.facing.tilt, look.front),
        source_hash,
        facing: look.facing,
        front: look.front,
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
    let worked = crate::heavy::run("placement", move || {
        let bytes = crate::analyze::geometry_glb(&model, &ext, &root)?;
        geometry::placement_glb(&bytes, facing, turn)
    })
    .await??;
    drop(dir);
    let Some(p) = worked else {
        return Err(AppError::not_found(tr!("error-derivative-not-found", kind = "placement", id = id.to_owned())));
    };
    let mut value = to_json(&p, now.front, now.facing);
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

/// Millimeters are as fine as a placement is worth giving.
fn mm(v: f32) -> f64 {
    // Plus zero, so a model standing on its origin isn't -0 above it.
    (f64::from(v) * 1000.0).round() / 1000.0 + 0.0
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
            said("hoard.placement.surface.x0y75z0", "", json!({ "colour": "red" }), 1, 0),
            // Not read at all: placement's keys start `hoard.placement.`.
            said("clearance_m", "", json!(0.6), 1, 0),
            said("placement.clearance_m", "", json!(0.6), 1, 0),
        ];
        let out = overlay(computed(), &observed, None, &BTreeMap::new());
        assert_eq!(out["clearance"], json!({}));
        assert_eq!(out["invalid"].as_array().unwrap().len(), 3);
        assert_eq!(out["surfaces"][0]["source"], "computed");
    }
}
