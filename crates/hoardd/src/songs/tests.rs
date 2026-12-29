use super::*;

/// A pack of sounds, as `(path, seconds)`, each with its path for an id and a hash.
fn library(files: &[(&str, f64)]) -> Connection {
    let c = db::test_library();
    c.execute("INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'Music', 'ready', 'x')", []).unwrap();
    for (path, secs) in files {
        add(&c, "p", path, *secs);
    }
    c
}

fn add(c: &Connection, pack: &str, path: &str, secs: f64) {
    c.execute("INSERT INTO blobs (hash, size, created_at) VALUES (?1, 1, 'x')", [path]).unwrap();
    c.execute(
        "INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, category, meta, created_at, updated_at)
         VALUES (?2, ?1, ?2, ?2, ?2, 'wav', 'audio', 'music', json_object('duration_secs', ?3), 'x', 'x')",
        params![pack, path, secs],
    )
    .unwrap();
}

struct Library {
    c: Connection,
    blobs: BlobStore,
    rt: tokio::runtime::Runtime,
    _dir: tempfile::TempDir,
}

impl Library {
    fn new(files: &[(&str, f64)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (cfg, pool) = crate::blobs::tests::setup(dir.path());
        crate::blobs::tests::add(&pool, dir.path(), "lib", &[], true);
        let blobs = BlobStore::open(&cfg, pool, crate::blobs::S3::default()).unwrap();
        Self { c: library(files), blobs, rt: tokio::runtime::Runtime::new().unwrap(), _dir: dir }
    }
    fn regroup(&self) -> (usize, Vec<Pair>) {
        regroup(&self.blobs, self.rt.handle(), &self.c, "p").unwrap()
    }
    fn change(&self, what: Change) -> Result<Option<String>, Refused> {
        change(&self.blobs, self.rt.handle(), &self.c, Some("kim"), what).unwrap()
    }
    fn group(&self, ids: &[&str]) -> Result<Option<String>, Refused> {
        self.change(Change::Group { assets: ids.iter().map(|i| (*i).to_owned()).collect(), name: None })
    }
    /// Each song as `name: part, part`, and the sounds in none.
    fn songs(&self) -> (Vec<String>, Vec<String>) {
        let list = |sql: &str| -> Vec<String> {
            self.c.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
        };
        (
            list(
                "SELECT s.name || ': ' || group_concat(p.asset_id, ', ' ORDER BY p.n) FROM song_parts p
                   JOIN assets s ON s.id = p.song_id GROUP BY s.id ORDER BY s.name",
            ),
            list(
                "SELECT id FROM assets WHERE ext <> 'dynamicmusic' AND id NOT IN (SELECT asset_id FROM song_parts)
                  ORDER BY id",
            ),
        )
    }
    fn asset(&self, id: &str) -> hoard_core::Asset {
        db::get_asset(&self.c, id).unwrap().unwrap()
    }
}

#[test]
fn files_of_a_song_are_one_and_still_shown() {
    let l = Library::new(&[("Cave_Loop.wav", 60.0), ("Cave_Intro.wav", 8.0), ("Rain.wav", 90.0)]);
    let (songs, missing) = l.regroup();
    assert_eq!((songs, missing.len()), (1, 1), "the intro is heard for where it starts");
    assert_eq!(l.songs(), (vec!["Cave: Cave_Loop.wav, Cave_Intro.wav".into()], vec!["Rain.wav".into()]));

    let id: String = l.c.query_row("SELECT DISTINCT song_id FROM song_parts", [], |r| r.get(0)).unwrap();
    let song = l.asset(&id);
    assert_eq!((song.path.as_str(), song.kind), ("Cave.dynamicmusic", AssetKind::Audio));
    assert_eq!(song.meta["duration_secs"], 60.0);
    assert_eq!(song.meta["song_lead"], serde_json::json!({ "id": "Cave_Loop.wav", "ext": "wav", "size": 1 }));
    assert_eq!(song.meta["song_files"], serde_json::json!({ "Cave_Intro.wav": 1, "Cave_Loop.wav": 1 }));
    let q = hoard_core::SearchQuery { hide_supporting: true, ..Default::default() };
    assert_eq!(
        db::search_ranked(&l.c, &q, false, None).unwrap().items.len(),
        4,
        "the song, its two parts and the rain"
    );
    assert_eq!(song.song.unwrap().parts[1].section.as_deref(), Some("intro"));
    assert_eq!(l.asset("Cave_Intro.wav").song.unwrap().id, id, "a part says which song it's in");
    let files = db::bundle_files(&l.c, &db::dependency_closure(&l.c, &id, false).unwrap()).unwrap();
    assert_eq!(files.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["Cave_Intro.wav", "Cave_Loop.wav"]);

    // Again, with nothing new: it's left alone, and keeps its id when a part comes or goes.
    l.c.execute("UPDATE assets SET updated_at = 'y' WHERE id = ?1", [&id]).unwrap();
    l.regroup();
    assert_eq!(l.asset(&id).updated_at, "y");
    // What its lead says of itself is what it says.
    l.c.execute("UPDATE assets SET source_description = 'Dripping' WHERE id = 'Cave_Loop.wav'", []).unwrap();
    l.regroup();
    assert_eq!(l.asset(&id).source_description.as_deref(), Some("Dripping"));
    add(&l.c, "p", "Cave_End.wav", 62.0);
    l.regroup();
    assert_eq!(l.asset(&id).song.unwrap().parts.len(), 3);
    l.c.execute("DELETE FROM assets WHERE id IN ('Cave_End.wav', 'Cave_Intro.wav')", []).unwrap();
    assert_eq!(l.regroup().0, 0);
    assert_eq!(l.songs().1, ["Cave_Loop.wav", "Rain.wav"]);
}

#[test]
fn long_sounds_are_music_unless_something_says_otherwise() {
    // Too short to be filed as music, and nothing in their names says they are.
    let l = Library::new(&[("Cave_Loop.wav", 32.0), ("Cave_Intro.wav", 2.0)]);
    l.c.execute("UPDATE assets SET category = 'sfx'", []).unwrap();
    assert_eq!(l.regroup().0, 1);
    l.c.execute(
        "INSERT INTO asset_tags (asset_id, tag, source, confidence) VALUES ('Cave_Loop.wav', 'sfx', 'rule', 0.6)",
        [],
    )
    .unwrap();
    assert_eq!(l.regroup().0, 0);
    // Filed as music, but only for its length, among effects.
    l.c.execute_batch(
        "UPDATE assets SET category = 'music', meta = json_object('duration_secs', 50) WHERE id = 'Cave_Loop.wav';
         UPDATE asset_tags SET tag = 'music', confidence = 0.55;",
    )
    .unwrap();
    assert_eq!(l.regroup().0, 1);
    add(&l.c, "p", "Drill.wav", 900.0);
    l.c.execute("UPDATE assets SET category = 'sfx/weapon' WHERE id = 'Drill.wav'", []).unwrap();
    assert_eq!(l.regroup().0, 0);
}

#[test]
fn a_song_has_its_leads_track_number() {
    let l = Library::new(&[("wav/14 bravery.wav", 228.0), ("wav/17 Bravery_inst.wav", 229.0)]);
    l.regroup();
    let song = l.asset("wav/14 bravery.wav").song.unwrap();
    assert_eq!((song.name.as_str(), l.asset(&song.id).path.as_str()), ("14 Bravery", "wav/14 Bravery.dynamicmusic"));

    // Written before it had one, and hiding its parts: put right, as the same asset.
    l.c.execute_batch(
        "UPDATE assets SET name = 'Bravery', path = 'wav/Bravery.dynamicmusic', meta = json_set(meta, '$.song_rev', 'x')
          WHERE ext = 'dynamicmusic';
         UPDATE asset_links SET rel = 'sample';",
    )
    .unwrap();
    l.regroup();
    let now = l.asset(&song.id);
    assert_eq!((now.name.as_str(), now.path.as_str()), ("14 Bravery", "wav/14 Bravery.dynamicmusic"));
    let hidden: i64 = l.c.query_row("SELECT COUNT(*) FROM assets WHERE supports", [], |r| r.get(0)).unwrap();
    assert_eq!(hidden, 0);
}

#[test]
fn what_names_leave_open_is_settled_by_ear() {
    let l = Library::new(&[("high collar.wav", 100.0), ("High Collar ACG ver.wav", 90.0)]);
    let (songs, missing) = l.regroup();
    assert_eq!((songs, missing.len()), (0, 1));
    let heard = |offset, score, lift| {
        let fit = Some(align::Fit { offset, score, lift });
        keep_match(&l.c, "high collar.wav", "High Collar ACG ver.wav", fit).unwrap();
        l.regroup()
    };
    assert_eq!(heard(49.3, 0.03, 6.5), (0, Vec::new()));
    let suggested = |id: &str| l.asset(id).song_suggestions.iter().map(|s| s.id.clone()).collect::<Vec<_>>();
    assert_eq!(suggested("high collar.wav"), ["High Collar ACG ver.wav"]);
    assert_eq!(l.asset("High Collar ACG ver.wav").song_suggested_with.unwrap().id, "high collar.wav");

    assert_eq!(heard(4.5, 0.4, 30.0).0, 1);
    let parts = l.asset("high collar.wav").song.unwrap().parts;
    assert_eq!((parts[1].version.as_deref(), parts[1].offset_secs), (Some("acg ver"), Some(4.5)));
    assert_eq!(suggested("high collar.wav"), [""; 0]);
}

#[test]
fn what_people_say_wins() {
    let l = Library::new(&[("Cave_Loop.wav", 60.0), ("Cave_Intro.wav", 8.0), ("Rain.wav", 90.0), ("Wind.wav", 80.0)]);
    l.regroup();
    let cave = l.asset("Cave_Loop.wav").song.unwrap().id;

    // Added to a song (by the song or by one of its parts), named as a part, and taken out again.
    assert_eq!(l.group(&["Wind.wav", "Cave_Intro.wav"]), Ok(Some(cave.clone())));
    l.change(Change::Apart(vec!["Wind.wav".into()])).unwrap();
    assert_eq!(l.group(&[&cave, "Rain.wav"]), Ok(Some(cave.clone())));
    let drums = Part { layer: Some("drums".into()), ..Part::default() };
    l.change(Change::Parts { song: cave.clone(), parts: vec![("Rain.wav".into(), drums.clone())] }).unwrap();
    l.regroup();
    let parts = l.asset(&cave).song.unwrap().parts;
    assert_eq!((parts.len(), parts[2].layer.as_deref(), parts[2].by_hand), (3, Some("drums"), true));
    l.change(Change::Apart(vec!["Rain.wav".into()])).unwrap();
    assert_eq!(l.songs().1, ["Rain.wav", "Wind.wav"]);

    // Taken apart, it stays apart, until it's put together again.
    l.change(Change::Apart(vec![cave])).unwrap();
    assert_eq!(l.regroup().0, 0);
    let song = l.group(&["Rain.wav", "Wind.wav"]).unwrap().unwrap();
    assert_eq!(l.songs().0, ["Rain: Rain.wav, Wind.wav"], "by the longer one's title");
    let both =
        l.change(Change::Group { assets: vec![song.clone(), "Cave_Loop.wav".into()], name: Some("Storm".into()) });
    assert_eq!(both, Ok(Some(song)));
    assert_eq!(l.regroup().0, 1);
    assert_eq!(l.songs().0, ["Storm: Rain.wav, Wind.wav, Cave_Loop.wav"]);

    // What can't be.
    add_pack(&l.c);
    assert_eq!(l.group(&["Cave_Intro.wav"]), Err(Refused::TooFew));
    assert_eq!(l.group(&["Cave_Intro.wav", "Far.wav"]), Err(Refused::TwoPacks));
    assert_eq!(l.group(&["Cave_Intro.wav", "none"]), Err(Refused::NoAsset("none".into())));
    let not_one = Change::Parts { song: "Cave_Intro.wav".into(), parts: vec![("Cave_Intro.wav".into(), drums)] };
    assert_eq!(l.change(not_one), Err(Refused::NoSong("Cave_Intro.wav".into())));
}

fn add_pack(c: &Connection) {
    c.execute("INSERT INTO packs (id, name, status, created_at) VALUES ('q', 'Other', 'ready', 'x')", []).unwrap();
    add(c, "q", "Far.wav", 90.0);
}

#[test]
fn a_song_goes_to_the_archive_whole() {
    let mut l = Library::new(&[("Cave_Loop.wav", 60.0), ("Cave_Intro.wav", 8.0)]);
    l.regroup();
    let id = l.asset("Cave_Loop.wav").song.unwrap().id;
    let ids = std::slice::from_ref(&id);
    assert_eq!(db::set_archived(&mut l.c, &[], ids, true).unwrap().assets, 3);
    assert_eq!(l.regroup().0, 0);
    assert!(l.asset(&id).archived_at.is_some(), "it's kept there");
    assert_eq!(db::set_archived(&mut l.c, &[], ids, false).unwrap().assets, 3);
    l.regroup();
    assert_eq!(l.asset("Cave_Loop.wav").song.unwrap().id, id);
    let queued: i64 = l.c.query_row("SELECT COUNT(*) FROM jobs WHERE kind = 'songs'", [], |r| r.get(0)).unwrap();
    assert_eq!(queued, 1, "once, however often it's asked for");

    db::set_archived(&mut l.c, &[], ids, true).unwrap();
    assert_eq!(db::purge_archived(&mut l.c, &[], ids, false).unwrap().0.assets, 3);
}

#[test]
fn a_song_is_found_by_what_its_parts_sound_like() {
    let l = Library::new(&[("Cave_Loop.wav", 60.0), ("Cave_Intro.wav", 8.0), ("Rain.wav", 90.0)]);
    l.regroup();
    let look = db::LookRank {
        scores: vec![("Cave_Intro.wav".into(), 0.9), ("Cave_Loop.wav".into(), 0.5), ("Rain.wav".into(), 0.7)],
        exclude: None,
        blend: false,
        keys: db::Keys::Files,
    };
    let q = hoard_core::SearchQuery { hide_supporting: true, ..Default::default() };
    let found = db::search_ranked(&l.c, &q, false, Some(&look)).unwrap();
    assert_eq!(
        found.items.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
        ["Cave", "Cave_Intro.wav", "Rain.wav", "Cave_Loop.wav"]
    );
}

#[test]
fn files_heard_name_the_packs_of_their_songs_and_suggestions() {
    let c = library(&[("part.wav", 30.0), ("song.wav", 60.0), ("maybe.wav", 30.0), ("with.wav", 30.0)]);
    c.execute("INSERT INTO packs (id, name, status, created_at) VALUES ('q', 'More', 'ready', 'x')", []).unwrap();
    for (pack, path) in [("q", "other.wav"), ("q", "lone.wav")] {
        add(&c, pack, path, 30.0);
    }
    c.execute("INSERT INTO song_parts (asset_id, song_id, n) VALUES ('part.wav', 'song.wav', 0)", []).unwrap();
    c.execute("INSERT INTO song_suggestions (asset_id, with_id, part) VALUES ('maybe.wav', 'other.wav', 'x')", [])
        .unwrap();
    let heard = |hashes: &[&str]| {
        let mut packs = heard_by(&c, &hashes.iter().map(|h| (*h).to_owned()).collect::<Vec<_>>()).unwrap();
        packs.sort();
        packs
    };
    assert_eq!(heard(&["part.wav"]), ["p"], "a song's part");
    assert_eq!(heard(&["maybe.wav"]), ["p"], "a file suggested for another");
    assert_eq!(heard(&["other.wav"]), ["q"], "the file it's suggested with");
    assert_eq!(heard(&["part.wav", "other.wav", "lone.wav"]), ["p", "q"]);
    assert!(heard(&["lone.wav", "with.wav", "missing"]).is_empty(), "in no song");
}
