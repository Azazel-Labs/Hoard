# Store sync

Fab sync is in **Settings → Adding packs → Fab library sync**. It connects an Epic account to the shared Hoard library, so only an administrator can set it up. Imported packs follow the library's normal access rules.

## Connect Fab

1. Choose **Sign in with Epic**. Epic opens in a separate browser tab or window; enter your password and complete any two-factor challenge there.
2. Epic displays JSON containing `authorizationCode`. Paste that JSON, the code itself, or its `https://localhost/launcher/authorized?code=…` address into Hoard.
3. Choose **Finish**. Hoard exchanges the one-use code directly with Epic and starts checking the whole library.

The code is an account credential. Enter it only into your own trusted Hoard installation, not chat or a third-party website. The field is cleared when submitted. Hoard never stores the authorization code or returns session tokens through the API. The desktop app seals session tokens using its existing system-keychain storage; a server stores them with its private settings database. Use HTTPS when connecting to a remote server.

This works with both a desktop installation and a server/NAS. The JSON page is on Epic's origin, so a normal Hoard browser page cannot read it automatically. The `localhost` URL in the JSON is not a callback that an arbitrary Hoard server can intercept. This implementation uses explicit paste; it does not require a public callback, a browser extension, or a local HTTPS listener.

## What is downloaded

Hoard checks every item returned by Fab's **Unreal library** endpoint. This is the endpoint used by [Fab Downloader](https://github.com/Fobal/fab-downloader/blob/main/docs/how-it-works.md). It is not a complete inventory of every non-Unreal format sold on Fab. Items without a downloadable Unreal project version are skipped.

For each item, Hoard picks the project version with the highest numeric Unreal version and requests its Windows distribution. It reconstructs the manifest's files from CDN chunks, verifies SHA-1 checksums, and imports into the normal Hoard pipeline. Nothing from the downloaded project is executed. The other store connectors are described below.

Only useful content becomes an import:

- Portable models, textures, audio, fonts and other supported media are retained with their accompanying documentation and licenses.
- Native Unreal exports use Hoard's existing converter: textures, sounds, materials and data tables become their common formats.
- Meshes, skeletal meshes, animation sequences, cube textures and other supported editor exports are queued for **`hoard unreal-worker`**. Their source packages, skeletons and supporting files remain available until the worker has resolved every pending export in that pack.
- Blueprints, levels, executable plugins and unsupported Unreal types are skipped. A pack with no useful assets is skipped as well.
- Once worker exports finish, raw Unreal packages and temporary dependency assets are removed. Successful outputs retain their original hash and converter provenance. A pack left empty is removed.

A worker that is unavailable leaves its exports pending; it is not treated as an export failure. Run the existing worker on a machine with a compatible Unreal Editor:

```sh
hoard --server https://your-hoard --token <editor-token> unreal-worker --editor /path/to/UnrealEditor-Cmd
```

The worker's explicit export failures and unsupported results are reported to Hoard. A failed upload or network interruption stays pending instead of deleting its source. See [the Unreal reference](REFERENCE.md#unreal-packs) for worker setup. The worker pages through large queues and retries unresolved uploads on later polling sweeps; `--once` attempts every current page once. The downloaded Unreal version must be compatible with the worker's installed editor.

## Repeat checks and progress

While enabled, a sync runs every six hours, and **Sync now** requests an immediate check. The browser can close. Restarting Hoard retries a sync that was interrupted; successfully queued builds are remembered. A file's chunks are shared within one pack download, but an interrupted unfinished pack is downloaded again on the next attempt.

The panel reports queued packs, unchanged/skipped items, failed items and packages waiting for the Unreal worker. Download failures do not stop the remaining library from being attempted. A failed library-wide check retries after fifteen minutes. Fab's upstream endpoints are undocumented and can change.

An unchanged build already in the library is not downloaded again, including after reconnecting. A new build becomes another pack, preserving edits to the previous version. Deleted packs can be imported again on the next check. Downloads obey the configured expansion limit; Unreal packages over 512 MiB are inspected by their headers and sent to the worker when its exporter supports their class.

**Pause sync** stops further downloading, keeping completed imports and the connection. **Sign out** forgets the local session and stops future syncing. Already queued imports and worker exports can still finish. It does not remove imported packs or revoke every Epic session.

## Implementation references

Hoard's Rust integration independently implements the protocol described by Fab Downloader; it does not embed or translate its GPL implementation. Binary/JSON manifests are read with the MIT-licensed [egs-api](https://github.com/AchetaGames/egs-api-rs) crate. Authentication and network error handling stay in Hoard so account credentials never enter parser logs or job payloads.

See [the API reference](API.md#store-accounts) for the connection and worker-report routes.

## Other stores

All connectors are in **Settings → Adding packs**, available to administrators. The demo build omits their controls and announcements. Each connector is disabled until you choose **Start importing**. They share the regular ingest and conversion pipeline, preserve source-store links, and retain imported packs when paused or disconnected.

| Connector | Imports | Setup and limits |
|---|---|---|
| itch.io | Owned projects classified as asset packs, including claimed bundle items | Paste an API key from [your itch.io settings](https://itch.io/user/settings/api-keys). Hoard lists owned download keys, deduplicates projects and downloads supported uploads. Unclaimed bundle items, external download links, games, tools, demos and preorder placeholders are not included. |
| Poly Haven | Public models, materials and HDRIs | No account required. Choose categories and a resolution limit (1K, 2K, 4K or 8K; default 2K). Models use glTF with their buffers and textures; textures prefer PNG and HDRIs prefer EXR. Source attribution and CC0 license context stay with the pack. |
| ambientCG | Public models, materials, textures and HDRIs | No account required. The same category and resolution controls apply. Hoard selects one downloadable encoding per asset, preferring PNG over JPG at the chosen resolution. |
| BlenderKit | Bookmarked models and HDRIs accessible to your account | Paste your BlenderKit API key. Models prefer a portable GLB when offered, otherwise a Blender file. Resolution selection applies to resolution variants; an available GLB or original Blender/HDR file can have its own fixed resolution. Scenes, add-ons, procedural materials and node groups are skipped. A bookmark does not grant access to a paid asset. |
| Unity Asset Store | Downloaded `.unitypackage` files | Set the Asset Store cache folder on the machine running Hoard. Hoard checks it every five minutes, copies stable packages into staging, and imports portable assets. Download purchases with Unity Package Manager first. This is a cache importer, **not remote purchase-library download**; UPM packages are not included. |

Public catalog sync can download a large amount of content. Starting it imports the selected categories across the catalog, at the selected resolution, and future checks pick up changes. To change categories, resolution or credentials, disconnect and reconnect with the new settings. Existing imports remain.

The other remote connectors check every six hours; failed checks or items retry after fifteen minutes. Pause cancels downloads, and disconnect also forgets the key. Completed ingest jobs can still finish. Updates become new packs, preserving edits to earlier versions. Unchanged packages are deduplicated across reconnects, while deleting a pack allows importing it again.

Secrets are submitted in request bodies, never query strings or job payloads. Keys use the same desktop keychain sealing/server-private database policy as Fab; status responses never return them. Hoard does not execute downloaded scripts or projects. Archives use the existing bounded unpacker; engine scenes, scripts and unsupported files are removed before analysis. Unity metadata and model dependencies remain long enough for ingestion. Unreal packages from any connector use the native reader and Unreal worker, with the same dependency retention and final cleanup as Fab.

Unity's default cache folders are `%APPDATA%/Unity/Asset Store-5.x` on Windows, `~/Library/Unity/Asset Store-5.x` on macOS, and `~/.local/share/unity3d/Asset Store-5.x` on Linux. Select the actual folder if Unity has a custom cache location. A remote Hoard server can only read a folder mounted on that server.

Protocols were checked against the official [itch.io API](https://itch.io/docs/api/serverside), [itch.io Go client](https://github.com/itchio/go-itchio), [Poly Haven API](https://polyhaven.com/our-api), [ambientCG API](https://docs.ambientcg.com/api/v2/full_json/), [BlenderKit client](https://github.com/BlenderKit/bk_client), and [Unity cache documentation](https://docs.unity.com/en-us/asset-store/downloads/asset-store-packages). Implementations are independent Rust code. Unity's experimental Asset Library CLI does not expose every purchased package, so it is not advertised as complete library synchronization.
