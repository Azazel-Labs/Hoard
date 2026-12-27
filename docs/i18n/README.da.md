<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Installation](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· Dansk&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Hver asset-pakke, du ejer, søgbar, med forhåndsvisning og ét klik fra dit spil.</h3>

Hoard er et selvhostet bibliotek til spil-assets. Smid en zip-fil, en Unity-pakke, en Fab-download eller en mappe med ti
tusind filer ind, og Hoard går i gang. Modeller drejer rundt i 3D med deres teksturer, løse teksturmaps bliver til
materialer, lyde tegner deres bølgeformer, sprite-ark afspiller deres animationer, og alt bliver tagget, så du finder
det ved at skrive `footsteps gravel` eller `rigged low-poly`. Derefter lander det i Godot, Unity eller Unreal med alt,
hvad det har brug for.

Intet abonnement, ingen upload til andres sky, ingen pris pr. bruger: ét Docker-image på din egen server, eller en app
på din egen computer, og det er dit. Tænk på det som en asset-butik uden kasse.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Hoard-biblioteket: 3D-modeller i et gitter, de største først (en scannet klippe, Apollo 11-kapslen, skibe, Littlest Tokyo), med NASA's Perseverance-rover åben i 3D-forhåndsvisningen ved siden af dens tags og downloads" src="../img/hero-light.webp">
</picture>

### Se alt, før du bruger det

Modeller åbner i 3D med deres teksturer, materialer og animationer. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL og voxels
læses af Hoard selv, uden at der skal være et 3D-program installeret; Blender-filer kommer ind via en headless Blender,
og Unreal-pakker viser, hvad editoren har gemt om dem, uden Unreal. Miniaturer tegnes på serveren, indrammet på samme
måde hver gang, så en hel pakke kan skimmes med et enkelt blik.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="En flyverhjelm vist på hele siden: en stor 3D-visning ved siden af dens fakta, tags, materialer og downloads" src="../img/page-light.webp">
</picture>

Mesh-udforskeren stiller alle de modeller, en søgning finder, op på ét gulv, som du kan flyve rundt over: dem tæt på
indlæses i 3D, animerede figurer bevæger sig, og dem langt væk vises som deres miniaturer. Hver animation i en fil
bliver sit eget asset med en miniature, der bevæger sig, og afspilles på sin figur.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Mesh-udforskeren: modeller og animerede figurer, der står i rækker på et gulv, hver mærket med sit navn" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Et gitter af animationer som bevægelige miniaturer af deres figurer, med en dans optaget med motion capture åben og i gang på en kvinde i jakkesæt ved siden af dens tags og downloads" src="../img/animation-light.webp">
</picture>

### Løse teksturmaps bliver til materialer

`Rock_BaseColor.png`, `Rock_Normal.png` og `Rock_Roughness.png` bliver til ét Rock-materiale på en belyst kugle. Hoard
forstår navngivningen fra Megascans, Poly Haven, ambientCG, Substance og Unreal, pakkede maps inklusive, og også Unitys
`.mat`-filer. Fuldskærmsfremviseren viser et materiale på en kugle, terning eller flade i dets virkelige størrelse, og
hvert map kan slås til og fra.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Et murstensmateriale i fuldskærmsfremviseren på en kugle, med kontakter til dets farve-, normal-, ruheds- og højdemaps" src="../img/material-light.webp">
</picture>

### Sprite-ark, der afspilles

Atlasser fra TexturePacker, Starling, libGDX, Cocos2d og Godot bliver til ét sprite-ark, der afspiller sine animationer
og viser sine sprites. Download det pakket om til den motor, du bruger: ti formater, som hver kun får det, de kan rumme.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Et figur-sprite-ark vist på hele siden, hvor en af dets animationer afspilles ved siden af dets tags og downloadformater" src="../img/sheet-light.webp">
</picture>

### Lyde, du kan se

Hver lyd får en bølgeform farvet efter, hvor lys den lyder, så et skarpt slag og en lang ambience ser forskellige ud,
før du afspiller dem. Metadata fra lydbiblioteker læses (UCS-kategorier, Soundminer- og BaseHead-felter, loop-punkter,
tempo, grundtone), og MIDI- og tracker-musik renderes, så den afspilles som enhver anden lyd.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Et gitter af lydeffekter tegnet som farvede bølgeformer, hvor én er åben og viser sin afspiller, sine tags og takes" src="../img/sound-light.webp">
</picture>

### Søgning, der ved, hvad tingene er

Hoard tagger alt selv, offline: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0` og en
kategori fra et træ over spil-assets. Søg på ord, på farve eller på, hvad et billede viser, og bed enhver tekstur eller
lyd om »Mere som dette«. Forbind det til en hvilken som helst OpenAI-kompatibel model, lokal eller hostet, så skriver
den også navne og beskrivelser.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="En søgning efter »wood«: et træbord, bark, planker og en træoverflade sammen, med filtre efter type og tag ved siden af" src="../img/search-light.webp">
</picture>

### Direkte ind i din motor

- **Motor-plugins** til Godot 4, Unity, Unreal Engine 5 og Lumina: gennemse biblioteket inde i editoren, og tryk på Føj til
  projekt. Modellen kommer med sine teksturer, på det rigtige sted, importeret.
- **`hoard sync`** henter præcis de filer, et projekt angiver, ind i projektet, fastlåst i en lockfil, så alle på holdet
  og alle build-maskiner får de samme bytes.
- **Download som** GLB, PNG, WAV, MP3 eller et sprite-ark-format, konverteret i farten, med teksturnavne efter dit
  studies konvention.
- **AI-agenter** søger i, undersøger og henter assets via MCP og kan alt andet, portalen kan, med de rettigheder,
  kontoen eller tokenet de logger ind med, har.

### Gemt én gang, holdt sikkert

Hver fil gemmes én gang efter sin BLAKE3-hash, så den samme tekstur i fem bundter kun fylder som én, og korruption ikke
kan gå ubemærket hen. Hav det på en lokal disk eller i en hvilken som helst S3-bucket. Mapper, du peger Hoard på, bliver
læst, aldrig ændret. Konti, skrivebeskyttede tokens, single sign-on, HTTPS og HTTP/3 er indbygget.

### Eller bare på din computer

Kører du ikke en server? Desktopappen til Windows, macOS og Linux er det samme bibliotek i sit eget vindue. Installér
den, vælg en mappe, og den virker offline: ingen konti, adgangskoder eller serverindstillinger, intet som resten af
netværket kan nå, og de nøgler, du indtaster, gemmes i systemets nøglering. Nye versioner hentes i baggrunden og
installeres, når den afsluttes.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Hoard-desktopappen i et Windows-vindue: bibliotekets modeller i et gitter, med Littlest Tokyo åben i 3D-forhåndsvisningen ved siden af dens tags og downloads" src="../img/desktop-light.webp">
</picture>

<sub>Demobiblioteket er overvejende CC0-grafik: modeller fra [Poly Haven](https://polyhaven.com) (glTF og USD),
scanninger fra [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) og
[Smithsonian](https://3d.si.edu), Flight Helmet fra
[Khronos' glTF-eksempler](https://github.com/KhronosGroup/glTF-Sample-Assets), overflader fra
[ambientCG](https://ambientcg.com), lyde, sprite-ark og skrifttyper fra [Kenney](https://kenney.nl) og animerede figurer
fra [Quaternius](https://quaternius.com). Desuden [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) af Glen Fox
(CC BY 4.0) samt mennesker og deres motion capture fra
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT).
`node web/scripts/readme-images.mts` laver disse billeder og det sociale kort.</sub>

<a id="installation"></a>

## Installation

- [Installation af desktopappen](#desktop) (Windows, macOS, Linux)
- [Installation med Docker](#docker)
- [Byg fra kildekoden](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Installation af desktopappen

Hent den fra den [seneste udgivelse](https://github.com/Azazel-Labs/Hoard/releases/latest): `-setup.exe` til Windows,
`.dmg` til macOS på Apple silicon, `.AppImage` eller `.deb` til Linux. På Windows installeres den kun for dig, uden at
der spørges efter en administrator. Installationsprogrammerne er endnu ikke signeret af Apple eller Microsoft, så
Windows spørger, før installationsprogrammet køres (Flere oplysninger → Kør alligevel), og macOS, før appen åbnes første
gang (Systemindstillinger → Anonymitet & sikkerhed → Åbn alligevel).

Første gang den åbner, spørger den, hvor biblioteket skal ligge. Alt andet findes under Indstillinger, ligesom på en
server.

Derefter holder den sig selv opdateret, uden at du skal klikke på noget: en ny udgivelse hentes i baggrunden og
installeres, når du lukker appen, så næste gang du åbner Hoard, er det den nye version. En `.deb` opdateres ved at
installere den næste.

<a id="docker"></a>

### Installation med Docker

Gem dette som `compose.yml`:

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

Hvert volume kan i stedet være en mappe på den disk, der passer bedst: `/mnt/big/hoard:/library` lægger dine filer på
den store disk, mens databasen forbliver lille og nem at sikkerhedskopiere. Mapper, du monterer, kræver ingen chown:
Hoard overtager `/config` og `/cache` og kører som den, der ejer `/library` (angiv `PUID` og `PGID` for selv at vælge
en bruger).

Start den derefter:

```sh
docker compose up -d
```

Åbn `http://<host>:4627`, opret din konto, vælg `/library` under opsætningen, og tilføj din første pakke.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Dokumentation

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Oversættelser

Hoards portal og servermeddelelser findes på 31 sprog og vælges under Indstillinger → Udseende (som standard browserens
sprog). De første oversættelser blev lavet med hjælp fra maskinoversættelse; rettelser fra modersmålstalende er velkomne. [docs/translations.md](../translations.md) forklarer hvordan.

## Fællesskab

Spørgsmål, idéer eller noget at vise frem? Kig forbi på [Azazel Labs’ Discord](https://discord.gg/bdwPUNwJv7). Fejl og ønsker til funktioner meldes bedst som [GitHub-issues](https://github.com/Azazel-Labs/Hoard/issues), hvor de ikke bliver væk.

## Licens

[MIT No Attribution](../../LICENSE) (MIT-0): brug, kopiér, ændr og videredistribuér Hoard til ethvert formål uden at
skulle bevare copyrightmeddelelsen. De asset-pakker, du gemmer i Hoard, beholder deres egne licenser.
