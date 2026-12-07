//! What a music file's name says: which song it's of, and which part of it.
//!
//! `14 Bravery.wav`, `17 Bravery_inst.wav` and `60sec_loop/14 Bravery_148bpm_64sec.wav` are one song: track numbers, tempos,
//! lengths and sample rates are left out, and words at the end (`loop`, `inst`, `no vocal`, `drums`) say which part a file
//! is. What's left is the title. `Reminisce` and `Reminisce II` are two songs. The song is named with the track number of
//! the part that stands for it (`14 Bravery`).
//!
//! The words are those packs use, WOW Sound's guide to its own among them: `RNR_Town_Atarah_Lite_Loop` is a lighter mix
//! that loops, `_END` the whole piece brought to an end (what's played after the loop is its `_End_Stinger`), `_noMel` a
//! mix without the melody and `_Part_B` one of several sections to put together. In an album numbered `MC01_05 - Rabbit`,
//! `MC01` is the song and `05` the file.

use std::collections::{BTreeMap, BTreeSet};

/// Which part of a song a file is. A file can be several of these at once: the loop, at high intensity, without vocals.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct Part {
    /// One of [`SECTION_NAMES`]; none for the whole song.
    pub(crate) section: Option<String>,
    /// Which of several (`loop02`, `Part B`).
    pub(crate) number: Option<u32>,
    /// What sets it apart from the song as it is: `instrumental`, `short`, `high`…, several joined with commas.
    pub(crate) version: Option<String>,
    /// The instruments it has, when it's one layer of the mix: `drums`, `bass`…
    pub(crate) layer: Option<String>,
}

/// A music file, as the matcher sees it.
#[derive(Debug, Clone)]
pub(crate) struct Sound {
    pub(crate) path: String,
    pub(crate) ext: String,
    pub(crate) secs: f64,
    /// Filed as music (a loop of a song may not be), or likely some.
    pub(crate) music: bool,
    /// Only because it's long, which a recording of rain is too.
    pub(crate) guessed: bool,
    /// Its tempo, and the other reading of it.
    pub(crate) bpm: [Option<f64>; 2],
}

/// Files that are one song, by their names.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Found {
    /// The title as it's compared: lowercase, without spaces or signs.
    pub(crate) key: String,
    pub(crate) title: String,
    /// The parts, the one that stands for the song first.
    pub(crate) parts: Vec<FoundPart>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FoundPart {
    /// Into the sounds given.
    pub(crate) at: usize,
    pub(crate) part: Part,
    /// The names and lengths settle it. Otherwise it's the song's only if it sounds like it (see `align`).
    pub(crate) sure: bool,
    /// The same recording in other formats, named differently enough that `alternates` didn't pair them.
    pub(crate) copies: Vec<usize>,
}

/// The sections, in the order they play. An `ending` or an `outro` goes after the loop.
pub(crate) const SECTION_NAMES: [&str; 7] = ["intro", "loop", "part", "transition", "ending", "outro", "stinger"];

/// Words for a section of a song, at the end of a name.
const SECTIONS: &[(&str, &[&str])] = &[
    ("intro", &["intro", "start", "begin", "beginning", "opening"]),
    ("loop", &["loop", "loops", "looped", "looping", "loopable"]),
    ("ending", &["end", "ending", "finish", "finale"]),
    ("outro", &["outro"]),
    ("stinger", &["stinger", "sting"]),
    ("transition", &["transition", "bridge"]),
];
/// Words for a version of it. An empty name is the song as it is.
const VERSIONS: &[(&str, &[&str])] = &[
    ("instrumental", &["inst", "instr", "instrumental", "instrument", "novocal", "novocals", "novox", "karaoke"]),
    ("vocal", &["vocal", "vocals", "vox", "voice"]),
    ("short", &["short", "cut"]),
    ("lite", &["lite", "light"]),
    ("low", &["low", "calm", "soft"]),
    ("medium", &["medium", "med", "mid"]),
    ("high", &["high", "intense", "hard"]),
    ("alternate", &["alt", "alternate", "alternative"]),
    ("ambient", &["amb", "ambient", "drone"]),
    ("underscore", &["underscore"]),
    ("fast", &["fast"]),
    ("", &["full", "long", "complete", "main", "intensity", "seamless"]),
];
/// Words for a layer of the mix, when a song has two or more; a song's only `piano` is a piano version.
const LAYERS: &[(&str, &[&str])] = &[
    ("drums", &["drum", "drums", "dr"]),
    ("percussion", &["perc", "percussion", "per"]),
    ("bass", &["bass"]),
    ("melody", &["melody", "lead", "mel"]),
    ("harmony", &["harmony", "chords"]),
    ("guitar", &["guitar", "guitars", "gt", "gtr"]),
    ("strings", &["strings", "violin", "cello"]),
    ("piano", &["piano", "pno"]),
    ("keys", &["keys", "organ"]),
    ("pads", &["pad", "pads"]),
    ("synth", &["synth", "synths", "arp"]),
    ("brass", &["brass", "horns"]),
    ("woodwinds", &["ww", "woodwind", "woodwinds"]),
    ("flute", &["flute", "flutes"]),
    ("choir", &["choir"]),
    ("effects", &["fx", "sfx"]),
];
/// Words for a version made otherwise, told by the word before them too (`hidden mix`, `ACG ver`).
const ARRANGED: &[&str] = &["mix", "remix", "ver", "version", "remaster", "remastered", "arrange", "edit"];
/// Formats and rates, which say nothing of the song.
const NOISE: &[&str] = &[
    "wav", "ogg", "mp3", "flac", "m4a", "aif", "aiff", "44100", "48000", "96000", "44k", "48k", "96k", "16bit",
    "24bit", "stem", "stems", "freebpm",
];
/// In a pack of music, a recording this long is some, whatever it's filed as.
pub(super) const MUSIC_SECS: f64 = 30.0;
/// In a pack of other sounds, a song has a part at least this long: `keys jingle` isn't one.
const SONG_SECS: f64 = 10.0;
/// An `END` at least this much of its loop's length is the whole piece, played once, when the loop is long enough to tell.
const PLAYED_THROUGH: f64 = 0.9;
const LOOP_SECS: f64 = 20.0;
/// Long recordings nothing else says are music make a pack one of music if they're at least one in this many of its files:
/// a few long ones of rain outlast hundreds of footsteps.
const LONG_ONE_IN: usize = 4;
/// A name without a part that's this much shorter than the song is a short version of it.
const SHORT: f64 = 0.7;

fn word_of(list: &[(&'static str, &[&str])], word: &str) -> Option<&'static str> {
    list.iter().find(|(_, words)| words.contains(&word)).map(|(name, _)| *name)
}

/// The words of a name, as written, with `noMel` as two. An apostrophe is part of its word.
fn words(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for w in text.split(|c: char| !c.is_alphanumeric() && c != '\'').map(|w| w.trim_matches('\'')) {
        let mut from = 0;
        let mut was_lower = false;
        for (i, c) in w.char_indices() {
            if was_lower && c.is_uppercase() {
                out.push(&w[from..i]);
                from = i;
            }
            was_lower = c.is_lowercase();
        }
        out.push(&w[from..]);
    }
    // `noSFXnoPer`.
    let mut out: Vec<&str> = out
        .into_iter()
        .flat_map(|w| match w.strip_suffix("no") {
            Some(caps) if caps.len() > 1 && caps.chars().all(char::is_uppercase) => [caps, "no"],
            _ => [w, ""],
        })
        .collect();
    out.retain(|w| !w.is_empty());
    out
}

fn digits(w: &str) -> bool {
    !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit())
}

/// `148bpm`, `bpm143`, `64sec`.
fn measure(w: &str) -> bool {
    ["bpm", "sec", "secs"].iter().any(|u| w.strip_suffix(u).is_some_and(digits))
        || w.strip_prefix("bpm").is_some_and(digits)
}

/// `MC01`, of `MC01_05 - Rabbit`: the song's number in its album, before the file's in the song.
fn album_code<'a>(words: &[&'a str]) -> Option<&'a str> {
    let [code, file, _, ..] = words else { return None };
    let number = code.trim_start_matches(|c: char| c.is_ascii_uppercase());
    let letters = code.len() - number.len();
    ((2..=4).contains(&letters) && (2..=3).contains(&number.len()) && digits(number) && digits(file) && file.len() <= 3)
        .then_some(*code)
}

/// A song cut to a length, at the end of a name (`60sec`, `30sec edit`, `A 15sec`, `60sec v2`): how many words that takes,
/// and the version it is.
fn cut(words: &[String]) -> Option<(usize, String)> {
    let mut left: Vec<&str> = words.iter().map(String::as_str).collect();
    left.pop_if(|w| *w == "edit");
    let mut which = None;
    if let [.., "v", n] = left[..]
        && digits(n)
    {
        which = Some(n);
        left.truncate(left.len() - 2);
    } else if let Some(n) = left.last().and_then(|w| w.strip_prefix('v')).filter(|n| digits(n)) {
        which = Some(n);
        left.pop();
    }
    let secs = left.pop()?.trim_end_matches('s').strip_suffix("sec").filter(|n| digits(n))?;
    if which.is_none() && left.len() > 1 {
        which = left.pop_if(|w| matches!(*w, "a" | "b"));
    }
    let version = which.map_or_else(|| format!("{secs}s"), |which| format!("{secs}s {which}"));
    (!left.is_empty()).then(|| (words.len() - left.len(), version))
}

/// A name read: its title and part.
#[derive(Debug, Clone, PartialEq)]
struct Named {
    key: String,
    title: String,
    /// Its [`album_code`], which its key starts with: two albums can each have a song of one title.
    album: String,
    /// The track's number, as written (`07`).
    track: Option<String>,
    part: Part,
    layers: Vec<&'static str>,
    /// The words [`Named::layers`] were read from, as written.
    layer_words: Vec<String>,
    /// Its file name says which part it is, rather than its folder or nothing.
    told: bool,
}

/// What a file's folder says of the files in it: `60sec_loop`, `Instrumental`, `Short loops`.
fn folder_part(dir: &str) -> Part {
    let name = dir.rsplit('/').next().unwrap_or("").to_lowercase().replace("shortloop", "short loop");
    let mut part = Part::default();
    for w in words(&name) {
        if measure(w) {
            part.version = Some("short".to_owned());
        } else if let Some(s) = word_of(SECTIONS, w) {
            part.section = Some(s.to_owned());
        } else if let Some(v) = word_of(VERSIONS, w).filter(|v| ["instrumental", "short"].contains(v)) {
            part.version = Some(v.to_owned());
        }
    }
    part
}

fn read(path: &str) -> Option<Named> {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    // `Constructionwav.wav`.
    let stem = stem.strip_suffix("wav").filter(|s| s.chars().count() > 3).unwrap_or(stem);
    let all = words(stem);
    let lower: Vec<String> = all.iter().map(|w| w.to_lowercase()).collect();
    // `148 bpm`, `60 sec`: the number goes with the word after it.
    let unit = |i: usize| lower.get(i).is_some_and(|w| ["bpm", "sec", "secs"].contains(&w.as_str()));
    let code = album_code(&all);
    let from = if code.is_some() { 2 } else { 0 };
    let cut = code.and_then(|_| cut(&lower[from..]));
    let to = lower.len() - cut.as_ref().map_or(0, |(took, _)| *took);
    let mut short = false;
    let mut kept: Vec<usize> = Vec::new();
    for (i, w) in lower.iter().enumerate().take(to).skip(from) {
        // A length before the title is a cut that long (`30sec too late urban night`); after it, it's only its length.
        short |= measure(w) && !w.contains("bpm") && kept.is_empty() && i + 1 < lower.len();
        if !(NOISE.contains(&w.as_str()) || measure(w) || unit(i) || (digits(w) && unit(i + 1))) {
            kept.push(i);
        }
    }
    let mut track = code.map(str::to_owned);
    if track.is_none() && kept.len() > 1 && digits(&lower[kept[0]]) && lower[kept[0]].len() <= 3 {
        track = Some(lower[kept.remove(0)].clone());
    }

    let mut part = Part::default();
    let mut versions: BTreeSet<String> = short.then(|| "short".to_owned()).into_iter().collect();
    let (mut layers, mut layer_words, mut told) = (Vec::new(), Vec::new(), short || cut.is_some());
    versions.extend(cut.map(|(_, version)| version));
    while let Some(&last) = kept.last() {
        let word = lower[last].as_str();
        let back = |n: usize| kept.len().checked_sub(n).map(|i| lower[kept[i]].as_str());
        // `Part B`, `P2`.
        let one =
            if let [c @ b'a'..=b'h'] = word.as_bytes() { Some(u32::from(c - b'a') + 1) } else { word.parse().ok() };
        let half = word.strip_prefix('p').filter(|n| n.len() == 1).and_then(|n| n.parse().ok());
        let section =
            if let Some(n) = half { Some((n, 1)) } else { one.filter(|_| back(2) == Some("part")).map(|n| (n, 2)) };
        if let Some((n, took)) = section.filter(|_| part.number.is_none()) {
            // A part that loops is still that part.
            part.section = Some("part".to_owned());
            part.number = Some(n);
            kept.truncate(kept.len() - took);
            told = true;
            continue;
        }
        // `looped version`, `soft version`. (`Slow Ambient Version` is an arrangement with its own loop.)
        let known = |w: &str| word_of(SECTIONS, w).is_some() || word_of(VERSIONS, w).is_some_and(|v| v != "ambient");
        if ["version", "ver"].contains(&word) && kept.len() > 2 && back(2).is_some_and(known) {
            kept.pop();
            continue;
        }
        // `60s`, as a cut that long.
        if word.strip_suffix('s').is_some_and(digits) && kept.len() > 1 {
            versions.insert(word.to_owned());
            kept.pop();
            told = true;
            continue;
        }
        // `loop02` and `loop 02`.
        let name = word.trim_end_matches(|c: char| c.is_ascii_digit());
        let (name, number, mut took) = if name.is_empty() && kept.len() > 1 {
            (back(2).unwrap_or_default(), word.parse().ok(), 2)
        } else {
            (name, word[name.len()..].parse().ok(), 1)
        };
        // `no vocal`, `noEthnicMel`.
        let no = |w: Option<&str>| w.is_some_and(|w| ["no", "non", "without", "off"].contains(&w));
        let without = if no(back(took + 1)) {
            Some(None)
        } else if no(back(took + 2)) && back(took + 1).is_some_and(|w| word_of(VERSIONS, w).is_none()) {
            Some(back(took + 1))
        } else {
            None
        };
        if let Some(s) = word_of(SECTIONS, name) {
            match part.section.as_deref() {
                None => part.section = Some(s.to_owned()),
                // `End Stinger`: what ends the loop.
                Some("stinger") if s == "ending" => part.section = Some("outro".to_owned()),
                Some(_) => break,
            }
        } else if word_of(VERSIONS, name) == Some("vocal") && without == Some(None) {
            versions.insert("instrumental".to_owned());
            took += 1;
        } else if let Some(v) = word_of(VERSIONS, name) {
            versions.insert(v.to_owned());
            took += usize::from(v == "vocal" && back(took + 1) == Some("with"));
        } else if let Some(l) = word_of(LAYERS, name) {
            if let Some(of) = without {
                versions.insert(of.map_or_else(|| format!("no {l}"), |of| format!("no {of} {l}")));
                took += 1 + usize::from(of.is_some());
            } else if back(took + 1) == Some("solo") {
                versions.insert(format!("solo {l}"));
                took += 1;
            } else {
                layers.push(l);
                layer_words.push(all[kept[kept.len() - took]].to_owned());
            }
        } else {
            break;
        }
        part.number = part.number.or(number);
        kept.truncate(kept.len() - took);
        told = true;
    }
    versions.remove("");
    layers.reverse();
    layer_words.reverse();
    let mut title: Vec<&str> = kept.iter().map(|i| all[*i]).collect();
    if title.is_empty() {
        // `Boss Theme/drums.wav`: the folder names the song, and `01 drums.wav` there is its first stem, not track 1.
        track = None;
        title = words(dir.rsplit('/').next().unwrap_or(""));
    }
    let key = key_of(&title);
    if key.is_empty() {
        return None;
    }
    let album = code.unwrap_or_default().to_lowercase();
    let key = format!("{album}{key}");
    let folder = folder_part(dir);
    part.section = part.section.or(folder.section);
    if let Some(v) = &folder.version {
        versions.insert(v.clone());
    }
    part.version = (!versions.is_empty()).then(|| versions.into_iter().collect::<Vec<_>>().join(", "));
    Some(Named { key, title: title.join(" "), album, track, part, layers, layer_words, told })
}

/// Whether two tempos can be of one song, taking one for half, double, or three beats for two.
fn same_tempo(a: &Sound, b: &Sound) -> bool {
    let (a, b): (Vec<f64>, Vec<f64>) =
        (a.bpm.iter().flatten().copied().collect(), b.bpm.iter().flatten().copied().collect());
    a.is_empty()
        || b.is_empty()
        || a.iter().any(|x| {
            b.iter().any(|y| {
                [1.0, 2.0, 0.5, 1.5, 2.0 / 3.0, 0.75, 4.0 / 3.0].iter().any(|r| (x * r / y - 1.0).abs() < 0.025)
            })
        })
}

/// The formats worth playing first.
fn format_rank(ext: &str) -> usize {
    ["flac", "wav", "aiff", "aif", "ogg", "opus", "m4a", "mp3"].iter().position(|e| *e == ext).unwrap_or(9)
}

/// What a file's name says of itself, for a song put together by hand.
pub(crate) fn part_of(path: &str) -> Part {
    let Some(n) = read(path) else { return Part::default() };
    let mut part = n.part;
    part.layer = (!n.layers.is_empty()).then(|| n.layers.join(", "));
    part
}

/// The title a file's name gives, as it's compared, and as it's written.
pub(crate) fn title_of(path: &str) -> Option<(String, String)> {
    read(path).map(|n| (n.key, n.title))
}

/// The track number a file's name starts with, as written.
pub(crate) fn track_of(path: &str) -> Option<String> {
    read(path).and_then(|n| n.track)
}

/// How the part that stands for a song is picked: the whole song as it is, or else its loop, or else its longest part.
pub(crate) fn standing(part: &Part) -> (bool, bool, bool) {
    let plain = part.version.is_none() && part.layer.is_none();
    (part.layer.is_none(), plain && part.section.is_none(), plain && part.section.as_deref() == Some("loop"))
}

/// The title without its arrangement, and what that is: `High Collar ACG ver` is `high collar`'s `acg ver`.
fn arranged(title: &str) -> Option<(String, String)> {
    let words: Vec<&str> = title.split(' ').collect();
    let (last, rest) = words.split_last()?;
    if rest.len() < 2 || !ARRANGED.contains(&last.to_lowercase().as_str()) {
        return None;
    }
    let (how, rest) = rest.split_last()?;
    Some((key_of(rest), format!("{how} {last}").to_lowercase()))
}

fn key_of(title: &[&str]) -> String {
    title.iter().flat_map(|w| w.chars()).filter(|c| *c != '\'').flat_map(char::to_lowercase).collect()
}

/// The words every name in the pack starts with (`isao bgm`, or the letters a seller puts before each, `RNR`), which are
/// no song's.
fn prefix(titles: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    loop {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        let after = |t: &&&str| t.split(' ').zip(&out).filter(|(a, b)| a == b).count() == out.len();
        for t in titles.iter().filter(after) {
            let mut rest = t.split(' ').skip(out.len());
            // A word the name is left with nothing but a number without is the song's.
            if let Some(w) = rest.next().filter(|_| rest.any(|w| w.chars().any(char::is_alphabetic))) {
                *counts.entry(w).or_default() += 1;
            }
        }
        let Some((w, n)) = counts.into_iter().max_by_key(|(_, n)| *n) else { return out };
        let letters = w.len() <= 4 && w.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        let shared = if letters { n >= 3 && n * 2 >= titles.len() } else { n >= 5 && n * 10 >= titles.len() * 9 };
        if !shared {
            return out;
        }
        out.push(w.to_owned());
    }
}

/// The songs of a pack whose files come in two parts or more (or in formats that need pairing).
pub(crate) fn find(sounds: &[Sound]) -> Vec<Found> {
    let mut groups: BTreeMap<String, Vec<(usize, Named)>> = BTreeMap::new();
    for (i, s) in sounds.iter().enumerate() {
        if let Some(n) = read(&s.path) {
            groups.entry(n.key.clone()).or_default().push((i, n));
        }
    }
    // A lone file that's an arrangement of another may be a version of it, if it sounds like it.
    let lone: Vec<(String, String, String)> = groups
        .iter()
        .filter(|(_, files)| files.len() == 1)
        .filter_map(|(key, files)| {
            let n = &files[0].1;
            arranged(&n.title).map(|(of, how)| (key.clone(), format!("{}{of}", n.album), how))
        })
        .filter(|(_, of, _)| groups.contains_key(of))
        .collect();
    for (key, of, how) in lone {
        let Some((i, mut n)) = groups.remove(&key).and_then(|mut f| f.pop()) else { continue };
        n.part.version = Some(n.part.version.take().map_or(how.clone(), |v| format!("{how}, {v}")));
        n.told = false;
        groups.entry(of).or_default().push((i, n));
    }
    let titles: BTreeMap<&str, &str> =
        groups.iter().map(|(k, files)| (k.as_str(), files[0].1.title.as_str())).collect();
    let prefix = prefix(&titles.into_values().collect::<Vec<_>>());
    let lengthy = sounds.iter().filter(|s| s.secs >= MUSIC_SECS).count();
    let guess = lengthy * LONG_ONE_IN >= sounds.len();
    let secs = |is: &dyn Fn(&Sound) -> bool| sounds.iter().filter(|s| is(s)).map(|s| s.secs).sum::<f64>();
    let of_music = secs(&|s| s.music && (guess || !s.guessed)) * 2.0 >= secs(&|_| true);
    let is_music = |s: &Sound| {
        if of_music { s.music || s.secs >= MUSIC_SECS } else { s.music && !s.guessed && s.secs >= SONG_SECS }
    };
    let mut songs: Vec<Found> = groups
        .into_iter()
        .filter(|(_, files)| files.len() > 1 && files.iter().any(|(i, _)| is_music(&sounds[*i])))
        .filter_map(|(key, files)| song(sounds, key, files))
        .collect();
    for s in &mut songs {
        let words: Vec<&str> = s.title.split(' ').collect();
        if words.len() > prefix.len() && words.iter().zip(&prefix).all(|(a, b)| a == b) {
            s.title = words[prefix.len()..].join(" ");
        }
    }
    songs
}

/// What a name can't say by itself, from the song's other files and how long they are.
fn compare(sounds: &[Sound], files: &mut [(usize, Named)]) {
    let is = |p: &Part, section: &str| p.section.as_deref() == Some(section);
    // Beside the loop itself, `Short Loop 1` and `Short Loop 2` are two short ones to choose from, not its next sections.
    // So are `Loop1` and `Loop2`, if they're that much shorter.
    let whole_loop = Part { section: Some("loop".to_owned()), ..Part::default() };
    let whole = files.iter().filter(|(_, n)| n.part == whole_loop).map(|(i, _)| sounds[*i].secs).reduce(f64::max);
    if let Some(whole) = whole {
        for (i, n) in files.iter_mut().filter(|(_, n)| is(&n.part, "loop")) {
            let short = (sounds[*i].secs < whole * SHORT).then(|| "short".to_owned());
            if let (Some(version), Some(number)) = (n.part.version.clone().or(short), n.part.number) {
                n.part = Part { version: Some(format!("{version} {number}")), number: None, ..n.part.clone() };
            }
        }
    }

    // An `END` as long as its loop isn't what's played after it, but the whole piece with an end to it.
    let loops: Vec<(Part, f64)> = files
        .iter()
        .filter(|(_, n)| is(&n.part, "loop"))
        .map(|(i, n)| (Part { section: None, ..n.part.clone() }, sounds[*i].secs))
        .collect();
    let wholes: BTreeSet<Part> =
        files.iter().filter(|(_, n)| n.part.section.is_none()).map(|(_, n)| n.part.clone()).collect();
    for (i, n) in files.iter_mut().filter(|(_, n)| is(&n.part, "ending")) {
        let whole = Part { section: None, ..n.part.clone() };
        // `60s`.
        let cut = whole.version.iter().flat_map(|v| v.split(", ")).find_map(|v| v.strip_suffix('s')?.parse().ok());
        let own = loops.iter().filter(|(p, _)| *p == whole).map(|(_, secs)| *secs).reduce(f64::max);
        let once = own.or(cut).or_else(|| loops.iter().map(|(_, secs)| *secs).reduce(f64::max));
        let through = once.is_some_and(|once| once >= LOOP_SECS && sounds[*i].secs >= once * PLAYED_THROUGH);
        if through && !wholes.contains(&whole) {
            n.part = whole;
        }
    }
}

/// The song these files are, all of one title.
fn song(sounds: &[Sound], key: String, mut files: Vec<(usize, Named)>) -> Option<Found> {
    // A word they all have (`Detroit Drums`) is the song's, not a part's.
    let shared = files[0].1.layers.clone();
    if !shared.is_empty() && files.iter().all(|(_, n)| n.layers == shared) {
        for (_, n) in &mut files {
            n.title = format!("{} {}", n.title, n.layer_words.join(" "));
            n.layers.clear();
        }
    }
    // Nor is it a version when they're all in `Instrumental HipHop`.
    let instrumental = |n: &Named| n.part.version.iter().flat_map(|v| v.split(", ")).any(|v| v == "instrumental");
    if files.iter().all(|(_, n)| instrumental(n)) {
        for (_, n) in &mut files {
            let left: Vec<&str> =
                n.part.version.iter().flat_map(|v| v.split(", ")).filter(|v| *v != "instrumental").collect();
            n.part.version = (!left.is_empty()).then(|| left.join(", "));
        }
    }
    let layers: BTreeSet<&str> = files.iter().flat_map(|(_, n)| n.layers.iter().copied()).collect();
    for (_, n) in &mut files {
        if n.layers.is_empty() {
            // The singer alone, beside the drums alone.
            if layers.len() >= 2 && n.part.version.as_deref() == Some("vocal") {
                (n.part.version, n.part.layer) = (None, Some("vocals".to_owned()));
            }
            continue;
        }
        let named = n.layers.join(", ");
        if layers.len() >= 2 {
            n.part.layer = Some(named);
        } else {
            n.part.version = Some(n.part.version.take().map_or(named.clone(), |v| format!("{v}, {named}")));
        }
    }
    compare(sounds, &mut files);
    files.sort_by(|(a, _), (b, _)| {
        (format_rank(&sounds[*a].ext), &sounds[*a].path).cmp(&(format_rank(&sounds[*b].ext), &sounds[*b].path))
    });

    // One recording in several formats is one part.
    let mut parts: Vec<(FoundPart, Named)> = Vec::new();
    let name = |at: usize| sounds[at].path.rsplit('/').next();
    for (at, n) in files {
        // The same file in another folder (a pack for two engines) is a copy, though what's written in it may differ.
        let again = |p: &FoundPart| name(p.at) == name(at) && (sounds[p.at].secs - sounds[at].secs).abs() < 0.15;
        if parts.iter().any(|(p, m)| m.part == n.part && again(p)) {
            continue;
        }
        let copy = parts.iter_mut().find(|(p, m)| {
            m.part == n.part
                && sounds[p.at].ext != sounds[at].ext
                && p.copies.iter().all(|c| sounds[*c].ext != sounds[at].ext)
                && (sounds[p.at].secs - sounds[at].secs).abs() < 0.15
        });
        match copy {
            Some((p, _)) => p.copies.push(at),
            None => parts.push((FoundPart { at, part: n.part.clone(), sure: n.told, copies: Vec::new() }, n)),
        }
    }

    // Stingers alone, or loops told apart only by number (each with its fast version, even), are sounds that go by one name
    // rather than a song's parts.
    let body = |p: &Part| !matches!(p.section.as_deref(), Some("stinger" | "transition" | "outro"));
    let unnumbered = |p: &Part| {
        let version = p.version.clone().filter(|v| v != "fast");
        Part { number: None, version, ..p.clone() }
    };
    let one = unnumbered(&parts[0].1.part);
    let series = parts.len() > 1
        && one.section.as_deref() != Some("part")
        && parts.iter().all(|(p, _)| p.part.number.is_some() && unnumbered(&p.part) == one);
    if series || !parts.iter().any(|(p, _)| body(&p.part)) {
        return None;
    }

    let (lead, _) = parts.iter().enumerate().max_by(|(_, (a, _)), (_, (b, _))| {
        (standing(&a.part).cmp(&standing(&b.part)))
            .then(sounds[a.at].secs.total_cmp(&sounds[b.at].secs))
            .then(b.at.cmp(&a.at))
    })?;
    let (mut first, named) = parts.remove(lead);
    first.sure = true;
    let whole = &sounds[first.at];
    let mut taken = BTreeSet::from([first.part.clone()]);
    for (p, _) in &mut parts {
        let s = &sounds[p.at];
        if p.part == Part::default() && s.secs < whole.secs * SHORT {
            p.part.version = Some("short".to_owned());
        }
        // Two files that say the same of themselves can't both be it on their word, nor can one at another tempo.
        // (A fast version is meant to be at another.)
        let fast = p.part.version.as_deref().is_some_and(|v| v.split(", ").any(|v| v == "fast"));
        p.sure &= taken.insert(p.part.clone()) && (fast || same_tempo(whole, s));
    }
    let mut parts: Vec<FoundPart> = parts.into_iter().map(|(p, _)| p).collect();
    parts.sort_by(|a, b| a.part.cmp(&b.part).then(sounds[a.at].path.cmp(&sounds[b.at].path)));
    parts.insert(0, first);
    (parts.len() > 1 || !parts[0].copies.is_empty()).then_some(Found { key, title: named.title, parts })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(path: &str) -> (String, String) {
        let n = read(path).unwrap();
        let p = n.part;
        let number = p.number.map(|n| n.to_string());
        let said: Vec<String> = [p.section, number, p.version].into_iter().flatten().collect();
        (n.title, said.join(" "))
    }

    #[test]
    fn names_say_the_song_and_the_part() {
        for (path, title, says) in [
            ("wav/14 Bravery.wav", "Bravery", ""),
            ("wav/17 Bravery_inst.wav", "Bravery", "instrumental"),
            ("60sec_loop/17 Bravery_inst_148bpm_64sec.wav", "Bravery", "loop instrumental, short"),
            ("shortloops/01 Pleiades Crusaders_136bpm_60sec.wav", "Pleiades Crusaders", "loop short"),
            ("60sec_wav/01 Ava Quartermain_48sec_bpm143.wav", "Ava Quartermain", "short"),
            ("ogg/02 LAZZULI LUVS_no vocal.ogg", "LAZZULI LUVS", "instrumental"),
            ("m4a/06 REVIVE LUVS(novocal).m4a", "REVIVE LUVS", "instrumental"),
            ("wav separated/02 REVIVE LUVS_loop03_44100.wav", "REVIVE LUVS", "loop 3"),
            ("RNR_Town_Atarah_FULL_Loop.wav", "RNR Town Atarah", "loop"),
            ("RNR_Town_Atarah_Lite_Loop.wav", "RNR Town Atarah", "loop lite"),
            ("RNR_Town_Atarah_FULL_End_Stinger.wav", "RNR Town Atarah", "outro"),
            ("PH_Amnesia_Stinger.wav", "PH Amnesia", "stinger"),
            ("KLL_Sweet_Ruby_noSFXnoPer_Loop.wav", "KLL Sweet Ruby", "loop no effects, no percussion"),
            ("RNR_Town_Atarah_60s_END.wav", "RNR Town Atarah", "ending 60s"),
            ("RNR_Town_Atarah_noMel_Loop.wav", "RNR Town Atarah", "loop no melody"),
            ("RNR_Town_Atarah_noEthnicMel_Loop.wav", "RNR Town Atarah", "loop no ethnic melody"),
            ("RNR_Town_Atarah_noVox_Loop.wav", "RNR Town Atarah", "loop instrumental"),
            ("CDA_Oriental_Fever_Short_Part_B_Loop.wav", "CDA Oriental Fever", "part 2 short"),
            ("CDA_Oriental_Fever_P1.wav", "CDA Oriental Fever", "part 1"),
            ("EA_Last_Bullet_MED_Loop.wav", "EA Last Bullet", "loop medium"),
            ("Music/WAV_FM_Playlist_Music_1_End.wav", "FM Playlist Music 1", "ending"),
            ("Boss_Loop_High_Intensity.ogg", "Boss", "loop high"),
            ("Boss with vocals.ogg", "Boss", "vocal"),
            ("30sec too late urban night.wav", "too late urban night", "short"),
            ("wav/14 Constructionwav.wav", "Construction", ""),
            ("06 Reminisce II.ogg", "Reminisce II", ""),
            ("Boss Theme/intro.wav", "Boss Theme", "intro"),
            ("Drive_Angry__looped_version_.wav", "Drive Angry", "loop"),
            ("MC01_01_-_Rabbit.wav", "Rabbit", ""),
            ("MC01_02_-_Rabbit__60s_.wav", "Rabbit", "60s"),
            ("MC01_05_-_Rabbit__Loop1_.wav", "Rabbit", "loop 1"),
            ("MC01_07_-_Rabbit__LoopFull_.wav", "Rabbit", "loop"),
            ("WN01_02_-_Dale_of_Cactus__60sec__edit_.wav", "Dale of Cactus", "60s"),
            ("WN01_09_-_Dale_of_Cactus__Full_Seamless_Loop_.wav", "Dale of Cactus", "loop"),
            ("LB01_05_-_I_G_L_O_O__B_60sec_.wav", "I G L O O", "60s b"),
            ("LB09_02_-_B_I_C_H_O__60sec_.wav", "B I C H O", "60s"),
            ("EA01_04_-_Saanjh__60sec_v_2__.wav", "Saanjh", "60s 2"),
            ("HH09_07_-_Porcelain_Heart__15sec_v2__.wav", "Porcelain Heart", "15s 2"),
            ("EA05_02_-_Shavasana__No_Flute__.wav", "Shavasana", "no flute"),
            ("EA05_03_-_Shavasana__Solo_Flute__.wav", "Shavasana", "solo flute"),
            ("CG05_02_-_Collect_Gems__Soft_Version_.wav", "Collect Gems", "low"),
        ] {
            assert_eq!(part(path), (title.to_owned(), says.to_owned()), "{path}");
        }
    }

    #[test]
    fn a_track_number_is_kept_as_written() {
        for (path, track) in [
            ("wav/07 Reminisce II.wav", Some("07")),
            ("wav/03 LUVS_instrument.wav", Some("03")),
            ("WAV_FM_Playlist_Music_1_Loop.wav", None),
            ("30sec too late urban night.wav", None),
            ("Boss Theme/01 drums.wav", None),
            ("1999.wav", None),
            ("MC01_05_-_Rabbit__Loop1_.wav", Some("MC01")),
        ] {
            assert_eq!(track_of(path).as_deref(), track, "{path}");
        }
    }

    fn sound(path: &str, secs: f64) -> Sound {
        let ext = path.rsplit('.').next().unwrap().to_owned();
        Sound { path: path.to_owned(), ext, secs, music: true, guessed: false, bpm: [None, None] }
    }

    fn found(sounds: &[Sound]) -> Vec<(String, Vec<String>)> {
        let list = |f: Found| {
            let parts = f.parts.iter().map(|p| format!("{}{}", sounds[p.at].path, if p.sure { "" } else { "?" }));
            (f.title.clone(), parts.collect())
        };
        find(sounds).into_iter().map(list).collect()
    }

    #[test]
    fn files_of_one_song_are_found_across_folders() {
        let sounds = [
            sound("wav/14 Bravery.wav", 228.6),
            sound("wav/17 Bravery_inst.wav", 229.0),
            sound("60sec_loop/14 Bravery_148bpm_64sec.wav", 64.9),
            sound("wav/06 Reminisce.wav", 170.9),
            sound("wav/07 Reminisce II.wav", 156.4),
        ];
        assert_eq!(
            found(&sounds),
            [(
                "Bravery".to_owned(),
                // Only its folder says the short one is a short one, so it has to sound like the song.
                vec![
                    "wav/14 Bravery.wav".to_owned(),
                    "wav/17 Bravery_inst.wav".to_owned(),
                    "60sec_loop/14 Bravery_148bpm_64sec.wav?".to_owned()
                ]
            )]
        );
    }

    #[test]
    fn an_album_with_numbered_songs_and_files_is_sorted_out() {
        let sounds = [
            sound("VG/VG09_01_-_Mushroom_Forest.wav", 139.9),
            sound("VG/VG09_02_-_Mushroom_Forest__60s_.wav", 60.0),
            sound("VG/VG09_05_-_Mushroom_Forest__Loop1_.wav", 23.2),
            sound("VG/VG09_09_-_Mushroom_Forest__LoopFull_.wav", 135.5),
            // Another recording, for another album.
            sound("FM/FM03_01_-_Mushroom_Forest.wav", 150.0),
            sound("FM/FM03_09_-_Mushroom_Forest__LoopFull_.wav", 135.5),
        ];
        let songs = find(&sounds);
        let said = |f: &Found| -> Vec<String> {
            f.parts.iter().map(|p| format!("{:?} {:?}", p.part.section, p.part.version)).collect()
        };
        assert_eq!(
            songs.iter().map(|s| (s.title.as_str(), s.parts.len())).collect::<Vec<_>>(),
            [("Mushroom Forest", 2), ("Mushroom Forest", 4)]
        );
        assert_eq!(
            said(&songs[1]),
            ["None None", "None Some(\"60s\")", "Some(\"loop\") None", "Some(\"loop\") Some(\"short 1\")"]
        );
    }

    #[test]
    fn a_folder_of_instrumentals_makes_none_of_them_a_version() {
        let hiphop = ["", "__60sec_", "__Full_Loop_"].map(|p| format!("Instrumental_HipHop/HH07_01_-_Toucans{p}.wav"));
        let songs = find(&hiphop.map(|p| sound(&p, 60.0)));
        let versions: Vec<Option<&str>> = songs[0].parts.iter().map(|p| p.part.version.as_deref()).collect();
        assert_eq!(versions, [None, Some("60s"), None]);
    }

    #[test]
    fn the_same_file_for_two_engines_is_one() {
        let jug = ["unreal/Jug_04.wav", "unity/Jug_04.wav"].map(|p| sound(p, 99.5));
        assert_eq!(find(&jug), []);
    }

    #[test]
    fn formats_named_differently_are_one_part() {
        let sounds = [
            sound("wav/02 LUVS.wav", 250.0),
            sound("wav/03 LUVS_instrument.wav", 250.0),
            sound("ogg/03 LUVS_no vocal.ogg", 250.0),
        ];
        let songs = find(&sounds);
        assert_eq!(songs[0].parts.len(), 2);
        assert_eq!(songs[0].parts[1].copies, [2]);
    }

    #[test]
    fn layers_are_layers_when_there_are_two() {
        let said = |paths: &[&str]| -> Vec<(Option<String>, Option<String>)> {
            let sounds: Vec<Sound> = paths.iter().map(|p| sound(p, 60.0)).collect();
            find(&sounds).remove(0).parts.into_iter().map(|p| (p.part.version, p.part.layer)).collect()
        };
        let some = |s: &str| Some(s.to_owned());
        assert_eq!(
            said(&["Cave.wav", "Cave_Drums.wav", "Cave_Bass.wav", "Cave_Vocals.wav"]),
            [(None, None), (None, some("bass")), (None, some("drums")), (None, some("vocals"))]
        );
        assert_eq!(said(&["Cave.wav", "Cave_Piano.wav"]), [(None, None), (some("piano"), None)]);
    }

    #[test]
    fn sounds_that_arent_music_and_lone_files_are_left_alone() {
        let engine = |p: &str| Sound { music: false, ..sound(p, 3.0) };
        assert_eq!(find(&[engine("engine_start.wav"), engine("engine_loop.wav"), engine("engine_end.wav")]), []);
        assert_eq!(find(&[sound("Cave_Loop.wav", 60.0), sound("Forest_Loop.wav", 60.0)]), []);
    }

    #[test]
    fn long_sound_effects_are_no_songs() {
        // Half an hour of effects, some long enough to be taken for music.
        let filed = |p: &str, secs: f64, music: bool, guessed: bool| Sound { music, guessed, ..sound(p, secs) };
        let effects = filed("Drill_Work.wav", 1800.0, false, false);
        let with = |pair: [Sound; 2]| found(&[pair[0].clone(), pair[1].clone(), effects.clone()]).len();
        assert_eq!(with(["Kettle_Long.wav", "Kettle_Short.wav"].map(|p| filed(p, 60.0, false, false))), 0);
        assert_eq!(with(["Rain.wav", "Rain_Hard.wav"].map(|p| filed(p, 60.0, true, true))), 0);
        assert_eq!(with(["Keys Jingle.wav", "Keys Jingle_Short.wav"].map(|p| filed(p, 3.0, true, false))), 0);
        assert_eq!(with(["Music/Cave_Loop.wav", "Music/Cave_Intro.wav"].map(|p| filed(p, 60.0, true, false))), 1);
        // Nor are they when a few long ones outlast many short ones.
        let mut steps: Vec<Sound> = (0..20).map(|n| filed(&format!("Step{n}.wav"), 1.0, false, false)).collect();
        steps.extend(["Rain.wav", "Rain_Hard.wav"].map(|p| filed(p, 60.0, true, true)));
        assert_eq!(found(&steps), []);
        // One of a pack of music is a song, filed as a voice or not.
        let vo = ["QD_Vo00.wav", "QD_Vo00_inst.wav"].map(|p| filed(p, 364.0, false, false));
        assert_eq!(found(&[vo[0].clone(), vo[1].clone(), filed("Prism.wav", 1800.0, true, true)]).len(), 1);
    }

    #[test]
    fn an_end_as_long_as_its_loop_is_the_whole_piece() {
        let said = |files: &[(&str, f64)]| -> Vec<String> {
            let sounds: Vec<Sound> = files.iter().map(|(p, secs)| sound(p, *secs)).collect();
            let say = |p: Part| {
                let number = p.number.map(|n| n.to_string());
                [p.section.or(Some("whole".to_owned())), number, p.version].into_iter().flatten().collect::<Vec<_>>()
            };
            find(&sounds).remove(0).parts.into_iter().map(|p| say(p.part).join(" ")).collect()
        };
        assert_eq!(
            said(&[("Sea_FULL_Loop.wav", 229.0), ("Sea_FULL_End.wav", 246.6), ("Sea_End_Stinger.wav", 17.6)]),
            ["whole", "loop", "outro"]
        );
        assert_eq!(said(&[("Cave_Loop.wav", 60.0), ("Cave_End.wav", 12.0)]), ["loop", "ending"]);
        assert_eq!(said(&[("Cave_Loop.wav", 4.0), ("Cave_End.wav", 6.0)]), ["loop", "ending"], "too short to tell");
        // Each against the loop of its own version, or the length it says.
        assert_eq!(
            said(&[("Inn_Loop.wav", 90.0), ("Inn_Lite_Loop.wav", 40.0), ("Inn_Lite_End.wav", 45.0)]),
            ["loop", "whole lite", "loop lite"]
        );
        assert_eq!(said(&[("Inn_Loop.wav", 120.0), ("Inn_60s_END.wav", 63.0)]), ["loop", "whole 60s"]);
        // In two formats, it's still one.
        assert_eq!(said(&[("Inn_Loop.wav", 90.0), ("Inn_End.wav", 99.0), ("Inn_End.ogg", 99.0)]), ["whole", "loop"]);
        // There's only one whole piece.
        assert_eq!(
            said(&[("Inn.wav", 99.0), ("Inn_Loop.wav", 90.0), ("Inn_End.wav", 95.0)]),
            ["whole", "ending", "loop"]
        );
    }

    #[test]
    fn numbered_short_loops_are_to_choose_from() {
        let said = |paths: &[&str]| -> Vec<(Option<u32>, Option<String>)> {
            let sounds: Vec<Sound> = paths.iter().map(|p| sound(p, 60.0)).collect();
            find(&sounds).remove(0).parts.into_iter().map(|p| (p.part.number, p.part.version)).collect()
        };
        let some = |s: &str| Some(s.to_owned());
        assert_eq!(
            said(&["Inn_Full_Loop.wav", "Inn_Short_Loop_1.wav", "Inn_Short_Loop_2.wav"]),
            [(None, None), (None, some("short 1")), (None, some("short 2"))]
        );
        assert_eq!(said(&["Inn.wav", "Inn_loop01.wav", "Inn_loop02.wav"])[1..], [(Some(1), None), (Some(2), None)]);
    }

    #[test]
    fn a_series_is_not_a_song() {
        assert_eq!(found(&[sound("Positive_Stinger_1.wav", 3.0), sound("Positive_Stinger_2.wav", 4.0)]), []);
        assert_eq!(found(&[sound("Battle_Loop_01.wav", 40.0), sound("Battle_Loop_02.wav", 50.0)]), []);
        let drums = ["Drums_Loop_1.wav", "Drums_Loop_2.wav", "Drums_Loop_2_fast_version.wav"];
        assert_eq!(found(&drums.map(|p| sound(p, 40.0))), []);
        assert_eq!(found(&[sound("Fever_Part_A.wav", 40.0), sound("Fever_Part_B.wav", 50.0)]).len(), 1);
        let detroit = [sound("Detroit Drums.wav", 200.0), sound("Detroit Drums_loop01.wav", 8.0)];
        assert_eq!(found(&detroit)[0].0, "Detroit Drums");
    }

    #[test]
    fn what_every_name_starts_with_is_no_songs() {
        let named = |names: &[&str]| -> Vec<String> {
            let both = |n: &&str| [sound(&format!("{n}_Loop.wav"), 60.0), sound(&format!("{n}_END.wav"), 62.0)];
            let sounds: Vec<Sound> = names.iter().flat_map(both).collect();
            found(&sounds).into_iter().map(|(t, _)| t).collect()
        };
        assert_eq!(named(&["RNR_Town", "RNR_Harbor", "RNR_Cave"]), ["Cave", "Harbor", "Town"]);
        assert_eq!(named(&["Battle_1", "Battle_2", "Battle_3", "Battle_4", "Battle_5"])[0], "Battle 1");
        assert_eq!(named(&["Dark Cave", "Dark Wood"]), ["Dark Cave", "Dark Wood"]);
    }

    #[test]
    fn an_arrangement_has_to_be_heard() {
        let sounds = [sound("high collar.wav", 100.0), sound("High Collar ACG ver.wav", 90.0)];
        let songs = find(&sounds);
        assert_eq!(songs[0].parts[1].part.version.as_deref(), Some("acg ver"));
        assert!(!songs[0].parts[1].sure);
    }

    #[test]
    fn another_tempo_has_to_be_heard() {
        let at = |p: &str, bpm: f64| Sound { bpm: [Some(bpm), None], ..sound(p, 60.0) };
        let sure = |a: f64, b: f64| find(&[at("Cave.wav", a), at("Cave_Inst.wav", b)])[0].parts[1].sure;
        assert!(sure(148.0, 74.0) && sure(176.0, 117.3));
        assert!(!sure(148.0, 131.0));
        assert!(find(&[at("Cave.wav", 120.0), at("Cave_Fast.wav", 135.0)])[0].parts[1].sure);
    }
}
