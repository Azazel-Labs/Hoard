# Developing Hoard

[Overview](../README.md) · [API](API.md)

## Build from source

```sh
# Server (stable Rust via rust-toolchain.toml, MSRV 1.100; rustup installs it automatically)
cargo build --release
(cd web && npm ci && npm run build)
./target/release/hoardd                      # http://127.0.0.1:4627

# Try it with a generated sample pack (textures, PBR set, sprites, audio, glTF/OBJ/GLB models, CC0 license)
python3 tools/make_sample_pack.py /tmp/sample       # needs Pillow + numpy; ffmpeg optional
./target/release/hoard --token <token> upload /tmp/sample/forest-starter-kit.zip   # make the token in Settings → Account
```

Or drop the zip onto the portal.

### Development

Open the folder in VS Code and accept the recommended extensions (rust-analyzer, CodeLLDB, Vue, TOML, YAML).
Ctrl+Shift+B starts the dev servers; the Run and Debug panel has configurations for `hoardd`, `hoardd` with a local
model, unit tests, the CLI, `xtask`, the portal in the browser, and a "full stack" compound. Everything is also a
`cargo xtask` command, so the terminal and the editor do the same thing:

```sh
cargo xtask dev              # hoardd + Vite with hot reload on http://127.0.0.1:5173; Ctrl-C stops both
cargo xtask dev --llm        # ...plus a local model server for AI tagging (pick a model in Settings)
cargo xtask ci               # fmt, clippy -D warnings, tests, web build: what CI runs
cargo xtask sample --upload  # generate the sample pack and upload it
cargo xtask web              # build the portal into web/dist
```

The version in Cargo.toml (`[workspace.package] version`) is the one source of truth for releases. Each push to `main`
that passes CI refreshes the `:edge` image; when the push carries a version that hasn't been released yet, CI tags that
commit `vX.Y.Z` and builds the binaries, the desktop installers, the container image and the GitHub release from it.
`cargo xtask bump patch` (or `minor`, `major`, or an exact version like `2.0.0-rc.1`) raises it in Cargo.toml and
Cargo.lock; commit those and push.

### Tests

Store sync has focused checks that do not contact Epic: `cargo test -p hoardd --lib fab::`,
`python -m unittest discover -s tools -p test_unreal_export.py`, and (from `web/`)
`node scripts/test-fab-account.mts`. The browser check uses the existing Playwright Chromium installation.

`cargo test --workspace` runs the Rust tests. The portal has an end-to-end suite in [web/e2e/](../web/e2e/) (Playwright,
Chromium): it starts its own `hoardd` on a free port with temporary data and library folders, makes the account and a
location, uploads packs it generates in code (PNGs, an OBJ with its material and texture, a glTF, JSON, text, a zip
and a 300-image pack), and drives the real portal: sign-in, the grid's infinite scroll and keyboard, the side panel,
the full-screen viewers, the packs finder, tag merging, collections, access tokens and copying, and phone-width and
dark-mode passes. It needs no network.

```sh
cargo build -p hoardd
cd web && npm ci && npm run build
npm run e2e:install          # once: Playwright's Chromium
npm run e2e                  # or: npx playwright test e2e/viewers.spec.ts --headed
```

It uses the newest `hoardd` under `target/` (debug, then release); `HOARD_BIN` points it at another, and
`HOARD_WEB_DIR` at another portal build. Failures keep a trace, a screenshot and the server's log in
`web/test-results/` (`npx playwright show-trace <trace.zip>`).

`e2e/engines.spec.ts` runs the engine plugins against that server: each adds a model to a scratch project through
the plugin's own code, the files, `hoard.toml`, `hoard.lock` and what the server was told are checked, and then the
real `hoard sync --verify` must find everything in place, downloading nothing and writing the same lock. The Unity
package's code runs on .NET whenever `dotnet` is installed (so in CI); Godot's runs headless when `GODOT_BIN` names a
Godot 4 executable; Unreal's runs as a commandlet (`-run=HoardAdd`) when `UNREAL_EDITOR` names `UnrealEditor-Cmd`,
which also checks the model was imported. The Unreal plugin is built with that engine's UAT the first time, and again
whenever its sources change. Lumina's core (everything but drawing and importing) is built into a small program with
the C++ compiler (`CXX`, or `c++`; `clang++` on Windows) against libcurl or WinHTTP, so it runs in CI too. All use the hoard CLI under `target/` (`cargo build -p hoard`), or `HOARD_CLI`.

### Local models for the tagger

The AI tagger works with any OpenAI-compatible endpoint. The simplest is a local model server: every compose file in
[deploy/](../deploy/) has an `llm` service (llama.cpp's server in router mode), and `cargo xtask llm` runs the same
thing on your machine. It starts with no model. In the portal, **Settings → AI tagging → Local model** lists these
vision models (they look at the contact sheets), all of which run on a laptop CPU, and downloads, switches and deletes
them with a click:

| Model | Hugging Face reference | Download | License | Notes |
|---|---|---|---|---|
| Qwen3.5 2B | `unsloth/Qwen3.5-2B-GGUF:Q4_K_M` | ~1.9 GB | Apache-2.0 | Good at the answer format; about 3 GB of RAM |
| Qwen3.5 4B | `unsloth/Qwen3.5-4B-GGUF:Q4_K_M` | ~3.4 GB | Apache-2.0 | Better names and descriptions; wants 6 GB of RAM |
| Qwen3-VL 2B | `Qwen/Qwen3-VL-2B-Instruct-GGUF:Q4_K_M` | ~1.9 GB | Apache-2.0 | Qwen's own GGUF build of the previous generation |
| Gemma 4 E2B | `unsloth/gemma-4-E2B-it-GGUF:Q4_K_M` | ~3.5 GB | Apache-2.0 | Google's edge model; strong captions |
| LFM2.5-VL 1.6B | `LiquidAI/LFM2.5-VL-1.6B-GGUF:Q4_0` | ~1.3 GB | LFM Open License 1.0 | Smallest and fastest; check the license for commercial use |

Any other GGUF model on Hugging Face can be downloaded the same way by its `owner/name:quant` reference; the vision
projector comes along with it. Thinking models run with reasoning off, since tagging wants a quick JSON answer.
`cargo xtask llm` needs llama.cpp (`curl -LsSf https://llama.app/install.sh | sh`, `brew install llama.cpp` or
`winget install llama.cpp`) and keeps models in `models/`. A hosted model (OpenAI, OpenRouter, …), your own Ollama,
or a ChatGPT plan through "Sign in with ChatGPT" is picked in the same place. `deploy/compose.yml` has ready-to-uncomment Ollama and vLLM services, and
[docs/DEPLOYMENT.md](../docs/DEPLOYMENT.md#ai-tagging) compares them.

### Bulk imports

Imports of many gigabytes work from the browser and the CLI. "Import folder" in the portal (or dropping a folder)
uploads every file in it; a folder that looks like a folder *of* packs can be split into one pack per subfolder.
Uploads go through resumable sessions: the file list is registered first, small files travel in batches and big
ones in 32 MB chunks, and a dropped connection picks up where it stopped. The browser remembers imports under way,
so reloading or closing the tab doesn't warn or lose them: they come back as interrupted and carry on with Resume,
reading a dropped folder again by itself in Chrome or Edge over https or on this machine, or once the same folder is
picked or dropped again. The import list folds down to a small pill in the corner when it's in the way.
The server fingerprints each import (paths and sizes), so re-running a bulk import skips packs it already has
("Import again anyway" or `hoard upload --force` overrides that).

```sh
hoard upload ~/Downloads/Humble-Bundle-2026/ --each    # one pack per subfolder or archive, resumable
```

Model thumbnails need a Vulkan/Metal/DX12/GL adapter. On a headless Linux box without a GPU, install Mesa's
software rasterizer (`apt install mesa-vulkan-drivers`). Without any adapter, everything else still works.

## Repository layout

```
crates/hoard-core     shared wire types (serde), kind detection, tag normalization
crates/hoard-render   headless wgpu renderer: glTF/GLB/OBJ in, thumbnail out (`cargo run -p hoard-render --example render`)
crates/hoardd         the server; formats/ describes the files stores ship beside their art (Megascans, Sketchfab)
crates/hoard          the CLI
crates/hoard-unreal   Unreal package reader and converters (textures, sounds, materials, data tables)
xtask/                `cargo xtask`: dev servers, checks, local model downloads and serving, Unreal export
integrations/godot    the Godot 4 editor plugin (addons/hoard) and its headless test script
integrations/unity    the Unity editor package (com.hoard.browser) and a .NET harness that runs its code without Unity
integrations/unreal   the Unreal Engine 5 editor plugin (Hoard), with a HoardAdd commandlet for headless tests
integrations/lumina   the Lumina editor plugin (Hoard), and a program that runs its core without the engine for tests
web/                  Vue 3 + TypeScript portal (Vite); three.js viewer is lazy-loaded
web/scripts/          readme-images.mts: the README's screenshots and the social card, in docs/img/
.vscode/              tasks, debug configurations, settings and recommended extensions
deploy/               Dockerfile companions: compose topologies, Garage config, .env.example
tools/                sample pack generator (now with a small Unreal content folder), Unreal Editor export script
```

Rust 2024 edition, stable toolchain (MSRV 1.100), clippy `pedantic` plus panic/footgun lints for the whole workspace
(`[workspace.lints]`), rustfmt at 120 columns. CI runs fmt, clippy `-D warnings`, tests and the web build.

## Status

Built and exercised end to end in development: ingest of the sample pack; offline tagging, PBR sets and license
detection; search and facets; Range proxying; the S3 backend (against a local S3 emulator); scrub catching a
deliberately corrupted blob; the LLM tagger (against a mock OpenAI-compatible server); MCP in both protocol eras;
wgpu thumbnails on lavapipe; link discovery and bundle zips; `hoard sync` including pruning and bundles; the
portal including the three.js viewer on its WebGL2 fallback; and source-format previews and links, checked against
spec-built .blend (raw and zstd), PSD, Krita and EXR files. These were generated from the formats' specs, not saved
by Blender, Photoshop or Krita. USD reading was checked against Poly Haven's USDC models (with their textures,
and packed as a `.usdz`) and ambientCG's material-only USDC. .blend reading, including Blender 5.0's new header,
was also checked against the 18 .blend files that ship with Blender 5.0.1 (saved by Blender 4.3 to 5.0, all zstd).

Written but not yet run against the real thing: files saved by real Photoshop/Krita (please throw some at it),
Blender conversion, Garage/RustFS specifically, Cloudflare Tunnel/Access, and LLM vision mode.

Also exercised: resumable browser and CLI imports of 1.1 GB with an interrupted, resumed run and duplicate refusal;
HTTPS with HTTP/2 and HTTP/3 in Chrome (page, thumbnails and uploads over h3); WAV library metadata, variant
families, duplicate detection, pack context with store-page fetching, contact sheets and multi-view renders against
a mock LLM; MCP inline previews; browser-drawn model thumbnails, light previews and the full-resolution swap in
headless Chromium; and the Docker image, its compose files and the viewer's WebGPU path on real hardware, deployed
and in daily use.

What's planned next is in [docs/roadmap.md](../docs/roadmap.md).
