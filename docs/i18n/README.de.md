<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Installation](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· Deutsch&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Jedes Asset-Paket, das Sie besitzen: durchsuchbar, mit Vorschau und nur einen Klick von Ihrem Spiel entfernt.</h3>

Hoard ist eine selbst gehostete Bibliothek für Spiele-Assets. Legen Sie ein Zip, ein Unity-Paket, einen Fab-Download
oder einen Ordner mit zehntausend Dateien ab, und Hoard macht sich an die Arbeit. Modelle drehen sich in 3D mit ihren
Texturen, lose Textur-Maps werden zu Materialien, Sounds zeichnen ihre Wellenformen, Spritesheets spielen ihre
Animationen ab, und alles bekommt Tags, sodass Sie es finden, wenn Sie `footsteps gravel` oder `rigged low-poly`
eintippen. Danach landet es mit allem, was es braucht, in Godot, Unity oder Unreal.

Kein Abo, kein Upload in irgendjemandes Cloud, keine Preise pro Arbeitsplatz: ein Docker-Image auf Ihrem eigenen Server
oder eine App auf Ihrem eigenen Computer, und es gehört Ihnen. Stellen Sie es sich als Asset-Store ohne Kasse vor.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Die Hoard-Bibliothek: 3D-Modelle in einem Raster, die größten zuerst (eine gescannte Klippe, die Apollo-11-Kapsel, Schiffe, Littlest Tokyo), daneben der geöffnete Perseverance-Rover der NASA in der 3D-Vorschau mit seinen Tags und Downloads" src="../img/hero-light.webp">
</picture>

### Alles sehen, bevor Sie es verwenden

Modelle öffnen sich in 3D mit ihren Texturen, Materialien und Animationen. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL und
Voxel liest Hoard selbst, ganz ohne installierte 3D-Software; Blender-Dateien kommen über ein Headless-Blender herein,
und Unreal-Pakete zeigen, was der Editor über sie gespeichert hat, ohne Unreal. Vorschaubilder werden auf dem Server
gezeichnet, jedes Mal gleich gerahmt, sodass sich ein ganzes Paket auf einen Blick überfliegen lässt.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Ein Fliegerhelm auf einer ganzen Seite: eine große 3D-Ansicht neben seinen Eckdaten, Tags, Materialien und Downloads" src="../img/page-light.webp">
</picture>

Der Mesh-Explorer stellt alle Modelle, die eine Suche findet, auf einen gemeinsamen Boden, über den Sie hinwegfliegen:
Modelle in der Nähe laden in 3D, animierte Figuren bewegen sich, und weit entfernte werden durch ihre Vorschaubilder
vertreten. Jede Animation in einer Datei wird zu einem eigenen Asset mit einem bewegten Vorschaubild und wird auf ihrer
Figur abgespielt.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Der Mesh-Explorer: Modelle und animierte Figuren stehen in Reihen auf einem Boden, jedes mit seinem Namen beschriftet" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Ein Raster aus Animationen als bewegte Vorschaubilder ihrer Figuren, mit einem geöffneten, per Motion Capture aufgenommenen Tanz, der neben seinen Tags und Downloads auf einer Frau im Hosenanzug abgespielt wird" src="../img/animation-light.webp">
</picture>

### Lose Textur-Maps werden zu Materialien

`Rock_BaseColor.png`, `Rock_Normal.png` und `Rock_Roughness.png` werden zu einem einzigen Rock-Material auf einer
beleuchteten Kugel. Hoard versteht die Benennung von Megascans, Poly Haven, ambientCG, Substance und Unreal, gepackte
Maps eingeschlossen, und auch `.mat`-Dateien aus Unity. Der Vollbild-Viewer zeigt ein Material auf einer Kugel, einem
Würfel oder einer Ebene, in seiner realen Größe, und jede Map lässt sich ein- und ausschalten.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Ein Ziegelmaterial im Vollbild-Viewer auf einer Kugel, mit Schaltern für seine Farb-, Normal-, Roughness- und Height-Map" src="../img/material-light.webp">
</picture>

### Spritesheets, die sich abspielen

Atlanten aus TexturePacker, Starling, libGDX, Cocos2d und Godot werden zu einem Spritesheet, das seine Animationen
abspielt und seine Sprites auflistet. Laden Sie es neu gepackt für die Engine herunter, die Sie gerade verwenden: zehn
Formate, und jedes bekommt nur, was es auch aufnehmen kann.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Ein Charakter-Spritesheet auf einer ganzen Seite, eine seiner Animationen läuft neben seinen Tags und Download-Formaten" src="../img/sheet-light.webp">
</picture>

### Sounds, die man sehen kann

Jeder Sound bekommt eine Wellenform, die danach eingefärbt ist, wie hell er klingt, sodass ein harter Schlag und eine
lange Atmo unterschiedlich aussehen, bevor Sie sie abspielen. Metadaten von Soundbibliotheken werden gelesen
(UCS-Kategorien, Soundminer- und BaseHead-Felder, Loop-Punkte, Tempo, Grundton), und MIDI- und Tracker-Musik wird
gerendert, sodass sie sich wie jeder andere Sound abspielen lässt.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Ein Raster aus Soundeffekten, als farbige Wellenformen gezeichnet, einer davon geöffnet mit seinem Player, seinen Tags und Takes" src="../img/sound-light.webp">
</picture>

### Eine Suche, die weiß, was Dinge sind

Hoard taggt alles selbst, offline: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0` und eine
Kategorie aus einem Baum für Spiele-Assets. Suchen Sie nach Wörtern, nach Farbe oder danach, was ein Bild zeigt, und
fragen Sie jede Textur und jeden Sound nach „Mehr davon“. Verbinden Sie es mit einem beliebigen OpenAI-kompatiblen
Modell, lokal oder gehostet, und es schreibt auch Namen und Beschreibungen.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Eine Suche nach „wood“: ein Holztisch, Rinde, Planken und eine Holzoberfläche beieinander, daneben Filter nach Art und Tag" src="../img/search-light.webp">
</picture>

### Direkt in Ihre Engine

- **Engine-Plugins** für Godot 4, Unity, Unreal Engine 5 und Lumina: Durchsuchen Sie die Bibliothek im Editor und drücken Sie
  Zum Projekt hinzufügen. Das Modell kommt mit seinen Texturen, am richtigen Ort, importiert.
- **`hoard sync`** holt genau die Dateien in ein Projekt, die es benennt, festgehalten in einem Lockfile, sodass jedes
  Teammitglied und jede Build-Maschine dieselben Bytes bekommt.
- **Herunterladen als** GLB, PNG, WAV, MP3 oder ein Spritesheet-Format, im Handumdrehen konvertiert, mit Texturnamen
  nach der Konvention Ihres Studios.
- **KI-Agents** suchen, untersuchen und holen Assets über MCP und können alles andere, was das Portal kann, mit den
  Rechten des Kontos oder Tokens, mit dem sie sich anmelden.

### Einmal gespeichert, sicher aufbewahrt

Jede Datei wird einmal anhand ihres BLAKE3-Hashes gespeichert, sodass dieselbe Textur in fünf Bundles nur den Platz
einer einzigen belegt und Beschädigungen nicht unbemerkt bleiben können. Bewahren Sie alles auf einer lokalen Festplatte
oder in einem beliebigen S3-Bucket auf. Ordner, auf die Sie Hoard ansetzen, werden gelesen, nie verändert. Konten,
schreibgeschützte Tokens, Single Sign-on, HTTPS und HTTP/3 sind eingebaut.

### Oder einfach auf Ihrem Computer

Sie betreiben keinen Server? Die Desktop-App für Windows, macOS und Linux ist dieselbe Bibliothek in einem eigenen
Fenster. Installieren Sie sie, wählen Sie einen Ordner, und sie funktioniert offline: keine Konten, Passwörter oder
Servereinstellungen, nichts, was der Rest des Netzwerks erreichen kann, und die Schlüssel, die Sie eingeben, liegen im
Schlüsselbund des Systems. Neue Versionen werden im Hintergrund heruntergeladen und beim Beenden installiert.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Die Hoard-Desktop-App in einem Windows-Fenster: die Modelle der Bibliothek in einem Raster, daneben das geöffnete Littlest Tokyo in der 3D-Vorschau mit seinen Tags und Downloads" src="../img/desktop-light.webp">
</picture>

<sub>Die Demo-Bibliothek besteht größtenteils aus CC0-Kunst: Modelle von [Poly Haven](https://polyhaven.com) (glTF und
USD), Scans der [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) und des
[Smithsonian](https://3d.si.edu), der Flight Helmet aus den
[glTF-Beispielen von Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets), Oberflächen von
[ambientCG](https://ambientcg.com), Sounds, Spritesheets und Schriften von [Kenney](https://kenney.nl) sowie animierte
Figuren von [Quaternius](https://quaternius.com). Dazu [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) von
Glen Fox (CC BY 4.0) und Menschen samt ihren Motion-Capture-Aufnahmen aus
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT). `node web/scripts/readme-images.mts`
erstellt diese Bilder und die Social-Media-Karte.</sub>

<a id="installation"></a>

## Installation

- [Installation der Desktop-App](#desktop) (Windows, macOS, Linux)
- [Installation mit Docker](#docker)
- [Aus dem Quellcode bauen](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Installation der Desktop-App

Laden Sie sie aus dem [neuesten Release](https://github.com/Azazel-Labs/Hoard/releases/latest) herunter: die
`-setup.exe` für Windows, die `.dmg` für macOS auf Apple silicon, das `.AppImage` oder die `.deb` für Linux. Unter
Windows wird sie nur für Sie installiert, ohne nach einem Administrator zu fragen. Die Installer sind noch nicht von
Apple oder Microsoft signiert, daher fragt Windows nach, bevor es den Installer ausführt (Weitere Informationen →
Trotzdem ausführen), und macOS, bevor es die App zum ersten Mal öffnet (Systemeinstellungen → Datenschutz & Sicherheit →
Dennoch öffnen).

Beim ersten Start fragt sie, wo die Bibliothek liegen soll. Alles andere finden Sie in den Einstellungen, wie auf einem
Server.

Danach hält sie sich selbst auf dem neuesten Stand, ohne dass Sie etwas anklicken müssen: Ein neues Release wird im
Hintergrund heruntergeladen und beim Beenden installiert, sodass Sie beim nächsten Öffnen von Hoard schon die neue
Version haben. Eine `.deb` wird aktualisiert, indem Sie die nächste installieren.

<a id="docker"></a>

### Installation mit Docker

Speichern Sie dies als `compose.yml`:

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

Jedes Volume kann stattdessen ein Ordner auf dem jeweils passenden Datenträger sein: `/mnt/big/hoard:/library` legt
Ihre Dateien auf den großen Datenträger, während die Datenbank klein und leicht zu sichern bleibt. Eingebundene Ordner
brauchen kein chown: Hoard übernimmt `/config` und `/cache` und läuft als der Benutzer, dem `/library` gehört
(setzen Sie `PUID` und `PGID`, um selbst einen Benutzer zu wählen).

Dann starten Sie es:

```sh
docker compose up -d
```

Öffnen Sie `http://<host>:4627`, erstellen Sie Ihr Konto, wählen Sie bei der Einrichtung `/library` und fügen Sie Ihr erstes Paket hinzu.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Dokumentation

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Übersetzungen

Das Portal und die Servermeldungen von Hoard gibt es in 31 Sprachen, auswählbar unter Einstellungen → Darstellung
(standardmäßig die Sprache des Browsers). Die ersten Übersetzungen entstanden maschinengestützt; Korrekturen von
Muttersprachlern sind willkommen. [docs/translations.md](../translations.md) erklärt, wie es geht.

## Community

Fragen, Ideen oder etwas zum Herzeigen? Sag Hallo auf dem [Discord von Azazel Labs](https://discord.gg/bdwPUNwJv7). Fehler und Funktionswünsche meldest du am besten als [GitHub-Issues](https://github.com/Azazel-Labs/Hoard/issues), dort gehen sie nicht verloren.

## Lizenz

[MIT No Attribution](../../LICENSE) (MIT-0): Hoard darf für jeden Zweck verwendet, kopiert, verändert und
weitergegeben werden, ohne dass der Copyright-Hinweis erhalten bleiben muss. Die Asset-Pakete, die Sie in Hoard
speichern, behalten ihre eigenen Lizenzen.
