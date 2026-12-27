<div align="center">

# <img src="web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Install Hoard](#installation)**

<!-- languages:start -->
English&nbsp;· [Afrikaans](docs/i18n/README.af.md)&nbsp;· [Català](docs/i18n/README.ca.md)&nbsp;· [Čeština](docs/i18n/README.cs.md)&nbsp;· [Dansk](docs/i18n/README.da.md)&nbsp;· [Deutsch](docs/i18n/README.de.md)&nbsp;· [Ελληνικά](docs/i18n/README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](docs/i18n/README.es-419.md)&nbsp;· [Español&nbsp;(España)](docs/i18n/README.es-ES.md)&nbsp;· [Suomi](docs/i18n/README.fi.md)&nbsp;· [Français](docs/i18n/README.fr.md)&nbsp;· [Magyar](docs/i18n/README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](docs/i18n/README.id.md)&nbsp;· [Italiano](docs/i18n/README.it.md)&nbsp;· [日&#8288;本&#8288;語](docs/i18n/README.ja.md)&nbsp;· [한&#8288;국&#8288;어](docs/i18n/README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](docs/i18n/README.nb.md)&nbsp;· [Nederlands](docs/i18n/README.nl.md)&nbsp;· [Polski](docs/i18n/README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](docs/i18n/README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](docs/i18n/README.pt-PT.md)&nbsp;· [Română](docs/i18n/README.ro.md)&nbsp;· [Русский](docs/i18n/README.ru.md)&nbsp;· [Српски](docs/i18n/README.sr-Cyrl.md)&nbsp;· [Svenska](docs/i18n/README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](docs/i18n/README.th.md)&nbsp;· [Türkçe](docs/i18n/README.tr.md)&nbsp;· [Українська](docs/i18n/README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](docs/i18n/README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](docs/i18n/README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](docs/i18n/README.zh-Hant.md)
<!-- languages:end -->

</div>

<h3 align="center">Every asset pack you own, searchable, previewable and one click from your game.</h3>

Hoard is a self-hosted library for game assets. Drop in a zip, a Unity package, a Fab download or a folder of ten
thousand files, and Hoard gets to work. Models turn in 3D with their textures, loose texture maps become materials,
sounds draw their waveforms, sprite sheets play their animations, and everything gets tagged, so typing
`footsteps gravel` or `rigged low-poly` finds it. Then it lands in Godot, Unity or Unreal with everything it needs.

No subscription, no upload to anyone's cloud, no per-seat pricing: one Docker image on your own server, or an app on
your own computer, and it's yours. Think of it as an asset store with no checkout.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/hero-dark.webp">
  <img alt="The Hoard library: 3D models in a grid, biggest first (a scanned cliff, the Apollo 11 capsule, ships, Littlest Tokyo), with NASA's Perseverance rover open in the 3D preview beside its tags and downloads" src="docs/img/hero-light.webp">
</picture>

### See everything before you use it

Models open in 3D with their textures, materials and animations. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM,
3MF, STL and voxels are read by Hoard itself, with no 3D app installed; Blender files come in through headless Blender, and
Unreal packages show what the editor saved about them, without Unreal. Thumbnails are drawn on the server, framed
the same way every time, so a whole pack can be skimmed at a glance.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/page-dark.webp">
  <img alt="A flight helmet shown full page: a large 3D view beside its facts, tags, materials and downloads" src="docs/img/page-light.webp">
</picture>

The mesh explorer lays every model a search finds on one floor to fly through: those nearby load in 3D, animated
characters move, and those far off stand in as their thumbnails. Each animation in a file becomes an asset of its
own, with a thumbnail that moves, and plays on its character.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/explorer-dark.webp">
  <img alt="The mesh explorer: models and animated characters standing in rows on a floor, each labeled with its name" src="docs/img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/animation-dark.webp">
  <img alt="A grid of animations as moving thumbnails of their characters, with a motion-captured dance open and playing on a woman in a suit beside its tags and downloads" src="docs/img/animation-light.webp">
</picture>

### Loose texture maps become materials

`Rock_BaseColor.png`, `Rock_Normal.png` and `Rock_Roughness.png` become one Rock material on a lit sphere. Hoard
reads the naming of Megascans, Poly Haven, ambientCG, Substance and Unreal, packed maps included, and Unity `.mat`
files too. The full-screen viewer shows a material on a sphere, cube or plane, at its real-world scale, with each
map switched on and off.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/material-dark.webp">
  <img alt="A brick material in the full-screen viewer, on a sphere, with switches for its color, normal, roughness and height maps" src="docs/img/material-light.webp">
</picture>

### Sprite sheets that play

Atlases from TexturePacker, Starling, libGDX, Cocos2d, Godot and DragonBones, Tiled tilesets, Unity images cut into sprites, and tile sheets that come with only a
note of their grid, become one sprite sheet that plays its animations and lists its sprites. Download it repacked for whichever engine you're using: ten formats, each told only what it
can hold.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/sheet-dark.webp">
  <img alt="A character sprite sheet shown full page, one of its animations playing beside its tags and download formats" src="docs/img/sheet-light.webp">
</picture>

### Sounds you can see

Every sound gets a waveform colored by how bright it sounds, so a sharp hit and a long ambience look different
before you play them. Sound library metadata is read (UCS categories, Soundminer and BaseHead fields, loop points,
tempo, root note), MIDI, tracker music, chiptunes and game audio banks (FMOD, Wwise) are rendered so they play like any
other sound, and instruments (SFZ, SF2) play a few notes.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/sound-dark.webp">
  <img alt="A grid of sound effects drawn as colored waveforms, with one open showing its player, tags and takes" src="docs/img/sound-light.webp">
</picture>

### Search that knows what things are

Hoard tags everything itself, offline: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`,
`license:cc0`, and a category from a game-asset tree. Search by words, by color or by what a picture shows, and
ask any texture or sound for "More like this". Point it at any OpenAI-compatible model, local or hosted, and it
writes names and descriptions too.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/search-dark.webp">
  <img alt="A search for wood: a wooden table, bark, planks and a wood surface together, with filters by kind and tag beside them" src="docs/img/search-light.webp">
</picture>

### Straight into your engine

- **Engine plugins** for Godot 4, Unity, Unreal Engine 5 and Lumina: browse the library inside the editor and press
  Add to project. The model comes with its textures, in the right place, imported.
- **`hoard sync`** pulls exactly the files a project names into it, pinned in a lockfile, so every teammate and
  build machine gets the same bytes.
- **Download as** GLB, PNG, WAV, MP3 or a sprite sheet format, converted on the fly, with texture names in your
  studio's convention.
- **AI agents** search, inspect and fetch assets over MCP, and can do anything else the portal does, with the
  permissions of the account or token they sign in with.

### Stored once, kept safe

Every file is stored once by its BLAKE3 hash, so the same texture in five bundles takes the space of one, and
corruption can't go unnoticed. Keep it on local disk or any S3 bucket. Folders you point Hoard at are read, never
changed. Accounts, read-only tokens, single sign-on, HTTPS and HTTP/3 are built in.

### Or just on your computer

Not running a server? The desktop app for Windows, macOS and Linux is the same library in a window of its own.
Install it, pick a folder, and it works offline: no accounts, passwords or server settings, nothing the rest of the
network can reach, and the keys you type in kept in the system's keychain. New versions download in the background
and install when it quits.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/desktop-dark.webp">
  <img alt="The Hoard desktop app in a Windows window: the library's models in a grid, with Littlest Tokyo open in the 3D preview beside its tags and downloads" src="docs/img/desktop-light.webp">
</picture>

<sub>The demo library is mostly CC0 art: models from [Poly Haven](https://polyhaven.com) (glTF and USD), scans
from [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) and the
[Smithsonian](https://3d.si.edu), the Flight Helmet from the
[Khronos glTF samples](https://github.com/KhronosGroup/glTF-Sample-Assets), surfaces from
[ambientCG](https://ambientcg.com), sounds, sprite sheets and fonts from [Kenney](https://kenney.nl), and animated
characters from [Quaternius](https://quaternius.com). Also [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX)
by Glen Fox (CC BY 4.0), and people and their motion capture from
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT).
`node web/scripts/readme-images.mts` makes these pictures and the social card.</sub>

## Installation

Choose how you want to run Hoard:

- **[Desktop app](#desktop)** — your own library on Windows, macOS or Linux.
- **[Docker](#docker)** — a shared library on your server or NAS.
- **[Build from source](docs/DEVELOPMENT.md#build-from-source)** — for development or a custom build.

<a id="desktop"></a>

### Desktop app

Download the [latest release](https://github.com/Azazel-Labs/Hoard/releases/latest): `-setup.exe` for Windows,
`.dmg` for macOS on Apple silicon, or `.AppImage` / `.deb` for Linux. Install it and choose a library folder.

<a id="docker"></a>

### Docker

With Docker and Docker Compose installed, save this minimal setup as `compose.yml`.
The image supports amd64 and arm64:

```yaml
services:
  hoard:
    container_name: hoard
    image: ghcr.io/azazel-labs/hoard:latest
    restart: unless-stopped
    volumes:
      - hoard-config:/config      # database, Settings, backups: small, back it up
      - hoard-library:/library    # your files: big, put it on the disk with room
      - hoard-cache:/cache        # thumbnails, uploads in progress, Blender/ffmpeg: fast disk, can be rebuilt
    ports:
      - "4627:4627"

volumes:
  hoard-config:
  hoard-library:
  hoard-cache:
```

Run this from the folder containing `compose.yml`:

```sh
docker compose up -d
```

Open `http://<host>:4627`, create your account, choose `/library` in setup, and drop in your first pack.
Use `http://localhost:4627` if Docker is running on this computer.

The three volumes keep your settings and database (`/config`), assets (`/library`), and rebuildable cache (`/cache`)
separate. To put assets on a particular disk, replace `hoard-library:/library` with a folder mapping such as
`/mnt/big/hoard:/library`.

For an optional local AI server, use [deploy/compose.yml](deploy/compose.yml).
[Installation and updates](docs/INSTALLATION.md) covers installer details and GPU setup;
[deployment](docs/DEPLOYMENT.md) covers NAS storage, remote access and backups.

## Documentation

The detailed documentation is maintained in English:

- [User reference](docs/REFERENCE.md): importing, searching, converting and using assets in your engine.
- [Store sync](docs/STORE-SYNC.md): bring your Fab library into Hoard, including portable Unreal exports.
- [API reference](docs/API.md): HTTP endpoints for integrations and scripts.
- [Deployment](docs/DEPLOYMENT.md): Docker, remote access, storage and backups.
- [Development](docs/DEVELOPMENT.md): building, testing and contributing.
- [Roadmap](docs/roadmap.md): what comes next.

## Translations

Hoard's portal and server messages come in 31 languages, picked in Settings → Appearance (the browser's language by
default). The first translations were machine-assisted; corrections from native speakers are welcome.
[docs/translations.md](docs/translations.md) explains how.

## Community

Questions, ideas or something to show off? Come say hi on the [Azazel Labs Discord](https://discord.gg/bdwPUNwJv7).
Bugs and feature requests are best filed as [GitHub issues](https://github.com/Azazel-Labs/Hoard/issues), where they won’t get lost.

## License

[MIT No Attribution](LICENSE) (MIT-0): use, copy, modify and redistribute Hoard for any purpose, with no need to
keep the copyright notice. The asset packs you store in Hoard keep their own licenses.
