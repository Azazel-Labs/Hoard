<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Installation](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· Svenska&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Alla resurspaket du äger: sökbara, förhandsvisade och ett klick från ditt spel.</h3>

Hoard är ett resursbibliotek för spel som du driftar själv. Släpp in en zip-fil, ett Unity-paket, en nedladdning från
Fab eller en mapp med tiotusen filer, så sätter Hoard igång. Modeller snurrar i 3D med sina texturer, lösa texturkartor
blir material, ljud ritar upp sina vågformer, spriteark spelar sina animationer och allt taggas, så att du hittar det
genom att skriva `footsteps gravel` eller `rigged low-poly`. Sedan landar det i Godot, Unity eller Unreal med allt det
behöver.

Ingen prenumeration, ingen uppladdning till någon annans moln, inget pris per användare: en Docker-avbild på din egen
server, eller en app på din egen dator, och den är din. Se det som en resursbutik utan kassa.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Hoard-biblioteket: 3D-modeller i ett rutnät, de största först (en skannad klippa, Apollo 11-kapseln, skepp, Littlest Tokyo), med Nasas Perseverance-rover öppen i 3D-förhandsvisningen bredvid dess taggar och nedladdningar" src="../img/hero-light.webp">
</picture>

### Se allt innan du använder det

Modeller öppnas i 3D med sina texturer, material och animationer. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL och voxlar
läses av Hoard själv, utan att något 3D-program behöver vara installerat; Blender-filer kommer in via Blender utan
gränssnitt (headless), och Unreal-paket visar vad redigeraren sparade om dem, utan Unreal. Miniatyrer ritas på servern
och ramas in på samma sätt varje gång, så att ett helt paket kan skummas igenom med en blick.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="En pilothjälm visad på helsida: en stor 3D-vy bredvid dess fakta, taggar, material och nedladdningar" src="../img/page-light.webp">
</picture>

Mesh-utforskaren ställer upp varje modell som en sökning hittar på ett och samma golv att flyga runt bland: de som står
nära laddas i 3D, animerade figurer rör sig och de som står långt bort visas som sina miniatyrer. Varje animation i en
fil blir en egen resurs, med en miniatyr som rör sig, och spelas upp på sin figur.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Mesh-utforskaren: modeller och animerade figurer som står i rader på ett golv, var och en märkt med sitt namn" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Ett rutnät av animationer som rörliga miniatyrer av sina figurer, med en dans inspelad med motion capture öppen och uppspelad på en kvinna i kostym bredvid dess taggar och nedladdningar" src="../img/animation-light.webp">
</picture>

### Lösa texturkartor blir material

`Rock_BaseColor.png`, `Rock_Normal.png` och `Rock_Roughness.png` blir ett enda Rock-material på en belyst sfär. Hoard
förstår namngivningen från Megascans, Poly Haven, ambientCG, Substance och Unreal, packade kartor inräknade, och Unitys
`.mat`-filer också. Helskärmsvisaren visar ett material på en sfär, en kub eller ett plan, i dess verkliga skala, där
varje karta kan slås på och av.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Ett tegelmaterial i helskärmsvisaren, på en sfär, med reglage för färg-, normal-, grovhets- och höjdkartorna" src="../img/material-light.webp">
</picture>

### Spriteark som spelas upp

Atlaser från TexturePacker, Starling, libGDX, Cocos2d och Godot blir ett enda spriteark som spelar upp sina animationer
och listar sina sprites. Ladda ner det ompackat för den motor du använder: tio format, där vart och ett bara får det som
det kan rymma.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Ett spriteark för en figur visat på helsida, där en av dess animationer spelas upp bredvid taggarna och nedladdningsformaten" src="../img/sheet-light.webp">
</picture>

### Ljud du kan se

Varje ljud får en vågform som färgas efter hur ljust det låter, så att ett skarpt slag och en lång ambiens ser olika ut
innan du spelar upp dem. Metadata från ljudbibliotek läses (UCS-kategorier, fält från Soundminer och BaseHead,
looppunkter, tempo, grundton), och MIDI- och trackermusik renderas så att den spelas upp som vilket annat ljud som
helst.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Ett rutnät med ljudeffekter ritade som färgade vågformer, där ett är öppet och visar sin spelare, sina taggar och tagningar" src="../img/sound-light.webp">
</picture>

### Sökning som vet vad saker är

Hoard taggar allt själv, offline: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0`, och en
kategori ur ett träd för spelresurser. Sök med ord, efter färg eller efter vad en bild föreställer, och be vilken textur
eller vilket ljud som helst om ”Fler som den här”. Peka Hoard mot valfri OpenAI-kompatibel modell, lokal eller i molnet,
så skriver den namn och beskrivningar också.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="En sökning efter trä: ett träbord, bark, plankor och en träyta tillsammans, med filter efter typ och tagg bredvid" src="../img/search-light.webp">
</picture>

### Direkt in i din spelmotor

- **Motorplugins** för Godot 4, Unity, Unreal Engine 5 och Lumina: bläddra i biblioteket inifrån redigeraren och tryck på Lägg
  till i projekt. Modellen kommer med sina texturer, på rätt plats, importerad.
- **`hoard sync`** hämtar in exakt de filer som ett projekt namnger, låsta i en låsfil, så att varje lagkamrat och
  byggmaskin får samma byte.
- **Ladda ner som** GLB, PNG, WAV, MP3 eller ett spritearkformat, konverterat i farten, med texturnamn enligt din
  studios konvention.
- **AI-agenter** söker efter, inspekterar och hämtar resurser via MCP, och kan göra allt annat portalen gör, med
  behörigheterna hos kontot eller token de loggar in med.

### Lagras en gång, hålls säkert

Varje fil lagras en gång utifrån sin BLAKE3-hash, så att samma textur i fem paket bara tar upp platsen för en, och
korruption kan inte gå obemärkt förbi. Förvara biblioteket på lokal disk eller i valfri S3-bucket. Mappar som du pekar
Hoard mot läses men ändras aldrig. Konton, skrivskyddade token, enkel inloggning (SSO), HTTPS och HTTP/3 är inbyggda.

### Eller bara på din dator

Kör du ingen server? Skrivbordsappen för Windows, macOS och Linux är samma bibliotek i ett eget fönster. Installera den,
välj en mapp, och den fungerar offline: inga konton, lösenord eller serverinställningar, inget som resten av nätverket
kan nå, och nycklarna du skriver in sparas i systemets nyckelring. Nya versioner laddas ner i bakgrunden och installeras
när du avslutar appen.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Hoards skrivbordsapp i ett Windows-fönster: bibliotekets modeller i ett rutnät, med Littlest Tokyo öppen i 3D-förhandsvisningen bredvid dess taggar och nedladdningar" src="../img/desktop-light.webp">
</picture>

<sub>Demobiblioteket består mest av CC0-grafik: modeller från [Poly Haven](https://polyhaven.com) (glTF och USD),
skanningar från [Nasa](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) och
[Smithsonian](https://3d.si.edu), Flight Helmet från
[Khronos glTF-exempel](https://github.com/KhronosGroup/glTF-Sample-Assets), ytor från
[ambientCG](https://ambientcg.com), ljud, spriteark och typsnitt från [Kenney](https://kenney.nl) och animerade figurer
från [Quaternius](https://quaternius.com). Dessutom [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) av Glen
Fox (CC BY 4.0), och människor och deras rörelseinspelningar från
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT). `node web/scripts/readme-images.mts`
skapar de här bilderna och delningsbilden.</sub>

<a id="installation"></a>

## Installation

- [Installera skrivbordsappen](#desktop) (Windows, macOS, Linux)
- [Installera med Docker](#docker)
- [Bygg från källkod](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Installera skrivbordsappen

Ladda ner den från [den senaste versionen](https://github.com/Azazel-Labs/Hoard/releases/latest): `-setup.exe` för
Windows, `.dmg` för macOS på Apple silicon, `.AppImage` eller `.deb` för Linux. På Windows installeras den bara för dig,
utan att be om administratörsbehörighet. Installationsprogrammen är ännu inte signerade av Apple eller Microsoft, så
Windows frågar innan installationsprogrammet körs (Mer information → Kör ändå) och macOS innan appen öppnas första
gången (Systeminställningar → Integritet och säkerhet → Öppna ändå).

Första gången den öppnas frågar den var biblioteket ska ligga. Allt annat finns i Inställningar, precis som på en
server.

Sedan håller den sig uppdaterad på egen hand, utan att du behöver klicka på något: en ny version laddas ner i bakgrunden
och installeras när du avslutar, så nästa gång du öppnar Hoard är det den nya versionen. En `.deb` uppdateras genom att
man installerar nästa.

<a id="docker"></a>

### Installera med Docker

Spara detta som `compose.yml`:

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

Varje volym kan i stället vara en mapp på den disk som passar den bäst: `/mnt/big/hoard:/library` lägger dina filer på den stora
disken, medan databasen förblir liten och lätt att säkerhetskopiera. Mappar som du monterar behöver ingen chown: Hoard tar över
`/config` och `/cache` och körs som den som äger `/library` (ange `PUID` och `PGID` för att välja en användare själv).

Starta det sedan:

```sh
docker compose up -d
```

Öppna `http://<host>:4627`, skapa ditt konto, välj `/library` under inställningen och lägg till ditt första paket.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Dokumentation

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Översättningar

Hoards portal och servermeddelanden finns på 31 språk, som väljs i Inställningar → Utseende (webbläsarens språk som
standard). De första översättningarna gjordes med maskinhjälp; rättelser från personer med språket som modersmål är välkomna. [docs/translations.md](../translations.md) förklarar hur.

## Gemenskap

Frågor, idéer eller något att visa upp? Kom och säg hej på [Azazel Labs Discord](https://discord.gg/bdwPUNwJv7). Buggar och önskemål om funktioner rapporteras bäst som [GitHub-issues](https://github.com/Azazel-Labs/Hoard/issues), där de inte försvinner.

## Licens

[MIT No Attribution](../../LICENSE) (MIT-0): använd, kopiera, ändra och distribuera Hoard i vilket syfte som helst, utan att behöva
behålla upphovsrättsmeddelandet. Resurspaketen som du lagrar i Hoard behåller sina egna licenser.
