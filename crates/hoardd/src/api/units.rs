//! Units: a named thing and the assets that make it up, each in one role.

use crate::auth::Who;
use crate::db::Membership;
use crate::error::{ApiResult, AppError};
use crate::i18n::tr;
use crate::{AppState, db};
use anyhow::Context;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use hoard_core::{Unit, UnitMembers, UnitPatch, UnitRole};
use rusqlite::{Connection, params};
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct UnitsParams {
    /// Only the units this asset (an id) is in.
    #[serde(default)]
    asset: Option<String>,
}

pub(super) async fn list_units(
    State(state): State<AppState>,
    Query(p): Query<UnitsParams>,
) -> ApiResult<Json<Vec<Unit>>> {
    let asset = p.asset.filter(|a| !a.is_empty());
    Ok(Json(db::call(&state.pool, move |c| db::list_units(c, asset.as_deref())).await?))
}

pub(super) async fn get_unit(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<Json<Unit>> {
    let key = id.clone();
    db::call(&state.pool, move |c| db::get_unit(c, &key, true))
        .await?
        .map(Json)
        .ok_or_else(|| AppError::not_found(tr!("error-unit-not-found", id = id)))
}

fn clean_name(name: Option<String>) -> Option<String> {
    name.map(|n| n.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect::<String>())
        .filter(|n| !n.is_empty())
}

/// A text as it's kept, `Some("")` where it's to be cleared.
fn clean_text(text: Option<String>, max: usize) -> Option<String> {
    text.map(|t| t.trim().chars().take(max).collect::<String>())
}

/// Why a change to a unit was turned down, as the client is told.
enum Refused {
    NoUnit,
    NameTaken(String),
    NoAsset(String),
    MainTaken { unit: String, asset: String },
}

impl From<Refused> for AppError {
    fn from(r: Refused) -> Self {
        match r {
            Refused::NoUnit => AppError::not_found(tr!("error-unit-gone")),
            Refused::NameTaken(name) => AppError::conflict(tr!("error-unit-exists", name = name)),
            Refused::NoAsset(id) => AppError::not_found(tr!("error-asset-not-found", id = id)),
            Refused::MainTaken { unit, asset } => {
                AppError::conflict(tr!("error-unit-main-taken", name = unit, asset = asset))
            }
        }
    }
}

fn asset_exists(c: &Connection, id: &str) -> anyhow::Result<bool> {
    Ok(c.query_row("SELECT EXISTS (SELECT 1 FROM assets WHERE id = ?1)", [id], |r| r.get(0))?)
}

pub(super) async fn create_unit(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Json(body): Json<UnitPatch>,
) -> ApiResult<(StatusCode, Json<Unit>)> {
    let name = clean_name(body.name).ok_or_else(|| AppError::bad_request(tr!("error-unit-needs-name")))?;
    let kind = clean_text(body.kind, 80).filter(|k| !k.is_empty());
    let description = clean_text(body.description, 1000).filter(|d| !d.is_empty());
    let cover = body.cover_id.filter(|c| !c.is_empty());
    let seed = body.asset.filter(|a| !a.is_empty());
    let actor = db::Actor::of(&who);
    let created = db::call(&state.pool, move |c| {
        if db::get_unit(c, &name, false)?.is_some() {
            return Ok(Err(Refused::NameTaken(name)));
        }
        for id in cover.iter().chain(&seed) {
            if !asset_exists(c, id)? {
                return Ok(Err(Refused::NoAsset(id.clone())));
            }
        }
        let id = uuid::Uuid::now_v7().to_string();
        let now = db::now();
        let tx = db::transaction(c, "api::units::create_unit")?;
        tx.execute(
            "INSERT INTO units (id, name, kind, description, cover_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![id, name, kind, description, cover, now],
        )?;
        if let Some(seed) = &seed {
            db::set_member(&tx, &id, seed, Some((UnitRole::Main, None)), &actor)?;
        }
        tx.commit()?;
        Ok(Ok(db::get_unit(c, &id, true)?.context("unit vanished")?))
    })
    .await?;
    Ok((StatusCode::CREATED, Json(created?)))
}

pub(super) async fn patch_unit(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UnitPatch>,
) -> ApiResult<Json<Unit>> {
    let name = clean_name(body.name);
    let kind = clean_text(body.kind, 80);
    let description = clean_text(body.description, 1000);
    let cover = body.cover_id.map(|c| c.trim().to_owned());
    let key = id.clone();
    let updated = db::call(&state.pool, move |c| {
        let Some(existing) = db::get_unit(c, &key, false)? else { return Ok(None) };
        if let Some(n) = &name
            && db::get_unit(c, n, false)?.is_some_and(|other| other.id != existing.id)
        {
            return Ok(Some(Err(Refused::NameTaken(n.clone()))));
        }
        if let Some(cover) = cover.as_deref().filter(|c| !c.is_empty())
            && !asset_exists(c, cover)?
        {
            return Ok(Some(Err(Refused::NoAsset(cover.to_owned()))));
        }
        let tx = db::transaction(c, "api::units::patch_unit")?;
        tx.execute(
            "UPDATE units SET name = COALESCE(?2, name),
                    kind = CASE WHEN ?3 IS NULL THEN kind WHEN ?3 = '' THEN NULL ELSE ?3 END,
                    description = CASE WHEN ?4 IS NULL THEN description WHEN ?4 = '' THEN NULL ELSE ?4 END,
                    cover_id = CASE WHEN ?5 IS NULL THEN cover_id WHEN ?5 = '' THEN NULL ELSE ?5 END,
                    updated_at = ?6 WHERE id = ?1",
            params![existing.id, name, kind, description, cover, db::now()],
        )?;
        tx.commit()?;
        Ok(Some(Ok(db::get_unit(c, &existing.id, true)?.context("unit vanished")?)))
    })
    .await?;
    match updated {
        None => Err(AppError::not_found(tr!("error-unit-not-found", id = id))),
        Some(r) => Ok(Json(r?)),
    }
}

pub(super) async fn delete_unit(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<StatusCode> {
    let key = id.clone();
    let n = db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "api::units::delete_unit")?;
        let n = tx.execute("DELETE FROM units WHERE id = ?1 OR name = ?1", [&key])?;
        tx.commit()?;
        Ok(n)
    })
    .await?;
    if n == 0 { Err(AppError::not_found(tr!("error-unit-not-found", id = id))) } else { Ok(StatusCode::NO_CONTENT) }
}

pub(super) async fn unit_members(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Path(id): Path<String>,
    Json(body): Json<UnitMembers>,
) -> ApiResult<Json<Unit>> {
    if body.add.len() + body.remove.len() > 10_000 {
        return Err(AppError::bad_request(tr!("error-too-many-assets")));
    }
    let actor = db::Actor::of(&who);
    let key = id.clone();
    let updated = db::call(&state.pool, move |c| {
        let Some(unit) = db::get_unit(c, &key, false)? else { return Ok(None) };
        let tx = db::transaction(c, "api::units::unit_members")?;
        for asset in &body.remove {
            db::set_member(&tx, &unit.id, asset, None, &actor)?;
        }
        for m in &body.add {
            let refused = match db::set_member(&tx, &unit.id, &m.asset, Some((m.role, m.label.as_deref())), &actor)? {
                Membership::Changed | Membership::Same => continue,
                Membership::NoUnit => Refused::NoUnit,
                Membership::NoAsset => Refused::NoAsset(m.asset.clone()),
                Membership::MainTaken(main) => {
                    let asset = tx.query_row("SELECT name FROM assets WHERE id = ?1", [&main], |r| r.get(0))?;
                    Refused::MainTaken { unit: unit.name.clone(), asset }
                }
            };
            // Nothing of the request is kept: it's taken back with the transaction.
            return Ok(Some(Err(refused)));
        }
        tx.commit()?;
        Ok(Some(Ok(db::get_unit(c, &unit.id, true)?.context("unit vanished")?)))
    })
    .await?;
    match updated {
        None => Err(AppError::not_found(tr!("error-unit-not-found", id = id))),
        Some(r) => Ok(Json(r?)),
    }
}
