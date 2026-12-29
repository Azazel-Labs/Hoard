//! File names in zips that don't say how they're written. The format only knows UTF-8, which the file says it uses, and
//! the characters of the first PCs (CP437), which is how the zip reader reads the rest. A zip made by Windows in Japan
//! has them in Shift-JIS, and some tools write UTF-8 without saying so: `あとがき.txt` came out as `éáé╞é¬é½.txt`.
//! Names stored that way before Hoard knew better are put right once, at start (migration 125 lists them).

use std::collections::{BTreeMap, HashMap};

use anyhow::Result;
use encoding_rs::SHIFT_JIS;
use rusqlite::{Connection, params};
use serde_json::json;

use crate::ingest::safe_rel_path;
use crate::{AppState, db, jobs, tagger};

/// CP437 from 0x80 on.
const CP437: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";

/// The bytes a name was read from, if it could have been read as CP437 and isn't plain ASCII.
fn bytes_of(name: &str) -> Option<Vec<u8>> {
    if name.is_ascii() {
        return None;
    }
    name.chars()
        .map(|c| match u8::try_from(c) {
            Ok(b) if b.is_ascii() => Some(b),
            _ => CP437.chars().position(|o| o == c).and_then(|i| u8::try_from(0x80 + i).ok()),
        })
        .collect()
}

fn shift_jis(bytes: &[u8]) -> Option<String> {
    SHIFT_JIS.decode_without_bom_handling_and_without_replacement(bytes).map(Into::into)
}

/// Two Japanese characters side by side, at least one of them kana: the bytes of accented Western letters can make one
/// by chance, but not that.
fn reads_as_japanese(text: &str) -> bool {
    let kana = |c: char| matches!(c, 'ぁ'..='ゖ' | 'ァ'..='ヺ');
    let japanese = |c: char| kana(c) || matches!(c, 'ー' | '々' | '一'..='鿿');
    text.chars().zip(text.chars().skip(1)).any(|(a, b)| japanese(a) && japanese(b) && (kana(a) || kana(b)))
}

/// How the names of one archive that don't say so are written.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Names {
    japanese: bool,
}

impl Names {
    /// Worked out from all of them: a name in kanji alone proves nothing, but one beside it in kana does.
    pub(crate) fn of<S: AsRef<str>>(names: impl IntoIterator<Item = S>) -> Self {
        let mut japanese = false;
        for bytes in names.into_iter().filter_map(|n| bytes_of(n.as_ref())).filter(|b| std::str::from_utf8(b).is_err())
        {
            match shift_jis(&bytes) {
                Some(text) => japanese |= reads_as_japanese(&text),
                None => return Self { japanese: false },
            }
        }
        Self { japanese }
    }

    /// The name as it was meant, if it was misread.
    pub(crate) fn meant(self, name: &str) -> Option<String> {
        let bytes = bytes_of(name)?;
        match String::from_utf8(bytes) {
            Ok(text) => Some(text),
            Err(e) if self.japanese => shift_jis(e.as_bytes()),
            Err(_) => None,
        }
    }
}

pub(crate) async fn run(state: AppState) {
    match db::call(&state.pool, |c| repair(c)).await {
        Ok(0) => {}
        Ok(n) => {
            tracing::info!(files = n, "put right file names misread from zips");
            state.wake.notify_one();
        }
        Err(e) => tracing::warn!(error = %format!("{e:#}"), "couldn't put right file names misread from zips"),
    }
}

/// Put right the listed files' paths, and the names made from them. Returns how many were wrong.
fn repair(conn: &Connection) -> Result<usize> {
    let listed: Vec<(String, String, String, String)> = conn
        // From the list, nearly always empty: left to itself, SQLite went through every asset at each start.
        .prepare(
            "SELECT a.pack_id, a.id, a.path, a.name FROM misread_names m CROSS JOIN assets a ON a.id = m.asset_id",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut packs: BTreeMap<String, Vec<(String, String, String)>> = BTreeMap::new();
    for (pack, id, path, name) in listed {
        packs.entry(pack).or_default().push((id, path, name));
    }
    let mut fixed = 0;
    let mut slices = db::Slices::new(conn, "zip_names::repair");
    for (pack, files) in packs {
        // A watched folder's files are called what they're called on disk.
        if crate::locations::watched_root(conn, &pack)?.is_some() {
            continue;
        }
        let names = Names::of(files.iter().map(|(_, path, _)| path.as_str()));
        let right: HashMap<&str, String> =
            files.iter().filter_map(|(id, path, _)| Some((id.as_str(), safe_rel_path(&names.meant(path)?)?))).collect();
        let mut again = Vec::new();
        for (id, path, name) in &files {
            let Some(new) = right.get(id.as_str()) else { continue };
            let tx = slices.tx()?;
            // One that's there under its right name already keeps it.
            let moved = tx
                .prepare_cached(
                    "UPDATE OR IGNORE assets SET path = ?3, name = ?4, words = ?5, updated_at = ?6
                      WHERE id = ?1 AND path = ?2",
                )?
                .execute(params![
                    id,
                    path,
                    new,
                    // One a person or the file itself gave it stays.
                    if *name == tagger::asset_name(None, path) { tagger::asset_name(None, new) } else { name.clone() },
                    tagger::fts_words(new),
                    db::now()
                ])?;
            if moved > 0 {
                for table in ["unity_guids", "unity_remaps"] {
                    tx.prepare_cached(&format!(
                        "UPDATE OR IGNORE {table} SET path = ?3 WHERE pack_id = ?1 AND path = ?2"
                    ))?
                    .execute(params![pack, path, new])?;
                }
                db::reindex_asset(tx, id)?;
                again.push(id);
            }
            tx.prepare_cached("DELETE FROM misread_names WHERE asset_id = ?1")?.execute([id])?;
        }
        if !again.is_empty() {
            // Read again for the tags their names give them.
            let what = json!({ "assets": again, "then_llm": false });
            db::enqueue(slices.tx()?, jobs::RETAG, Some(&pack), &what)?;
            fixed += again.len();
        }
    }
    slices.tx()?.execute("DELETE FROM misread_names", [])?;
    slices.commit()?;
    Ok(fixed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the zip reader reads a name that doesn't say how it's written.
    fn misread(bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|&b| if b < 0x80 { b as char } else { CP437.chars().nth(b as usize - 0x80).unwrap() })
            .collect()
    }

    #[test]
    fn names_are_read_as_they_were_written() {
        let sjis = |s: &str| misread(&SHIFT_JIS.encode(s).0);
        assert_eq!(CP437.chars().count(), 128);
        assert_eq!(sjis("あとがき(JP).txt"), "éáé╞é¬é½(JP).txt");

        // The second byte of 表 is a backslash, which isn't a folder here.
        let zip = [sjis("音楽/お読みください(JP).txt"), sjis("音楽/一覧表.txt"), "EN.txt".to_owned()];
        let names = Names::of(zip.iter().map(String::as_str));
        assert_eq!(names.meant(&zip[0]).unwrap(), "音楽/お読みください(JP).txt");
        assert_eq!(names.meant(&zip[1]).unwrap(), "音楽/一覧表.txt");
        assert_eq!(names.meant(&zip[2]), None);

        // UTF-8 that doesn't say so.
        let utf8 = misread("Café – 雨.wav".as_bytes());
        assert_eq!(Names::of([utf8.as_str()]).meant(&utf8).unwrap(), "Café – 雨.wav");

        // Names that were right all along.
        for right in ["pâte à modeler.png", "été/forêt.wav", "Ñandú águila.png", "Größe.txt", "あとがき.txt", "Ã©.txt"]
        {
            assert_eq!(Names::of([right]).meant(right), None, "{right}");
        }
        // One that can't be Shift-JIS says the rest aren't either.
        let mixed = [sjis("あとがき.txt"), "Übersicht ².txt".to_owned(), "x²".to_owned()];
        assert!(Names::of(mixed.iter().map(String::as_str)).meant("x²").is_none());
    }

    #[test]
    fn stored_names_are_put_right_once() {
        let dir = tempfile::tempdir().unwrap();
        let pool = db::open(&dir.path().join("t.db"), &dir.path().join("backups")).unwrap();
        let c = pool.get().unwrap();
        c.execute_batch(
            "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
             INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'P', 'ready', 'x'), ('q', 'Q', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('auto', 'p', 'h', 'éáé╞é¬é½(JP).txt', 'éáé é é½ jp', 'txt', 'document', 'x', 'x'),
               ('named', 'p', 'h', 'é¿ô╟é▌é¡é╛é│éó(JP).txt', 'Read me', 'txt', 'document', 'x', 'x'),
               ('west', 'q', 'h', 'pâte.txt', 'Pâte', 'txt', 'document', 'x', 'x');
             INSERT INTO misread_names SELECT id FROM assets;",
        )
        .unwrap();
        assert_eq!(repair(&c).unwrap(), 2);
        let rows: Vec<String> = c
            .prepare("SELECT path || ' | ' || name FROM assets ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(rows, ["あとがき(JP).txt | あとがき jp", "お読みください(JP).txt | Read me", "pâte.txt | Pâte"]);
        let left: i64 = c.query_row("SELECT COUNT(*) FROM misread_names", [], |r| r.get(0)).unwrap();
        assert_eq!((left, repair(&c).unwrap()), (0, 0));
    }
}
