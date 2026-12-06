//! Units: a named thing (a character, a soda can) and the assets that make it up, each in one role (see
//! [`hoard_core::Unit`]). Putting an asset in one, changing its role or taking it out is written down in the asset's
//! history as `unit:<id>`, so it can be undone like any other change to it.

use anyhow::Result;
use hoard_core::{Unit, UnitMember, UnitRef, UnitRole};
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::{Actor, now};

const UNIT_COLS: &str = "u.id, u.name, u.kind, u.description, u.cover_id, u.created_at, u.updated_at,
    (SELECT COUNT(*) FROM unit_members m WHERE m.unit_id = u.id)";

/// Members in the order [`UnitRole::ALL`] lists their roles.
const ROLE_ORDER: &str = "CASE m.role WHEN 'main' THEN 0 WHEN 'look' THEN 1 WHEN 'rig' THEN 2 WHEN 'animation' THEN 3
    WHEN 'part' THEN 4 WHEN 'skin' THEN 5 WHEN 'variant' THEN 6 WHEN 'sound' THEN 7 ELSE 8 END";

fn unit_from_row(r: &Row<'_>) -> rusqlite::Result<Unit> {
    Ok(Unit {
        id: r.get(0)?,
        name: r.get(1)?,
        kind: r.get(2)?,
        description: r.get(3)?,
        cover_id: r.get(4)?,
        created_at: r.get(5)?,
        updated_at: r.get(6)?,
        member_count: r.get::<_, i64>(7)? as u64,
        preview: Vec::new(),
        members: Vec::new(),
    })
}

fn role_of(s: &str) -> UnitRole {
    UnitRole::parse(s).unwrap_or(UnitRole::Extra)
}

/// Up to four members with thumbnails for a cover: the chosen cover first (a member or not), then by role.
fn unit_preview(conn: &Connection, u: &mut Unit) -> Result<()> {
    let mut ids = Vec::new();
    if let Some(cover) = &u.cover_id
        && conn
            .prepare_cached("SELECT EXISTS (SELECT 1 FROM assets WHERE id = ?1 AND thumb_hash IS NOT NULL)")?
            .query_row([cover], |r| r.get::<_, bool>(0))?
    {
        ids.push(cover.clone());
    }
    let mut stmt = conn.prepare_cached(&format!(
        "SELECT a.id FROM unit_members m JOIN assets a ON a.id = m.asset_id
         WHERE m.unit_id = ?1 AND a.thumb_hash IS NOT NULL ORDER BY {ROLE_ORDER}, m.added_at, a.path LIMIT 5"
    ))?;
    for id in stmt.query_map([&u.id], |r| r.get::<_, String>(0))? {
        let id = id?;
        if ids.len() < 4 && !ids.contains(&id) {
            ids.push(id);
        }
    }
    u.preview = ids;
    Ok(())
}

/// Every unit, by name; with `asset`, only those it's in.
pub(crate) fn list_units(conn: &Connection, asset: Option<&str>) -> Result<Vec<Unit>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {UNIT_COLS} FROM units u
         WHERE ?1 IS NULL OR EXISTS (SELECT 1 FROM unit_members m WHERE m.unit_id = u.id AND m.asset_id = ?1)
         ORDER BY u.name COLLATE NOCASE"
    ))?;
    let mut rows = stmt.query_map([asset], unit_from_row)?.collect::<rusqlite::Result<Vec<_>>>()?;
    for u in &mut rows {
        unit_preview(conn, u)?;
    }
    Ok(rows)
}

/// A unit by id or (case-insensitive) name, with its members when `members`.
pub(crate) fn get_unit(conn: &Connection, key: &str, members: bool) -> Result<Option<Unit>> {
    let found = conn
        .query_row(&format!("SELECT {UNIT_COLS} FROM units u WHERE u.id = ?1 OR u.name = ?1"), [key], unit_from_row)
        .optional()?;
    let Some(mut u) = found else { return Ok(None) };
    unit_preview(conn, &mut u)?;
    if members {
        u.members = unit_members(conn, &u.id)?;
    }
    Ok(Some(u))
}

fn unit_members(conn: &Connection, id: &str) -> Result<Vec<UnitMember>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT m.asset_id, a.name, a.kind, a.pack_id, a.thumb_hash IS NOT NULL, m.role, m.label, m.who, m.source,
                m.suggested, COALESCE(a.archived_at, p.archived_at) IS NOT NULL, m.added_at
         FROM unit_members m JOIN assets a ON a.id = m.asset_id JOIN packs p ON p.id = a.pack_id
         WHERE m.unit_id = ?1 ORDER BY {ROLE_ORDER}, COALESCE(m.label, ''), a.name COLLATE NOCASE, a.path"
    ))?;
    let rows = stmt.query_map([id], |r| {
        Ok(UnitMember {
            asset_id: r.get(0)?,
            name: r.get(1)?,
            kind: r.get(2)?,
            pack_id: r.get(3)?,
            has_thumb: r.get(4)?,
            role: role_of(&r.get::<_, String>(5)?),
            label: r.get(6)?,
            who: r.get(7)?,
            source: r.get(8)?,
            suggested: r.get(9)?,
            archived: r.get(10)?,
            added_at: r.get(11)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The units an asset is in, with its role in each, by name.
pub(crate) fn unit_refs(conn: &Connection, asset: &str) -> Result<Vec<UnitRef>> {
    let mut stmt = conn.prepare_cached(
        "SELECT u.id, u.name, m.role, m.label FROM unit_members m JOIN units u ON u.id = m.unit_id
         WHERE m.asset_id = ?1 ORDER BY u.name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([asset], |r| {
        Ok(UnitRef { id: r.get(0)?, name: r.get(1)?, role: role_of(&r.get::<_, String>(2)?), label: r.get(3)? })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// What putting an asset in a unit, changing its role or taking it out came to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Membership {
    Changed,
    /// It was already so.
    Same,
    NoUnit,
    NoAsset,
    /// The unit has a main member already: this asset.
    MainTaken(String),
}

/// A member's role and label as its history keeps them: `skin|red`, or `main` with no label.
fn member_state(role: UnitRole, label: Option<&str>) -> String {
    match label {
        Some(l) => format!("{role}|{l}"),
        None => role.to_string(),
    }
}

/// The role and label a history entry holds (see [`member_state`]).
pub(super) fn parse_member_state(s: &str) -> Option<(UnitRole, Option<String>)> {
    let (role, label) = s.split_once('|').map_or((s, None), |(r, l)| (r, hoard_core::normalize_unit_label(l)));
    Some((UnitRole::parse(role)?, label))
}

/// Put `asset` in the unit `unit` (an id) as `to` says, change its role or label there, or with `None` take it out,
/// writing the change into the asset's history. The caller commits.
pub(crate) fn set_member(
    tx: &Connection,
    unit: &str,
    asset: &str,
    to: Option<(UnitRole, Option<&str>)>,
    actor: &Actor,
) -> Result<Membership> {
    if !tx.prepare_cached("SELECT EXISTS (SELECT 1 FROM units WHERE id = ?1)")?.query_row([unit], |r| r.get(0))? {
        return Ok(Membership::NoUnit);
    }
    if to.is_some()
        && !tx.prepare_cached("SELECT EXISTS (SELECT 1 FROM assets WHERE id = ?1)")?.query_row([asset], |r| r.get(0))?
    {
        return Ok(Membership::NoAsset);
    }
    let to = to.map(|(role, label)| (role, label.and_then(hoard_core::normalize_unit_label)));
    let old: Option<(String, Option<String>)> = tx
        .prepare_cached("SELECT role, label FROM unit_members WHERE unit_id = ?1 AND asset_id = ?2")?
        .query_row(params![unit, asset], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    let old = old.map(|(role, label)| (role_of(&role), label));
    if old == to {
        return Ok(Membership::Same);
    }
    let at = now();
    match &to {
        Some((role, label)) => {
            if *role == UnitRole::Main {
                let main: Option<String> = tx
                    .prepare_cached(
                        "SELECT asset_id FROM unit_members WHERE unit_id = ?1 AND role = 'main' AND asset_id != ?2",
                    )?
                    .query_row(params![unit, asset], |r| r.get(0))
                    .optional()?;
                if let Some(main) = main {
                    return Ok(Membership::MainTaken(main));
                }
            }
            tx.prepare_cached(
                "INSERT INTO unit_members (unit_id, asset_id, role, label, who, source, suggested, added_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)
                 ON CONFLICT (unit_id, asset_id) DO UPDATE SET role = excluded.role, label = excluded.label,
                   who = excluded.who, source = excluded.source, suggested = 0",
            )?
            .execute(params![unit, asset, role.as_str(), label, actor.who, actor.source, at])?;
        }
        None => {
            tx.prepare_cached("DELETE FROM unit_members WHERE unit_id = ?1 AND asset_id = ?2")?
                .execute(params![unit, asset])?;
        }
    }
    let state = |m: &Option<(UnitRole, Option<String>)>| m.as_ref().map(|(r, l)| member_state(*r, l.as_deref()));
    tx.prepare_cached(
        "INSERT INTO asset_history (asset_id, field, old, new, who, source, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?
    .execute(params![asset, format!("unit:{unit}"), state(&old), state(&to), actor.who, actor.source, at])?;
    tx.prepare_cached("UPDATE units SET updated_at = ?2 WHERE id = ?1")?.execute(params![unit, at])?;
    Ok(Membership::Changed)
}

/// Tombstones of members whose assets went this long ago are no use for finding them again.
pub(super) const KEEP_TOMBSTONES: time::Duration = time::Duration::days(90);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{get_asset, history, revert, search, test_library};
    use hoard_core::SearchQuery;

    fn library() -> Connection {
        let conn = test_library();
        conn.execute_batch(
            "INSERT INTO blobs (hash, size, created_at) VALUES ('h1', 1, 'x'), ('h2', 1, 'x'), ('h3', 1, 'x');
             INSERT INTO packs (id, name, status, tags, created_at) VALUES ('p1', 'Bob', 'ready', '[]', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('body', 'p1', 'h1', 'bob.fbx', 'bob', 'fbx', 'model', 'x', 'x'),
               ('red', 'p1', 'h2', 'bob_red.png', 'bob red', 'png', 'texture', 'x', 'x'),
               ('walk', 'p1', 'h3', 'walk.fbx', 'walk', 'fbx', 'animation', 'x', 'x');
             INSERT INTO units (id, name, created_at, updated_at) VALUES
               ('u1', 'Bob', 'x', 'x'), ('u2', 'Soda can', 'x', 'x');",
        )
        .unwrap();
        conn
    }

    fn me() -> Actor {
        Actor { who: Some("sam".into()), source: "human" }
    }

    fn put(conn: &Connection, unit: &str, asset: &str, role: UnitRole, label: Option<&str>) -> Membership {
        set_member(conn, unit, asset, Some((role, label)), &me()).unwrap()
    }

    fn ids(conn: &Connection, q: &SearchQuery) -> Vec<String> {
        let mut ids: Vec<String> = search(conn, q, false).unwrap().items.into_iter().map(|a| a.id).collect();
        ids.sort();
        ids
    }

    #[test]
    fn members_join_change_role_and_leave() {
        let conn = library();
        assert_eq!(put(&conn, "u1", "body", UnitRole::Main, None), Membership::Changed);
        assert_eq!(put(&conn, "u1", "red", UnitRole::Skin, Some("  Red ")), Membership::Changed);
        assert_eq!(put(&conn, "u1", "red", UnitRole::Skin, Some("red")), Membership::Same);
        assert_eq!(put(&conn, "u1", "nope", UnitRole::Part, None), Membership::NoAsset);
        assert_eq!(put(&conn, "u9", "red", UnitRole::Part, None), Membership::NoUnit);

        let bob = get_unit(&conn, "bob", true).unwrap().unwrap();
        assert_eq!(bob.member_count, 2);
        let members: Vec<_> = bob.members.iter().map(|m| (m.asset_id.as_str(), m.role, m.label.as_deref())).collect();
        assert_eq!(members, [("body", UnitRole::Main, None), ("red", UnitRole::Skin, Some("red"))]);

        // One role an asset in a unit: putting it in again changes it.
        assert_eq!(put(&conn, "u1", "red", UnitRole::Look, None), Membership::Changed);
        assert_eq!(unit_refs(&conn, "red").unwrap()[0].role, UnitRole::Look);
        assert_eq!(get_unit(&conn, "u1", false).unwrap().unwrap().member_count, 2);

        assert_eq!(set_member(&conn, "u1", "red", None, &me()).unwrap(), Membership::Changed);
        assert_eq!(set_member(&conn, "u1", "red", None, &me()).unwrap(), Membership::Same);
        let fields: Vec<_> =
            history(&conn, "red", 10).unwrap().into_iter().map(|c| (c.field, c.old, c.new, c.source)).collect();
        let h = |old: Option<&str>, new: Option<&str>| {
            ("unit:u1".to_owned(), old.map(str::to_owned), new.map(str::to_owned), "human".to_owned())
        };
        assert_eq!(fields, [h(Some("look"), None), h(Some("skin|red"), Some("look")), h(None, Some("skin|red"))]);
    }

    #[test]
    fn a_name_is_one_units_whatever_its_case() {
        let conn = library();
        assert_eq!(get_unit(&conn, "SODA CAN", false).unwrap().unwrap().id, "u2");
        let clash =
            conn.execute("INSERT INTO units (id, name, created_at, updated_at) VALUES ('u3', 'bob', 'x', 'x')", []);
        assert!(clash.is_err(), "no second Bob");
        let rename = conn.execute("UPDATE units SET name = 'BOB' WHERE id = 'u2'", []);
        assert!(rename.is_err(), "nor a rename to one");
    }

    #[test]
    fn a_unit_has_one_main_member_at_most() {
        let conn = library();
        put(&conn, "u1", "body", UnitRole::Main, None);
        assert_eq!(put(&conn, "u1", "walk", UnitRole::Main, None), Membership::MainTaken("body".into()));
        let main_again =
            conn.execute("INSERT INTO unit_members VALUES ('u1', 'walk', 'main', NULL, NULL, 'human', 0, 'x')", []);
        assert!(main_again.is_err(), "the database says so too");
        put(&conn, "u1", "body", UnitRole::Variant, None);
        assert_eq!(put(&conn, "u1", "walk", UnitRole::Main, None), Membership::Changed);
    }

    #[test]
    fn an_asset_can_be_in_many_units() {
        let conn = library();
        put(&conn, "u1", "red", UnitRole::Skin, Some("red"));
        put(&conn, "u2", "red", UnitRole::Look, None);
        let refs = get_asset(&conn, "red").unwrap().unwrap().units;
        let refs: Vec<_> = refs.iter().map(|u| (u.name.as_str(), u.role)).collect();
        assert_eq!(refs, [("Bob", UnitRole::Skin), ("Soda can", UnitRole::Look)]);
        assert_eq!(list_units(&conn, Some("red")).unwrap().len(), 2);
        assert_eq!(list_units(&conn, Some("body")).unwrap().len(), 0);
        assert_eq!(list_units(&conn, None).unwrap().len(), 2);
    }

    #[test]
    fn a_deleted_asset_leaves_a_tombstone_and_one_taken_out_by_hand_none() {
        let conn = library();
        put(&conn, "u1", "red", UnitRole::Skin, Some("red"));
        put(&conn, "u1", "walk", UnitRole::Animation, None);
        set_member(&conn, "u1", "walk", None, &me()).unwrap();
        conn.execute("DELETE FROM assets WHERE id = 'red'", []).unwrap();
        let stones: Vec<(String, String, String, String, Option<String>)> = conn
            .prepare("SELECT unit_id, blob_hash, path, role, label FROM unit_tombstones")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(stones, [("u1".into(), "h2".into(), "bob_red.png".into(), "skin".into(), Some("red".into()))]);
        assert_eq!(get_unit(&conn, "u1", false).unwrap().unwrap().member_count, 0);
        // Deleting the unit takes its tombstones with it.
        conn.execute("DELETE FROM units WHERE id = 'u1'", []).unwrap();
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM unit_tombstones", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    }

    #[test]
    fn reverting_puts_a_member_back_as_it_was() {
        let conn = library();
        put(&conn, "u1", "red", UnitRole::Skin, Some("red"));
        set_member(&conn, "u1", "red", None, &me()).unwrap();
        let left = history(&conn, "red", 1).unwrap().remove(0);
        assert!(revert(&conn, "red", left.id, &me()).unwrap());
        let refs = unit_refs(&conn, "red").unwrap();
        assert_eq!((refs[0].role, refs[0].label.as_deref()), (UnitRole::Skin, Some("red")));
        // And reverting the joining takes it out again.
        let joined = history(&conn, "red", 10).unwrap().pop().unwrap();
        assert_eq!(joined.old, None);
        revert(&conn, "red", joined.id, &me()).unwrap();
        assert_eq!(unit_refs(&conn, "red").unwrap(), []);
    }

    #[test]
    fn searches_find_a_units_members_by_role_but_not_archived_ones() {
        let conn = library();
        put(&conn, "u1", "body", UnitRole::Main, None);
        put(&conn, "u1", "red", UnitRole::Skin, Some("red"));
        put(&conn, "u2", "walk", UnitRole::Main, None);
        let q = |unit: Option<&str>, roles: &[&str]| SearchQuery {
            unit: unit.map(str::to_owned),
            roles: roles.iter().map(|r| (*r).to_owned()).collect(),
            ..Default::default()
        };
        assert_eq!(ids(&conn, &q(Some("Bob"), &[])), ["body", "red"]);
        assert_eq!(ids(&conn, &q(Some("u1"), &["skin"])), ["red"]);
        assert_eq!(ids(&conn, &q(Some("bob"), &["main", "skin"])), ["body", "red"]);
        assert_eq!(ids(&conn, &q(None, &["main"])), ["body", "walk"], "every unit's main members");
        assert_eq!(ids(&conn, &q(Some("nobody"), &[])), Vec::<String>::new());
        conn.execute("UPDATE assets SET archived_at = 'x' WHERE id = 'red'", []).unwrap();
        assert_eq!(ids(&conn, &q(Some("Bob"), &[])), ["body"]);
        let bob = get_unit(&conn, "u1", true).unwrap().unwrap();
        assert!(bob.members.iter().any(|m| m.asset_id == "red" && m.archived), "the unit still lists it");
    }
}
