//! Running Unreal Editor on what can't be converted without it (`tools/unreal_export.py` is the part that runs in it):
//! the throwaway project it opens, and getting every export out of an editor that may crash. That's what each run should
//! export, what a run that died got done, and what to do about the file it died on.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// Where the script says what it did, once it's done.
pub const REPORT: &str = "hoard-export.json";
/// Where it says so as it goes.
pub const JOURNAL: &str = "hoard-journal.jsonl";

/// Whether the script exports assets of a class.
pub fn exports(class: &str) -> bool {
    matches!(class, "StaticMesh" | "SkeletalMesh" | "AnimSequence" | "Texture2D" | "TextureCube" | "SoundWave")
}

/// How the editor is started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Without a graphics card: quick to start, and enough for most exports.
    Plain,
    /// Able to render, off screen. Exporting a skeletal mesh, Unreal 5.8 always gets it ready for baking its materials, for
    /// which it has to have been set up for drawing, and crashes if it wasn't.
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

    pub fn flags(self) -> &'static [&'static str] {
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
pub enum End {
    /// The script got to its end (the editor may still have crashed closing down).
    Finished,
    Crashed,
    TimedOut,
    /// The script stopped early so that the editor starts again with its memory free.
    Paused,
}

/// The exports still to do. Each is tried in at most two modes, so this always comes to an end.
#[derive(Debug, Default)]
pub struct Plan {
    todo: Vec<Todo>,
    /// Packages the editor couldn't even get to, in either mode: nothing is known against them.
    pub stuck: usize,
}

impl Plan {
    pub fn new<'a>(packages: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Self {
        let todo = packages
            .into_iter()
            .map(|(package, class)| Todo { package: package.to_owned(), mode: Mode::first_for(class), last_try: false })
            .collect();
        Self { todo, stuck: 0 }
    }

    /// The next run: its mode, and what to export, in order.
    pub fn next(&self) -> Option<(Mode, Vec<String>)> {
        let mode = [Mode::Plain, Mode::Rendering].into_iter().find(|m| self.todo.iter().any(|t| t.mode == *m))?;
        Some((mode, self.todo.iter().filter(|t| t.mode == mode).map(|t| t.package.clone()).collect()))
    }

    /// Take in how a run went: what it `answered` (exported or not), and what it was `on` when it ended. Returns the
    /// package to give up on, if that was its last chance.
    pub fn ran(&mut self, mode: Mode, end: End, answered: &HashSet<String>, on: Option<&str>) -> Option<String> {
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
pub enum Entry {
    Started {
        package: String,
    },
    Exported {
        package: String,
        class: Option<String>,
        file: String,
        /// How many files, one for each channel, Unreal exported this sound as, if the script made one of them.
        joined: Option<u32>,
    },
    Failed {
        package: String,
        class: Option<String>,
        reason: Option<String>,
    },
    Skipped {
        package: String,
        class: Option<String>,
    },
    /// The editor's memory is filling up: the script stops here, with the rest still to do.
    Paused,
}

/// What became of one package, as [`REPORT`] lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub package: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// [`REPORT`] for several runs together.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub root: String,
    pub exported: Vec<Line>,
    pub skipped: Vec<Line>,
    pub failed: Vec<Line>,
}

impl Report {
    /// Take in a line of the journal. Returns the package it answers for, if it does.
    pub fn add(&mut self, entry: Entry) -> Option<String> {
        let (list, line) = match entry {
            Entry::Started { .. } | Entry::Paused => return None,
            Entry::Exported { package, class, file, .. } => {
                (&mut self.exported, Line { package, class, file: Some(file), reason: None })
            }
            Entry::Failed { package, class, reason } => (&mut self.failed, Line { package, class, file: None, reason }),
            Entry::Skipped { package, class } => (&mut self.skipped, Line { package, class, file: None, reason: None }),
        };
        let package = line.package.clone();
        list.push(line);
        Some(package)
    }
}

/// The script's journal, read as it's written.
#[derive(Debug)]
pub struct Journal {
    path: PathBuf,
    read: usize,
}

impl Journal {
    pub fn new(path: PathBuf) -> Self {
        Self { path, read: 0 }
    }

    /// The lines finished since the last call. One cut short (by a crash, or still being written) is left.
    pub fn news(&mut self) -> Result<Vec<Entry>> {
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

/// The `.uproject` that `project` names: a path to one, or the name of a project beside the engine (in the engine's
/// root, or a folder its `.uprojectdirs` files list), as Unreal's own command line takes it.
fn find_project(editor: &Path, project: &str) -> Result<PathBuf> {
    // Explorer's "Copy as path" puts quotes around it.
    let project = project.trim().trim_matches('"');
    let path = Path::new(project);
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("uproject")) {
        if !path.is_absolute() || !path.is_file() {
            bail!("Unreal project not found: {project} (give its full path)");
        }
        return Ok(path.to_owned());
    }
    if project.is_empty() || project.contains(['/', '\\', ':']) || project.starts_with('.') {
        bail!("Give the Unreal project's .uproject file, or just its name if it's beside the engine");
    }
    let root = editor
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "Engine"))
        .and_then(Path::parent)
        .context("Expected an editor inside an Unreal Engine directory")?;
    let mut dirs = vec![root.to_owned()];
    for entry in std::fs::read_dir(root)?.flatten() {
        if entry.path().extension().is_some_and(|e| e == "uprojectdirs") {
            let list = std::fs::read_to_string(entry.path())?;
            let lines = list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';'));
            dirs.extend(lines.map(|l| root.join(l)));
        }
    }
    dirs.iter()
        .map(|d| d.join(project).join(format!("{project}.uproject")))
        .find(|p| p.is_file())
        .with_context(|| format!("No Unreal project named {project} beside {}", root.join("Engine").display()))
}

/// The throwaway project's `.uproject`. An editor built for one project has only the plugins that project uses, so
/// given that project, its choices of plugins are taken over: others would stop the editor as it starts. Its own code
/// and plugins stay behind (optional plugins that aren't found are passed over), so nothing of the game runs.
pub fn descriptor(editor: &Path, project: Option<&str>) -> Result<serde_json::Value> {
    use serde_json::{Value, json};
    let mut plugins = Vec::new();
    let mut out = json!({ "FileVersion": 3, "EngineAssociation": "" });
    if let Some(project) = project {
        let path = find_project(editor, project)?;
        let text = std::fs::read_to_string(&path).with_context(|| format!("Can't read {}", path.display()))?;
        let theirs: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .with_context(|| format!("Can't read {} as an Unreal project", path.display()))?;
        if let Some(only_listed) = theirs.get("DisableEnginePluginsByDefault") {
            out["DisableEnginePluginsByDefault"] = only_listed.clone();
        }
        plugins = theirs.get("Plugins").and_then(Value::as_array).cloned().unwrap_or_default();
        plugins.retain(|p| p.get("Name").and_then(Value::as_str).is_some_and(|n| n != "PythonScriptPlugin"));
        for plugin in &mut plugins {
            if plugin.get("Enabled").and_then(Value::as_bool) == Some(true) {
                plugin["Optional"] = json!(true);
            }
        }
    }
    plugins.push(json!({ "Name": "PythonScriptPlugin", "Enabled": true }));
    out["Plugins"] = Value::Array(plugins);
    Ok(out)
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
    fn an_editor_started_again_for_its_memory_goes_on_with_the_rest() {
        let mut plan = Plan::new(PACK);
        let step = HashSet::from(["step".to_owned()]);
        assert_eq!(plan.ran(Mode::Plain, End::Paused, &step, None), None);
        assert_eq!(plan.next().unwrap(), (Mode::Plain, vec!["walk".into(), "jump".into()]));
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
        assert_eq!(
            journal.news().unwrap(),
            [Entry::Exported {
                package: "/Game/A".into(),
                class: Some("SoundWave".into()),
                file: "A.wav".into(),
                joined: None
            }]
        );
        assert_eq!(journal.news().unwrap(), []);
    }

    #[test]
    fn a_project_lends_its_plugins_but_not_its_code() {
        let root = tempfile::tempdir().unwrap();
        let editor = root.path().join("Engine/Binaries/Win64/UnrealEditor-Cmd.exe");
        let game = root.path().join("Games/Kart/Kart.uproject");
        std::fs::create_dir_all(editor.parent().unwrap()).unwrap();
        std::fs::create_dir_all(game.parent().unwrap()).unwrap();
        std::fs::write(root.path().join("Default.uprojectdirs"), "; where projects are\n./\nGames/\n").unwrap();
        std::fs::write(
            &game,
            "\u{feff}{ \"FileVersion\": 3, \"Modules\": [ { \"Name\": \"KartGame\" } ],
                \"DisableEnginePluginsByDefault\": true, \"AdditionalPluginDirectories\": [ \"../Shared\" ],
                \"Plugins\": [ { \"Name\": \"Water\", \"Enabled\": true, \"TargetAllowList\": [ \"Editor\" ] },
                    { \"Name\": \"ResonanceAudio\", \"Enabled\": false },
                    { \"Name\": \"PythonScriptPlugin\", \"Enabled\": false } ] }",
        )
        .unwrap();
        let quoted = format!("\"{}\"", game.display());
        for project in ["Kart", " Kart ", quoted.as_str()] {
            assert_eq!(
                descriptor(&editor, Some(project)).unwrap(),
                serde_json::json!({
                    "FileVersion": 3, "EngineAssociation": "", "DisableEnginePluginsByDefault": true,
                    "Plugins": [
                        { "Name": "Water", "Enabled": true, "TargetAllowList": ["Editor"], "Optional": true },
                        { "Name": "ResonanceAudio", "Enabled": false },
                        { "Name": "PythonScriptPlugin", "Enabled": true },
                    ],
                })
            );
        }
        for wrong in ["", "Boat", "../Kart", "Kart.uproject"] {
            assert!(descriptor(&editor, Some(wrong)).is_err(), "{wrong}");
        }
        let plain = descriptor(&editor, None).unwrap();
        assert_eq!(plain["Plugins"], serde_json::json!([{ "Name": "PythonScriptPlugin", "Enabled": true }]));
    }
}
