<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Telepítés](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· Magyar&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Minden assetcsomagja kereshető, előnézetben megnézhető, és egy kattintásnyira van a játékától.</h3>

A Hoard saját szerveren futó könyvtár játékassetekhez. Dobjon be egy zipet, egy Unity-csomagot, egy Fab-letöltést vagy
egy tízezer fájlt tartalmazó mappát, és a Hoard munkához lát. A modellek a textúráikkal együtt forognak 3D-ben, a
különálló textúratérképekből anyagok lesznek, a hangok kirajzolják a hullámformájukat, a spritelapok lejátsszák az
animációikat, és minden címkét kap, így a `footsteps gravel` vagy a `rigged low-poly` beírására előkerül. Aztán
mindazzal együtt érkezik a Godotba, a Unitybe vagy az Unrealbe, amire szüksége van.

Nincs előfizetés, nincs feltöltés senki felhőjébe, nincs felhasználónkénti díj: egyetlen Docker-image a saját szerverén,
vagy egy alkalmazás a saját számítógépén, és az az Öné. Olyan, mint egy assetáruház, csak pénztár nélkül.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="A Hoard könyvtára: 3D-modellek rácsban, elöl a legnagyobbak (egy beszkennelt sziklafal, az Apollo 11 kapszulája, hajók, a Littlest Tokyo), a 3D-előnézetben pedig a NASA Perseverance marsjárója a címkéi és letöltései mellett" src="../img/hero-light.webp">
</picture>

### Lásson mindent, mielőtt használja

A modellek 3D-ben nyílnak meg a textúráikkal, anyagaikkal és animációikkal. Az FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF és STL
fájlokat, valamint a voxeleket maga a Hoard olvassa be, telepített 3D-alkalmazás nélkül; a Blender-fájlok felület nélkül
futó Blenderen keresztül érkeznek, az Unreal-csomagoknál pedig látszik, mit mentett róluk a szerkesztő, Unreal nélkül. A
bélyegképeket a szerver rajzolja, mindig ugyanúgy keretezve, így egy teljes csomagot egy pillantással át lehet futni.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Egy repülősisak teljes oldalas nézetben: nagy 3D-nézet az adatai, címkéi, anyagai és letöltései mellett" src="../img/page-light.webp">
</picture>

A hálóböngésző egy keresés összes modelljét egyetlen padlóra állítja, amely fölött körbe lehet repülni: a közeliek
3D-ben töltődnek be, az animált karakterek mozognak, a távoliak helyén pedig a bélyegképük áll. Egy fájl minden
animációja önálló asset lesz, mozgó bélyegképpel, és a saját karakterén játszódik le.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="A hálóböngésző: modellek és animált karakterek sorokban egy padlón, mindegyik a nevével felcímkézve" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Animációk rácsa a karaktereik mozgó bélyegképeiként, egy megnyitott, mozgásrögzítéssel felvett tánccal, amelyet egy kosztümös nő ad elő a címkéi és letöltései mellett" src="../img/animation-light.webp">
</picture>

### A különálló textúratérképekből anyagok lesznek

A `Rock_BaseColor.png`, a `Rock_Normal.png` és a `Rock_Roughness.png` egyetlen Rock anyaggá áll össze egy megvilágított
gömbön. A Hoard érti a Megascans, a Poly Haven, az ambientCG, a Substance és az Unreal elnevezési szokásait, az
összecsomagolt térképeket is beleértve, és a Unity `.mat` fájljait is beolvassa. A teljes képernyős nézegető gömbön,
kockán vagy síkon mutatja az anyagot, valós méretarányban, és minden térkép külön be- és kikapcsolható.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Téglaanyag a teljes képernyős nézegetőben egy gömbön, a szín-, normál-, érdesség- és magasságtérképek kapcsolóival" src="../img/material-light.webp">
</picture>

### Lejátszható spritelapok

A TexturePacker, a Starling, a libGDX, a Cocos2d és a Godot atlaszaiból egyetlen spritelap lesz, amely lejátssza az
animációit és felsorolja a spritejait. Töltse le újracsomagolva ahhoz a motorhoz, amelyet éppen használ: tíz formátum,
és mindegyik csak azt kapja meg, amit tárolni tud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Egy karakter spritelapja teljes oldalas nézetben, az egyik animációja lejátszás közben a címkéi és letöltési formátumai mellett" src="../img/sheet-light.webp">
</picture>

### Látható hangok

Minden hang kap egy hullámformát, amelynek színe attól függ, mennyire fényesen szól, így egy éles ütés és egy hosszú
atmoszféra már lejátszás előtt is másképp néz ki. A Hoard beolvassa a hangkönyvtárak metaadatait (UCS-kategóriák,
Soundminer- és BaseHead-mezők, looppontok, tempó, alaphang), a MIDI- és trackerzenét pedig lerendereli, így az is úgy
szól, mint bármely más hang.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Hangeffektek rácsa színes hullámformákként, az egyik megnyitva a lejátszójával, címkéivel és felvételeivel" src="../img/sound-light.webp">
</picture>

### Keresés, amely tudja, mi micsoda

A Hoard mindent maga címkéz fel, offline: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0`,
valamint egy kategória egy játékasset-fából. Keressen szavakkal, színnel vagy azzal, ami egy képen látható, és kérjen
bármely textúrához vagy hanghoz „Több ilyen” találatot. Irányítsa bármely OpenAI-kompatibilis modellre, helyire vagy
felhőben futóra, és neveket meg leírásokat is ír.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Keresés a wood szóra: egy faasztal, fakéreg, deszkák és egy fafelület együtt, mellettük típus és címke szerinti szűrők" src="../img/search-light.webp">
</picture>

### Egyenesen a játékmotorba

- **Motorbővítmények** a Godot 4-hez, a Unityhez, az Unreal Engine 5-höz és a Luminához: böngéssze a könyvtárat a szerkesztőn belül,
  és nyomja meg a Hozzáadás a projekthez gombot. A modell a textúráival együtt, a megfelelő helyre, importálva érkezik.
- A **`hoard sync`** pontosan azokat a fájlokat húzza be egy projektbe, amelyeket a projekt megnevez, egy lockfájlban
  rögzítve, így minden csapattag és buildgép ugyanazokat a bájtokat kapja.
- **Letöltés másként**: GLB, PNG, WAV, MP3 vagy spritelap-formátum, menet közben átalakítva, a textúrák neveit a
  stúdiója konvenciója szerint adva.
- **MI-ügynökök** keresnek, vizsgálnak meg és töltenek le asseteket MCP-n keresztül, és bármi mást is megtehetnek,
  amit a portál, annak a fióknak vagy tokennek a jogaival, amellyel bejelentkeznek.

### Egyszer tárolva, biztonságban

Minden fájl egyszer tárolódik a BLAKE3-hash-e alapján, így ugyanaz a textúra öt csomagban is csak egynyi helyet foglal,
és a sérülés nem maradhat észrevétlen. Tárolhatja helyi lemezen vagy bármilyen S3-bucketben. Azokat a mappákat,
amelyekre a Hoardot ráirányítja, csak olvassa, sosem módosítja. Fiókok, csak olvasható tokenek, egyszeri bejelentkezés,
HTTPS és HTTP/3 beépítve.

### Vagy csak a saját számítógépén

Nem futtat szervert? A Windowsra, macOS-re és Linuxra készült asztali alkalmazás ugyanaz a könyvtár, a saját ablakában.
Telepítse, válasszon egy mappát, és internet nélkül is működik: nincsenek fiókok, jelszavak vagy szerverbeállítások, a
hálózat többi része semmit sem ér el belőle, a beírt kulcsokat pedig a rendszer jelszótárolója őrzi. Az új verziók a
háttérben töltődnek le, és kilépéskor települnek.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="A Hoard asztali alkalmazása egy Windows-ablakban: a könyvtár modelljei rácsban, a 3D-előnézetben a Littlest Tokyo a címkéi és letöltései mellett" src="../img/desktop-light.webp">
</picture>

<sub>A bemutatókönyvtár többnyire CC0 grafikákból áll: modellek a [Poly Havenről](https://polyhaven.com) (glTF és USD),
szkennelt modellek a [NASA-tól](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) és a
[Smithsoniantól](https://3d.si.edu), a Flight Helmet a
[Khronos glTF-mintái](https://github.com/KhronosGroup/glTF-Sample-Assets) közül, felületek az
[ambientCG-ről](https://ambientcg.com), hangok, spritelapok és betűtípusok a [Kenneytől](https://kenney.nl), animált
karakterek pedig a [Quaterniustól](https://quaternius.com). Emellett Glen Fox
[Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) című munkája (CC BY 4.0), valamint emberek és
mozgásrögzítéseik a [Microsoft Rocketboxból](https://github.com/microsoft/Microsoft-Rocketbox) (MIT). A
`node web/scripts/readme-images.mts` készíti ezeket a képeket és a közösségimédia-kártyát.</sub>

<a id="installation"></a>

## Telepítés

- [Az asztali alkalmazás telepítése](#desktop) (Windows, macOS, Linux)
- [Telepítés Dockerrel](#docker)
- [Fordítás forrásból](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Az asztali alkalmazás telepítése

Töltse le a [legújabb kiadásból](https://github.com/Azazel-Labs/Hoard/releases/latest): Windowsra a `-setup.exe`, Apple
chipes Macen futó macOS-re a `.dmg`, Linuxra az `.AppImage` vagy a `.deb` fájlt. Windowson csak az Ön számára települ,
és nem kér rendszergazdai jogosultságot. A telepítőket az Apple és a Microsoft még nem írta alá, ezért a Windows
rákérdez, mielőtt futtatná a telepítőt (További információ → Futtatás mindenképp), a macOS pedig az alkalmazás első
megnyitása előtt (System Settings → Privacy & Security → Open Anyway).

Első megnyitáskor megkérdezi, hová kerüljön a könyvtár. Minden más a Beállításokban van, ahogy a szerveren is.

Ezután magától naprakész marad, semmire sem kell kattintania: az új kiadás a háttérben letöltődik, és kilépéskor
települ, így amikor legközelebb megnyitja a Hoardot, már az új verzió indul el. A `.deb` csomagot a következő
telepítésével lehet frissíteni.

<a id="docker"></a>

### Telepítés Dockerrel

Mentsd ezt `compose.yml` néven:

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

Bármelyik kötet lehet helyette egy mappa azon a lemezen, amelyik illik hozzá: a `/mnt/big/hoard:/library` a nagy
lemezre teszi a fájljait, míg az adatbázis kicsi marad, és könnyen menthető. A csatolt mappákhoz nem kell chown: a
Hoard átveszi a `/config` és a `/cache` mappát, és a `/library` tulajdonosaként fut (a `PUID` és a `PGID` beállításával
maga is választhat felhasználót).

Ezután indítsa el:

```sh
docker compose up -d
```

Nyisd meg a `http://<host>:4627` címet, hozz létre fiókot, a beállításkor válaszd a `/library` mappát, és add hozzá az első csomagodat.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Dokumentáció

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Fordítások

A Hoard portálja és szerverüzenetei 31 nyelven érhetők el, a nyelv a Beállítások → Megjelenés alatt választható
(alapértelmezés szerint a böngésző nyelve). Az első fordítások gépi segítséggel készültek; az anyanyelvi beszélők
javításait szívesen fogadjuk. Hogy hogyan, azt a [docs/translations.md](../translations.md) írja le.

## Közösség

Kérdésed, ötleted van, vagy mutatnál valamit? Köszönj be az [Azazel Labs Discordján](https://discord.gg/bdwPUNwJv7). A hibákat és a funkciókéréseket legjobb [GitHub-issue-ként](https://github.com/Azazel-Labs/Hoard/issues) beküldeni, ott nem vesznek el.

## Licenc

[MIT No Attribution](../../LICENSE) (MIT-0): a Hoard bármilyen célra használható, másolható, módosítható és
továbbterjeszthető, a szerzői jogi megjegyzés megtartása nélkül is. A Hoardban tárolt assetcsomagokra a saját
licencük vonatkozik.
