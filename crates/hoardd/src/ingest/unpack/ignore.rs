//! `.hoardignore`: files in a pack that Hoard leaves out, said by the pack itself. It's a text file anywhere in a
//! pack folder, one pattern a line, read the way Git reads a `.gitignore`, and it covers the folder it's in and
//! everything below. A watched folder can keep files there that something else needs (a game's own previews, build
//! output) without them turning up in the library: the files stay where they are, Hoard just doesn't index them.
//!
//! - A blank line, or one starting with `#`, says nothing.
//! - `*` stands for any run of characters but `/`, `?` for any one, and `**` for any run of folders.
//! - A pattern ending in `/` matches only folders (and so everything in them).
//! - A pattern with a `/` at its start or in its middle is from the `.hoardignore`'s folder; one without matches a
//!   file or folder of that name at any depth.
//! - `!` at the start brings back what an earlier line left out.
//! - Case is ignored, as most of the file systems packs come from ignore it.
//!
//! Lines are read in order, outer folders' files first, and the last one that matches a file decides.

use std::path::{Path, PathBuf};

/// The file's name.
pub(crate) const FILE: &str = ".hoardignore";

struct Rule {
    /// The folder of the `.hoardignore` it came from, relative to the pack ("" for the pack's own), with a
    /// trailing `/` when not empty.
    base: String,
    pattern: String,
    negate: bool,
    folders_only: bool,
}

/// The rules of every `.hoardignore` among a pack's files.
pub(super) struct Ignore {
    rules: Vec<Rule>,
}

impl Ignore {
    /// The rules of the `.hoardignore` files among `files` (paths under `root`).
    pub(super) fn read(root: &Path, files: &[PathBuf]) -> Self {
        let mut found: Vec<(String, &PathBuf)> = files
            .iter()
            .filter(|f| f.file_name().is_some_and(|n| n.eq_ignore_ascii_case(FILE)))
            .map(|f| (super::rel_of(root, f.parent().unwrap_or(root)), f))
            .collect();
        // Outer folders first, so a deeper file's lines come later and win.
        found.sort_by_key(|(base, _)| (base.matches('/').count() + usize::from(!base.is_empty()), base.clone()));
        let mut rules = Vec::new();
        for (base, file) in found {
            let Ok(text) = std::fs::read_to_string(file) else { continue };
            let base = if base.is_empty() { base } else { format!("{base}/") };
            rules.extend(parse(&text).map(|(pattern, negate, folders_only)| Rule {
                base: base.clone(),
                pattern,
                negate,
                folders_only,
            }));
        }
        Self { rules }
    }

    /// Whether the pack's file at `rel` is left out. The `.hoardignore` files themselves always are.
    pub(super) fn ignores(&self, rel: &str) -> bool {
        if rel.rsplit('/').next().is_some_and(|n| n.eq_ignore_ascii_case(FILE)) {
            return true;
        }
        let mut out = false;
        for r in &self.rules {
            let Some(rel) = strip_prefix_ci(rel, &r.base) else { continue };
            if matches_path(r, rel) {
                out = !r.negate;
            }
        }
        out
    }
}

/// Each line's pattern, as matched against a path from the file's folder, whether it's a `!` line, and whether it
/// matches folders only.
fn parse(text: &str) -> impl Iterator<Item = (String, bool, bool)> + '_ {
    text.lines().filter_map(|line| {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        let (negate, line) = line.strip_prefix('!').map_or((false, line), |l| (true, l));
        let (folders_only, line) = line.strip_suffix('/').map_or((false, line), |l| (true, l));
        let anchored = line.starts_with('/') || line.contains('/');
        let line = line.trim_start_matches('/');
        if line.is_empty() {
            return None;
        }
        let pattern = if anchored { line.to_owned() } else { format!("**/{line}") };
        Some((pattern, negate, folders_only))
    })
}

/// Whether the rule matches the file at `rel` or a folder it's in.
fn matches_path(r: &Rule, rel: &str) -> bool {
    let folders = rel.match_indices('/').map(|(i, _)| &rel[..i]);
    folders.into_iter().any(|f| wild(r.pattern.as_bytes(), f.as_bytes()))
        || (!r.folders_only && wild(r.pattern.as_bytes(), rel.as_bytes()))
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    (s.len() >= prefix.len() && s.is_char_boundary(prefix.len()) && s[..prefix.len()].eq_ignore_ascii_case(prefix))
        .then(|| &s[prefix.len()..])
}

/// Whether `s` matches the wildcard pattern `p` (see the module's docs).
fn wild(p: &[u8], s: &[u8]) -> bool {
    match p {
        [] => s.is_empty(),
        [b'*', b'*', b'/', rest @ ..] => {
            // No folders, or any number of them.
            wild(rest, s) || s.iter().enumerate().any(|(i, &c)| c == b'/' && wild(rest, &s[i + 1..]))
        }
        [b'*', b'*', rest @ ..] => (0..=s.len()).any(|i| wild(rest, &s[i..])),
        [b'*', rest @ ..] => {
            let run = s.iter().position(|&c| c == b'/').unwrap_or(s.len());
            (0..=run).any(|i| wild(rest, &s[i..]))
        }
        [b'?', rest @ ..] => s.first().is_some_and(|&c| c != b'/') && wild(rest, &s[1..]),
        [c, rest @ ..] => s.first().is_some_and(|d| d.eq_ignore_ascii_case(c)) && wild(rest, &s[1..]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(lines: &[(&str, &str)]) -> Ignore {
        let mut rules = Vec::new();
        for (base, text) in lines {
            let base = if base.is_empty() { String::new() } else { format!("{base}/") };
            rules.extend(parse(text).map(|(pattern, negate, folders_only)| Rule {
                base: base.clone(),
                pattern,
                negate,
                folders_only,
            }));
        }
        Ignore { rules }
    }

    #[test]
    fn a_folder_pattern_leaves_out_everything_in_it() {
        let i = rules(&[("", "# previews the game makes\napartment/views/\n")]);
        assert!(i.ignores("apartment/views/snack_wrapper_5.jpg"));
        assert!(i.ignores("Apartment/Views/deep/x.png"));
        assert!(!i.ignores("apartment/viewsets/x.png"));
        assert!(!i.ignores("other/apartment/views/x.png"), "a pattern with a slash is from the file's folder");
        assert!(i.ignores(".hoardignore"));
    }

    #[test]
    fn a_name_without_a_slash_matches_at_any_depth() {
        let i = rules(&[("", "views/\n*.tmp\nthumbs")]);
        assert!(i.ignores("a/b/views/x.jpg"));
        assert!(i.ignores("x.tmp") && i.ignores("a/x.tmp"));
        assert!(i.ignores("a/thumbs/x.png") && i.ignores("a/thumbs"));
        assert!(!i.ignores("a/views.jpg"), "views/ matches folders only");
    }

    #[test]
    fn wildcards_stay_in_their_folder_but_two_stars_cross_them() {
        let i = rules(&[("", "/renders/*.png\nbuild/**/*.log")]);
        assert!(i.ignores("renders/a.png"));
        assert!(!i.ignores("renders/sub/a.png"));
        assert!(i.ignores("build/a.log") && i.ignores("build/x/y/a.log"));
        assert!(!i.ignores("a.png"));
    }

    #[test]
    fn a_pack_is_listed_without_what_it_leaves_out() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("apartment/views")).unwrap();
        std::fs::write(
            root.join(FILE),
            "apartment/views/
",
        )
        .unwrap();
        std::fs::write(root.join("apartment/views/a.jpg"), b"x").unwrap();
        std::fs::write(root.join("apartment/b.glb"), b"x").unwrap();
        let rels: Vec<String> =
            super::super::listed(root).unwrap().iter().map(|f| super::super::rel_of(root, f)).collect();
        assert_eq!(rels, ["apartment/b.glb"]);
    }

    #[test]
    fn a_later_line_or_a_deeper_file_can_bring_one_back() {
        let i = rules(&[("", "*.jpg\n!keep.jpg"), ("art", "!*.jpg")]);
        assert!(i.ignores("a.jpg"));
        assert!(!i.ignores("x/keep.jpg"));
        assert!(!i.ignores("art/b.jpg"));
    }
}
