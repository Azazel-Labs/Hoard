# The online demo

[azazel-labs.github.io/Hoard](https://azazel-labs.github.io/Hoard/) is the portal with a library of CC0 art in it,
on GitHub Pages. There's no server behind it. A real Hoard was filled with the art and recorded, and a service worker
in the page answers from the recording.

## How it's made

The pages workflow ([.github/workflows/pages.yml](../.github/workflows/pages.yml)) runs after each release, every week,
and by hand for any release:

1. It starts the release's container image and builds the portal with `npm run build:demo`. That build is served
   from `/Hoard/`, carries the service worker (`web/demo/sw.ts`, served as `sw.js`) and has a note at the foot of the
   page saying what it is.
2. `node web/scripts/demo-site.mts` fills the server with the demo library: the same CC0 art the README's pictures
   show (models from Poly Haven, surfaces from ambientCG, sounds, sprite sheets and fonts from Kenney; see
   `web/scripts/demo-library.mts`). Once everything is analyzed, a browser goes through the portal: every kind,
   every pack, every Settings page and every asset opened. Each GET the portal makes is recorded. Then it asks the
   server for whatever the tour might have missed: every asset's record, thumbnail and previews, its "More like
   this", and which files only support others.
3. Each body is kept once, by its hash, in `demo/f/`. `demo/manifest.json` says which request gets which file.
   `demo/index.json` is the library as search needs it.
4. Hoard's distros go into `distros/`: the newest list the `distros` workflow made with
   [Offshoot](https://github.com/Azazel-Labs/Offshoot). It lists the forks that carry changes of their own, ranked, and
   checks them against the rules in [.github/offshoot.json](../.github/offshoot.json). Only the forks that keep to
   them are listed, and each fork checked gets a badge at `distros/badges/<owner>/<repo>.json`. Offshoot runs in a
   workflow of its own, with a token that can only read, so it never runs next to the demo.
5. The site goes to GitHub Pages.

Each recording is kept as an artifact for 90 days. The `distros` workflow runs every Wednesday, and when it finishes
this one puts the site together again from the recording with the new list, without recording the demo again; that
only happens for a new release, or when no recording of the latest one is kept. A fork runs `distros` as it is once
its owner turns on Actions, which keeps the fork certified; this workflow does nothing in a fork without releases.

## What the service worker does

- A request recorded as it was sent gets what the server said. Cache-busting parameters such as `v` don't count.
- A search the tour didn't make is worked out over `index.json`, near enough to how the server does it: words,
  `-word`, `pack:`, `|`, kinds, tags, a pack's folders, sorting, "More like this" (the server's own answers) and
  color (from each thumbnail's palette). Anything else falls back to what was recorded for the same path.
- Sounds and text get the byte ranges they ask for, and `?download=1` saves the file.
- Nothing can be changed. A request to change anything gets "This is a demo: changes aren't saved.", which the
  portal shows like any other refusal.
- Whatever needs the server to work it out on the spot, such as converting a download to another format, zipping
  a pack, or the microphone search, isn't there.

## Making it yourself

```sh
cd web
npm run build && npm run build:demo
node scripts/demo-site.mts          # or HOARD_URL=http://127.0.0.1:4627 for a server that's already running
```

The art is fetched into `target/readme-assets` the first time. Serve `web/dist-demo` as `/Hoard/` on any static
server to try it, or set `HOARD_DEMO_BASE` when building for another folder.
