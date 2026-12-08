# Hoard on Steam

The desktop app is also sold on Steam. The Steam build is the same app with Steam in it: it starts through Steam,
earns Steam achievements, links to its store page from Settings → About, and leaves updates to Steam (it has no
updater of its own). There's no Steam build of the server.

## Building it

The Steam build is `hoard-desktop` with the `steam` feature, its app id given when it's built:

```sh
HOARD_STEAM_APP_ID=1234560 cargo build --release -p hoard-desktop --no-default-features --features steam
```

Without `HOARD_STEAM_APP_ID` it's built as Spacewar (480), Valve's test app, which any Steam account can run, so
achievements can be tried before the store page exists. A build with the real id that's started outside Steam asks
Steam to start it and quits.

The Steamworks library (`steam_api64.dll`, `libsteam_api.so` or `libsteam_api.dylib`) comes with the `steamworks`
crate, which leaves it in `target/release/build/steamworks-sys-*/out/`. It ships beside the app, so to run a local
build, copy it beside the executable. The app runs without Steam too: achievements it earns then reach Steam the next
time it's started through Steam.

## Releasing it

The `steam` workflow (`.github/workflows/steam.yml`, started by hand from the Actions tab with a release's tag) builds
the Steam app for Windows, macOS and Linux and uploads it to Steam with SteamCMD. Each system's copy is a folder
Steam installs as it is:

| System | Depot | Launch executable |
|---|---|---|
| Windows | the app id + 1 | `Hoard.exe` (it needs the WebView2 runtime, which Steam can install as a redistributable) |
| macOS | the app id + 2 | `Hoard.app` |
| Linux | the app id + 3 | `usr/bin/` and the app's name the workflow prints |

It needs these repository secrets, and uploads nothing without them:

| Secret | What it is |
|---|---|
| `STEAM_APP_ID` | the app's id on Steam |
| `STEAM_USERNAME` | a Steam account with the Edit App Metadata and Publish App Changes To Steam permissions, used for uploads alone |
| `STEAM_CONFIG_VDF` | that account's `config/config.vdf` after signing in to SteamCMD once with Steam Guard, base64-encoded, so CI signs in without a code |

The build is set live on the `beta` branch, which has to be made on the partner site first, never on the default
branch: try it there, then set it live from the Steamworks partner site.

## Achievements

Hoard's achievements (docs/ACHIEVEMENTS.md) are Steam's: the Steam build hands each the server earns to Steam, every
one earned before included at each start. Each is set up on the partner site under Stats & Achievements with its id as
the API name, and its name and description from that list. Each also needs two 256×256 JPEG icons, earned and not
yet earned.
