//! A short-lived, single-use grant creates a token only when its recipient claims it.
//! Both secrets are random and stored only as hashes. GET never consumes a grant.
use super::{Role, Who, digest, owner_filter, random_bytes};
use crate::{
    AppState,
    catalog::{Access, Operation},
    db,
    error::{ApiResult, AppError},
    i18n::tr,
    signin::Gate,
    tools,
};
use axum::{
    Extension, Json,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};

pub(super) fn operations() -> Vec<Operation> {
    vec![
        Access::SignedIn
            .get("/api/admin/quicky", list)
            .named("list_quicky", "Unclaimed quicky links; secrets are never returned."),
        Access::SignedIn
            .post("/api/admin/quicky", create)
            .named("create_quicky", "Create a single-use claim code; no access token exists until it is claimed.")
            .for_people("a person chooses who receives access"),
        Access::SignedIn
            .delete("/api/admin/quicky/{id}", revoke)
            .named("revoke_quicky", "Revoke an unclaimed quicky link.")
            .for_people("a person manages pending access"),
    ]
}

fn private_json(value: Value) -> Response {
    ([(header::CACHE_CONTROL, "no-store"), (header::REFERRER_POLICY, "no-referrer")], Json(value)).into_response()
}

#[derive(Deserialize, schemars::JsonSchema)]
struct NewClaim {
    name: String,
    role: Option<String>,
    #[serde(default = "claim_minutes")]
    claim_minutes: u32,
    #[serde(default = "idle_days")]
    idle_days: u32,
}
const fn claim_minutes() -> u32 {
    15
}
const fn idle_days() -> u32 {
    7
}

async fn create(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Json(body): Json<NewClaim>,
) -> ApiResult<Response> {
    let owner = who.person()?;
    let name = body.name.trim().to_owned();
    if name.is_empty() || name.chars().count() > 80 || name.chars().any(char::is_control) {
        return Err(AppError::bad_request(tr!("error-token-name")));
    }
    if !(1..=1440).contains(&body.claim_minutes) || !(1..=365).contains(&body.idle_days) {
        return Err(AppError::bad_request(tr!("quicky-limits")));
    }
    let role = Role::requested(body.role.as_deref(), Role::View)?;
    if role > who.role() {
        return Err(AppError::forbidden(tr!("error-token-role")));
    }
    let code = tools::hex(&random_bytes::<32>()?);
    let hash = digest(&code);
    let label = name.clone();
    let expires = time::OffsetDateTime::now_utc().unix_timestamp() + i64::from(body.claim_minutes) * 60;
    let id = db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "auth::quicky::create")?;
        let count: i64 = tx.query_row("SELECT COUNT(*) FROM token_claims WHERE created_by = ?1 AND expires_at > unixepoch('now')", [owner], |r| r.get(0))?;
        anyhow::ensure!(count < 100, "Too many pending quicky links; revoke one first");
        tx.execute("INSERT INTO token_claims(code_hash, name, role, created_by, created_at, expires_at, idle_days) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![hash, label, role.as_str(), owner, db::now(), expires, body.idle_days])?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(id)
    }).await?;
    Ok(private_json(
        json!({"id":id, "code":code, "name":name, "role":role.as_str(), "expires_at":expires, "idle_days":body.idle_days}),
    ))
}

async fn list(State(state): State<AppState>, Extension(who): Extension<Who>) -> ApiResult<Json<Value>> {
    let only = owner_filter(&who)?;
    let rows = db::call(&state.pool, move |c| {
        let mut stmt = c.prepare("SELECT id, name, role, expires_at, idle_days FROM token_claims WHERE (?1 IS NULL OR created_by = ?1) AND expires_at > unixepoch('now') ORDER BY id DESC")?;
        Ok(stmt.query_map([only], |r| Ok(json!({"id":r.get::<_,i64>(0)?, "name":r.get::<_,String>(1)?, "role":r.get::<_,String>(2)?, "expires_at":r.get::<_,i64>(3)?, "idle_days":r.get::<_,i64>(4)?})))?.collect::<rusqlite::Result<Vec<_>>>()?)
    }).await?;
    Ok(Json(json!({"claims":rows})))
}

async fn revoke(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    let only = owner_filter(&who)?;
    db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "auth::quicky::revoke")?;
        tx.execute("DELETE FROM token_claims WHERE id = ?1 AND (?2 IS NULL OR created_by = ?2)", params![id, only])?;
        tx.commit()?;
        Ok(())
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub(super) struct Claim {
    code: String,
}

pub(super) async fn claim(State(state): State<AppState>, Json(body): Json<Claim>) -> ApiResult<Response> {
    if body.code.len() != 64 || !body.code.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(AppError::bad_request(tr!("quicky-invalid")));
    }
    let hash = digest(&body.code);
    let gate = state.settings.get().auth.gate();
    let result = db::call(&state.pool, move |c| redeem(c, &hash, gate)).await?;
    match result {
        Some(value) => Ok(private_json(value)),
        None => Err(AppError::bad_request(tr!("quicky-invalid"))),
    }
}

fn redeem(c: &Connection, hash: &str, gate: Gate) -> anyhow::Result<Option<Value>> {
    // Generate randomness before taking the write lock. Only the successful claimant ever receives it.
    let token = format!("hoard_{}", tools::hex(&random_bytes::<32>()?));
    let token_hash = digest(&token);
    let tx = db::transaction(c, "auth::quicky::claim")?;
    let row = tx.query_row("SELECT q.name, q.role, q.created_by, q.idle_days, u.role, u.source FROM token_claims q JOIN users u ON u.id = q.created_by WHERE q.code_hash = ?1 AND q.expires_at > unixepoch('now')",
        [hash], |r| Ok((r.get::<_,String>(0)?, r.get::<_,String>(1)?, r.get::<_,i64>(2)?, r.get::<_,i64>(3)?, r.get::<_,String>(4)?, r.get::<_,String>(5)?))).optional()?;
    let Some((name, role, owner, days, maker, source)) = row else { return Ok(None) };
    if !gate.lets_in(&source) {
        return Ok(None);
    }
    let role = Role::stored(&role).min(Role::stored(&maker));
    tx.execute("DELETE FROM token_claims WHERE code_hash = ?1", [hash])?;
    tx.execute("INSERT INTO access_tokens(name, token_hash, created_by, role, created_at, idle_days) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![name,token_hash,owner,role.as_str(),db::now(),days])?;
    let id = tx.last_insert_rowid();
    tx.commit()?;
    Ok(Some(json!({"id":id,"name":name,"token":token,"role":role.as_str(),"idle_days":days})))
}

fn sweep(c: &Connection) -> anyhow::Result<()> {
    // Bounded batches; authorization checks expiry independently, even while this sweep waits for a writer.
    let tx = db::transaction(c, "auth::quicky::sweep")?;
    tx.execute("DELETE FROM token_claims WHERE id IN (SELECT id FROM token_claims WHERE expires_at <= unixepoch('now') LIMIT 200)", [])?;
    tx.execute("DELETE FROM access_tokens WHERE id IN (SELECT id FROM access_tokens WHERE idle_days IS NOT NULL AND COALESCE(unixepoch(COALESCE(last_used_at, created_at)) + idle_days * 86400 <= unixepoch('now'), 1) LIMIT 200)", [])?;
    tx.commit()?;
    Ok(())
}

pub(crate) async fn sweep_loop(state: AppState) {
    loop {
        if let Err(error) = db::call(&state.pool, |c| sweep(c)).await {
            tracing::warn!(server_issue = true, %error, "Could not collect expired quicky access");
        }
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> Connection {
        let c = db::test_library();
        c.execute(
            "INSERT INTO users(id, username, password_hash, created_at, role) VALUES (1, 'owner', 'x', 'x', 'admin')",
            [],
        )
        .unwrap();
        c.execute("INSERT INTO token_claims(code_hash,name,role,created_by,created_at,expires_at,idle_days) VALUES (?1,'test','admin',1,?2,unixepoch('now')+900,7)",params![digest("code"),db::now()]).unwrap();
        c
    }
    fn gate() -> Gate {
        crate::signin::AuthConfig::default().gate()
    }
    #[test]
    fn claim_is_single_use_and_does_not_preallocate_a_token() {
        let c = setup();
        assert_eq!(c.query_row("SELECT COUNT(*) FROM access_tokens", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
        let v = redeem(&c, &digest("code"), gate()).unwrap().unwrap();
        assert!(redeem(&c, &digest("code"), gate()).unwrap().is_none());
        let secret = v["token"].as_str().unwrap();
        assert_ne!(c.query_row("SELECT token_hash FROM access_tokens", [], |r| r.get::<_, String>(0)).unwrap(), secret);
        assert!(super::super::lookup(&c, &super::super::Credential::Bearer(secret.into()), gate()).unwrap().is_some());
    }
    #[test]
    fn expired_revoked_and_disabled_claims_fail_and_demotion_limits_role() {
        let c = setup();
        c.execute("UPDATE token_claims SET expires_at=unixepoch('now')", []).unwrap();
        assert!(redeem(&c, &digest("code"), gate()).unwrap().is_none());
        c.execute("UPDATE token_claims SET expires_at=unixepoch('now')+900", []).unwrap();
        c.execute("UPDATE users SET source='ldap'", []).unwrap();
        assert!(redeem(&c, &digest("code"), gate()).unwrap().is_none());
        c.execute("UPDATE users SET source='internal',role='view'", []).unwrap();
        assert_eq!(redeem(&c, &digest("code"), gate()).unwrap().unwrap()["role"], "view");
        assert!(redeem(&c, &digest("revoked"), gate()).unwrap().is_none());
    }
    #[test]
    fn idle_expiry_cannot_be_revived_and_collection_preserves_regular_tokens() {
        let c = setup();
        let v = redeem(&c, &digest("code"), gate()).unwrap().unwrap();
        let cred = super::super::Credential::Bearer(v["token"].as_str().unwrap().into());
        c.execute("UPDATE access_tokens SET created_at=datetime('now','-8 days')", []).unwrap();
        assert!(super::super::lookup(&c, &cred, gate()).unwrap().is_none());
        c.execute("UPDATE access_tokens SET last_used_at=datetime('now','-1 day')", []).unwrap();
        assert!(super::super::lookup(&c, &cred, gate()).unwrap().is_some());
        c.execute("UPDATE access_tokens SET last_used_at=datetime('now','-8 days')", []).unwrap();
        c.execute("INSERT INTO access_tokens(name,token_hash,created_by,created_at) VALUES ('regular','regular',1,'2000-01-01')",[]).unwrap();
        sweep(&c).unwrap();
        assert_eq!(c.query_row("SELECT name FROM access_tokens", [], |r| r.get::<_, String>(0)).unwrap(), "regular");
    }

    #[test]
    fn expiry_is_enforced_while_another_writer_holds_the_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.db");
        let pool = db::open(&path, &dir.path().join("backups")).unwrap();
        let c = pool.get().unwrap();
        c.execute(
            "INSERT INTO users(id, username, password_hash, created_at, role) VALUES (1,'owner','x','x','admin')",
            [],
        )
        .unwrap();
        c.execute("INSERT INTO access_tokens(name,token_hash,created_by,created_at,idle_days) VALUES ('expired',?1,1,datetime('now','-8 days'),7)", [digest("expired")]).unwrap();
        let writer = Connection::open(&path).unwrap();
        writer.execute_batch("BEGIN IMMEDIATE").unwrap();
        c.busy_timeout(std::time::Duration::ZERO).unwrap();
        let before = std::time::Instant::now();
        assert!(
            super::super::lookup(&c, &super::super::Credential::Bearer("expired".into()), gate()).unwrap().is_none()
        );
        assert!(before.elapsed() < std::time::Duration::from_secs(1));
        writer.execute_batch("ROLLBACK").unwrap();
        sweep(&c).unwrap();
        assert_eq!(c.query_row("SELECT COUNT(*) FROM access_tokens", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    }
}
