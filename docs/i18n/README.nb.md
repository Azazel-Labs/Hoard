<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Installasjon](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· Norsk&nbsp;bokmål&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Hver ressurspakke du eier, søkbar, med forhåndsvisning og ett klikk unna spillet ditt.</h3>

Hoard er et selvhostet bibliotek for spillressurser. Slipp inn en zip-fil, en Unity-pakke, en Fab-nedlasting eller en
mappe med ti tusen filer, så setter Hoard i gang. Modeller roterer i 3D med teksturene sine, løse teksturkart blir
materialer, lyder tegner bølgeformene sine, spriteark spiller animasjonene sine, og alt blir tagget, så du finner det
ved å skrive `footsteps gravel` eller `rigged low-poly`. Deretter havner det i Godot, Unity eller Unreal med alt det
trenger.

Ingen abonnement, ingen opplasting til noens sky, ingen pris per bruker: ett Docker-image på din egen server, eller en
app på din egen datamaskin, og det er ditt. Tenk på det som en ressursbutikk uten kasse.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Hoard-biblioteket: 3D-modeller i et rutenett, de største først (en skannet klippe, Apollo 11-kapselen, skip, Littlest Tokyo), med NASAs Perseverance-rover åpen i 3D-forhåndsvisningen ved siden av taggene og nedlastingene" src="../img/hero-light.webp">
</picture>

### Se alt før du bruker det

Modeller åpnes i 3D med teksturer, materialer og animasjoner. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL og voksler leses
av Hoard selv, uten at noe 3D-program er installert; Blender-filer kommer inn via Blender uten grensesnitt, og
Unreal-pakker viser hva editoren lagret om dem, uten Unreal. Miniatyrbilder tegnes på serveren, beskåret likt hver gang,
så en hel pakke kan skummes med ett blikk.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="En flyhjelm vist på hel side: en stor 3D-visning ved siden av fakta, tagger, materialer og nedlastinger" src="../img/page-light.webp">
</picture>

Mesh-utforskeren legger alle modellene et søk finner, på ett gulv du kan fly rundt over: de som er nær, lastes i 3D,
animerte figurer beveger seg, og de som er langt unna, vises som miniatyrbildene sine. Hver animasjon i en fil blir en
egen ressurs, med et miniatyrbilde som beveger seg, og spilles av på figuren sin.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Mesh-utforskeren: modeller og animerte figurer som står i rader på et gulv, hver merket med navnet sitt" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Et rutenett med animasjoner som bevegelige miniatyrbilder av figurene sine, med en motion capture-dans åpen og i avspilling på en kvinne i dress ved siden av taggene og nedlastingene" src="../img/animation-light.webp">
</picture>

### Løse teksturkart blir materialer

`Rock_BaseColor.png`, `Rock_Normal.png` og `Rock_Roughness.png` blir ett Rock-materiale på en opplyst kule. Hoard
forstår navngivingen til Megascans, Poly Haven, ambientCG, Substance og Unreal, også pakkede kart, og leser Unitys
`.mat`-filer også. Fullskjermvisningen viser et materiale på en kule, kube eller flate, i virkelig skala, og hvert kart
kan slås av og på.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Et mursteinsmateriale i fullskjermvisningen, på en kule, med brytere for farge-, normal-, ruhets- og høydekartene" src="../img/material-light.webp">
</picture>

### Spriteark som spiller

Atlas fra TexturePacker, Starling, libGDX, Cocos2d og Godot blir ett spriteark som spiller animasjonene sine og lister
opp spritene sine. Last det ned pakket om for den motoren du bruker: ti formater, og hvert får bare det det kan romme.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Et spriteark for en figur vist på hel side, med én av animasjonene som spilles ved siden av taggene og nedlastingsformatene" src="../img/sheet-light.webp">
</picture>

### Lyder du kan se

Hver lyd får en bølgeform farget etter hvor lys den låter, så et skarpt slag og en lang ambiens ser forskjellige ut før
du spiller dem av. Metadata fra lydbiblioteker leses (UCS-kategorier, Soundminer- og BaseHead-felt, looppunkter, tempo,
grunntone), og MIDI- og trackermusikk rendres så den spilles som hvilken som helst annen lyd.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Et rutenett av lydeffekter tegnet som fargede bølgeformer, med én åpen som viser avspilleren, taggene og opptakene" src="../img/sound-light.webp">
</picture>

### Søk som vet hva ting er

Hoard tagger alt selv, uten nett: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0` og en
kategori fra et tre for spillressurser. Søk med ord, med farge eller etter hva et bilde viser, og be enhver tekstur
eller lyd om «Mer som dette». Pek det mot en hvilken som helst OpenAI-kompatibel modell, lokal eller i skyen, så skriver
det navn og beskrivelser også.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Et søk etter wood: et trebord, bark, planker og en treoverflate sammen, med filtre etter type og tagg ved siden av" src="../img/search-light.webp">
</picture>

### Rett inn i motoren din

- **Motorutvidelser** for Godot 4, Unity, Unreal Engine 5 og Lumina: bla gjennom biblioteket inne i editoren og trykk Legg til i
  prosjekt. Modellen kommer med teksturene sine, på riktig sted, importert.
- **`hoard sync`** henter nøyaktig de filene et prosjekt navngir inn i prosjektet, låst i en låsefil, så hver lagkamerat
  og byggemaskin får de samme bytene.
- **Last ned som** GLB, PNG, WAV, MP3 eller et spritearkformat, konvertert fortløpende, med teksturnavn etter studioets
  konvensjon.
- **AI-agenter** søker i, undersøker og henter ressurser over MCP, og kan gjøre alt annet portalen gjør, med
  rettighetene til kontoen eller tokenet de logger på med.

### Lagret én gang, holdt trygt

Hver fil lagres én gang etter BLAKE3-hashen sin, så den samme teksturen i fem pakker tar plassen til én, og korrupsjon
kan ikke gå ubemerket hen. Ha det på lokal disk eller i en hvilken som helst S3-bøtte. Mapper du peker Hoard mot, leses,
men endres aldri. Kontoer, skrivebeskyttede tokener, enkel pålogging, HTTPS og HTTP/3 er innebygd.

### Eller bare på datamaskinen din

Kjører du ikke en server? Skrivebordsappen for Windows, macOS og Linux er det samme biblioteket i et eget vindu.
Installer den, velg en mappe, og den virker uten nett: ingen kontoer, passord eller serverinnstillinger, ingenting
resten av nettverket kan nå, og nøklene du skriver inn lagres i systemets nøkkelring. Nye versjoner lastes ned i
bakgrunnen og installeres når du avslutter.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Hoard-skrivebordsappen i et Windows-vindu: bibliotekets modeller i et rutenett, med Littlest Tokyo åpen i 3D-forhåndsvisningen ved siden av taggene og nedlastingene" src="../img/desktop-light.webp">
</picture>

<sub>Demobiblioteket er stort sett CC0-kunst: modeller fra [Poly Haven](https://polyhaven.com) (glTF og USD), skanninger
fra [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) og [Smithsonian](https://3d.si.edu),
Flight Helmet fra [Khronos' glTF-eksempler](https://github.com/KhronosGroup/glTF-Sample-Assets), overflater fra
[ambientCG](https://ambientcg.com), lyder, spriteark og fonter fra [Kenney](https://kenney.nl), og animerte figurer fra
[Quaternius](https://quaternius.com). I tillegg [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) av Glen Fox
(CC BY 4.0), og mennesker med tilhørende motion capture fra
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT).
`node web/scripts/readme-images.mts` lager disse bildene og delingskortet.</sub>

<a id="installation"></a>

## Installasjon

- [Installere skrivebordsappen](#desktop) (Windows, macOS, Linux)
- [Installere med Docker](#docker)
- [Bygge fra kildekoden](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Installere skrivebordsappen

Last den ned fra [siste versjon](https://github.com/Azazel-Labs/Hoard/releases/latest): `-setup.exe` for Windows, `.dmg`
for macOS på Mac med Apple-chip, `.AppImage` eller `.deb` for Linux. På Windows installeres den bare for deg, uten å be
om administratortilgang. Installasjonsprogrammene er ikke signert av Apple eller Microsoft ennå, så Windows spør før det
kjører installasjonsprogrammet (Mer informasjon → Kjør likevel), og macOS før appen åpnes første gang
(Systeminnstillinger → Personvern og sikkerhet → Åpne likevel).

Første gang den åpnes, spør den hvor biblioteket skal ligge. Alt annet ligger i Innstillinger, som på en server.

Etter det holder den seg oppdatert av seg selv, uten at du trenger å klikke på noe: en ny versjon lastes ned i
bakgrunnen og installeres når du avslutter, så neste gang du åpner Hoard, er det den nye versjonen. En `.deb` oppdateres
ved å installere den neste.

<a id="docker"></a>

### Installere med Docker

Lagre dette som `compose.yml`:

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

Hvert volum kan i stedet være en mappe på den disken som passer best: `/mnt/big/hoard:/library` legger filene dine på den
store disken, mens databasen forblir liten og enkel å sikkerhetskopiere. Mapper du monterer, trenger ingen chown: Hoard tar over
`/config` og `/cache` og kjører som den som eier `/library` (sett `PUID` og `PGID` for å velge en bruker selv).

Start den deretter:

```sh
docker compose up -d
```

Åpne `http://<host>:4627`, opprett kontoen din, velg `/library` under oppsettet og legg til din første pakke.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Dokumentasjon

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Oversettelser

Hoards portal og servermeldinger finnes på 31 språk, og velges under Innstillinger → Utseende (nettleserens språk som
standard). De første oversettelsene ble laget med maskinhjelp; rettelser fra morsmålsbrukere er velkomne. [docs/translations.md](../translations.md) forklarer hvordan.

## Fellesskap

Spørsmål, idéer eller noe å vise fram? Stikk innom [Azazel Labs’ Discord](https://discord.gg/bdwPUNwJv7). Feil og ønsker om funksjoner meldes best som [GitHub-issues](https://github.com/Azazel-Labs/Hoard/issues), der de ikke blir borte.

## Lisens

[MIT No Attribution](../../LICENSE) (MIT-0): bruk, kopier, endre og videredistribuer Hoard til et hvilket som helst formål, uten at
opphavsrettsmerknaden må beholdes. Ressurspakkene du lagrer i Hoard, beholder sine egne lisenser.
