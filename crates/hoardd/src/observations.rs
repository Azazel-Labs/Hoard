//! What agents (and people) learned about an asset while using it, kept so the next one doesn't have to learn it
//! again: a model's pivot sits at its base, a lamp needs a wall behind it, a crate's collision is too big for a
//! doorway. Each is an observation: a `key` (named like a tag, so agents reuse each other's), a value (any JSON), an
//! optional `scope` it holds in (a project, an engine: `godot`, `my-game`; none for everywhere), a note and the
//! evidence for it, and who wrote it and how.
//!
//! The list only grows: a new observation never overwrites an old one, so many agents' findings add up. How sure one
//! is comes from how many said the same and how many said otherwise ([`Summary`]), not from what each says of itself.
//! A wrong one is retracted, which keeps it but leaves it out. A person can make one an asset field of its own
//! (`front` turns a model, `material` and `weight_kg` replace Hoard's guesses), but nothing waits on that: an agent
//! asking about the asset gets the summary either way.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use rusqlite::{Connection, OptionalExtension as _, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::AppState;
use crate::auth::Who;
use crate::catalog::{Access, Operation};
use crate::db;
use crate::error::{ApiResult, AppError};
use crate::i18n::tr;

/// The longest a key and a scope may be.
const KEY_MAX: usize = 60;
const SCOPE_MAX: usize = 100;
/// The longest a value (as JSON), a note and evidence may be.
const VALUE_MAX: usize = 2000;
const TEXT_MAX: usize = 4000;
/// The most kept of one key in one scope on one asset: past it, the oldest go. Agreement is counted over what's kept.
const KEPT_PER_KEY: i64 = 200;

pub(crate) fn operations() -> Vec<Operation> {
    use Access::{Editor, Reader};
    vec![
        Reader.get("/api/assets/{id}/observations", list).named(
            "list_observations",
            "What agents and people learned about an asset while using it (a pivot's place, a clearance, what it \
             needs beside it), each with who wrote it, and a summary per key and scope: the latest value, how many \
             said the same and what else was said. With `scope`, what holds everywhere and in that scope.",
        ),
        Editor.post("/api/assets/{id}/observations", add).named(
            "add_observation",
            "Write down something learned about an asset, for the next agent or person: a key (named like a tag, \
             e.g. `pivot`, `clearance_m`, `needs_wall`), a value (any JSON), and optionally the scope it holds in (a \
             project or engine; none for everywhere), a note and the evidence. It's added to what's known, never \
             written over it.",
        ),
        Editor.post("/api/assets/{id}/observations/{obs}/retract", retract).named(
            "retract_observation",
            "Take back an observation that turned out wrong: it's kept, marked retracted, and left out of the summary.",
        ),
        Editor.post("/api/assets/{id}/observations/{obs}/promote", promote).named(
            "promote_observation",
            "Make an observation one of the asset's own fields (its key, or `field`), as if typed in: `front`, \
             `material` and `weight_kg` change how Hoard draws and weighs it. Written in the asset's history.",
        ),
        Reader.get("/api/observations/keys", keys).named(
            "list_observation_keys",
            "The keys observations have been written under, most-used first, with how many assets have each: the \
             names to reuse. `prefix` narrows them; `scope` counts what holds everywhere and in that scope.",
        ),
    ]
}

/// A key as it's kept: lowercase, with runs of spaces, dashes and other marks made one `_`, keeping `.` and `:` to
/// group them (`placement.clearance_m`). None when nothing's left.
pub(crate) fn normalize_key(key: &str) -> Option<String> {
    let mut out = String::new();
    let mut gap = false;
    for c in key.trim().chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() || c == '.' || c == ':' {
            if gap && !out.is_empty() && !out.ends_with(['.', ':']) {
                out.push('_');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
        if out.chars().count() >= KEY_MAX {
            break;
        }
    }
    let out = out.trim_matches(['.', ':']).to_owned();
    (!out.is_empty()).then_some(out)
}

/// A scope as it's kept: trimmed and lowercase; `""` for everywhere.
fn normalize_scope(scope: Option<&str>) -> String {
    scope.unwrap_or_default().trim().to_lowercase().chars().take(SCOPE_MAX).collect()
}

fn clip(s: Option<&str>) -> Option<String> {
    s.map(|s| s.trim().chars().take(TEXT_MAX).collect::<String>()).filter(|s| !s.is_empty())
}

#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub(crate) struct Observation {
    pub id: i64,
    pub key: String,
    pub value: Value,
    /// Where it holds: a project or engine, or `""` for everywhere.
    pub scope: String,
    pub note: Option<String>,
    pub evidence: Option<String>,
    /// Who wrote it, and how: `mcp` (an assistant), `app` (an access token) or `human` (in the portal).
    pub who: Option<String>,
    pub source: String,
    pub at: String,
    /// When it was taken back, and by whom; retracted ones are left out unless asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retracted_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retracted_by: Option<String>,
}

/// What's known of one key in one scope, from everything not retracted.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub(crate) struct Summary {
    pub key: String,
    pub scope: String,
    /// The latest value, and when it was written.
    pub value: Value,
    pub at: String,
    /// How many observations gave the latest value (it among them), and how many gave another.
    pub agree: u32,
    pub disagree: u32,
    /// The other values given, most-given first, with how many gave each.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<Said>,
}

#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub(crate) struct Said {
    pub value: Value,
    pub count: u32,
}

const COLUMNS: &str = "id, key, value, scope, note, evidence, who, source, at, retracted_at, retracted_by";

fn row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Observation> {
    let value: String = r.get(2)?;
    Ok(Observation {
        id: r.get(0)?,
        key: r.get(1)?,
        value: serde_json::from_str(&value).unwrap_or(Value::String(value)),
        scope: r.get(3)?,
        note: r.get(4)?,
        evidence: r.get(5)?,
        who: r.get(6)?,
        source: r.get(7)?,
        at: r.get(8)?,
        retracted_at: r.get(9)?,
        retracted_by: r.get(10)?,
    })
}

/// Asset `id`'s observations, the latest first: with `scope`, only those holding everywhere or there; with `key`,
/// only that key; retracted ones too with `all`.
pub(crate) fn of_asset(
    c: &Connection,
    id: &str,
    scope: Option<&str>,
    key: Option<&str>,
    all: bool,
) -> rusqlite::Result<Vec<Observation>> {
    let mut stmt = c.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM asset_observations
          WHERE asset_id = ?1 AND (?2 IS NULL OR scope IN ('', ?2)) AND (?3 IS NULL OR key = ?3)
            AND (?4 OR retracted_at IS NULL)
          ORDER BY id DESC"
    ))?;
    stmt.query_map(params![id, scope, key, all], row)?.collect()
}

/// What's known per key and scope, from `observations` (the latest first, as [`of_asset`] gives them): keys in
/// order, everywhere before any one scope.
pub(crate) fn summarize(observations: &[Observation]) -> Vec<Summary> {
    let mut by: BTreeMap<(&str, &str), Vec<&Observation>> = BTreeMap::new();
    for o in observations.iter().filter(|o| o.retracted_at.is_none()) {
        by.entry((o.key.as_str(), o.scope.as_str())).or_default().push(o);
    }
    by.into_iter()
        .map(|((key, scope), list)| {
            let latest = list[0];
            let mut counts: Vec<(&Value, u32)> = Vec::new();
            for o in &list {
                match counts.iter_mut().find(|(v, _)| *v == &o.value) {
                    Some((_, n)) => *n += 1,
                    None => counts.push((&o.value, 1)),
                }
            }
            let agree = counts.iter().find(|(v, _)| *v == &latest.value).map_or(0, |(_, n)| *n);
            let mut others: Vec<Said> = counts
                .into_iter()
                .filter(|(v, _)| *v != &latest.value)
                .map(|(v, count)| Said { value: v.clone(), count })
                .collect();
            others.sort_by_key(|s| std::cmp::Reverse(s.count));
            let disagree = others.iter().map(|s| s.count).sum();
            Summary {
                key: key.to_owned(),
                scope: scope.to_owned(),
                value: latest.value.clone(),
                at: latest.at.clone(),
                agree,
                disagree,
                others,
            }
        })
        .collect()
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub(crate) struct ListParams {
    /// Only what holds everywhere and in this scope (a project or engine).
    #[serde(default)]
    scope: Option<String>,
    /// Only this key.
    #[serde(default)]
    key: Option<String>,
    /// Retracted ones too.
    #[serde(default)]
    all: bool,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
struct Listed {
    summary: Vec<Summary>,
    observations: Vec<Observation>,
}

async fn list(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(p): Query<ListParams>,
) -> ApiResult<Json<Listed>> {
    let scope = p.scope.as_deref().map(|s| normalize_scope(Some(s))).filter(|s| !s.is_empty());
    let key = p.key.as_deref().and_then(normalize_key);
    let id2 = id.clone();
    let found = db::call(&state.pool, move |c| {
        if !exists(c, &id2)? {
            return Ok(None);
        }
        Ok(Some(of_asset(c, &id2, scope.as_deref(), key.as_deref(), p.all)?))
    })
    .await?;
    let observations = found.ok_or_else(|| AppError::not_found(tr!("error-asset-not-found", id = id)))?;
    Ok(Json(Listed { summary: summarize(&observations), observations }))
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct NewObservation {
    /// What it's about, named like a tag (`pivot`, `clearance_m`, `needs_wall`): reuse a key from
    /// `list_observation_keys` where one fits.
    pub key: String,
    /// What was found: a number, text, true or false, or a JSON object.
    pub value: Value,
    /// Where it holds, when not everywhere: a project's name or an engine (`godot`, `unreal`).
    #[serde(default)]
    pub scope: Option<String>,
    /// What it means, or how it was found.
    #[serde(default)]
    pub note: Option<String>,
    /// What shows it: the error, the measurement, what was tried.
    #[serde(default)]
    pub evidence: Option<String>,
}

/// Add `new` to asset `id`'s observations as `who` (an assistant over MCP, an app or a person); the observation
/// written, or None when there's no such asset.
pub(crate) fn write(
    c: &Connection,
    id: &str,
    new: &NewObservation,
    actor: &db::Actor,
) -> anyhow::Result<Option<Observation>> {
    let tx = db::transaction(c, "observations::write")?;
    if !exists(&tx, id)? {
        return Ok(None);
    }
    let key = normalize_key(&new.key).ok_or_else(|| anyhow::anyhow!("empty key"))?;
    let scope = normalize_scope(new.scope.as_deref());
    let value = serde_json::to_string(&new.value)?;
    tx.prepare_cached(
        "INSERT INTO asset_observations (asset_id, key, value, scope, note, evidence, who, source, at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?
    .execute(params![
        id,
        key,
        value,
        scope,
        clip(new.note.as_deref()),
        clip(new.evidence.as_deref()),
        actor.who,
        actor.source,
        db::now()
    ])?;
    let new_id = tx.last_insert_rowid();
    // Past the most kept of this key here, the oldest go.
    tx.prepare_cached(
        "DELETE FROM asset_observations WHERE asset_id = ?1 AND key = ?2 AND scope = ?3 AND id NOT IN (
           SELECT id FROM asset_observations WHERE asset_id = ?1 AND key = ?2 AND scope = ?3 ORDER BY id DESC LIMIT ?4)",
    )?
    .execute(params![id, key, scope, KEPT_PER_KEY])?;
    let written = tx
        .prepare_cached(&format!("SELECT {COLUMNS} FROM asset_observations WHERE id = ?1"))?
        .query_row([new_id], row)?;
    crate::api::placement::observed(&tx, id, &key)?;
    tx.commit()?;
    Ok(Some(written))
}

/// Check `new` before writing it: an error a person (or agent) can act on.
pub(crate) fn check(new: &NewObservation) -> ApiResult<()> {
    if normalize_key(&new.key).is_none() {
        return Err(AppError::bad_request(tr!("error-observation-key")));
    }
    if new.value.is_null() || serde_json::to_string(&new.value).map_or(true, |v| v.chars().count() > VALUE_MAX) {
        return Err(AppError::bad_request(tr!("error-observation-value", most = VALUE_MAX)));
    }
    Ok(())
}

async fn add(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Path(id): Path<String>,
    Json(new): Json<NewObservation>,
) -> ApiResult<Json<Observation>> {
    check(&new)?;
    let actor = db::Actor::of(&who);
    let id2 = id.clone();
    let written = db::call(&state.pool, move |c| write(c, &id2, &new, &actor)).await?;
    written.map(Json).ok_or_else(|| AppError::not_found(tr!("error-asset-not-found", id = id)))
}

async fn retract(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Path((id, obs)): Path<(String, i64)>,
) -> ApiResult<Json<Observation>> {
    let by = who.name().to_owned();
    let id2 = id.clone();
    let done = db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "observations::retract")?;
        tx.prepare_cached(
            "UPDATE asset_observations SET retracted_at = ?3, retracted_by = ?4
              WHERE id = ?1 AND asset_id = ?2 AND retracted_at IS NULL",
        )?
        .execute(params![obs, id2, db::now(), by])?;
        let found = tx
            .prepare_cached(&format!("SELECT {COLUMNS} FROM asset_observations WHERE id = ?1 AND asset_id = ?2"))?
            .query_row(params![obs, id2], row)
            .optional()?;
        if let Some(o) = &found {
            crate::api::placement::observed(&tx, &id2, &o.key)?;
        }
        tx.commit()?;
        Ok(found)
    })
    .await?;
    done.map(Json).ok_or_else(|| AppError::not_found(tr!("error-observation-not-found", id = obs)))
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub(crate) struct Promote {
    /// The field to set, when not the observation's own key.
    #[serde(default)]
    field: Option<String>,
}

async fn promote(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Path((id, obs)): Path<(String, i64)>,
    body: Option<Json<Promote>>,
) -> ApiResult<Json<hoard_core::Asset>> {
    let field = body.and_then(|Json(p)| p.field).map(|f| f.trim().to_owned()).filter(|f| !f.is_empty());
    let actor = db::Actor::of(&who);
    let id2 = id.clone();
    let asset = db::call(&state.pool, move |c| {
        let found: Option<(String, String)> = c
            .prepare_cached("SELECT key, value FROM asset_observations WHERE id = ?1 AND asset_id = ?2")?
            .query_row(params![obs, id2], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        let Some((key, value)) = found else { return Ok(None) };
        // A field holds text: a string as it is, anything else as its JSON.
        let text = match serde_json::from_str::<Value>(&value) {
            Ok(Value::String(s)) => s,
            _ => value,
        };
        let mut patch = hoard_core::AssetPatch::default();
        patch.fields.insert(field.unwrap_or(key), text);
        let tx = db::transaction(c, "observations::promote")?;
        db::apply(&tx, &id2, &patch, &actor)?;
        tx.commit()?;
        db::get_asset(c, &id2)
    })
    .await?;
    asset.map(Json).ok_or_else(|| AppError::not_found(tr!("error-observation-not-found", id = obs)))
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub(crate) struct KeyParams {
    /// Only keys starting with this.
    #[serde(default)]
    pub prefix: Option<String>,
    /// Count only what holds everywhere and in this scope.
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub(crate) struct KeyUse {
    pub key: String,
    /// How many assets have it, and how many observations there are of it.
    pub assets: u64,
    pub observations: u64,
}

/// The keys in use starting with `?1`, counted in scope `?2` (or all), most-used first, at most `?3`. The prefix is
/// also a range of keys, so the index on them finds it: no key holds U+10FFFF, the last character there is.
const KEY_USES: &str = "SELECT key, COUNT(DISTINCT asset_id), COUNT(*) FROM asset_observations
  WHERE retracted_at IS NULL AND key >= ?1 AND key < ?1 || char(1114111) AND substr(key, 1, length(?1)) = ?1
    AND (?2 IS NULL OR scope IN ('', ?2))
  GROUP BY key ORDER BY COUNT(DISTINCT asset_id) DESC, key LIMIT ?3";

/// The keys in use, most-used first.
pub(crate) fn key_uses(c: &Connection, p: &KeyParams) -> rusqlite::Result<Vec<KeyUse>> {
    let prefix = p.prefix.as_deref().and_then(normalize_key).unwrap_or_default();
    let scope = p.scope.as_deref().map(|s| normalize_scope(Some(s))).filter(|s| !s.is_empty());
    let limit = p.limit.unwrap_or(100).clamp(1, 500);
    let mut stmt = c.prepare_cached(KEY_USES)?;
    stmt.query_map(params![prefix, scope, limit], |r| {
        Ok(KeyUse {
            key: r.get(0)?,
            assets: r.get::<_, i64>(1)?.unsigned_abs(),
            observations: r.get::<_, i64>(2)?.unsigned_abs(),
        })
    })?
    .collect()
}

async fn keys(State(state): State<AppState>, Query(p): Query<KeyParams>) -> ApiResult<Json<Vec<KeyUse>>> {
    Ok(Json(db::call(&state.pool, move |c| Ok(key_uses(c, &p)?)).await?))
}

/// The keys known for each of `ids` (those with any), for search results to say what's been learned.
pub(crate) fn keys_of(
    c: &Connection,
    ids: &[String],
) -> rusqlite::Result<std::collections::HashMap<String, Vec<String>>> {
    let mut out: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    if ids.is_empty() {
        return Ok(out);
    }
    let list = serde_json::to_string(ids).unwrap_or_default();
    let mut stmt = c.prepare_cached(
        "SELECT DISTINCT asset_id, key FROM asset_observations
          WHERE asset_id IN (SELECT value FROM json_each(?1)) AND retracted_at IS NULL ORDER BY asset_id, key",
    )?;
    for r in stmt.query_map([list], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, key) = r?;
        out.entry(id).or_default().push(key);
    }
    Ok(out)
}

fn exists(c: &Connection, id: &str) -> rusqlite::Result<bool> {
    c.prepare_cached("SELECT EXISTS (SELECT 1 FROM assets WHERE id = ?1)")?.query_row([id], |r| r.get(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn keys_starting_so_are_found_through_their_index() {
        let c = db::test_library();
        c.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
        for (asset, key, retracted) in [
            ("a", "hoard.placement.pivot", None),
            ("b", "hoard.placement.pivot", None),
            ("a", "hoard.placement.clearance", None),
            ("a", "hoard.placementx", None),
            ("a", "hoard.other", None),
            ("a", "hoard.placement.gone", Some("x")),
            ("a", "pivot", None),
        ] {
            c.execute(
                "INSERT INTO asset_observations (asset_id, key, value, source, at, retracted_at)
                 VALUES (?1, ?2, '1', 'mcp', 'x', ?3)",
                params![asset, key, retracted],
            )
            .unwrap();
        }
        let keys = |prefix: &str| -> Vec<(String, u64)> {
            let p = KeyParams { prefix: Some(prefix.into()), ..KeyParams::default() };
            key_uses(&c, &p).unwrap().into_iter().map(|k| (k.key, k.assets)).collect()
        };
        assert_eq!(keys("Hoard.Placement.P"), [("hoard.placement.pivot".into(), 2)]);
        // Written as a key is, so without the dot it ends with.
        assert_eq!(keys("hoard.placement.").len(), 3, "and hoard.placementx");
        assert_eq!(keys("Hoard Placement"), []);
        assert_eq!(keys("").len(), 5);
        assert_eq!(keys("pivot"), [("pivot".into(), 1)]);
        assert_eq!(keys("zzz"), []);
        let plan: String = c
            .prepare(&format!("EXPLAIN QUERY PLAN {KEY_USES}"))
            .unwrap()
            .query_map(params!["hoard.", None::<String>, 100], |r| r.get::<_, String>(3))
            .unwrap()
            .map(Result::unwrap)
            .collect::<Vec<_>>()
            .join(" | ");
        assert!(plan.contains("asset_observations_key (key>? AND key<?)"), "{plan}");
    }

    #[test]
    fn keys_are_named_one_way_however_they_are_written() {
        assert_eq!(normalize_key("Pivot Offset").as_deref(), Some("pivot_offset"));
        assert_eq!(normalize_key("  pivot-offset ").as_deref(), Some("pivot_offset"));
        assert_eq!(normalize_key("placement.Clearance (m)").as_deref(), Some("placement.clearance_m"));
        assert_eq!(normalize_key("godot:collision").as_deref(), Some("godot:collision"));
        assert_eq!(normalize_key(" -- "), None);
    }

    fn said(id: i64, key: &str, scope: &str, value: Value) -> Observation {
        Observation {
            id,
            key: key.into(),
            value,
            scope: scope.into(),
            note: None,
            evidence: None,
            who: None,
            source: "mcp".into(),
            at: format!("2026-12-06T00:00:{id:02}Z"),
            retracted_at: None,
            retracted_by: None,
        }
    }

    #[test]
    fn the_summary_counts_who_said_the_same_and_who_said_otherwise() {
        // The latest first, as they're read.
        let mut list = vec![
            said(5, "clearance_m", "", json!(0.3)),
            said(4, "clearance_m", "", json!(0.5)),
            said(3, "clearance_m", "", json!(0.3)),
            said(2, "clearance_m", "", json!(0.30)),
            said(1, "clearance_m", "godot", json!(0.4)),
        ];
        list.insert(1, Observation { retracted_at: Some("x".into()), ..said(6, "clearance_m", "", json!(9)) });
        let s = summarize(&list);
        assert_eq!(s.len(), 2, "everywhere and godot apart");
        assert_eq!((s[0].scope.as_str(), &s[0].value, s[0].agree, s[0].disagree), ("", &json!(0.3), 3, 1));
        assert_eq!(s[0].others.len(), 1);
        assert_eq!((s[1].scope.as_str(), s[1].agree, s[1].disagree), ("godot", 1, 0));
    }
}
