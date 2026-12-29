<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Installatie](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· Nederlands&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Elk assetpakket dat je hebt, doorzoekbaar, te bekijken en één klik van je game verwijderd.</h3>

Hoard is een assetbibliotheek voor games die je zelf host. Zet er een zip, een Unity-pakket, een Fab-download of een
map met tienduizend bestanden in, en Hoard gaat aan de slag. Modellen draaien in 3D met hun texturen, losse
texturemaps worden materialen, geluiden tekenen hun golfvorm, spritesheets spelen hun animaties af, en alles krijgt
tags, zodat je het vindt door `footsteps gravel` of `rigged low-poly` te typen. Daarna belandt het in Godot, Unity of
Unreal, met alles wat het nodig heeft.

Geen abonnement, geen upload naar andermans cloud, geen prijs per gebruiker: één Docker-image op je eigen server, of een
app op je eigen computer, en het is van jou. Zie het als een assetstore zonder kassa.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="De Hoard-bibliotheek: 3D-modellen in een raster, de grootste eerst (een gescande klif, de Apollo 11-capsule, schepen, Littlest Tokyo), met NASA's Perseverance-rover geopend in het 3D-voorbeeld naast de tags en downloads ervan" src="../img/hero-light.webp">
</picture>

### Bekijk alles voordat je het gebruikt

Modellen openen in 3D met hun texturen, materialen en animaties. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL en voxels
leest Hoard zelf, zonder dat er een 3D-programma geïnstalleerd hoeft te zijn; Blender-bestanden komen binnen via
headless Blender, en Unreal-pakketten laten zien wat de editor erover heeft opgeslagen, zonder Unreal. Miniaturen
worden op de server getekend, elke keer op dezelfde manier in beeld gebracht, zodat je een heel pakket in één
oogopslag doorziet.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Een vliegerhelm op een volledige pagina: een grote 3D-weergave naast de gegevens, tags, materialen en downloads ervan" src="../img/page-light.webp">
</picture>

De mesh-verkenner zet alle modellen die een zoekopdracht vindt op één vloer om tussendoor te vliegen: modellen dichtbij
laden in 3D, geanimeerde personages bewegen en modellen ver weg staan er als hun miniatuur. Elke animatie in een bestand
wordt een eigen asset, met een miniatuur die beweegt, en speelt af op het bijbehorende personage.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="De mesh-verkenner: modellen en geanimeerde personages in rijen op een vloer, elk met een label met de naam" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Een raster van animaties als bewegende miniaturen van hun personages, met een motion-capturedans geopend en afspelend op een vrouw in mantelpak naast de tags en downloads ervan" src="../img/animation-light.webp">
</picture>

### Losse texturemaps worden materialen

`Rock_BaseColor.png`, `Rock_Normal.png` en `Rock_Roughness.png` worden één Rock-materiaal op een belichte bol. Hoard
kent de naamgeving van Megascans, Poly Haven, ambientCG, Substance en Unreal, gecombineerde maps inbegrepen, en ook
Unity-`.mat`-bestanden. De schermvullende viewer toont een materiaal op een bol, kubus of vlak, op ware grootte, en
elke map kan los aan en uit.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Een bakstenen materiaal in de schermvullende viewer, op een bol, met schakelaars voor de kleur-, normal-, roughness- en hoogtemap ervan" src="../img/material-light.webp">
</picture>

### Spritesheets die afspelen

Atlassen uit TexturePacker, Starling, libGDX, Cocos2d en Godot worden één spritesheet die zijn animaties afspeelt en
zijn sprites opsomt. Download hem opnieuw verpakt voor welke engine je ook gebruikt: tien formaten, die elk alleen
krijgen wat ze kunnen bevatten.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Een spritesheet van een personage op een volledige pagina, met een van de animaties die afspeelt naast de tags en downloadformaten ervan" src="../img/sheet-light.webp">
</picture>

### Geluiden die je kunt zien

Elk geluid krijgt een golfvorm die gekleurd is naar hoe helder het klinkt, zodat een scherpe klap en een lange
ambience er anders uitzien voordat je ze afspeelt. Metadata van geluidsbibliotheken wordt gelezen (UCS-categorieën,
velden van Soundminer en BaseHead, looppunten, tempo, grondtoon), en MIDI- en trackermuziek wordt gerenderd zodat die
afspeelt zoals elk ander geluid.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Een raster van geluidseffecten getekend als gekleurde golfvormen, met één geopend dat zijn speler, tags en takes toont" src="../img/sound-light.webp">
</picture>

### Zoeken dat weet wat dingen zijn

Hoard tagt alles zelf, offline: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0`, en een
categorie uit een boom voor game-assets. Zoek op woorden, op kleur of op wat een afbeelding laat zien, en vraag bij
elke textuur of elk geluid om “Meer zoals dit”. Wijs het een OpenAI-compatibel model aan, lokaal of gehost, en het
schrijft ook namen en beschrijvingen.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Een zoekopdracht naar hout: een houten tafel, schors, planken en een houtoppervlak bij elkaar, met filters op soort en tag ernaast" src="../img/search-light.webp">
</picture>

### Rechtstreeks in je engine

- **Engine-plugins** voor Godot 4, Unity, Unreal Engine 5 en Lumina: blader door de bibliotheek in de editor en druk op
  Toevoegen aan project. Het model komt mee met zijn texturen, op de juiste plek, geïmporteerd.
- **`hoard sync`** haalt precies de bestanden binnen die een project noemt, vastgelegd in een lockfile, zodat elke
  teamgenoot en elke buildmachine dezelfde bytes krijgt.
- **Downloaden als** GLB, PNG, WAV, MP3 of een spritesheetformaat, ter plekke geconverteerd, met texturenamen volgens
  de conventie van je studio.
- **AI-agents** zoeken, inspecteren en halen assets op via MCP, en kunnen alles wat het portaal kan, met de rechten
  van het account of token waarmee ze inloggen.

### Eén keer opgeslagen, veilig bewaard

Elk bestand wordt één keer opgeslagen aan de hand van zijn BLAKE3-hash, zodat dezelfde textuur in vijf bundels de
ruimte van één inneemt, en beschadiging niet onopgemerkt kan blijven. Bewaar het op een lokale schijf of in een
willekeurige S3-bucket. Mappen waar je Hoard op richt worden gelezen, nooit gewijzigd. Accounts, alleen-lezentokens,
single sign-on, HTTPS en HTTP/3 zijn ingebouwd.

### Of gewoon op je computer

Draai je geen server? De desktop-app voor Windows, macOS en Linux is dezelfde bibliotheek in een eigen venster.
Installeer hem, kies een map en hij werkt offline: geen accounts, wachtwoorden of serverinstellingen, niets wat de rest
van het netwerk kan bereiken, en de sleutels die je invoert bewaard in de sleutelhanger van het systeem. Nieuwe versies
worden op de achtergrond gedownload en geïnstalleerd wanneer je de app afsluit.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="De Hoard-desktop-app in een Windows-venster: de modellen uit de bibliotheek in een raster, met Littlest Tokyo geopend in het 3D-voorbeeld naast de tags en downloads ervan" src="../img/desktop-light.webp">
</picture>

<sub>De demobibliotheek bestaat grotendeels uit CC0-art: modellen van [Poly Haven](https://polyhaven.com) (glTF en USD),
scans van [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) en het
[Smithsonian](https://3d.si.edu), de Flight Helmet uit de
[glTF-voorbeelden van Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets), oppervlakken van
[ambientCG](https://ambientcg.com), geluiden, spritesheets en lettertypen van [Kenney](https://kenney.nl) en geanimeerde
personages van [Quaternius](https://quaternius.com). Verder [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX)
van Glen Fox (CC BY 4.0), en mensen met hun motion capture van
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT).
`node web/scripts/readme-images.mts` maakt deze afbeeldingen en de social card.</sub>

<a id="installation"></a>

## Installatie

- [De desktop-app installeren](#desktop) (Windows, macOS, Linux)
- [Installeren met Docker](#docker)
- [Bouwen vanaf de broncode](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### De desktop-app installeren

Download hem van de [nieuwste release](https://github.com/Azazel-Labs/Hoard/releases/latest): de `-setup.exe` voor
Windows, de `.dmg` voor macOS op een Mac met Apple-chip, de `.AppImage` of `.deb` voor Linux. Op Windows installeert hij
alleen voor jou, zonder om beheerdersrechten te vragen. De installatieprogramma's zijn nog niet door Apple of Microsoft
ondertekend, dus Windows vraagt het eerst voordat het installatieprogramma wordt uitgevoerd (Meer informatie → Toch
uitvoeren) en macOS voordat de app de eerste keer opent (Systeeminstellingen → Privacy en beveiliging → Open toch).

De eerste keer dat hij opent, vraagt hij waar de bibliotheek moet komen. Al het andere staat in Instellingen, net als op
een server.

Daarna houdt hij zichzelf up-to-date, zonder dat je ergens op hoeft te klikken: een nieuwe release wordt op de
achtergrond gedownload en geïnstalleerd zodra je hem afsluit, dus de volgende keer dat je Hoard opent, is het de nieuwe
versie. Een `.deb` werk je bij door de volgende te installeren.

<a id="docker"></a>

### Installeren met Docker

Sla dit op als `compose.yml`:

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

Elk volume kan in plaats daarvan een map zijn op de schijf die er het best bij past: `/mnt/big/hoard:/library` zet je
bestanden op de grote schijf, terwijl de database klein en makkelijk te back-uppen blijft. Mappen die je mount, hebben
geen chown nodig: Hoard neemt `/config` en `/cache` over en draait als de eigenaar van `/library` (stel `PUID` en
`PGID` in om zelf een gebruiker te kiezen).

Start het daarna:

```sh
docker compose up -d
```

Open `http://<host>:4627`, maak je account aan, kies `/library` tijdens het instellen en voeg je eerste pakket toe.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Documentatie

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Vertalingen

Het portaal en de serverberichten van Hoard zijn er in 31 talen, te kiezen in Instellingen → Weergave (standaard de
taal van de browser). De eerste vertalingen zijn met hulp van machines gemaakt; correcties van moedertaalsprekers zijn
welkom. [docs/translations.md](../translations.md) legt uit hoe.

## Community

Vragen, ideeën of iets om te laten zien? Kom gedag zeggen op de [Discord van Azazel Labs](https://discord.gg/bdwPUNwJv7). Bugs en functieverzoeken meld je het best als [GitHub-issues](https://github.com/Azazel-Labs/Hoard/issues), daar raken ze niet zoek.

## Licentie

[MIT No Attribution](../../LICENSE) (MIT-0): gebruik, kopieer, wijzig en verspreid Hoard voor elk doel, zonder dat je
de copyrightvermelding hoeft te behouden. De assetpakketten die je in Hoard opslaat, houden hun eigen licenties.
