//! Getting every export out of an editor that may crash: what each run should export, what a run that died got done,
//! and what to do about the file it died on.

use std::collections::HashSet;
use std::path::PathBuf;

use anyhow::Result;
use serde::Deserialize;

/// How the editor is started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    /// Without a graphics card: quick to start, and enough for most exports.
    Plain,
    /// Able to render, off screen. Unreal 5.8 poses a skeletal mesh with the renderer to export it, and crashes without.
    Rendering,
}

impl Mode {
    fn first_for(class: Option<&str>) -> Self {
        if class == Some("SkeletalMesh") { Self::Rendering } else { Self::Plain }
    }

    fn other(self) -> Self {
        match self {
            Self::Plain => Self::Rendering,
            Self::Rendering => Self::Plain,
        }
    }

    pub(super) fn flags(self) -> &'static [&'static str] {
        match self {
            Self::Plain => &["-NullRHI"],
            Self::Rendering => &["-AllowCommandletRendering", "-RenderOffscreen"],
        }
    }
}

#[derive(Debug)]
struct Todo {
    package: String,
    mode: Mode,
    /// The other mode didn't work.
    last_try: bool,
}

/// How a run of the editor ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    /// The script got to its end (the editor may still have crashed closing down).
    Finished,
    Crashed,
    TimedOut,
}

/// The exports still to do. Each is tried in at most two modes, so this always comes to an end.
#[derive(Debug, Default)]
pub(super) struct Plan {
    todo: Vec<Todo>,
    /// Packages the editor couldn't even get to, in either mode: nothing is known against them.
    pub(super) stuck: usize,
}

impl Plan {
    pub(super) fn new<'a>(packages: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Self {
        let todo = packages
            .into_iter()
            .map(|(package, class)| Todo { package: package.to_owned(), mode: Mode::first_for(class), last_try: false })
            .collect();
        Self { todo, stuck: 0 }
    }

    /// The next run: its mode, and what to export, in order.
    pub(super) fn next(&self) -> Option<(Mode, Vec<String>)> {
        let mode = [Mode::Plain, Mode::Rendering].into_iter().find(|m| self.todo.iter().any(|t| t.mode == *m))?;
        Some((mode, self.todo.iter().filter(|t| t.mode == mode).map(|t| t.package.clone()).collect()))
    }

    /// Take in how a run went: what it `answered` (exported or not), and what it was `on` when it ended. Returns the
    /// package to give up on, if that was its last chance.
    pub(super) fn ran(&mut self, mode: Mode, end: End, answered: &HashSet<String>, on: Option<&str>) -> Option<String> {
        self.todo.retain(|t| !answered.contains(&t.package));
        if end == End::Finished {
            self.todo.retain(|t| t.mode != mode);
            return None;
        }
        let on = on.and_then(|p| self.todo.iter().position(|t| t.mode == mode && t.package == p));
        match on {
            // Time ran out on a run that was getting somewhere, which says nothing about this one: it goes first next.
            Some(at) if end == End::TimedOut && !answered.is_empty() => {
                let todo = self.todo.remove(at);
                self.todo.insert(0, todo);
                None
            }
            Some(at) if self.todo[at].last_try => Some(self.todo.remove(at).package),
            Some(at) => {
                self.todo[at].mode = mode.other();
                self.todo[at].last_try = true;
                None
            }
            None if !answered.is_empty() => None,
            // The editor doesn't start in this mode.
            None => {
                let before = self.todo.len();
                self.todo.retain(|t| t.mode != mode || !t.last_try);
                self.stuck += before - self.todo.len();
                for t in self.todo.iter_mut().filter(|t| t.mode == mode) {
                    t.mode = mode.other();
                    t.last_try = true;
                }
                None
            }
        }
    }
}

/// A line of the script's journal.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "event", rename_all = "lowercase")]
pub(super) enum Entry {
    Started { package: String },
    Exported { package: String, file: String },
    Failed { package: String },
    Skipped { package: String },
}

/// The script's journal, read as it's written.
#[derive(Debug)]
pub(super) struct Journal {
    path: PathBuf,
    read: usize,
}

impl Journal {
    pub(super) fn new(path: PathBuf) -> Self {
        Self { path, read: 0 }
    }

    /// The lines finished since the last call. One cut short (by a crash, or still being written) is left.
    pub(super) fn news(&mut self) -> Result<Vec<Entry>> {
        let bytes = match std::fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        let bytes = bytes.get(self.read..).unwrap_or_default();
        let whole = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        self.read += whole;
        let lines = bytes[..whole].split(|b| *b == b'\n').filter(|l| !l.trim_ascii().is_empty());
        Ok(lines.map(serde_json::from_slice).collect::<Result<_, _>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run a plan on a pretend editor that crashes on some packages in some modes. Returns what was exported, what was
    /// given up on and how many runs it took.
    fn export(plan: &mut Plan, crashes: impl Fn(Mode, &str) -> bool) -> (Vec<String>, Vec<String>, usize) {
        let (mut exported, mut gave_up, mut runs) = (Vec::new(), Vec::new(), 0);
        while let Some((mode, packages)) = plan.next() {
            runs += 1;
            assert!(runs < 50, "no end to it");
            let on = packages.iter().position(|p| crashes(mode, p));
            let answered: HashSet<String> = packages[..on.unwrap_or(packages.len())].iter().cloned().collect();
            exported.extend(packages[..on.unwrap_or(packages.len())].iter().cloned());
            let end = if on.is_some() { End::Crashed } else { End::Finished };
            gave_up.extend(plan.ran(mode, end, &answered, on.map(|i| packages[i].as_str())));
        }
        (exported, gave_up, runs)
    }

    const PACK: [(&str, Option<&str>); 4] = [
        ("step", Some("SoundWave")),
        ("manny", Some("SkeletalMesh")),
        ("walk", Some("AnimSequence")),
        ("jump", Some("SoundWave")),
    ];

    #[test]
    fn skeletal_meshes_get_a_run_that_can_render() {
        let mut plan = Plan::new(PACK);
        assert_eq!(plan.next().unwrap(), (Mode::Plain, vec!["step".into(), "walk".into(), "jump".into()]));
        let (exported, gave_up, runs) = export(&mut plan, |mode, p| mode == Mode::Plain && p == "manny");
        assert_eq!(exported, ["step", "walk", "jump", "manny"]);
        assert_eq!((gave_up.len(), runs), (0, 2));
    }

    #[test]
    fn a_file_that_crashes_the_editor_both_ways_is_given_up_and_the_rest_go_on() {
        let (mut exported, gave_up, _) = export(&mut Plan::new(PACK), |_, p| p == "walk");
        exported.sort();
        assert_eq!(exported, ["jump", "manny", "step"]);
        assert_eq!(gave_up, ["walk"]);
    }

    #[test]
    fn an_editor_that_will_not_start_blames_no_file() {
        let nothing = HashSet::new();
        let mut plan = Plan::new(PACK);
        // No graphics card: the mesh is tried without.
        plan.ran(Mode::Rendering, End::Crashed, &nothing, None);
        assert_eq!(plan.next().unwrap().1.len(), 4);
        // Not without one either: the rest are tried with, and then it's over.
        assert_eq!(plan.ran(Mode::Plain, End::Crashed, &nothing, None), None);
        assert_eq!(plan.stuck, 1);
        assert_eq!(plan.next().unwrap().0, Mode::Rendering);
        assert_eq!(plan.ran(Mode::Rendering, End::Crashed, &nothing, None), None);
        assert_eq!((plan.stuck, plan.next()), (4, None));
    }

    #[test]
    fn running_out_of_time_only_counts_against_a_file_that_had_all_of_it() {
        let mut plan = Plan::new(PACK);
        let step = HashSet::from(["step".to_owned()]);
        plan.ran(Mode::Plain, End::TimedOut, &step, Some("jump"));
        assert_eq!(plan.next().unwrap(), (Mode::Plain, vec!["jump".into(), "walk".into()]));
        plan.ran(Mode::Plain, End::TimedOut, &HashSet::new(), Some("jump"));
        assert_eq!(plan.next().unwrap(), (Mode::Plain, vec!["walk".into()]));
    }

    #[test]
    fn a_journal_is_read_as_it_grows_and_a_cut_off_line_is_left() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("journal");
        let mut journal = Journal::new(path.clone());
        assert_eq!(journal.news().unwrap(), []);
        let first = "{\"event\": \"started\", \"package\": \"/Game/A\"}\r\n{\"event\": \"exported\", \"pack";
        std::fs::write(&path, first).unwrap();
        assert_eq!(journal.news().unwrap(), [Entry::Started { package: "/Game/A".into() }]);
        std::fs::write(&path, format!("{first}age\": \"/Game/A\", \"class\": \"SoundWave\", \"file\": \"A.wav\"}}\n"))
            .unwrap();
        assert_eq!(journal.news().unwrap(), [Entry::Exported { package: "/Game/A".into(), file: "A.wav".into() }]);
        assert_eq!(journal.news().unwrap(), []);
    }
}
