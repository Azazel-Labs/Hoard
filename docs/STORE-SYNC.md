# Store imports

Store imports are in **Settings → Adding packs**. Choose Fab or another saved store connection, then **Choose items**. It connects an Epic account to the shared Hoard library, so only an administrator can set it up. Imported packs follow the library's normal access rules.

## Connect Fab

1. Choose **Sign in with Epic**. Epic opens in a separate browser tab or window; enter your password and complete any two-factor challenge there.
2. Epic displays JSON containing `authorizationCode`. Paste that JSON, the code itself, or its `https://localhost/launcher/authorized?code=…` address into Hoard.
3. Choose **Finish**. Hoard exchanges the one-use code directly with Epic and saves the connection. Connecting does not start downloads.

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

On Linux x86-64 Docker servers, enable Unreal Editor under **Settings → Tools → Automatic** to download the
precompiled editor using this Epic connection and run the worker automatically.

A worker that is unavailable leaves its exports pending; it is not treated as an export failure. Run the existing worker on a machine with a compatible Unreal Editor:

```sh
hoard --server https://your-hoard --token <editor-token> unreal-worker --editor /path/to/UnrealEditor-Cmd
```

The worker's explicit export failures and unsupported results are reported to Hoard. A failed upload or network interruption stays pending instead of deleting its source. See [the Unreal reference](REFERENCE.md#unreal-packs) for worker setup. The worker pages through large queues and retries unresolved uploads on later polling sweeps; `--once` attempts every current page once. The downloaded Unreal version must be compatible with the worker's installed editor.

## Choose items and review

1. Connect a store once, or reuse its saved connection. Fab refreshes its session when possible; if Epic refuses it, use **Sign in with Epic** for a fresh code. API keys stay saved until disconnected or replaced.
2. Choose **Choose items** to fetch the available library. New items are selected by default. Use search, **Select new**, **Select all**, or individual checkboxes to change the selection. Bulk selection covers the full listing, including rows not currently displayed.
3. Choose **Review import**. Previously imported items are marked using this library’s import history, not a guess from filenames. History is a hint: files imported by other means may not have a store receipt.
4. Choose **Import selected**. If the selection includes previous imports, explicitly confirm replacement first, or go back and choose only new items.

There is no scheduled syncing, automatic updating, or downloading when a store is connected. Older automatic-sync settings are disabled at startup. Closing the browser does not stop a submitted batch. Restarting the server stops the remaining download selection; already queued ingestion jobs keep their normal durable behavior. Choose items again to continue. Completed imports remain marked.

History survives signing out, reconnecting, deleting whole packs, and deleting individual assets. An upstream update does not make a previously imported item new. Normal import will skip it even if its files are gone. Explicit reimport downloads and validates into staging first, then replaces the existing pack’s contents through the ingest queue, retaining the pack ID and name. This replaces **all assets and asset-level edits in that pack**, including derived or extracted assets, and restores deleted files. If the pack was deleted, a new pack is created. A pack that is still processing cannot be replaced until its jobs finish. Failure before the replacement is queued leaves the old contents intact; a failure during ingestion can leave a partially rebuilt pack and is reported by the normal pack issues.

Progress shows the current item, download/inspection/extraction phase, current filename, transferred KiB, elapsed seconds, and files visited. The overall item counter advances after each item. Queued means handed to normal ingestion, not that conversion and Unreal worker exports are finished. Failed item names remain visible; retry them through the wizard. Failed downloads do not prevent other selected items from being attempted, and they are not retried automatically as a new batch.

**Cancel** stops further downloads and keeps the connection. **Sign out** or **Disconnect** forgets credentials while retaining import history. Already queued ingestion and Unreal worker exports can still finish. Signing out does not revoke every Epic session.

## Implementation references

Hoard's Rust integration independently implements the protocol described by Fab Downloader; it does not embed or translate its GPL implementation. Binary/JSON manifests are read with the MIT-licensed [egs-api](https://github.com/AchetaGames/egs-api-rs) crate. Authentication and network error handling stay in Hoard so account credentials never enter parser logs or job payloads.

See [the API reference](API.md#store-accounts) for the connection and worker-report routes.

## Other stores

All connectors are in **Settings → Adding packs**, available to administrators. The demo build omits their controls and announcements. Each connector requires an explicit item selection before importing. They share the regular ingest and conversion pipeline, preserve source-store links, and retain imported packs when paused or disconnected.

| Connector | Imports | Setup and limits |
|---|---|---|
| itch.io | Owned projects classified as asset packs, including claimed bundle items | Paste an API key from [your itch.io settings](https://itch.io/user/settings/api-keys). Hoard lists owned download keys, deduplicates projects and downloads supported uploads. Unclaimed bundle items, external download links, games, tools, demos and preorder placeholders are not included. |
| Poly Haven | Public models, materials and HDRIs | No account required. Choose categories and a resolution limit (1K, 2K, 4K or 8K; default 2K). Models use glTF with their buffers and textures; textures prefer PNG and HDRIs prefer EXR. Source attribution and CC0 license context stay with the pack. |
| ambientCG | Public models, materials, textures and HDRIs | No account required. The same category and resolution controls apply. Hoard selects one downloadable encoding per asset, preferring PNG over JPG at the chosen resolution. |
| BlenderKit | Bookmarked models and HDRIs accessible to your account | Paste your BlenderKit API key. Models prefer a portable GLB when offered, otherwise a Blender file. Resolution selection applies to resolution variants; an available GLB or original Blender/HDR file can have its own fixed resolution. Scenes, add-ons, procedural materials and node groups are skipped. A bookmark does not grant access to a paid asset. |
| Unity Asset Store | Downloaded `.unitypackage` files | Set the Asset Store cache folder on the machine running Hoard. The wizard lists stable packages in that folder, copies selected packages into staging, and imports portable assets. Download purchases with Unity Package Manager first. This is a cache importer, **not remote purchase-library download**; UPM packages are not included. |

Public catalogs can contain a large amount of content. Review the selection before importing. Use **Edit** on a saved connection to change categories, resolution, folder, or credentials. Leaving an API key blank keeps the saved key. Options apply to the next explicit import; they do not update existing packs automatically.

Secrets are submitted in request bodies, never query strings or job payloads. Keys use the same desktop keychain sealing/server-private database policy as Fab; status responses never return them. Hoard does not execute downloaded scripts or projects. Archives use the existing bounded unpacker; engine scenes, scripts and unsupported files are removed before analysis. Unity metadata and model dependencies remain long enough for ingestion. Unreal packages from any connector use the native reader and Unreal worker, with the same dependency retention and final cleanup as Fab.

Unity's default cache folders are `%APPDATA%/Unity/Asset Store-5.x` on Windows, `~/Library/Unity/Asset Store-5.x` on macOS, and `~/.local/share/unity3d/Asset Store-5.x` on Linux. Select the actual folder if Unity has a custom cache location. A remote Hoard server can only read a folder mounted on that server.

Protocols were checked against the official [itch.io API](https://itch.io/docs/api/serverside), [itch.io Go client](https://github.com/itchio/go-itchio), [Poly Haven API](https://polyhaven.com/our-api), [ambientCG API](https://docs.ambientcg.com/api/v2/full_json/), [BlenderKit client](https://github.com/BlenderKit/bk_client), and [Unity cache documentation](https://docs.unity.com/en-us/asset-store/downloads/asset-store-packages). Implementations are independent Rust code. Unity's experimental Asset Library CLI does not expose every purchased package, so it is not advertised as complete library synchronization.
