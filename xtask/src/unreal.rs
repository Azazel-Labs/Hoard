//! `cargo xtask unreal-export`: a pack's Content folder, exported to plain files by a local Unreal Editor.
//!
//! Like `hoard unreal-worker`, it starts the editor once for what can do without a graphics card and once for what can't,
//! and again for the rest whenever it crashes (see [`hoard_unreal::editor`]).

use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use hoard_unreal::editor::{self, End, Entry, JOURNAL, Journal, Mode, Plan, REPORT, Report};

use crate::{cargo, root, run};

#[derive(Debug, clap::Args)]
pub(crate) struct ExportArgs {
    /// The pack's Content folder (or a folder containing it), e.g. a Fab download or a project's Content/<Pack>.
    content: PathBuf,
    /// Where the exported files go (default: target/unreal-export/<name>).
    #[arg(long)]
    out: Option<PathBuf>,
    /// Unreal's command-line editor (`UnrealEditor-Cmd`). Defaults to `$UNREAL_EDITOR`.
    #[arg(long, env = "UNREAL_EDITOR")]
    editor: PathBuf,
    /// The project the editor was built for, if it was built for one: its `.uproject`, or its name when it's beside the
    /// engine. The plugins it uses are loaded; the project itself isn't opened.
    #[arg(long)]
    project: Option<String>,
    /// Upload the result to the Hoard server afterwards (uses `hoard upload`).
    #[arg(long)]
    upload: bool,
}

/// Wrap a pack's Content folder in a throwaway project and run `tools/unreal_export.py` in the headless editor.
pub(crate) fn export(args: &ExportArgs) -> Result<()> {
    let root = root();
    // Accept either `.../Content` or a folder that contains one.
    let content = if args.content.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Content")) {
        args.content.clone()
    } else if args.content.join("Content").is_dir() {
        args.content.join("Content")
    } else {
        args.content.clone()
    };
    anyhow::ensure!(content.is_dir(), "{} isn't a folder", content.display());
    let name = content
        .parent()
        .and_then(Path::file_name)
        .or_else(|| content.file_name())
        .map_or_else(|| "pack".to_owned(), |n| n.to_string_lossy().into_owned());
    let descriptor = editor::descriptor(&args.editor, args.project.as_deref())?;
    let mut report = Report { root: "/Game".to_owned(), ..Report::default() };
    let packages = packages(&content, &mut report)?;
    anyhow::ensure!(!packages.is_empty(), "nothing in {} is of a kind Unreal Editor exports", content.display());

    let work = root.join("target/unreal-export/project");
    // The editor has a working folder of its own, so it's given whole paths.
    let out = std::path::absolute(args.out.clone().unwrap_or_else(|| root.join("target/unreal-export").join(&name)))?;
    if work.exists() {
        std::fs::remove_dir_all(&work)?;
    }
    std::fs::create_dir_all(&work)?;
    // The editor needs a project; packages mount under /Game from its Content folder.
    let project = work.join("HoardExport.uproject");
    std::fs::write(&project, descriptor.to_string())?;
    eprintln!("Copying {} into a temporary project…", content.display());
    copy_dir(&content, &work.join("Content"))?;
    std::fs::create_dir_all(&out)?;

    let mut plan = Plan::new(packages.iter().map(|(p, class)| (p.as_str(), class.as_deref())));
    let only = work.join("only.txt");
    let ran = run_all(&mut plan, &out, &mut report, |mode, packages| {
        std::fs::write(&only, packages.join("\n") + "\n")?;
        let mut cmd = Command::new(&args.editor);
        cmd.arg(&project)
            .args(["-run=pythonscript", "-unattended", "-nosplash", "-nop4", "-stdout"])
            .args(mode.flags())
            // Script arguments go through the environment: paths with spaces survive Unreal's command-line parsing.
            .env("HOARD_EXPORT_ROOT", "/Game")
            .env("HOARD_EXPORT_OUT", &out)
            .env("HOARD_EXPORT_ONLY", &only)
            .stdin(Stdio::null());
        script_arg(&mut cmd, &root.join("tools/unreal_export.py"));
        let mut child = cmd.spawn().with_context(|| format!("couldn't start {}", args.editor.display()))?;
        // Its exit code says little: it's often 1 after a good run.
        Ok(move || Ok(child.try_wait()?.is_some()))
    });
    // Whatever stopped it, what was exported stands.
    let path = out.join(REPORT);
    std::fs::write(&path, serde_json::to_vec_pretty(&report)?)?;
    ran?;
    println!(
        "Exported {} to {}, skipped {}, failed {} (see {REPORT})",
        report.exported.len(),
        out.display(),
        report.skipped.len(),
        report.failed.len()
    );
    for f in &report.failed {
        println!("  failed: {} ({})", f.package, f.reason.as_deref().unwrap_or("the editor couldn't export it"));
    }
    if args.upload {
        run(
            cargo().current_dir(&root).args(["run", "-q", "-p", "hoard", "--", "upload", "--name", &name]).arg(&out),
            "hoard upload",
        )?;
    }
    Ok(())
}

/// The packages under a Content folder for the editor to export, by the names it has for them, with their classes. Those
/// of a kind it doesn't export are put down as skipped. One that can't be read here is left to the editor.
fn packages(content: &Path, report: &mut Report) -> Result<Vec<(String, Option<String>)>> {
    let mut out = Vec::new();
    let mut dirs = vec![content.to_owned()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).with_context(|| format!("read {}", dir.display()))? {
            let path = entry?.path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("uasset") || e.eq_ignore_ascii_case("umap")) {
                continue;
            }
            let rel = path.strip_prefix(content)?.with_extension("");
            let parts: Vec<_> = rel.iter().map(OsStr::to_string_lossy).collect();
            let package = format!("/Game/{}", parts.join("/"));
            let class = hoard_unreal::read(&path).ok().and_then(|p| p.class);
            if class.as_deref().is_none_or(editor::exports) {
                out.push((package, class));
            } else {
                report.add(Entry::Skipped { package, class });
            }
        }
    }
    out.sort();
    report.skipped.sort_by(|a, b| a.package.cmp(&b.package));
    Ok(out)
}

/// Run the editor until everything in `plan` is exported or given up on. `start` starts it on some packages, and returns
/// what says whether it has ended.
fn run_all<E: FnMut() -> Result<bool>>(
    plan: &mut Plan,
    out: &Path,
    report: &mut Report,
    mut start: impl FnMut(Mode, &[String]) -> Result<E>,
) -> Result<()> {
    while let Some((mode, packages)) = plan.next() {
        let with = if mode == Mode::Rendering { " with rendering on" } else { "" };
        eprintln!("» Unreal Editor{with}: {} package(s)", packages.len());
        // What an earlier run left would be taken for this one's.
        for file in [REPORT, JOURNAL] {
            remove(&out.join(file))?;
        }
        let mut journal = Journal::new(out.join(JOURNAL));
        let (mut answered, mut on, mut paused) = (HashSet::new(), None, false);
        let mut ended = start(mode, &packages)?;
        loop {
            // Asked first, so that nothing written before it ended is missed.
            let done = ended()?;
            for entry in journal.news()? {
                on = match &entry {
                    Entry::Started { package } => Some(package.clone()),
                    _ => None,
                };
                paused |= entry == Entry::Paused;
                answered.extend(report.add(entry));
            }
            if done {
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        let end = match (out.join(REPORT).is_file(), paused) {
            (true, _) => End::Finished,
            (false, true) => End::Paused,
            (false, false) => End::Crashed,
        };
        if end == End::Crashed {
            eprintln!("The editor crashed{}", on.as_ref().map_or_else(String::new, |p| format!(" exporting {p}")));
            if let Some(package) = &on {
                remove_partial(out, package)?;
            }
        }
        if let Some(package) = plan.ran(mode, end, &answered, on.as_deref()) {
            report.add(Entry::Failed { package, class: None, reason: Some("Unreal Editor crashed on it".to_owned()) });
        }
    }
    remove(&out.join(JOURNAL))?;
    if plan.stuck > 0 {
        bail!("the editor didn't get to {} package(s); check its log above", plan.stuck);
    }
    Ok(())
}

/// Delete what was written of a package the editor crashed on: it may be cut short.
fn remove_partial(out: &Path, package: &str) -> Result<()> {
    let rel = package.strip_prefix("/Game/").unwrap_or(package);
    for ext in ["fbx", "obj", "png", "exr", "tga", "hdr", "wav"] {
        remove(&out.join(format!("{rel}.{ext}")))?;
    }
    Ok(())
}

/// Delete a file, if it's there.
fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("couldn't delete {}", path.display()))
        }
        _ => Ok(()),
    }
}

/// `-script="<path>"`, quoted the way Unreal's parser expects on each platform.
#[cfg(windows)]
fn script_arg(cmd: &mut Command, script: &Path) {
    use std::os::windows::process::CommandExt as _;
    // Windows hands Unreal the raw command line, so the quotes must be literal.
    cmd.raw_arg(format!("-script=\"{}\"", script.display()));
}

/// `-script="<path>"`, quoted the way Unreal's parser expects on each platform.
#[cfg(not(windows))]
fn script_arg(cmd: &mut Command, script: &Path) {
    // Unix launchers rebuild the command line from argv and quote values with spaces themselves.
    cmd.arg(format!("-script={}", script.display()));
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), &dest)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pretend editor that writes what the script would, and crashes on `walk` whatever it's started with.
    #[test]
    fn a_crash_costs_only_the_file_it_was_on() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path();
        // Left by an export before this one.
        std::fs::write(out.join(REPORT), "{}").unwrap();
        std::fs::write(out.join(JOURNAL), "{\"event\": \"exported\", \"package\": \"/Game/walk\", \"file\": \"x\"}\n")
            .unwrap();
        let pack = [
            ("/Game/step", Some("SoundWave")),
            ("/Game/walk", Some("AnimSequence")),
            ("/Game/jump", Some("SoundWave")),
            ("/Game/manny", Some("SkeletalMesh")),
        ];
        let mut runs = Vec::new();
        let mut report = Report::default();
        run_all(&mut Plan::new(pack), out, &mut report, |mode, packages| {
            runs.push((mode, packages.to_vec()));
            let mut journal = Vec::new();
            let mut crashed = false;
            for p in packages {
                journal.push(format!("{{\"event\": \"started\", \"package\": \"{p}\"}}\n"));
                let file = format!("{}.fbx", p.strip_prefix("/Game/").unwrap());
                std::fs::write(out.join(&file), "x")?;
                crashed = p == "/Game/walk";
                if crashed {
                    break;
                }
                journal.push(format!("{{\"event\": \"exported\", \"package\": \"{p}\", \"file\": \"{file}\"}}\n"));
            }
            std::fs::write(out.join(JOURNAL), journal.concat())?;
            if !crashed {
                std::fs::write(out.join(REPORT), "{}")?;
            }
            Ok(|| Ok(true))
        })
        .unwrap();
        let names = |p: &[&str]| p.iter().map(|p| format!("/Game/{p}")).collect::<Vec<_>>();
        assert_eq!(runs[0], (Mode::Plain, names(&["step", "walk", "jump"])));
        assert_eq!(runs[1], (Mode::Plain, names(&["jump"])));
        assert_eq!(runs[2], (Mode::Rendering, names(&["walk", "manny"])));
        assert_eq!(runs[3], (Mode::Rendering, names(&["manny"])));
        assert_eq!(runs.len(), 4);
        let exported: Vec<_> = report.exported.iter().map(|l| l.package.clone()).collect();
        assert_eq!(exported, names(&["step", "jump", "manny"]));
        assert_eq!(report.failed.len(), 1);
        assert_eq!(report.failed[0].package, "/Game/walk");
        assert!(!out.join("walk.fbx").exists(), "cut short");
        assert!(out.join("step.fbx").exists() && !out.join(JOURNAL).exists());
    }

    #[test]
    fn an_editor_that_will_not_start_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let mut report = Report::default();
        let mut plan = Plan::new([("/Game/step", Some("SoundWave"))]);
        let ran = run_all(&mut plan, dir.path(), &mut report, |_, _| Ok(|| Ok(true)));
        assert!(ran.unwrap_err().to_string().contains("1 package(s)"));
        assert!(report.failed.is_empty(), "no file is to blame");
    }

    #[test]
    fn packages_are_named_as_the_editor_names_them() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("Kit/Meshes")).unwrap();
        for file in ["Kit/Meshes/SM_Rock.uasset", "Kit/Meshes/SM_Rock.ubulk", "Kit/readme.txt"] {
            std::fs::write(dir.path().join(file), "not really").unwrap();
        }
        let mut report = Report::default();
        assert_eq!(packages(dir.path(), &mut report).unwrap(), [("/Game/Kit/Meshes/SM_Rock".to_owned(), None)]);
    }
}
