//! Songs: music that comes in several files, as one asset. An intro, a loop and an ending, the vocal and the instrumental
//! version, a minute's cut, the drums and the bass on their own: `names` says which files of a pack are one song and
//! which part each is, and `align` listens to those whose names don't settle it, and finds where in the song each starts.
//!
//! A song is an asset of its own (kind `audio`, ext `dynamicmusic`) beside the part that stands for it (its lead), whose
//! picture, facts and tags it takes. Its file is a small JSON list of its parts. They're linked from it as `part`s, so
//! they come along in a download; each is still a sound of its own in the grid.
//!
//! What people say is kept apart (`song_choices`: this file is in that song, as this part, or in none) and always wins.
//! Songs are worked out again from that, the names and the comparisons kept (`song_matches`) by [`regroup`]: after a pack
//! is read, when somebody changes one, and by the `songs` job, which does the listening.

mod align;
mod edit;
mod names;
mod plan;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Mutex, PoisonError};

use anyhow::Result;
use hoard_core::{AssetKind, SongInfo, SongPart, TagSource};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use tokio::runtime::Handle;

use crate::blobs::{BlobStore, StoredBlob};
use crate::{AppState, db, links};
pub(crate) use edit::{Change, Refused, change};
pub(crate) use names::{Part, SECTION_NAMES};
use plan::{Choice, Known, Plan, Row, Song, plan};

/// A song made from its parts, as SQL over an asset `a`.
pub(crate) const IS_SONG: &str = "(a.ext = 'dynamicmusic' AND json_extract(a.meta, '$.song_parts') IS NOT NULL)";

/// Raise when what's written for the same song changes, so songs there already are written again.
const REVISION: u32 = 2;

/// Held while a pack's songs are worked out and written, so a job can't undo what somebody has just changed.
static WRITING: Mutex<()> = Mutex::new(());

/// Two recordings to compare: each one's hash and extension, the song's lead first.
type Pair = [(String, String); 2];

/// A tag with where it's from and how sure that is.
type TagRow = (String, TagSource, f32);

fn pack_rows(c: &Connection, pack_id: &str) -> Result<Vec<Row>> {
    // Another format's copy of a file is downloaded from it; an Unreal package is heard once it's converted.
    let mut stmt = c.prepare(&format!(
        "SELECT a.id, a.path, lower(a.ext), a.blob_hash,
                CAST(COALESCE(json_extract(a.meta, '$.duration_secs'), 0) AS REAL),
                COALESCE(a.category, '') LIKE 'music%',
                COALESCE(json_extract(a.meta, '$.tempo_bpm'), json_extract(a.meta, '$.measured_bpm')),
                json_extract(a.meta, '$.measured_bpm_alt'),
                EXISTS (SELECT 1 FROM asset_tags t WHERE t.asset_id = a.id AND t.tag = 'music' AND t.source = 'rule'
                           AND t.confidence < ?2),
                COALESCE(a.category, 'sfx') = 'sfx'
                  AND NOT EXISTS (SELECT 1 FROM asset_tags t WHERE t.asset_id = a.id AND t.tag = 'sfx')
           FROM assets a
          WHERE a.pack_id = ?1 AND a.kind = 'audio' AND a.archived_at IS NULL AND a.ext <> 'uasset' AND NOT {IS_SONG}
            AND NOT EXISTS (SELECT 1 FROM asset_links l WHERE l.to_id = a.id AND l.rel = 'format')
          ORDER BY a.path"
    ))?;
    // Between what its length alone gives it and what a word in its path does.
    let guess = f64::from(crate::tagger::LONG_IS_MUSIC) + 0.01;
    let rows = stmt.query_map(params![pack_id, guess], |r| {
        let (secs, filed): (f64, bool) = (r.get(4)?, r.get(5)?);
        // Long, and nothing says what it is.
        let maybe = !filed && secs >= names::MUSIC_SECS && r.get(9)?;
        Ok(Row {
            id: r.get(0)?,
            hash: r.get(3)?,
            sound: names::Sound {
                path: r.get(1)?,
                ext: r.get(2)?,
                secs,
                music: filed || maybe,
                guessed: maybe || r.get(8)?,
                bpm: [r.get(6)?, r.get(7)?],
            },
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn pack_choices(c: &Connection, pack_id: &str) -> Result<HashMap<String, Choice>> {
    let mut stmt = c.prepare(
        "SELECT s.asset_id, s.song_key, s.part FROM song_choices s JOIN assets a ON a.id = s.asset_id
          WHERE a.pack_id = ?1",
    )?;
    let rows = stmt.query_map([pack_id], |r| {
        let part: Option<String> = r.get(2)?;
        Ok((r.get(0)?, Choice { key: r.get(1)?, part: part.and_then(|p| serde_json::from_str(&p).ok()) }))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn pack_matches(c: &Connection, pack_id: &str) -> Result<Known> {
    let mut stmt = c.prepare(
        "SELECT m.whole, m.part, m.offset_secs, m.score, m.lift FROM song_matches m
          WHERE m.version = ?2 AND m.whole IN (SELECT blob_hash FROM assets WHERE pack_id = ?1 AND kind = 'audio')",
    )?;
    let rows = stmt.query_map(params![pack_id, align::VERSION], |r| {
        let fit = match r.get::<_, Option<f64>>(2)? {
            Some(offset) => Some(align::Fit { offset, score: r.get(3)?, lift: r.get(4)? }),
            None => None,
        };
        Ok(((r.get(0)?, r.get(1)?), fit))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// A song in the library already.
struct Existing {
    id: String,
    key: String,
    path: String,
    /// What it was written from, as a hash: a song that would be written the same is left alone.
    rev: String,
}

/// A song to write.
struct Made {
    id: String,
    path: String,
    name: String,
    lead: String,
    blob: StoredBlob,
    meta: Value,
    words: String,
    category: String,
    tags: Vec<TagRow>,
    parts: Vec<(String, plan::Member)>,
}

/// Where a song goes: beside its lead, under its title, with a number if the pack has a file there.
fn song_path(lead: &str, title: &str, taken: &HashSet<String>) -> String {
    let file: String =
        title.chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { '_' } else { c }).collect();
    let dir = lead.rsplit_once('/').map_or_else(String::new, |(d, _)| format!("{d}/"));
    let mut path = format!("{dir}{file}.dynamicmusic");
    let mut n = 2;
    while taken.contains(&path.to_lowercase()) {
        path = format!("{dir}{file} {n}.dynamicmusic");
        n += 1;
    }
    path
}

/// A song's file: what each part is, and how far into the lead it starts.
fn descriptor(rows: &[Row], song: &Song) -> Value {
    let paths: Vec<&str> = song.members.iter().map(|m| rows[m.at].sound.path.as_str()).collect();
    let dir = db::common_dir(&paths);
    let parts: Vec<Value> = song
        .members
        .iter()
        .map(|m| {
            let mut v = json!({ "file": db::strip_dir(&rows[m.at].sound.path, &dir), "hash": rows[m.at].hash });
            let p = &m.part;
            let facts = [
                ("section", json!(p.section)),
                ("number", json!(p.number)),
                ("version", json!(p.version)),
                ("layer", json!(p.layer)),
                ("offset_secs", json!(m.fit.map(|f| f.offset))),
            ];
            for (k, fact) in facts.into_iter().filter(|(_, v)| !v.is_null()) {
                v[k] = fact;
            }
            v
        })
        .collect();
    json!({ "hoard_song": 1, "name": song.title, "parts": parts })
}

/// What a song takes from the part that stands for it.
struct Lead {
    meta: Value,
    /// Which file it is and how it's played, for `song_lead`.
    file: Value,
    category: Option<String>,
    thumb: Option<String>,
    /// What the file says of itself.
    description: Option<String>,
    tags: Vec<TagRow>,
}

fn read_lead(c: &Connection, id: &str) -> Result<Lead> {
    type Row = (String, Option<String>, Option<String>, Option<String>, String, i64);
    let (meta, category, thumb, description, ext, size): Row = c
        .prepare_cached(
            "SELECT a.meta, a.category, a.thumb_hash, a.source_description, lower(a.ext), b.size
               FROM assets a JOIN blobs b ON b.hash = a.blob_hash WHERE a.id = ?1",
        )?
        .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?;
    let tags = c
        .prepare_cached("SELECT tag, source, confidence FROM asset_tags WHERE asset_id = ?1 ORDER BY tag")?
        .query_map([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, f32>(2)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .into_iter()
        // Its parts may be in several formats.
        .filter(|(tag, ..)| !tag.starts_with("format:"))
        .map(|(tag, source, confidence)| match TagSource::parse(&source) {
            TagSource::Human => (tag, TagSource::Rule, confidence),
            s => (tag, s, confidence),
        })
        .collect();
    let mut meta = serde_json::from_str(&meta).ok().filter(Value::is_object).unwrap_or_else(|| json!({}));
    let mut file = json!({ "id": id, "ext": ext, "size": size });
    if let Some(m) = meta.as_object_mut() {
        // What's true of the file rather than the music. How it's played goes with the file.
        m.retain(|k, _| k != "analysis_error" && !k.starts_with("ue_"));
        for k in ["preview", "source_ext"] {
            if let Some(v) = m.remove(k) {
                file[k] = v;
            }
        }
    }
    Ok(Lead { meta, file, category, thumb, description, tags })
}

/// Work out a pack's songs and bring the library in line: new ones added, changed ones updated (keeping their id, the tags
/// people gave them and collections), ones that are no longer songs taken away. Returns how many songs it has, and the
/// recordings to compare to be sure of the rest.
pub(crate) fn regroup(blobs: &BlobStore, rt: &Handle, c: &Connection, pack_id: &str) -> Result<(usize, Vec<Pair>)> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    regroup_held(blobs, rt, c, pack_id)
}

/// [`regroup`], for who holds [`WRITING`].
fn regroup_held(blobs: &BlobStore, rt: &Handle, c: &Connection, pack_id: &str) -> Result<(usize, Vec<Pair>)> {
    let rows = pack_rows(c, pack_id)?;
    let Plan { songs, suggestions, copies, missing } =
        plan(&rows, &pack_choices(c, pack_id)?, &pack_matches(c, pack_id)?);
    // One in the archive stays there as it is, with its parts.
    let existing: Vec<Existing> = c
        .prepare(&format!(
            "SELECT a.id, json_extract(a.meta, '$.song_key'), a.path, COALESCE(json_extract(a.meta, '$.song_rev'), '')
               FROM assets a WHERE a.pack_id = ?1 AND a.archived_at IS NULL AND {IS_SONG} ORDER BY a.id"
        ))?
        .query_map([pack_id], |r| Ok(Existing { id: r.get(0)?, key: r.get(1)?, path: r.get(2)?, rev: r.get(3)? }))?
        .collect::<rusqlite::Result<_>>()?;
    let mut taken: HashSet<String> = c
        .prepare("SELECT path FROM assets WHERE pack_id = ?1")?
        .query_map([pack_id], |r| r.get::<_, String>(0))?
        .map(|p| Ok(p?.to_lowercase()))
        .collect::<rusqlite::Result<_>>()?;

    // Their files first, outside any transaction.
    let mut kept: HashSet<&str> = HashSet::new();
    let mut made: Vec<Made> = Vec::new();
    for song in &songs {
        let was = existing.iter().find(|e| e.key == song.key);
        let first = &rows[song.members[0].at];
        let Lead { mut meta, file, category, thumb, description, tags } = read_lead(c, &first.id)?;
        let descriptor = descriptor(&rows, song);
        let parts: Vec<Value> = song.members.iter().map(|m| json!([rows[m.at].id, m.by_hand])).collect();
        let tag_names: Vec<(&str, &str)> = tags.iter().map(|(t, s, _)| (t.as_str(), s.as_str())).collect();
        let from = json!([REVISION, descriptor, parts, meta, file, category, thumb, description, tag_names]);
        let rev = blake3::hash(from.to_string().as_bytes()).to_hex()[..16].to_owned();
        if let Some(e) = was {
            kept.insert(&e.id);
            if e.rev == rev {
                continue;
            }
        }
        if let Some(e) = was {
            taken.remove(&e.path.to_lowercase());
        }
        let path = song_path(&first.sound.path, &song.title, &taken);
        taken.insert(path.to_lowercase());
        meta["song_parts"] = json!(song.members.len());
        meta["song_key"] = json!(song.key);
        meta["song_lead"] = file;
        let ids: Vec<&str> = song.members.iter().map(|m| rows[m.at].id.as_str()).collect();
        // Each part's size, by its id: what the song comes to, without counting a part picked with it twice.
        let sizes: BTreeMap<String, i64> = c
            .prepare_cached(
                "SELECT a.id, b.size FROM assets a JOIN blobs b ON b.hash = a.blob_hash
                  WHERE a.id IN (SELECT value FROM json_each(?1))",
            )?
            .query_map([serde_json::to_string(&ids)?], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        meta["song_files"] = json!(sizes);
        meta["song_rev"] = json!(rev);
        // Found by any word of any of its parts.
        let mut words = vec!["song".to_owned()];
        for text in song.members.iter().map(|m| &rows[m.at].sound.path).chain([&path]) {
            for w in crate::tagger::fts_words(text).split(' ') {
                if !words.iter().any(|x| x == w) {
                    words.push(w.to_owned());
                }
            }
        }
        made.push(Made {
            id: was.map_or_else(|| uuid::Uuid::now_v7().to_string(), |e| e.id.clone()),
            path,
            name: song.title.clone(),
            lead: first.id.clone(),
            blob: rt.block_on(blobs.put_bytes(serde_json::to_vec_pretty(&descriptor)?, AssetKind::Audio))?,
            meta,
            words: words.join(" "),
            category: category.filter(|c| c.starts_with("music")).unwrap_or_else(|| "music".to_owned()),
            tags,
            parts: song.members.iter().map(|m| (rows[m.at].id.clone(), m.clone())).collect(),
        });
    }

    let gone: Vec<&str> = existing.iter().map(|e| e.id.as_str()).filter(|id| !kept.contains(id)).collect();
    let changed = !made.is_empty() || !gone.is_empty();
    let mut slices = db::Slices::new(c, "songs::regroup");
    for id in gone {
        slices.tx()?.prepare_cached("DELETE FROM assets WHERE id = ?1")?.execute([id])?;
    }
    for m in &made {
        write(slices.tx()?, pack_id, m)?;
    }
    for (of, copy) in &copies {
        slices
            .tx()?
            .prepare_cached(
                "INSERT INTO asset_links (from_id, to_id, rel) VALUES (?1, ?2, 'format') ON CONFLICT DO NOTHING",
            )?
            .execute([&rows[*of].id, &rows[*copy].id])?;
    }
    slices.tx()?.execute(
        "DELETE FROM song_suggestions WHERE asset_id IN (SELECT id FROM assets WHERE pack_id = ?1)",
        [pack_id],
    )?;
    for (lead, at, part) in &suggestions {
        slices
            .tx()?
            .prepare_cached("INSERT OR REPLACE INTO song_suggestions (asset_id, with_id, part) VALUES (?1, ?2, ?3)")?
            .execute(params![rows[*at].id, rows[*lead].id, serde_json::to_string(part)?])?;
    }
    slices.commit()?;
    if changed {
        // Its loops were numbered takes of one sound until now, or are again.
        links::assign_families(c, pack_id)?;
    }
    let file = |i: usize| (rows[i].hash.clone(), rows[i].sound.ext.clone());
    Ok((songs.len(), missing.into_iter().map(|(whole, part)| [file(whole), file(part)]).collect()))
}

fn write(tx: &Connection, pack_id: &str, m: &Made) -> Result<()> {
    let now = db::now();
    tx.prepare_cached("INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT (hash) DO NOTHING")?
        .execute(params![m.blob.hash, i64::try_from(m.blob.size).unwrap_or(i64::MAX), now])?;
    // It's as old as its lead, so finding a library's songs doesn't put them all under what's new; and what a person said
    // of the lead holds for the song too.
    tx.prepare_cached(
        "INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, category, meta, words, thumb_hash,
                             thumb_drawn, thumb_px, thumb_q, description, source_description, ai_description, rating,
                             license, source_url, created_at, updated_at)
         SELECT ?1, ?2, ?3, ?4, ?5, 'dynamicmusic', 'audio', ?6, ?7, ?8, l.thumb_hash, l.thumb_drawn, l.thumb_px,
                l.thumb_q, l.description, l.source_description, l.ai_description, l.rating, l.license, l.source_url,
                l.created_at, ?9
           FROM assets l WHERE l.id = ?10
         ON CONFLICT (id) DO UPDATE SET
             blob_hash = excluded.blob_hash, path = excluded.path, meta = excluded.meta, words = excluded.words,
             thumb_hash = excluded.thumb_hash, thumb_drawn = excluded.thumb_drawn, thumb_px = excluded.thumb_px,
             thumb_q = excluded.thumb_q, source_description = excluded.source_description,
             updated_at = excluded.updated_at,
             name = CASE WHEN human_edited THEN name ELSE excluded.name END,
             category = CASE WHEN human_edited THEN category ELSE excluded.category END",
    )?
    .execute(params![
        m.id,
        pack_id,
        m.blob.hash,
        m.path,
        m.name,
        m.category,
        m.meta.to_string(),
        m.words,
        now,
        m.lead
    ])?;
    // A reviewed asset keeps the rule tags it was reviewed with.
    tx.prepare_cached(
        "DELETE FROM asset_tags WHERE asset_id = ?1 AND (source = 'meta' OR source = 'rule' AND NOT EXISTS
           (SELECT 1 FROM assets WHERE id = ?1 AND reviewed_at IS NOT NULL))",
    )?
    .execute([&m.id])?;
    for (tag, source, confidence) in &m.tags {
        db::upsert_tag(tx, &m.id, tag, *source, *confidence)?;
    }
    db::reindex_asset(tx, &m.id)?;
    tx.prepare_cached("DELETE FROM song_parts WHERE song_id = ?1")?.execute([&m.id])?;
    tx.prepare_cached("DELETE FROM asset_links WHERE from_id = ?1")?.execute([&m.id])?;
    for (n, (asset, p)) in m.parts.iter().enumerate() {
        tx.prepare_cached(
            "INSERT OR REPLACE INTO song_parts (asset_id, song_id, n, section, number, version, layer, offset_secs,
                                                by_hand)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )?
        .execute(params![
            asset,
            m.id,
            i64::try_from(n)?,
            p.part.section,
            p.part.number,
            p.part.version,
            p.part.layer,
            p.fit.map(|f| f.offset),
            p.by_hand
        ])?;
        tx.prepare_cached(
            "INSERT INTO asset_links (from_id, to_id, rel) VALUES (?1, ?2, 'part') ON CONFLICT DO NOTHING",
        )?
        .execute([&m.id, asset])?;
    }
    Ok(())
}

/// [`regroup`] as a step of reading a pack: a failure is only logged. What's left to listen to is queued.
pub(crate) fn detect_logged(state: &AppState, rt: &Handle, c: &Connection, pack_id: &str) {
    let done = regroup(&state.blobs, rt, c, pack_id).and_then(|(n, missing)| {
        if !missing.is_empty() {
            queue(c, [pack_id])?;
            state.wake.notify_one();
        }
        Ok(n)
    });
    match done {
        Ok(0) => {}
        Ok(songs) => tracing::info!(pack = pack_id, songs, "songs in several parts found"),
        Err(e) => tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not look for songs"),
    }
}

/// Queue a `songs` job for each pack that has none waiting.
pub(crate) fn queue<S: AsRef<str>>(c: &Connection, packs: impl IntoIterator<Item = S>) -> Result<()> {
    for p in packs {
        db::enqueue_once(c, crate::jobs::SONGS, Some(p.as_ref()), &json!({}))?;
    }
    Ok(())
}

/// The packs with songs these files are part of, or suggested for, which take up their tempo and the rest once
/// they're listened to (see [`queue`]). A read, to do before the write that queues them.
pub(crate) fn heard_by(c: &Connection, hashes: &[String]) -> Result<Vec<String>> {
    // From the files: left to itself, SQLite went through every sound in the library for each of the three,
    // over 5 seconds for 32 files while the sounds job held the write.
    let packs = c
        .prepare(
            "SELECT DISTINCT a.pack_id FROM json_each(?1) h CROSS JOIN assets a ON a.blob_hash = h.value
              WHERE a.kind = 'audio'
                AND (EXISTS (SELECT 1 FROM song_parts p WHERE p.asset_id = a.id)
                     OR EXISTS (SELECT 1 FROM song_suggestions s WHERE s.asset_id = a.id)
                     OR EXISTS (SELECT 1 FROM song_suggestions s WHERE s.with_id = a.id))",
        )?
        .query_map([serde_json::to_string(hashes)?], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(packs)
}

/// These assets and, for each that's a song, its parts: what's archived, restored or deleted together.
pub(crate) fn with_parts(c: &Connection, ids: &[String]) -> Result<Vec<String>> {
    let mut stmt = c.prepare("SELECT asset_id FROM song_parts WHERE song_id = ?1 ORDER BY n")?;
    let mut out = ids.to_vec();
    let mut seen: HashSet<String> = ids.iter().cloned().collect();
    for id in ids {
        for part in stmt.query_map([id], |r| r.get::<_, String>(0))? {
            let part = part?;
            if seen.insert(part.clone()) {
                out.push(part);
            }
        }
    }
    Ok(out)
}

/// The packs whose songs may change when these assets come or go.
pub(crate) fn packs_of(c: &Connection, ids: &[String]) -> Result<Vec<String>> {
    Ok(c.prepare(
        "SELECT DISTINCT pack_id FROM assets WHERE id IN (SELECT value FROM json_each(?1)) AND kind = 'audio'",
    )?
    .query_map([serde_json::to_string(ids)?], |r| r.get(0))?
    .collect::<rusqlite::Result<_>>()?)
}

/// Listen to what a pack's songs are in doubt about, and work them out again with it.
pub(crate) async fn run_job(state: &AppState, pack_id: &str) -> Result<()> {
    let mut unreadable: HashSet<String> = HashSet::new();
    let (mut songs, mut missing) = regroup_in(state, pack_id).await?;
    // Again if need be: what's heard can make another part the lead, to compare the rest with.
    for _ in 0..3 {
        missing.retain(|pair| !pair.iter().any(|(hash, _)| unreadable.contains(hash)));
        if missing.is_empty() {
            break;
        }
        let total = missing.len();
        while let Some([whole, _]) = missing.first().cloned() {
            let (parts, rest): (Vec<Pair>, Vec<Pair>) = missing.into_iter().partition(|p| p[0] == whole);
            missing = rest;
            compare(state, &whole, parts.into_iter().map(|[_, part]| part).collect(), &mut unreadable).await?;
            let done = total - missing.len();
            crate::activity::job_progress(crate::jobs::SONGS, Some(pack_id), done, total, "recordings");
        }
        (songs, missing) = regroup_in(state, pack_id).await?;
    }
    tracing::info!(pack = pack_id, songs, "songs in several parts found");
    Ok(())
}

async fn regroup_in(state: &AppState, pack_id: &str) -> Result<(usize, Vec<Pair>)> {
    let (st, pid, rt) = (std::sync::Arc::clone(state), pack_id.to_owned(), Handle::current());
    db::call(&state.pool, move |c| regroup(&st.blobs, &rt, c, &pid)).await
}

/// A recording, ready to compare, or none if it can't be decoded.
async fn hear(state: &AppState, (hash, ext): (String, String)) -> Result<Option<align::Heard>> {
    let bytes = state.blobs.read_all(&hash).await?;
    crate::heavy::run("songs", move || align::hear(bytes, &ext)).await
}

/// Compare a song's lead with its other parts, and keep what's found. A file that can't be fetched is left for another
/// time; one that can't be decoded never fits.
async fn compare(
    state: &AppState,
    whole: &(String, String),
    parts: Vec<(String, String)>,
    unreadable: &mut HashSet<String>,
) -> Result<()> {
    let lead = match hear(state, whole.clone()).await {
        Ok(h) => std::sync::Arc::new(h),
        Err(e) => {
            tracing::debug!(hash = whole.0, error = %format!("{e:#}"), "a song's lead can't be read");
            unreadable.insert(whole.0.clone());
            return Ok(());
        }
    };
    for part in parts {
        let other = match hear(state, part.clone()).await {
            Ok(h) => h,
            Err(e) => {
                tracing::debug!(hash = part.0, error = %format!("{e:#}"), "a song's part can't be read");
                unreadable.insert(part.0);
                continue;
            }
        };
        let lead = std::sync::Arc::clone(&lead);
        let fit = crate::heavy::run("songs", move || {
            Option::as_ref(&lead).zip(other.as_ref()).and_then(|(whole, part)| align::find(whole, part))
        })
        .await?;
        let whole = whole.0.clone();
        db::call(&state.pool, move |c| keep_match(c, &whole, &part.0, fit)).await?;
    }
    Ok(())
}

fn keep_match(c: &Connection, whole: &str, part: &str, fit: Option<align::Fit>) -> Result<()> {
    let tx = db::transaction(c, "songs::keep_match")?;
    tx.execute(
        "INSERT OR REPLACE INTO song_matches (whole, part, version, offset_secs, score, lift)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![whole, part, align::VERSION, fit.map(|f| f.offset), fit.map(|f| f.score), fit.map(|f| f.lift)],
    )?;
    tx.commit()?;
    Ok(())
}

fn part_row(r: &rusqlite::Row<'_>, at: usize) -> rusqlite::Result<Part> {
    Ok(Part { section: r.get(at)?, number: r.get(at + 1)?, version: r.get(at + 2)?, layer: r.get(at + 3)? })
}

const PART_COLS: &str = "a.id, a.name, a.path, a.ext, json_extract(a.meta, '$.duration_secs'),
    json_extract(a.meta, '$.preview'), json_extract(a.meta, '$.source_ext'), a.thumb_hash IS NOT NULL";

fn song_part(r: &rusqlite::Row<'_>, part: Part, offset_secs: Option<f64>, by_hand: bool) -> rusqlite::Result<SongPart> {
    Ok(SongPart {
        id: r.get(0)?,
        name: r.get(1)?,
        path: r.get(2)?,
        ext: r.get(3)?,
        secs: r.get(4)?,
        preview: r.get(5)?,
        source_ext: r.get(6)?,
        has_thumb: r.get(7)?,
        section: part.section,
        number: part.number,
        version: part.version,
        layer: part.layer,
        offset_secs,
        by_hand,
    })
}

/// Fill in a sound's song: the one it is or is part of, and the sounds that may belong with it.
pub(crate) fn attach(c: &Connection, asset: &mut hoard_core::Asset) -> Result<()> {
    if asset.kind != AssetKind::Audio {
        return Ok(());
    }
    let song: Option<(String, String)> = c
        .prepare_cached(&format!(
            "SELECT a.id, a.name FROM assets a WHERE {IS_SONG}
               AND a.id = COALESCE((SELECT song_id FROM song_parts WHERE asset_id = ?1), ?1)"
        ))?
        .query_row([&asset.id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    if let Some((id, name)) = song {
        let parts = c
            .prepare_cached(&format!(
                "SELECT {PART_COLS}, s.section, s.number, s.version, s.layer, s.offset_secs, s.by_hand
                   FROM song_parts s JOIN assets a ON a.id = s.asset_id WHERE s.song_id = ?1 ORDER BY s.n"
            ))?
            .query_map([&id], |r| song_part(r, part_row(r, 8)?, r.get(12)?, r.get(13)?))?
            .collect::<rusqlite::Result<_>>()?;
        asset.song = Some(SongInfo { id, name, parts });
    }
    let lead = asset.song.as_ref().and_then(|s| s.parts.first()).map_or(asset.id.as_str(), |p| p.id.as_str());
    asset.song_suggestions = c
        .prepare_cached(&format!(
            "SELECT {PART_COLS}, s.part FROM song_suggestions s JOIN assets a ON a.id = s.asset_id
              WHERE s.with_id = ?1 AND a.archived_at IS NULL ORDER BY a.path"
        ))?
        .query_map([lead], |r| {
            let part: String = r.get(8)?;
            song_part(r, serde_json::from_str(&part).unwrap_or_default(), None, false)
        })?
        .collect::<rusqlite::Result<_>>()?;
    asset.song_suggested_with = c
        .prepare_cached(&format!(
            "SELECT {PART_COLS} FROM song_suggestions s JOIN assets a ON a.id = s.with_id
              WHERE s.asset_id = ?1 AND a.archived_at IS NULL"
        ))?
        .query_row([&asset.id], |r| song_part(r, Part::default(), None, false))
        .optional()?;
    Ok(())
}

#[cfg(test)]
mod tests;
