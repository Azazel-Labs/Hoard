<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Instalacja](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· Polski&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Każda posiadana paczka zasobów: do przeszukania, do podejrzenia i o jedno kliknięcie od gry.</h3>

Hoard to samodzielnie hostowana biblioteka zasobów do gier. Wystarczy wrzucić plik zip, paczkę Unity, pobranie z Fab
albo folder z dziesięcioma tysiącami plików, a Hoard zabiera się do pracy. Modele obracają się w 3D razem
z teksturami, luźne mapy tekstur stają się materiałami, dźwięki rysują swoje przebiegi, arkusze sprite’ów odtwarzają
swoje animacje, a wszystko dostaje tagi, więc wystarczy wpisać `footsteps gravel` albo `rigged low-poly`, żeby to
znaleźć. Potem trafia to do Godota, Unity lub Unreala ze wszystkim, czego potrzebuje.

Bez abonamentu, bez wysyłania czegokolwiek do cudzej chmury, bez opłat za stanowisko: jeden obraz Dockera na własnym
serwerze albo aplikacja na własnym komputerze, i to na własność. To coś jak sklep z zasobami, tylko bez kasy.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Biblioteka Hoard: modele 3D w siatce, od największych (zeskanowany klif, kapsuła Apollo 11, statki, Littlest Tokyo), a obok otwarty w podglądzie 3D łazik Perseverance od NASA, wraz z jego tagami i pobraniami" src="../img/hero-light.webp">
</picture>

### Wszystko widać, zanim się tego użyje

Modele otwierają się w 3D z teksturami, materiałami i animacjami. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL i woksele
Hoard czyta sam, bez instalowania żadnego programu 3D; pliki Blendera przechodzą przez Blendera w trybie headless,
a paczki Unreal pokazują to, co zapisał o nich edytor, bez Unreala. Miniatury są rysowane na serwerze i za każdym
razem kadrowane tak samo, więc całą paczkę da się przejrzeć jednym rzutem oka.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Hełm lotniczy na całej stronie: duży widok 3D obok jego danych, tagów, materiałów i pobrań" src="../img/page-light.webp">
</picture>

Eksplorator siatek rozstawia wszystkie modele znalezione przez wyszukiwanie na jednej podłodze, nad którą można latać:
te w pobliżu wczytują się w 3D, animowane postacie się ruszają, a te daleko zastępują ich miniatury. Każda animacja w
pliku staje się osobnym zasobem z ruchomą miniaturą i odtwarza się na swojej postaci.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Eksplorator siatek: modele i animowane postacie stojące w rzędach na podłodze, każdy z nich podpisany swoją nazwą" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Siatka animacji pokazanych jako ruchome miniatury ich postaci, a obok otwarty taniec nagrany metodą motion capture, odtwarzany na kobiecie w garniturze, wraz z jego tagami i pobraniami" src="../img/animation-light.webp">
</picture>

### Luźne mapy tekstur stają się materiałami

`Rock_BaseColor.png`, `Rock_Normal.png` i `Rock_Roughness.png` stają się jednym materiałem Rock na oświetlonej kuli.
Hoard rozumie nazewnictwo Megascans, Poly Haven, ambientCG, Substance i Unreal, łącznie ze spakowanymi mapami, a także
pliki `.mat` z Unity. Pełnoekranowa przeglądarka pokazuje materiał na kuli, sześcianie lub płaszczyźnie,
w rzeczywistej skali, a każdą mapę można włączyć i wyłączyć.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Materiał z cegieł w pełnoekranowej przeglądarce, na kuli, z przełącznikami map koloru, normalnych, chropowatości i wysokości" src="../img/material-light.webp">
</picture>

### Arkusze sprite’ów, które się odtwarzają

Atlasy z TexturePacker, Starling, libGDX, Cocos2d i Godot stają się jednym arkuszem sprite’ów, który odtwarza swoje
animacje i wymienia swoje sprite’y. Można go pobrać przepakowanego dla dowolnego silnika: dziesięć formatów, a każdy
dostaje tylko to, co potrafi pomieścić.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Arkusz sprite’ów postaci na całej stronie, z jedną z jego animacji odtwarzaną obok tagów i formatów pobierania" src="../img/sheet-light.webp">
</picture>

### Dźwięki, które widać

Każdy dźwięk dostaje przebieg pokolorowany według tego, jak jasno brzmi, więc ostre uderzenie i długi ambient wyglądają
inaczej, zanim się je odtworzy. Odczytywane są metadane bibliotek dźwięków (kategorie UCS, pola Soundminer i BaseHead,
punkty pętli, tempo, dźwięk podstawowy), a muzyka MIDI i trackerowa jest renderowana, więc odtwarza się jak każdy inny
dźwięk.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Siatka efektów dźwiękowych narysowanych jako kolorowe przebiegi, z jednym otwartym, pokazującym odtwarzacz, tagi i ujęcia" src="../img/sound-light.webp">
</picture>

### Wyszukiwanie, które wie, czym są rzeczy

Hoard sam taguje wszystko, offline: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0`
oraz kategorię z drzewa zasobów do gier. Można szukać po słowach, po kolorze albo po tym, co pokazuje obraz, a przy
każdej teksturze lub dźwięku poprosić o „Więcej podobnych”. Po wskazaniu dowolnego modelu zgodnego z OpenAI,
lokalnego lub hostowanego, Hoard pisze też nazwy i opisy.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Wyszukiwanie drewna: drewniany stół, kora, deski i drewniana powierzchnia razem, a obok filtry według rodzaju i tagu" src="../img/search-light.webp">
</picture>

### Prosto do silnika

- **Wtyczki do silników** Godot 4, Unity, Unreal Engine 5 i Lumina: bibliotekę przegląda się w edytorze i naciska Dodaj
  do projektu. Model trafia na miejsce razem z teksturami, od razu zaimportowany.
- **`hoard sync`** ściąga do projektu dokładnie te pliki, które on wymienia, przypięte w pliku blokady, więc każdy
  członek zespołu i każda maszyna budująca dostaje te same bajty.
- **Pobierz jako** GLB, PNG, WAV, MP3 lub format arkusza sprite’ów, z konwersją w locie i z nazwami tekstur zgodnymi
  z konwencją studia.
- **Agenci AI** wyszukują, sprawdzają i pobierają zasoby przez MCP, a także mogą zrobić wszystko inne, co robi
  portal, z uprawnieniami konta lub tokenu, którym się logują.

### Zapisane raz, bezpiecznie przechowane

Każdy plik jest zapisywany raz, według skrótu BLAKE3, więc ta sama tekstura w pięciu pakietach zajmuje miejsce jednej,
a uszkodzenie nie może przejść niezauważone. Wszystko można trzymać na dysku lokalnym albo w dowolnym kubełku S3.
Foldery wskazane Hoardowi są tylko odczytywane, nigdy zmieniane. Konta, tokeny tylko do odczytu, logowanie
jednokrotne (SSO), HTTPS i HTTP/3 są wbudowane.

### Albo po prostu na komputerze

Bez serwera? Aplikacja desktopowa dla Windows, macOS i Linuksa to ta sama biblioteka we własnym oknie. Wystarczy ją
zainstalować i wybrać folder, a działa offline: bez kont, haseł i ustawień serwera, bez niczego, do czego mogłaby
dotrzeć reszta sieci, a wpisane klucze trafiają do systemowego pęku kluczy. Nowe wersje pobierają się w tle i instalują
przy zamykaniu aplikacji.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Aplikacja desktopowa Hoard w oknie Windows: modele z biblioteki w siatce, a obok otwarte w podglądzie 3D Littlest Tokyo, wraz z jego tagami i pobraniami" src="../img/desktop-light.webp">
</picture>

<sub>Biblioteka demonstracyjna to w większości grafiki na licencji CC0: modele z [Poly Haven](https://polyhaven.com)
(glTF i USD), skany z [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) i ze
[Smithsonian](https://3d.si.edu), Flight Helmet z
[przykładów glTF od Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets), powierzchnie z
[ambientCG](https://ambientcg.com), dźwięki, arkusze sprite’ów i fonty z [Kenney](https://kenney.nl) oraz animowane
postacie z [Quaternius](https://quaternius.com). Do tego [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX)
autorstwa Glena Foxa (CC BY 4.0) oraz ludzie i ich motion capture z
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT).
`node web/scripts/readme-images.mts` tworzy te obrazy i kartę do mediów społecznościowych.</sub>

<a id="installation"></a>

## Instalacja

- [Instalacja aplikacji desktopowej](#desktop) (Windows, macOS, Linux)
- [Instalacja przez Dockera](#docker)
- [Kompilacja ze źródeł](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Instalacja aplikacji desktopowej

Można ją pobrać z [najnowszego wydania](https://github.com/Azazel-Labs/Hoard/releases/latest): plik `-setup.exe` dla
Windows, `.dmg` dla macOS na Macach z układem Apple, `.AppImage` lub `.deb` dla Linuksa. W Windows instaluje się tylko
dla bieżącego użytkownika, bez proszenia o uprawnienia administratora. Instalatory nie są jeszcze podpisane przez Apple
ani Microsoft, więc Windows pyta przed uruchomieniem instalatora (Więcej informacji → Uruchom mimo to), a macOS przed
pierwszym otwarciem aplikacji (Ustawienia systemowe → Prywatność i ochrona → Otwórz mimo to).

Przy pierwszym otwarciu aplikacja pyta, gdzie ma trafić biblioteka. Wszystko inne jest w Ustawieniach, tak jak na
serwerze.

Później aplikacja sama dba o aktualizacje i nie trzeba niczego klikać: nowa wersja pobiera się w tle i instaluje przy
zamknięciu, więc przy następnym otwarciu Hoard działa już w nowej wersji. Pakiet `.deb` aktualizuje się, instalując
kolejny.

<a id="docker"></a>

### Instalacja przez Dockera

Zapisz to jako `compose.yml`:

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

Każdy wolumin może zamiast tego być folderem na dowolnym, najlepiej pasującym dysku: `/mnt/big/hoard:/library`
umieszcza pliki na dużym dysku, a baza danych pozostaje mała i łatwa do skopiowania. Montowane foldery nie wymagają
chown: Hoard przejmuje `/config` i `/cache` i działa jako właściciel `/library` (aby samodzielnie wybrać użytkownika,
należy ustawić `PUID` i `PGID`).

Następnie należy go uruchomić:

```sh
docker compose up -d
```

Otwórz `http://<host>:4627`, utwórz konto, wybierz `/library` podczas konfiguracji i dodaj pierwszy pakiet.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Dokumentacja

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Tłumaczenia

Komunikaty portalu i serwera Hoard są dostępne w 31 językach, do wyboru w Ustawienia → Wygląd (domyślnie język
przeglądarki). Pierwsze tłumaczenia powstały z pomocą maszynową; poprawki od rodzimych użytkowników języka są mile
widziane. [docs/translations.md](../translations.md) wyjaśnia, jak je zgłaszać.

## Społeczność

Pytania, pomysły albo coś do pokazania? Wpadnij się przywitać na [Discordzie Azazel Labs](https://discord.gg/bdwPUNwJv7). Błędy i prośby o funkcje najlepiej zgłaszać jako [issues na GitHubie](https://github.com/Azazel-Labs/Hoard/issues), gdzie nie zginą.

## Licencja

[MIT No Attribution](../../LICENSE) (MIT-0): Hoard można używać, kopiować, modyfikować i rozpowszechniać w dowolnym
celu, bez obowiązku zachowania informacji o prawach autorskich. Paczki zasobów przechowywane w Hoard zachowują
własne licencje.
