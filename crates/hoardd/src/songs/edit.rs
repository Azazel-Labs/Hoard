//! Putting a pack's songs right by hand: grouping files as a song, saying what a part is, taking files apart again.

use std::sync::PoisonError;

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use tokio::runtime::Handle;

use super::{IS_SONG, Part, WRITING, part_row, queue, regroup_held, with_parts};
use crate::blobs::BlobStore;
use crate::db;

/// Why songs weren't changed as asked.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    NoAsset(String),
    /// A song that isn't one.
    NoSong(String),
    /// Not a sound (for grouping), or not one of the song's parts (for changing them).
    NotAPart(String),
    TwoPacks,
    TooFew,
}

/// What somebody says of a pack's songs.
#[derive(Debug)]
pub(crate) enum Change {
    /// These are one song: files, or songs to put together. The first song among them is the one they go into; with none,
    /// the one song some of them are part of already.
    Group { assets: Vec<String>, name: Option<String> },
    /// What these parts of a song are.
    Parts { song: String, parts: Vec<(String, Part)> },
    /// These files, or these songs' parts, are in no song.
    Apart(Vec<String>),
}

/// The files asked about, with the pack they're in and the key of the first song among them.
struct Asked {
    pack: String,
    key: Option<String>,
    files: Vec<String>,
}

fn look_up(c: &Connection, ids: &[String]) -> Result<Result<Asked, Refused>> {
    let mut asked: Option<Asked> = None;
    for id in with_parts(c, ids)? {
        let row: Option<(String, bool, Option<String>)> = c
            .prepare_cached(&format!(
                "SELECT a.pack_id, a.kind = 'audio', CASE WHEN {IS_SONG} THEN json_extract(a.meta, '$.song_key') END
                   FROM assets a WHERE a.id = ?1"
            ))?
            .query_row([&id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()?;
        let (pack, song) = match row {
            None => return Ok(Err(Refused::NoAsset(id))),
            Some((_, false, _)) => return Ok(Err(Refused::NotAPart(id))),
            Some((pack, true, song)) => (pack, song),
        };
        let a = asked.get_or_insert_with(|| Asked { pack: pack.clone(), key: None, files: Vec::new() });
        if a.pack != pack {
            return Ok(Err(Refused::TwoPacks));
        }
        match song {
            Some(k) => a.key = a.key.take().or(Some(k)),
            None => a.files.push(id),
        }
    }
    Ok(asked.ok_or(Refused::TooFew))
}

/// Which part a file is of the song it's in, or would be of the one it's suggested for.
fn part_now(c: &Connection, id: &str) -> Result<Option<Part>> {
    let part = c
        .prepare_cached("SELECT section, number, version, layer FROM song_parts WHERE asset_id = ?1")?
        .query_row([id], |r| part_row(r, 0))
        .optional()?;
    if part.is_some() {
        return Ok(part);
    }
    let suggested: Option<String> = c
        .prepare_cached("SELECT part FROM song_suggestions WHERE asset_id = ?1")?
        .query_row([id], |r| r.get(0))
        .optional()?;
    Ok(suggested.and_then(|p| serde_json::from_str(&p).ok()))
}

/// The song that some of these files are part of, when the rest are in none: they go into it, rather than taking its parts
/// out to make another.
fn song_of_some(c: &Connection, files: &[String]) -> Result<Option<String>> {
    let mut songs: Vec<Option<String>> = Vec::new();
    for f in files {
        let key = c
            .prepare_cached(
                "SELECT json_extract(a.meta, '$.song_key') FROM song_parts p JOIN assets a ON a.id = p.song_id
                  WHERE p.asset_id = ?1",
            )?
            .query_row([f], |r| r.get(0))
            .optional()?;
        if !songs.contains(&key) {
            songs.push(key);
        }
    }
    let loose = songs.contains(&None);
    let mut songs = songs.into_iter().flatten();
    Ok(match (loose, songs.next(), songs.next()) {
        (true, Some(one), None) => Some(one),
        _ => None,
    })
}

/// Change a pack's songs as a person asks, and work them out again. Returns the song that came of it, if one did.
pub(crate) fn change(
    blobs: &BlobStore,
    rt: &Handle,
    c: &Connection,
    who: Option<&str>,
    change: Change,
) -> Result<Result<Option<String>, Refused>> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let ids = match &change {
        Change::Group { assets, .. } | Change::Apart(assets) => assets.as_slice(),
        Change::Parts { song, .. } => std::slice::from_ref(song),
    };
    let Asked { pack, key, files } = match look_up(c, ids)? {
        Ok(a) => a,
        Err(r) => return Ok(Err(r)),
    };
    // What each is to be in, and as what.
    let mut chosen: Vec<(String, Option<Part>)> = Vec::new();
    let (key, name) = match change {
        Change::Apart(_) => {
            chosen.extend(files.into_iter().map(|f| (f, None)));
            (None, None)
        }
        Change::Group { name, .. } => {
            if files.len() < 2 {
                return Ok(Err(Refused::TooFew));
            }
            let key = match key {
                Some(k) => Some(k),
                None => song_of_some(c, &files)?,
            };
            for f in files {
                let part = part_now(c, &f)?;
                chosen.push((f, part));
            }
            (Some(key.unwrap_or_else(|| format!("hand:{}", uuid::Uuid::now_v7()))), name)
        }
        Change::Parts { song, parts } => {
            let Some(key) = key else { return Ok(Err(Refused::NoSong(song))) };
            for (id, part) in parts {
                if !files.contains(&id) {
                    return Ok(Err(Refused::NotAPart(id)));
                }
                chosen.push((id, Some(part)));
            }
            (Some(key), None)
        }
    };
    let now = db::now();
    let tx = db::transaction(c, "songs::change")?;
    for (id, part) in &chosen {
        let part = part.as_ref().map(serde_json::to_string).transpose()?;
        tx.prepare_cached(
            "INSERT OR REPLACE INTO song_choices (asset_id, song_key, part, who, at) VALUES (?1, ?2, ?3, ?4, ?5)",
        )?
        .execute(params![id, key, part, who, now])?;
    }
    tx.commit()?;
    let (_, missing) = regroup_held(blobs, rt, c, &pack)?;
    if !missing.is_empty() {
        queue(c, [&pack])?;
    }
    let Some(key) = key else { return Ok(Ok(None)) };
    let song: Option<String> = c
        .prepare(&format!(
            "SELECT a.id FROM assets a WHERE a.pack_id = ?1 AND a.archived_at IS NULL AND {IS_SONG}
               AND json_extract(a.meta, '$.song_key') = ?2"
        ))?
        .query_row([&pack, &key], |r| r.get(0))
        .optional()?;
    if let Some((id, name)) = song.as_ref().zip(name) {
        let tx = db::transaction(c, "songs::change_name")?;
        tx.execute("UPDATE assets SET name = ?2, human_edited = 1 WHERE id = ?1", [id, &name])?;
        db::reindex_asset(&tx, id)?;
        tx.commit()?;
    }
    Ok(Ok(song))
}
