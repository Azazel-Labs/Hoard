# Hoard project guidance

## Point out what's new

When a release brings something a person would notice and want to try (a feature, a new kind of file read, a
setting, a new place in the portal), add it to the "New in Hoard" list, `NEWS` in
[web/src/news.ts](web/src/news.ts), in the same change:

- Newest first. `id` is short, lowercase and never reused. `date` is the day it ships. `need` is the role that can use
  it, if any, and `where` is the page it lives on, which gets the gold pip.
- Its `news-<id>-title` and `news-<id>-body` go into all 31 catalogs (`cargo xtask translations review`).
- Keep one current announcement per feature. When a followup expands or changes an announced feature, remove
  the superseded entries and describe the combined capability in its replacement (for example, replace Fab-only
  importing with one announcement covering all supported stores). Use a fresh ID and ship date for a meaningful
  followup so people who saw the earlier entry can discover it; keep the latest ID/date for wording corrections
  or consolidation alone. Remove the superseded translation keys and review their removal in every catalog.
- Leave out fixes, speedups, memory savings and refactors that change nothing a person does.
- Drop entries from the end once they're well past `NEW_FOR_DAYS`.

Why: the list is the only place people learn what a release added. Features shipped without an entry, such as Hoard
reading Collada and VRM itself, went unnoticed.

## Visual output needs a human look before it's done

When a change makes Hoard produce a picture it hasn't produced before (a new thumbnail source, a new viewer, an
animation player, a color conversion, a converted texture), passing tests and good-looking numbers do not mean
it's right. Before calling the work finished:

- Build a before/after page (an artifact or a contact sheet) showing real files from each affected path. Include
  known answers: assets whose correct look is certain from their name or what they are, such as a red icon, a flat
  normal map (lavender), a sky (blue) or a lookup table whose ramps run a known way.
- Show it to the user and wait for their verdict. Say what wasn't checked, such as a user's own files that weren't
  available.
- Look at the images yourself as well. Don't rely on a score that compares one output with another, because both
  can be wrong in the same way.

Why: both of these passed their tests and still looked wrong to the first person who saw them.

- **Animation playback.** Root motion, rotation keys and the followed node were "fixed" several times over before
  anyone watched the result play.
- **Unreal thumbnails came out blue.** Unreal stores thumbnail and PNG texture-source pixels with red and blue
  swapped (BGRA memory compressed as RGBA). Hoard showed them as stored, so red assets turned blue. Every check
  compared Hoard's output with other Hoard output, so they all agreed.

## Never lose where a file came from

Any file Hoard makes in place of a user's file (a conversion, a rule, an editor export) must record, for good, what
it came from and what made it, even after the original is discarded and even if nothing shows the record:

- The original's hash goes in `asset_origin.orig_hash` and is never cleared. `blob_hash` is only the original
  while it's kept.
- What made it goes in `asset_origin.converter`: the code, its version or revision, and which way it went
  (`hoard-unreal r2: PNG source, red and blue put right`). A second conversion is added after `; then `, not
  written over the first. Free-text `notes` are not a record.
- When what a converter writes changes, raise its revision (`hoard_unreal::convert::REVISION`; library versions
  named in `reformat.rs`, which a test checks against Cargo.lock), so files the old code made can be found and
  made again.

Why: when the Unreal converter turned out to have swapped red and blue in PNG textures, nothing said which files it
had made or which way. Where the original was discarded even its hash was gone. Which PNGs to fix had to be guessed
from notes and from how the bytes were compressed. See "What a converted file came from" in
[docs/roadmap.md](docs/roadmap.md) for what's still missing.

## Database writes must be named and short

- Use `db::transaction(connection, "module::operation")` for every write transaction. Keep the job/request span active.
- Do file I/O, network calls, rendering, and expensive matching before acquiring the write lock.
- Split bulk work with `db::Slices`, which yields between approximately 100 ms batches. Keep each batch restartable.
- Holding a write for 5 seconds is an ERROR, reported by the live watchdog with its operation, job/request, connection,
  database, and duration. Do not raise that limit or hide the error to accommodate a slow operation: shorten its writes.
- The watchdog diagnoses long holds; it does not forcibly commit or roll back work from a different thread.
- Generic server errors, operational warnings, and database lock incidents belong in Settings > Issues > Server errors.
  Queue them without I/O in the log layer/watchdog; persist them in the separate diagnostics database.
- Use `issue_scope = "library"` on failure logs already represented by actionable pack/import issues. Use
  `server_issue = true` to promote an operational warning inside a job. Never feed diagnostics-recorder failures back
  into that recorder (`issue_scope = "diagnostics"`).
