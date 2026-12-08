//! A pack's store files put to use: read from the library, they name, tag and describe the pack and its assets.

use std::collections::BTreeSet;

use anyhow::Result;
use hoard_core::{AssetKind, TagSource};
use rusqlite::{OptionalExtension as _, params, params_from_iter};

use super::{
    MAP_ORDER, MAX_SIDECARS, SIDECAR_BYTES, Sidecar, lead, lod_of, map_words, name_is_automatic, names_id, path_filter,
    read,
};
use crate::{AppState, context, db, tagger, uploads};

/// The store files in a pack (small files any format reads), the ones for the whole of it first.
pub(crate) async fn pack_sidecars(state: &AppState, pack_id: &str) -> Result<Vec<Sidecar>> {
    let pid = pack_id.to_owned();
    let files = db::call(&state.pool, move |c| {
        let (filter, patterns) = path_filter();
        let mut stmt = c.prepare(&format!(
            "SELECT a.path, a.blob_hash FROM assets a JOIN blobs b ON b.hash = a.blob_hash
             WHERE a.pack_id = ? AND b.size <= ? AND {filter}
             ORDER BY length(a.path) - length(replace(a.path, '/', '')), a.path LIMIT ?"
        ))?;
        let mut args: Vec<rusqlite::types::Value> = vec![pid.into(), SIDECAR_BYTES.into()];
        args.extend(patterns.into_iter().map(Into::into));
        args.push(MAX_SIDECARS.into());
        let rows = stmt
            .query_map(params_from_iter(args), |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    })
    .await?;
    let mut out = Vec::new();
    for (path, hash) in files {
        if let Ok(bytes) = state.blobs.read_all(&hash).await
            && let Some(s) = read(&path, &String::from_utf8_lossy(&bytes))
        {
            out.push(s);
        }
    }
    Ok(out)
}

/// What [`apply`] did.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Applied {
    pub(crate) files: usize,
    pub(crate) renamed: Option<String>,
    pub(crate) described: bool,
}

/// Name, tag and describe a pack from its store files. The name changes only when nobody typed it (`auto_name`, or
/// see [`name_is_automatic`]; `folder` is the upload's folder name). Tags go on the pack and on the files each
/// JSON describes (a whole pack's keywords on the pack alone); the description is written only where the pack has none.
pub(crate) async fn apply(state: &AppState, pack_id: &str, auto_name: bool, folder: Option<String>) -> Result<Applied> {
    let sidecars = pack_sidecars(state, pack_id).await?;
    let pid = pack_id.to_owned();
    db::call(&state.pool, move |c| write(c, &pid, &sidecars, auto_name, folder.as_deref())).await
}

fn write(
    c: &rusqlite::Connection,
    pack_id: &str,
    sidecars: &[Sidecar],
    auto_name: bool,
    folder: Option<&str>,
) -> Result<Applied> {
    let (file_tags, descriptions) = write_files(c, pack_id, sidecars)?;
    write_pack(c, pack_id, sidecars, auto_name, folder, &file_tags, &descriptions)
}

/// Tag, name and link the files each store file describes. Returns what the store files say of the pack: its tags, and
/// a description from each.
///
/// In slices, as a store file can describe thousands of files. Cut short, it's all done again with the job.
fn write_files(c: &rusqlite::Connection, pack_id: &str, sidecars: &[Sidecar]) -> Result<(Vec<String>, Vec<String>)> {
    let mut file_tags: Vec<String> = Vec::new();
    let mut descriptions = Vec::new();
    if sidecars.is_empty() {
        return Ok((file_tags, descriptions));
    }
    let assets: Vec<(String, String, String)> = {
        let mut stmt = c.prepare("SELECT id, path, kind FROM assets WHERE pack_id = ?1")?;
        stmt.query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?
    };
    let alias = |t: String| -> rusqlite::Result<String> {
        Ok(c.query_row("SELECT into_tag FROM tag_aliases WHERE tag = ?1", [&t], |r| r.get(0)).optional()?.unwrap_or(t))
    };
    let mut slices = db::Slices::new(c, "sidecar::apply::write_files");
    let mut touched = BTreeSet::new();
    for s in sidecars {
        let dir = s.path.rsplit_once('/').map_or("", |(d, _)| d);
        let id = s.id.as_deref().map(str::to_ascii_lowercase);
        // Several assets in one folder: each JSON speaks for the files named with its id.
        let ids_in_folder = id.as_ref().is_some_and(|id| {
            assets.iter().any(|(_, p, _)| {
                p.rsplit_once('/').map_or("", |(d, _)| d) == dir
                    && *p != s.path
                    && p.rsplit('/').next().unwrap_or(p).to_ascii_lowercase().contains(id.as_str())
            })
        });
        let mine: Vec<&(String, String, String)> = assets.iter().filter(|(_, p, _)| s.owns(p, ids_in_folder)).collect();
        let mut maps: Vec<&str> = mine
            .iter()
            .filter(|(_, _, k)| k == AssetKind::Texture.as_str())
            .filter_map(|(_, p, _)| {
                let file = p.rsplit('/').next().unwrap_or(p);
                tagger::map_suffix(file.rsplit_once('.').map_or(file, |(st, _)| st)).map(|h| h.map)
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        maps.sort_by_key(|m| MAP_ORDER.iter().position(|o| o == m).unwrap_or(MAP_ORDER.len()));
        let words: Vec<&str> = maps.iter().map(|m| map_words(m)).collect();
        descriptions.push(s.describe(&words));
        let tags: Vec<String> = s.all_tags().into_iter().map(&alias).collect::<rusqlite::Result<_>>()?;
        let on_files: Vec<String> = s.all_file_tags().into_iter().map(&alias).collect::<rusqlite::Result<_>>()?;
        // One for the whole pack with nothing to say of its files leaves them, and their search entries, as they are.
        let says = !s.whole_pack || !on_files.is_empty();
        for (asset, _, kind) in mine.iter().filter(|_| says) {
            let tx = slices.tx()?;
            for t in &on_files {
                // A color is the model's, not its normal map's.
                if t.starts_with("color:") && kind != AssetKind::Model.as_str() {
                    continue;
                }
                db::upsert_tag(tx, asset, t, TagSource::Meta, 0.9)?;
            }
            touched.insert(asset.clone());
        }
        if !s.whole_pack {
            name_and_link(slices.tx()?, s, &mine)?;
        }
        // A model whose file couldn't be read for its triangles takes the count the store gives.
        for (asset, path, kind) in &mine {
            if kind == AssetKind::Model.as_str()
                && let Some(tris) = s.lod_tris(path)
            {
                slices
                    .tx()?
                    .prepare_cached(
                        "UPDATE assets SET meta = json_set(COALESCE(meta, '{}'), '$.triangles', ?2)
                         WHERE id = ?1 AND json_extract(meta, '$.triangles') IS NULL",
                    )?
                    .execute(params![asset, i64::try_from(tris).unwrap_or(i64::MAX)])?;
            }
        }
        for t in tags {
            if !file_tags.contains(&t) {
                file_tags.push(t);
            }
        }
    }
    for a in &touched {
        db::reindex_asset(slices.tx()?, a)?;
    }
    slices.commit()?;
    Ok((file_tags, descriptions))
}

/// Name, tag, describe and credit the pack itself.
fn write_pack(
    c: &rusqlite::Connection,
    pack_id: &str,
    sidecars: &[Sidecar],
    auto_name: bool,
    folder: Option<&str>,
    file_tags: &[String],
    descriptions: &[String],
) -> Result<Applied> {
    let tx = db::transaction(c, "sidecar::apply::write_pack")?;
    let Some((name, description, tags, old_file_tags)) = tx
        .query_row("SELECT name, description, tags, file_tags FROM packs WHERE id = ?1", [pack_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })
        .optional()?
    else {
        return Ok(Applied::default());
    };
    tx.execute("UPDATE packs SET files_read_at = ?2 WHERE id = ?1", params![pack_id, db::now()])?;
    if sidecars.is_empty() {
        tx.commit()?;
        return Ok(Applied::default());
    }
    // Pack tags: what the files said last time makes way for what they say now; other tags stay.
    let old: Vec<String> = old_file_tags.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut pack_tags: Vec<String> = serde_json::from_str::<Vec<String>>(&tags)
        .unwrap_or_default()
        .into_iter()
        .filter(|t| !old.contains(t))
        .collect();
    for t in file_tags {
        if !pack_tags.contains(t) {
            pack_tags.push(t.clone());
        }
    }

    let mut applied = Applied { files: sidecars.len(), ..Applied::default() };
    let lead = lead(sidecars);
    if let Some(s) = lead
        && name != s.title
        && (auto_name || name_is_automatic(&name, s, folder))
    {
        applied.renamed = Some(s.title.clone());
        if s.id.as_deref().is_some_and(|id| names_id(&name, id)) {
            uploads::known_as(&tx, pack_id, &name)?;
        }
    }
    let for_all = lead.and_then(|l| sidecars.iter().zip(descriptions).find(|(s, _)| s.path == l.path));
    let new_description = if let Some((_, one)) = for_all { one.clone() } else { describe_several(sidecars) };
    applied.described = description.is_none();
    tx.prepare_cached(
        "UPDATE packs SET name = COALESCE(?2, name), description = COALESCE(description, ?3), tags = ?4, file_tags = ?5
         WHERE id = ?1",
    )?
    .execute(params![
        pack_id,
        applied.renamed,
        new_description,
        serde_json::to_string(&pack_tags)?,
        serde_json::to_string(file_tags)?
    ])?;
    credit(&tx, pack_id, lead.map_or(sidecars, std::slice::from_ref))?;
    // One kit of several that's for Unreal only is reason enough to look.
    if let Some(u) = sidecars.iter().filter_map(|s| s.unreal_only).max() {
        tx.prepare_cached(
            "INSERT INTO pack_context (pack_id, unreal_only) VALUES (?1, ?2)
             ON CONFLICT (pack_id) DO UPDATE SET unreal_only = excluded.unreal_only",
        )?
        .execute(params![pack_id, u.as_str()])?;
    }
    if let Some(s) = lead.filter(|s| s.whole_pack) {
        store_page(&tx, pack_id, s)?;
    }
    tx.commit()?;
    Ok(applied)
}

/// A pack of several assets or kits in a line: "2 Kenney packs: Car Kit, Pirate Kit."
fn describe_several(sidecars: &[Sidecar]) -> String {
    let titles: BTreeSet<&str> = sidecars.iter().map(|s| s.title.as_str()).collect();
    let names: Vec<&str> = titles.iter().copied().collect();
    let shown = names.iter().take(4).copied().collect::<Vec<_>>().join(", ");
    let more = names.len().saturating_sub(4);
    // Only so many files are read: a bundle of hundreds of kits has more than were counted.
    let capped = i64::try_from(sidecars.len()).is_ok_and(|n| n >= MAX_SIDECARS);
    let formats: BTreeSet<&str> = sidecars.iter().map(|s| s.format.as_str()).collect();
    let whose = match formats.into_iter().collect::<Vec<_>>().as_slice() {
        [one] => format!("{one} "),
        _ => String::new(),
    };
    let things = if sidecars.iter().all(|s| s.whole_pack) { "packs" } else { "assets" };
    format!(
        "{}{} {whose}{things}: {shown}{}.",
        sidecars.len(),
        if capped { "+" } else { "" },
        if capped {
            " and more".to_owned()
        } else if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        }
    )
}

/// Who made the pack, and the license the credits give it when every file that names one names the same one, and it's
/// one they know. Neither replaces what's there.
fn credit(tx: &rusqlite::Connection, pack_id: &str, sidecars: &[Sidecar]) -> Result<()> {
    if let Some(seller) = sidecars.iter().find_map(|s| s.seller.as_deref()) {
        tx.prepare_cached(
            "INSERT INTO pack_context (pack_id, seller) VALUES (?1, ?2)
             ON CONFLICT (pack_id) DO UPDATE SET seller = COALESCE(seller, excluded.seller)",
        )?
        .execute(params![pack_id, seller])?;
    }
    let licenses: BTreeSet<&str> = sidecars.iter().filter_map(|s| s.license.as_deref()).collect();
    if let [license] = licenses.into_iter().collect::<Vec<_>>().as_slice()
        && crate::credits::license_name(license).is_some()
    {
        tx.prepare_cached(
            "INSERT INTO pack_context (pack_id, store_license) VALUES (?1, ?2)
             ON CONFLICT (pack_id) DO UPDATE SET store_license = COALESCE(store_license, excluded.store_license)",
        )?
        .execute(params![pack_id, license])?;
    }
    Ok(())
}

/// The store page and what it says, from a file with the whole listing in it, so there's nothing to search for or fetch.
/// It takes the place of a link found in a README, which may be to anything; a page someone chose stays, and so does
/// text that's neither from such a file nor from a page it replaces.
fn store_page(tx: &rusqlite::Connection, pack_id: &str, s: &Sidecar) -> Result<()> {
    let Some((url, store)) = s.url.as_deref().and_then(|u| Some((u, context::store_from_url(u)?))) else {
        return Ok(());
    };
    tx.prepare_cached("INSERT INTO pack_context (pack_id) VALUES (?1) ON CONFLICT DO NOTHING")?.execute([pack_id])?;
    let (had, readme): (Option<String>, Option<String>) = tx
        .prepare_cached("SELECT NULLIF(store_url, ''), readme FROM pack_context WHERE pack_id = ?1")?
        .query_row([pack_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    if had.as_deref() != Some(url) {
        if had.is_some() && had != readme.as_deref().and_then(context::store_link).map(|(_, u)| u) {
            return Ok(());
        }
        tx.prepare_cached(
            "UPDATE pack_context SET store = ?2, store_url = ?3, store_auto = NULL,
                    store_text = IIF(store_text_read IS NULL, store_text, NULL), store_text_read = NULL
             WHERE pack_id = ?1",
        )?
        .execute(params![pack_id, store, url])?;
    }
    if let Some(text) = &s.text {
        tx.prepare_cached(
            "UPDATE pack_context SET store_text = ?2, store_text_read = ?3
             WHERE pack_id = ?1 AND (COALESCE(store_text, '') = '' OR store_text_read = ?3)",
        )?
        .execute(params![pack_id, text, context::STORE_FILE])?;
    }
    Ok(())
}

/// The model a store's file describes takes the listing's title (each LOD with its number), unless someone renamed
/// it; and the file goes behind the model or material it describes rather than showing as a tile of its own.
fn name_and_link(tx: &rusqlite::Connection, s: &Sidecar, mine: &[&(String, String, String)]) -> Result<()> {
    let models: Vec<&(String, String, String)> =
        mine.iter().copied().filter(|(_, _, k)| k == AssetKind::Model.as_str()).collect();
    for (id, path, _) in &models {
        let name = if models.len() == 1 {
            s.title.clone()
        } else if let Some(lod) = lod_of(path) {
            format!("{} LOD{lod}", s.title)
        } else {
            continue;
        };
        tx.prepare_cached("UPDATE assets SET name = ?2 WHERE id = ?1 AND NOT human_edited AND name <> ?2")?
            .execute(params![id, name])?;
    }
    let Some((json, ..)) = mine.iter().find(|(_, p, _)| *p == s.path) else { return Ok(()) };
    for (id, _, kind) in mine {
        if kind == AssetKind::Model.as_str() || kind == AssetKind::Material.as_str() {
            tx.prepare_cached(
                "INSERT INTO asset_links (from_id, to_id, rel) VALUES (?1, ?2, 'sidecar') ON CONFLICT DO NOTHING",
            )?
            .execute(params![id, json])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::credits::UnrealOnly;

    #[test]
    fn a_bundle_of_kits_is_credited_to_their_maker_and_its_models_keep_their_names() {
        let conn = db::test_library();
        conn.execute_batch(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'Kenney All-in-1', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('ship', 'p', 'h', 'Pirate Kit/Models/ship.glb', 'Ship', 'glb', 'model', 'x', 'x'),
               ('lic1', 'p', 'h', 'Pirate Kit/License.txt', 'License', 'txt', 'document', 'x', 'x'),
               ('car', 'p', 'h', 'Car Kit/Models/car.glb', 'Car', 'glb', 'model', 'x', 'x'),
               ('lic2', 'p', 'h', 'Car Kit/License.txt', 'License', 'txt', 'document', 'x', 'x');",
        )
        .unwrap();
        let license = |kit: &str| {
            format!(
                "\t\n\n\t{kit} (1.2)\n\n\tCreated/distributed by Kenney (www.kenney.nl)\n\n\t\t\t----------\n\n\
                 \tLicense: (Creative Commons Zero, CC0)\n\thttp://creativecommons.org/publicdomain/zero/1.0/\n"
            )
        };
        let sidecars: Vec<Sidecar> = [("Pirate Kit", "Pirate Kit/License.txt"), ("Car Kit", "Car Kit/License.txt")]
            .into_iter()
            .map(|(kit, path)| read(path, &license(kit)).expect("read as Kenney's"))
            .collect();
        let applied = write(&conn, "p", &sidecars, false, None).unwrap();
        assert_eq!(applied.renamed, None);

        let names: Vec<String> = conn
            .prepare("SELECT name FROM assets WHERE kind = 'model' ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(names, ["Car", "Ship"]);
        let (description, seller, license): (String, String, String) = conn
            .query_row(
                "SELECT p.description, c.seller, c.store_license FROM packs p JOIN pack_context c ON c.pack_id = p.id",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(description, "2 Kenney packs: Car Kit, Pirate Kit.");
        assert_eq!((seller.as_str(), license.as_str()), ("Kenney", "CC0"));
    }

    const FAB: &str = include_str!("../../formats/samples/fab/fab.json");
    const PAGE: &str = "https://www.fab.com/listings/11111111-2222-4333-8444-555555555555";

    fn fab_pack(name: &str) -> rusqlite::Connection {
        let conn = db::test_library();
        conn.execute_batch(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES ('p', '', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('hit', 'p', 'h', 'UE_5.4/Content/Hit.uasset', 'Hit', 'uasset', 'audio', 'x', 'x'),
               ('fab', 'p', 'h', 'fab.json', 'fab', 'json', 'data', 'x', 'x');",
        )
        .unwrap();
        conn.execute("UPDATE packs SET name = ?1", [name]).unwrap();
        conn
    }

    type Page = (Option<String>, Option<String>, Option<String>, Option<i64>);

    fn page(c: &rusqlite::Connection) -> Page {
        c.query_row("SELECT store, store_url, store_text, store_text_read FROM pack_context", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap()
    }

    #[test]
    fn a_fab_listing_names_credits_and_explains_its_pack() {
        let c = fab_pack("Pickaxe Mining Sounds [8f4e6f03]");
        let files = [read("fab.json", FAB).unwrap()];
        let applied = write(&c, "p", &files, false, None).unwrap();
        assert_eq!(applied.renamed.as_deref(), Some("Pickaxe Mining Sounds"));
        let one = |c: &rusqlite::Connection, sql: &str| -> String { c.query_row(sql, [], |r| r.get(0)).unwrap() };
        assert_eq!(
            one(&c, "SELECT description FROM packs"),
            "Audio pack from Example Studio. License: Fab Standard License."
        );
        assert_eq!(
            one(&c, "SELECT seller || '/' || store_license FROM pack_context"),
            "Example Studio/Fab Standard License"
        );
        // The folder it came from is still known by its name.
        assert_eq!(one(&c, "SELECT import_key FROM import_keys"), "name:pickaxe mining sounds [8f4e6f03]");
        // The keywords say what's somewhere in the pack; what the license allows goes for each file.
        let pack_tags: Vec<String> = serde_json::from_str(&one(&c, "SELECT tags FROM packs")).unwrap();
        assert!(pack_tags.contains(&"mining".to_owned()) && pack_tags.contains(&"no-ai-training".to_owned()));
        let on_file: Vec<String> = c
            .prepare("SELECT tag FROM asset_tags WHERE asset_id = 'hit'")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(on_file, ["no-ai-training"]);
        let text = files[0].text.clone();
        assert_eq!(page(&c), (Some("Fab".into()), Some(PAGE.into()), text, Some(context::STORE_FILE)));

        // The listing changed: its text does too, until someone writes their own.
        let newer = [read("fab.json", &FAB.replace("50 sounds", "60 sounds")).unwrap()];
        write(&c, "p", &newer, false, None).unwrap();
        assert_eq!(page(&c).2, newer[0].text);
        c.execute("UPDATE pack_context SET store_text = 'mine', store_text_read = NULL", []).unwrap();
        write(&c, "p", &files, false, None).unwrap();
        assert_eq!(page(&c).2.as_deref(), Some("mine"));
    }

    #[test]
    fn credits_know_which_packs_are_for_unreal_only() {
        let c = fab_pack("Pickaxe Mining Sounds [8f4e6f03]");
        let read_as = |says: &str, sql: &str| {
            c.execute_batch("DELETE FROM asset_tags").unwrap();
            let text = FAB.replace(r#""unrealEngineOnly": "no""#, &format!(r#""unrealEngineOnly": "{says}""#));
            write(&c, "p", &[read("fab.json", &text).unwrap()], false, None).unwrap();
            c.execute_batch(sql).unwrap();
            crate::credits::for_packs(&c, &BTreeSet::from(["p".to_owned()]), None).unwrap().packs[0].unreal_only
        };
        for (says, is) in [
            ("yes", UnrealOnly::Yes),
            ("likely", UnrealOnly::Likely),
            ("unknown", UnrealOnly::Unknown),
            ("no", UnrealOnly::No),
        ] {
            assert_eq!(read_as(says, ""), Some(is), "{says}");
        }
        // Someone who found out tags its files, or takes the tag off them.
        let tag = "INSERT INTO asset_tags (asset_id, tag, source) VALUES ('hit', 'unreal-only', 'human')";
        assert_eq!(read_as("unknown", &format!("DELETE FROM asset_tags; {tag}")), Some(UnrealOnly::Yes));
        assert_eq!(read_as("likely", "DELETE FROM asset_tags"), Some(UnrealOnly::No));
        // A Fab pack nothing was read about.
        let unread = "DELETE FROM asset_tags; UPDATE pack_context SET unreal_only = NULL";
        assert_eq!(read_as("no", unread), Some(UnrealOnly::Unknown));
        // The tag merged into another is still the tag.
        let merged = "INSERT INTO tag_aliases (tag, into_tag) VALUES ('unreal-only', 'ue-only')";
        assert_eq!(read_as("no", merged), Some(UnrealOnly::No));
        assert_eq!(read_as("yes", ""), Some(UnrealOnly::Yes));
    }

    #[test]
    fn a_fab_listing_beats_a_readmes_link_but_not_a_chosen_page_or_name() {
        let files = [read("fab.json", FAB).unwrap()];
        let other = "https://www.artstation.com/someone";
        let with = |readme: &str| {
            let c = fab_pack("My pickaxes");
            c.execute(
                "INSERT INTO pack_context (pack_id, readme, store, store_url, store_text, store_text_read)
                 VALUES ('p', ?1, 'ArtStation', ?2, 'Art', 1)",
                [readme, other],
            )
            .unwrap();
            assert_eq!(write(&c, "p", &files, false, None).unwrap().renamed, None);
            page(&c)
        };
        assert_eq!(with(&format!("See {other}.")).1.as_deref(), Some(PAGE));
        assert_eq!(with("Hello"), (Some("ArtStation".into()), Some(other.into()), Some("Art".into()), Some(1)));
    }

    #[test]
    fn a_listing_speaks_for_the_files_under_it() {
        let c = fab_pack("Pickaxe Mining Sounds [8f4e6f03]");
        let stand = read("UE_5.4/stand/xeokah0.json", crate::sidecar::tests::STAND).unwrap();
        let files = [read("fab.json", FAB).unwrap(), stand];
        assert_eq!(write(&c, "p", &files, false, None).unwrap().renamed.as_deref(), Some("Pickaxe Mining Sounds"));
        assert!(lead(&files[1..]).is_some());
        // Two packs side by side: neither speaks for both.
        assert!(lead(&[read("a/fab.json", FAB).unwrap(), read("b/fab.json", FAB).unwrap()]).is_none());
    }
}
