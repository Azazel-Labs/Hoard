//! Which songs a pack has: what the names say, what people said, and what listening found, put together.

use std::collections::{BTreeMap, HashMap};

use super::align::Fit;
use super::names::{self, Part, SECTION_NAMES, Sound};

/// A sound of the pack.
#[derive(Debug, Clone)]
pub(super) struct Row {
    pub(super) id: String,
    pub(super) hash: String,
    pub(super) sound: Sound,
}

/// What a person said of a file: the song it's in (none: it's in no song), and which part it is if they said.
#[derive(Debug, Clone, Default)]
pub(super) struct Choice {
    pub(super) key: Option<String>,
    pub(super) part: Option<Part>,
}

/// The recordings compared, by hash, the song's lead first: where the part fits, if it can be heard at all.
pub(super) type Known = HashMap<(String, String), Option<Fit>>;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Member {
    /// Into the rows.
    pub(super) at: usize,
    pub(super) part: Part,
    /// Where it fits in the lead, when it's surely the same recording.
    pub(super) fit: Option<Fit>,
    pub(super) by_hand: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Song {
    pub(super) key: String,
    pub(super) title: String,
    /// The lead first.
    pub(super) members: Vec<Member>,
}

/// Everything there is to say of a pack's songs. Files are given by where they are in the rows.
#[derive(Debug, Default)]
pub(super) struct Plan {
    pub(super) songs: Vec<Song>,
    /// The lead, a file that may go with it, and the part it would be.
    pub(super) suggestions: Vec<(usize, usize, Part)>,
    /// A file, and the same recording in another format.
    pub(super) copies: Vec<(usize, usize)>,
    /// The lead and a file to compare with it.
    pub(super) missing: Vec<(usize, usize)>,
}

#[derive(Default)]
struct Group {
    title: Option<String>,
    members: Vec<Member>,
    /// Files whose names alone don't settle it.
    unsure: Vec<(usize, Part)>,
}

pub(super) fn plan(rows: &[Row], choices: &HashMap<String, Choice>, known: &Known) -> Plan {
    let mut plan = Plan::default();
    let chosen = |at: usize| choices.get(&rows[at].id);
    let usable: Vec<usize> =
        (0..rows.len()).filter(|&i| rows[i].sound.secs > 0.0 && chosen(i).is_none_or(|c| c.key.is_some())).collect();
    let sounds: Vec<Sound> = usable.iter().map(|&i| rows[i].sound.clone()).collect();

    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    for f in names::find(&sounds) {
        let group = groups.entry(f.key.clone()).or_default();
        group.title = Some(f.title);
        for (n, p) in f.parts.into_iter().enumerate() {
            let at = usable[p.at];
            plan.copies.extend(p.copies.iter().map(|c| (at, usable[*c])));
            match chosen(at) {
                // Put in another song by hand.
                Some(c) if c.key.as_ref() != Some(&f.key) => {}
                Some(c) => {
                    let part = c.part.clone().unwrap_or(p.part);
                    group.members.push(Member { at, part, fit: None, by_hand: true });
                }
                None if p.sure || n == 0 => group.members.push(Member { at, part: p.part, fit: None, by_hand: false }),
                None => group.unsure.push((at, p.part)),
            }
        }
    }
    for (at, row) in rows.iter().enumerate() {
        let Some(Choice { key: Some(key), part }) = chosen(at) else { continue };
        let group = groups.entry(key.clone()).or_default();
        if !group.members.iter().any(|m| m.at == at) {
            let part = part.clone().unwrap_or_else(|| names::part_of(&row.sound.path));
            group.members.push(Member { at, part, fit: None, by_hand: true });
        }
    }
    for (key, group) in groups {
        settle(rows, known, key, group, &mut plan);
    }
    plan
}

/// Which of a group's files are its song's, once they've been listened to.
fn settle(rows: &[Row], known: &Known, key: String, group: Group, plan: &mut Plan) {
    let Group { title, mut members, unsure } = group;
    let secs = |at: usize| rows[at].sound.secs;
    let lead = members.iter().enumerate().max_by(|(_, a), (_, b)| {
        (names::standing(&a.part).cmp(&names::standing(&b.part)))
            .then(secs(a.at).total_cmp(&secs(b.at)))
            .then(b.at.cmp(&a.at))
    });
    let Some((i, _)) = lead else { return };
    let lead = members.remove(i);
    let mut hashes = vec![rows[lead.at].hash.as_str()];
    let mut kept: Vec<Member> = Vec::new();
    let fit = |at: usize| known.get(&(rows[lead.at].hash.clone(), rows[at].hash.clone()));
    for mut m in members {
        // The same file twice in a pack is a copy of a part, not one more.
        if hashes.contains(&rows[m.at].hash.as_str()) && !m.by_hand {
            continue;
        }
        hashes.push(&rows[m.at].hash);
        match fit(m.at) {
            Some(f) => m.fit = f.filter(Fit::sure),
            None => plan.missing.push((lead.at, m.at)),
        }
        kept.push(m);
    }
    for (at, part) in unsure {
        if hashes.contains(&rows[at].hash.as_str()) {
            continue;
        }
        match fit(at) {
            None => plan.missing.push((lead.at, at)),
            Some(Some(f)) if f.sure() => {
                // The same recording, saved twice.
                if part == lead.part && f.score > 0.9 && (secs(at) - secs(lead.at)).abs() < 0.15 {
                    continue;
                }
                hashes.push(&rows[at].hash);
                kept.push(Member { at, part, fit: Some(*f), by_hand: false });
            }
            Some(_) => plan.suggestions.push((lead.at, at, part)),
        }
    }
    if kept.is_empty() {
        return;
    }
    // The whole song and its versions, then its sections as they play, then its layers.
    kept.sort_by_cached_key(|m| {
        let p = &m.part;
        let section = p.section.as_deref().map(|s| SECTION_NAMES.iter().position(|n| *n == s).unwrap_or(usize::MAX));
        (p.layer.clone(), section, p.number, p.version.clone(), rows[m.at].sound.path.clone())
    });
    let title = title
        .or_else(|| names::title_of(&rows[lead.at].sound.path).map(|(_, title)| title))
        .unwrap_or_else(|| rows[lead.at].sound.path.clone());
    let mut letters = title.chars();
    let mut title = letters.next().map_or_else(String::new, |c| c.to_uppercase().chain(letters).collect());
    if let Some(track) = names::track_of(&rows[lead.at].sound.path) {
        title = format!("{track} {title}");
    }
    plan.songs.push(Song { key, title, members: std::iter::once(lead).chain(kept).collect() });
}
