# Hoard API reference

This reference is maintained in English. [Overview](../README.md) · [User reference](REFERENCE.md)

## API overview

Every request needs a signed-in session or `Authorization: Bearer <token>`, except reads while guest browsing is on.
Requests that change something are marked 🔒: guests and accounts that can only look can't make them. Those under
`/api/admin/` (except your own tokens and connected apps), deleting a pack and emptying the archive need an admin. A
browser session's changes must also carry an `X-Hoard` header, which pages on other sites can't add.

`GET /api/openapi.json` describes every operation as OpenAPI 3.1: its name, what it does, who may call it, and the
parameters and body it takes, read off the server's own types. It's the same catalog the server's routes and the MCP
operation tools are built from, so it can't fall behind them.

**Assets**

| Method | Path | |
|---|---|---|
| GET | `/api/assets` | search: `q`, `kind`, `tags=a,b`, `pack`, `collection`, `unit` (id or name), `roles=main,skin` (with `unit`, its members in those roles; alone, those roles in any unit), `ext`, `similar=<asset id>`, `color=<hex>`, `imitation=<word>` (sounds shaped like it), `surface_min_width_m`, `surface_min_depth_m`, `surface_height_min_m`, `surface_height_max_m`, `surface_min_clear_m` (models with one [support surface](REFERENCE.md#finding-by-surface) meeting all of them), `favorites=true` (whoever's asking), `project` (name or id), `sort`, `limit`, `offset`, `hide_supporting`; results plus kind/tag facets |
| GET | `/api/assets/{id}` | one asset, with tags, metadata and dependencies |
| GET | `/api/duplicates?offset=&limit=` | the library's sets of near copies, the best of each first, the most space taken by the rest first, and how much they take in all |
| PATCH 🔒 | `/api/assets/{id}` | rename, recategorize, describe, tag; `apply_to_family` for a whole variant family |
| GET | `/api/assets/{id}/observations` | what agents and people learned using it, the latest first, and a summary per key and scope (latest value, how many agreed or said otherwise); `?scope=` for what holds everywhere and there, `?key=`, `?all=true` for retracted ones too |
| POST 🔒 | `/api/assets/{id}/observations` | add one: `{key, value, scope?, note?, evidence?}`; never written over |
| POST 🔒 | `/api/assets/{id}/observations/{obs}/retract` | take one back (kept, marked retracted) |
| POST 🔒 | `/api/assets/{id}/observations/{obs}/promote` | make one the asset's own field (its key, or `{field}`) |
| GET | `/api/observations/keys` | the keys in use, most-used first (`?prefix=`, `?scope=`) |
| GET | `/api/assets/{id}/placement` | a model's [placement](REFERENCE.md#placement): footprint, floor contact and support surfaces (height, usable size, room above), with corrections from `hoard.placement.` observations applied; worked out the first time it's asked for; `?scope=` for one project's corrections |
| POST 🔒 | `/api/placement/work-out` | `{pack_id?}`: work out the placement of a pack's models (or the library's) that have none or one out of date, in the background, so a [search by surface](REFERENCE.md#finding-by-surface) finds them |
| GET | `/api/assets/{id}/file` | the file (`?download=1` to save it) |
| GET | `/api/assets/{id}/thumb` | thumbnail (`?v=` its `thumb_rev`, for a URL that's cached for good) |
| PUT 🔒 | `/api/assets/{id}/thumb` | a model's thumbnail drawn by a browser (PNG/JPEG/WebP body, `?source=browser` or `browser-partial`); kept only if it's no worse than the one there |
| GET | `/api/assets/{id}/lite` | a texture's light preview (at most 2048 px), made on first request if it has none |
| GET | `/api/assets/{id}/lottie.json` | a Lottie animation to play: a `.json` as it is, a `.lottie`'s first animation with its images inlined |
| GET | `/api/assets/{id}/frames.png` | an Aseprite file's frames on one sheet, as many columns as rows, each its `width`×`height`, to play with its `frame_ms` |
| GET | `/api/assets/{id}/measured` | a model's measured view strip (WebP): a 3/4 view, then flat front, right, back, left and top views at one scale over a metric grid, drawn on first request; `?object=<name>` draws one of the separate things the file holds. Its size, volume, area and objects go in the asset's `measured` facts |
| GET | `/api/assets/{id}/front` | a model's flat front view alone (WebP, nothing behind it), from the side set as its front |
| GET | `/api/assets/{id}/turntable` | a model turning once about its up axis, or a material's sphere (WebP: 24 square frames, 6 to a row), for spinning its tile without a 3D viewer |
| GET | `/api/assets/{id}/original` | the file as it came in, when it was converted on ingest |
| GET | `/api/assets/{id}/derivative/{kind}` | `glb`, `views`, `spine` (a JSON preview of a Spine 4.2 `.skel`), `source` (a recovered WAV/PNG), or a map painted for a material that mixes several textures: `painted-base_color`, `painted-orm` |
| GET | `/api/assets/{id}/as/{format}` | download converted (`?max=` size, `?wait=` seconds); `/status` to follow a slow one |
| GET | `/api/assets/{id}/bundle.zip` | the asset and everything it needs (`?animations=1`) |
| POST 🔒 | `/api/assets/{id}/replace?ext=` | swap in a new file (body is the file) |
| POST 🔒 | `/api/assets/{id}/unconvert` | put back the original a conversion rule replaced |
| GET | `/api/bundle.zip?ids=a,b,c` | a selection as one zip (`&deps=0`, `&sources=1`, `&glb=1` for models as GLBs) |
| POST | `/api/manifest` | a flat file list (hash, path, URL) for `ids` or a search, with `include_deps`; what engine tools pull from |
| POST | `/api/credits` | credits for `packs` (ids or names), `collections`, asset `ids` and `selections` (manifest requests), for a project made with `engine`; `?format=md` for `CREDITS.md` |
| GET | `/api/blobs/{hash}` | raw content by BLAKE3 hash |
| GET | `/api/tags?prefix=` | tag autocomplete (`anywhere=true` matches inside names, for Settings → Tags) |
| GET | `/api/tags/suggest?q=` | what the tag box offers for what's typed: matches (an old, merged name leads to the tag it became), whether it's a tag in use, and tags in use a new one looks like |
| POST 🔒 | `/api/tags/merge` | `{from: [...], into}`: retag those assets and remember the old names |
| GET, DELETE 🔒 | `/api/tags/aliases` | merged-away names; `DELETE ?tag=` allows one again |

**Packs**

| Method | Path | |
|---|---|---|
| GET | `/api/packs` | all packs |
| POST 🔒 | `/api/packs` | upload a pack in one request (multipart) |
| GET | `/api/packs/{id}` | one pack and its status |
| PATCH 🔒 | `/api/packs/{id}` | rename it (`{name}`), turn its models (`{facing: {turn, tilt}}`, quarter turns in degrees) |
| DELETE 🔒 | `/api/packs/{id}` | delete it (blobs go at the next `gc`); admins only |
| POST 🔒 | `/api/packs/{id}/retag` | run the tagger again |
| POST 🔒 | `/api/packs/{id}/read-files` | read the pack's store files again (name, tags, description) |
| GET, PUT 🔒 | `/api/packs/{id}/context` | store link, seller, license, README and notes the tagger reads |
| GET 🔒 | `/api/packs/{id}/store-matches` | likely store pages (`q` to search for something else, `fresh` to search again) |
| POST 🔒 | `/api/packs/{id}/store/undo` | take off a store page that was found automatically |
| GET | `/api/packs/{id}/files/{path}` | a pack file by its original path (the 3D viewer uses this) |
| GET | `/api/packs/{id}/bundle.zip` | the whole pack |
| GET | `/api/packs/{id}/credits` | seller, license and credit line as JSON (`?format=md` for `CREDITS.md`) |

**Archive**

| Method | Path | |
|---|---|---|
| GET | `/api/packs?archived=true`, `/api/assets?archived=true` | what's in the archive |
| POST 🔒 | `/api/archive` | `{packs?, assets?}`: archive them |
| POST 🔒 | `/api/archive/restore` | `{packs?, assets?}`: put them back |
| POST 🔒 | `/api/archive/purge` | `{packs?, assets?, all?}`: delete archived ones for good; admins only |

**Resumable uploads** (what the portal and `hoard push` use)

| Method | Path | |
|---|---|---|
| POST 🔒 | `/api/uploads` | start: the list of files and sizes |
| PUT 🔒 | `/api/uploads/{id}/chunk?path=&offset=` | one part of a large file (`part_bytes` each, any order, several at once) |
| POST 🔒 | `/api/uploads/{id}/batch` | many small files in one request |
| GET, DELETE 🔒 | `/api/uploads/{id}` | what's arrived (to resume), or abandon it |
| POST 🔒 | `/api/uploads/{id}/complete` | all there: ingest it |

**Collections**

| Method | Path | |
|---|---|---|
| GET, POST 🔒 | `/api/collections` | list, or create |
| GET, PATCH 🔒, DELETE 🔒 | `/api/collections/{id}` | one collection |
| POST 🔒 | `/api/collections/{id}/assets` | `add` / `remove` assets |
| GET | `/api/collections/{id}/bundle.zip` | all of it as a zip (`?sources=1`) |
| GET | `/api/collections/{id}/credits` | credits for its packs (`?format=md`) |

**Units** (a named thing, such as a character or a prop, and the assets that make it up)

| Method | Path | |
|---|---|---|
| GET, POST 🔒 | `/api/units` | list (`?asset=<id>`: the units it's in), or create (`name`, `kind`, `description`, `cover_id`; `asset` starts it as its main member) |
| GET, PATCH 🔒, DELETE 🔒 | `/api/units/{id}` | one unit, by id or name, with its `members` in role order |
| POST 🔒 | `/api/units/{id}/assets` | `add: [{asset, role, label}]` (or change an asset's role), `remove: [asset ids]` |

Each member has one role: `main` (one a unit at most), `look`, `rig`, `animation`, `part`, `skin`, `variant`, `sound`
or `extra`; a `label` (lowercase) says which skin or variant. An asset can be in many units, and its detail lists them
under `units`. Joining, leaving and changing role are written in the asset's history as `unit:<id>` and can be
reverted.

**Songs** (music that comes in several files, as one asset of kind `audio` and extension `dynamicmusic`)

| Method | Path | |
|---|---|---|
| POST 🔒 | `/api/songs` | `{assets, name?}`: one song of these sounds of one pack. With a song among them, or a part of one, the rest go into it |
| PATCH 🔒 | `/api/songs/{id}` | `{parts: [{asset, section, number, version, layer}]}`: which part each of these is; what's left out is cleared |
| POST 🔒 | `/api/songs/apart` | `{assets}`: these sounds, or these songs' parts, are in no song (turns a suggestion down too) |

A song's detail, and each of its parts', has `song: {id, name, parts}`, the part that stands for it first. A part's
`section` is `intro`, `loop`, `part`, `transition`, `ending`, `outro` or `stinger`, or null for the whole song;
`version` says what sets it apart (`instrumental`), `layer` which instruments it has when it's one layer of the mix.
`offset_secs` is how far into the first part it starts when it's the same recording, negative when it starts before
it. `song_suggestions` lists sounds named like more of the song that don't clearly sound it, and `song_suggested_with`
on one of those is the sound it may go with. What a person says is kept when the pack is read again.

**Projects** (what each `hoard sync` last had)

| Method | Path | |
|---|---|---|
| GET | `/api/projects` | every project, with how many assets it has and when and by whom it last synced |
| PUT | `/api/projects/{name}` | `{assets: [{id, path}]}`: what this project has now, replacing the last report; looking is enough |
| DELETE 🔒 | `/api/projects/{name}` | forget it |
| POST | `/api/usage` | `{packs?, assets?, archived?}`: the projects using any of these, with how many and a few of their paths |

**Favorites, saved searches and the hoard** (each person's own, so a guest has none; looking is enough)

| Method | Path | |
|---|---|---|
| GET, POST | `/api/me/favorites` | your favorite asset ids, or change them: `{add?: [ids], remove?: [ids]}` |
| GET, POST | `/api/me/searches` | your saved searches, or save one: `{name, query}` (the portal's query string, like `q=rock&kind=texture`) |
| PUT | `/api/me/searches/{id}` | change one: any of `{name, query, default}`; `default: true` makes it what the library opens to (only one is) |
| DELETE | `/api/me/searches/{id}` | forget one |
| GET, PUT | `/api/me/hoard` | how many assets of each kind you've collected into your hoard (`{seen: {kind: count}}`, `null` before you have), or record it |

**Unreal**

| Method | Path | |
|---|---|---|
| GET | `/api/packs/{id}/unreal` | what's converted and what's waiting |
| POST 🔒 | `/api/packs/{id}/unreal/convert` | convert (`discard_originals`, `drop_unsupported`) |
| POST 🔒 | `/api/packs/{id}/unreal/finish` | after a worker's replacements: read them again (sounds by themselves, anything else with its whole pack), queue previews, free discarded originals |
| GET | `/api/unreal/pending?limit=` | Unreal packages still waiting for the Unreal worker |

**Server**

| Method | Path | |
|---|---|---|
| GET | `/api/health` | `{"ok": true}` |
| GET | `/api/stats` | counts, storage, renderer, a newer release if there is one |
| GET | `/api/activity` | background work in progress |
| GET | `/api/admin/jobs` | the job queue |
| GET 🔒 | `/api/admin/profile?after=` | the profiler: processor and memory use each second, what's running, and each request's time in the database, on disk and sending, for the last ten minutes or since `after` |
| GET 🔒, PUT 🔒 | `/api/admin/settings` | Settings: read, or change some (`null` goes back to the flag) |
| POST 🔒 | `/api/admin/conversions/preview` | what conversion rules (`{"rules": …}`) would convert in the library, and what they'd leave alone |
| POST 🔒 | `/api/admin/conversions/run` | convert files already in the library by the saved rules |
| GET 🔒 | `/api/admin/update` | this version, the newer release if one is out, whether Hoard is idle and what's keeping it busy, the last call to the update address |
| POST 🔒 | `/api/admin/update/hook` | call the update address now |
| GET, POST 🔒 | `/api/admin/store-formats` | the store file formats, and files that look like a store's that none reads; `{toml, replaces?}` saves one in the data folder and reads the packs with such a file again |
| POST 🔒 | `/api/admin/store-formats/try` | `{toml, example?}`: what a format reads in a file and in the library's files with a name it takes, without saving |
| POST 🔒 | `/api/admin/store-formats/share` | `{toml, example}`: a zip of the format, its sample and what the sample reads as, laid out like the repository |
| DELETE 🔒 | `/api/admin/store-formats/{file}` | remove one of the data folder's formats |
| GET 🔒, PUT 🔒 | `/api/admin/https` | Settings → Connection: what's served, or change it: `{mode?: "off"\|"own"\|"custom", names?, http3?, redirect?, cert?, key?}` (tried before it's switched to; 400 with the reason if it doesn't work) |
| POST 🔒 | `/api/admin/https/check` | `{cert, key}`: what a certificate covers and until when, and whether the key matches, without saving |
| GET | `/api/https/ca.crt` | Hoard's certificate authority, to install on devices |
| GET 🔒, POST 🔒 | `/api/admin/locations` | library locations (with whether each is reachable and its pack count), or add one: `{mode, path, kinds, catch_all, name?}` |
| PATCH 🔒, DELETE 🔒 | `/api/admin/locations/{id}` | rename one, change its kinds or make it the catch-all; or remove it. A managed one must be empty (409 otherwise), and one that can't be reached is refused with 503 unless `?force=true` |
| POST 🔒 | `/api/admin/locations/{id}/empty` | move a managed location's files to the other locations by kind, then remove it; returns 202 and runs as a job |
| POST 🔒 | `/api/admin/locations/rebalance` | move every stored file to the location its kind goes to now; returns 202 and runs as a job |
| POST 🔒 | `/api/admin/locations/{id}/scan` | look through a watched folder now; returns 202 and the scan runs as a job |
| GET 🔒 | `/api/admin/fs?path=` | the folders in a folder on the server, for picking a location |
| POST 🔒 | `/api/admin/llm/models` | `{url, api_key?}`: the models an AI service offers (also a connection test) |
| POST 🔒 | `/api/admin/scrub` | re-hash every blob |
| POST 🔒 | `/api/admin/gc` | delete blobs nothing uses |
| POST 🔒 | `/api/admin/backup` | snapshot the database |
| GET 🔒 | `/api/admin/maintenance` | maintenance tasks, what's running, past runs |
| POST 🔒 | `/api/admin/maintenance/{task}` | start `backup`, `scrub`, `reanalyze`, `clear_cache` or `gc` |
| POST 🔒 | `/api/admin/maintenance/{task}/stop` | stop `scrub` or `reanalyze` after the item it's on |
| POST 🔒 | `/api/admin/jobs/{id}/stop` | take a waiting job off the queue, or stop a running background one (not ingests) |
| POST 🔒 | `/api/admin/jobs/stop` | `{"kind": "llm_tag"}`: stop every job of a kind, waiting or running; returns `{"stopped": n}` |
| POST | `/mcp` | MCP over streamable HTTP (needs a sign-in: OAuth or an access token) |
| GET | `/.well-known/oauth-protected-resource/mcp`, `/.well-known/oauth-authorization-server` | OAuth discovery for MCP apps |
| POST | `/oauth/register`, `/oauth/token` | OAuth dynamic client registration; codes and refresh tokens for access tokens |
| GET 🔒 | `/api/admin/connections` | apps signed in over OAuth: your own, or everyone's for an admin (`DELETE /api/admin/connections/{id}` disconnects one) |

**Accounts**

| Method | Path | |
|---|---|---|
| GET | `/api/auth/status` | whether there's an account yet, and who's signed in with what role |
| POST | `/api/auth/setup`, `/api/auth/login`, `/api/auth/logout` | the first account; signing in and out |
| POST 🔒 | `/api/auth/password` | change your password |
| GET 🔒, POST 🔒 | `/api/admin/tokens` | your access tokens (an admin sees all), or make one: `{name, role?}` (it defaults to yours) |
| PATCH 🔒, DELETE 🔒 | `/api/admin/tokens/{id}` | change what one can do, `{role}` (up to what you and the account that made it can; the token itself stays the same), or revoke it |
| GET 🔒, POST 🔒 | `/api/admin/users` | accounts, or add one: `{username, password, role?, source?}` (role `view`, `edit`, the default, or `admin`; source `internal`, the default, or `ldap` or `oauth` with no password); admins only |
| GET 🔒, PUT 🔒 | `/api/admin/auth` | Settings → Authentication, and the OAuth redirect address; secrets are never sent back, and left empty they're kept; admins only |
| POST 🔒 | `/api/admin/auth/ldap/test`, `/api/admin/auth/oauth/discover` | test an LDAP setup (`{kind, config, username?, password?}`); read a provider's addresses from its issuer (`{issuer}`); admins only |
| GET | `/api/auth/oauth/start`, `/api/auth/oauth/callback` | signing in with the OAuth provider |
| PATCH 🔒, DELETE 🔒 | `/api/admin/users/{id}` | change another account's role (`{role}`), or remove it; admins only |


## Store accounts

Fab connects one Epic account to the shared library. All `/api/admin/stores/fab` routes require an administrator.

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/admin/stores/fab` | Connection name, login URL, import progress, per-item results, last run and pending worker count. Never returns tokens. |
| POST | `/api/admin/stores/fab/connect` | Portal-only: `{code}` accepts Epic JSON, a one-use code or its localhost redirect URL. Saves the connection without downloading. |
| POST | `/api/admin/stores/fab/library` | List `{id, title, imported, pack}` entries without downloading assets. Refreshes the session when possible. |
| POST | `/api/admin/stores/fab/import` | `{items: [ids], reimport: [ids]}` submits one explicit batch. `reimport` must be a subset of `items` and explicitly permits replacement. |
| POST | `/api/admin/stores/fab/pause` | Cancel remaining downloads. |
| DELETE | `/api/admin/stores/fab` | Portal-only: forget the local session; imported packs remain. |
| POST | `/api/packs/{id}/unreal/report` | Editor access: `{failed: [asset_ids]}` reports explicit worker export failures/unsupported results. Only still-pending assets in that pack are affected. Completes processing and removes unusable packages from Fab imports. |

See [Store imports](STORE-SYNC.md) for login, supported assets, worker setup and import behavior. Authentication codes belong in the request body, never a URL or a job payload.

### Additional store connectors

`store` is `itch`, `polyhaven`, `ambientcg`, `blenderkit` or `unity`. All routes require administrator access. Connect and disconnect require a person using the portal; API/MCP tokens cannot submit store credentials or local folder paths.

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/admin/stores` | Array of connector IDs/names, connected/enabled flags, public options, progress counts, pending Unreal worker counts and last import. Never returns keys. |
| POST | `/api/admin/stores/{store}/connect` | `{token?, options?: {resolution: 2, models: true, materials: true, hdris: true, folder: ""}}`. Save the connection; downloads require a selection. A blank token retains an existing saved key. itch.io and BlenderKit require an API key; Unity requires an existing absolute cache folder (blank selects the platform default). |
| POST | `/api/admin/stores/{store}/library` | List `{id, title, imported, pack}` entries for selection; provider secrets and signed URLs are omitted. |
| POST | `/api/admin/stores/{store}/import` | `{items: [ids], reimport: [ids]}` imports only selected items. Previous imports are skipped unless explicitly listed in `reimport`. |
| POST | `/api/admin/stores/{store}/pause` | Cancel remaining downloads, retaining the connection and import history. |
| DELETE | `/api/admin/stores/{store}` | Forget the connection and stop downloads. Imported packs and history remain. |

Connection, import and cancellation responses return the same array as GET. Library responses return selectable entries. There are no recurring imports; the former `/sync` routes are removed. Status `enabled` means a manually submitted batch is pending or running. `progress` contains phase, filename, byte count, file counts, elapsed and idle seconds. `results` identifies queued, skipped and failed items. Import history is library-wide and survives deleting packs or signing out. Reimport replaces the whole pack contents, including asset edits; see the wizard’s replacement warning. `resolution` is 1, 2, 4 or 8 (K). Category and resolution options apply to public catalogs and BlenderKit; BlenderKit supports models and HDRIs. Unity imports local downloads, not remote purchases. See [supported content and limits](STORE-SYNC.md#other-stores).
