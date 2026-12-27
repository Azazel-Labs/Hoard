<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Instalasi](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· Bahasa&nbsp;Indonesia&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Setiap paket aset yang Anda miliki, dapat dicari, dapat dipratinjau, dan hanya sekali klik dari game Anda.</h3>

Hoard adalah pustaka self-hosted untuk aset game. Masukkan zip, paket Unity, unduhan Fab, atau folder berisi sepuluh
ribu berkas, dan Hoard langsung bekerja. Model berputar dalam 3D dengan teksturnya, map tekstur yang lepas menjadi
material, suara menggambar bentuk gelombangnya, lembar sprite memutar animasinya, dan semuanya diberi tag, sehingga
mengetik `footsteps gravel` atau `rigged low-poly` langsung menemukannya. Lalu aset itu masuk ke Godot, Unity, atau
Unreal beserta semua yang dibutuhkannya.

Tanpa langganan, tanpa unggahan ke cloud siapa pun, tanpa harga per pengguna: satu image Docker di server Anda sendiri,
atau sebuah aplikasi di komputer Anda sendiri, dan itu milik Anda. Anggap saja toko aset tanpa kasir.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Pustaka Hoard: model 3D dalam kisi, yang terbesar lebih dulu (tebing hasil pindaian, kapsul Apollo 11, kapal-kapal, Littlest Tokyo), dengan wahana penjelajah Perseverance milik NASA terbuka di pratinjau 3D di samping tag dan unduhannya" src="../img/hero-light.webp">
</picture>

### Lihat semuanya sebelum Anda memakainya

Model terbuka dalam 3D dengan tekstur, material, dan animasinya. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL, dan voxel
dibaca oleh Hoard sendiri, tanpa aplikasi 3D yang terpasang; berkas Blender masuk melalui Blender headless (tanpa
antarmuka), dan paket Unreal menampilkan apa yang disimpan editor tentangnya, tanpa Unreal. Thumbnail digambar di
server, dibingkai dengan cara yang sama setiap kali, sehingga seluruh paket bisa ditelusuri sekilas.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Sebuah helm penerbang ditampilkan satu halaman penuh: tampilan 3D besar di samping fakta, tag, material, dan unduhannya" src="../img/page-light.webp">
</picture>

Penjelajah mesh menata semua model yang ditemukan sebuah pencarian di satu lantai untuk dijelajahi sambil terbang: model
yang dekat dimuat dalam 3D, karakter beranimasi bergerak, dan yang jauh diwakili oleh thumbnail-nya. Setiap animasi
dalam sebuah berkas menjadi aset tersendiri, dengan thumbnail yang bergerak, dan diputar pada karakternya.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Penjelajah mesh: model dan karakter beranimasi berdiri berjajar di lantai, masing-masing diberi label namanya" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Kisi animasi berupa thumbnail bergerak dari karakternya, dengan tarian hasil motion capture yang dibuka dan sedang diputar pada seorang perempuan bersetelan jas di samping tag dan unduhannya" src="../img/animation-light.webp">
</picture>

### Map tekstur yang lepas menjadi material

`Rock_BaseColor.png`, `Rock_Normal.png`, dan `Rock_Roughness.png` menjadi satu material Rock pada bola yang diterangi.
Hoard memahami penamaan Megascans, Poly Haven, ambientCG, Substance, dan Unreal, termasuk map yang dikemas, serta
membaca berkas `.mat` Unity juga. Penampil layar penuh menampilkan material pada bola, kubus, atau bidang, dalam skala
dunia nyatanya, dengan setiap map bisa dinyalakan dan dimatikan.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Material bata di penampil layar penuh, pada bola, dengan sakelar untuk map warna, normal, kekasaran, dan ketinggiannya" src="../img/material-light.webp">
</picture>

### Lembar sprite yang bisa diputar

Atlas dari TexturePacker, Starling, libGDX, Cocos2d, dan Godot menjadi satu lembar sprite yang memutar animasinya dan
mencantumkan sprite-nya. Unduh dalam bentuk dikemas ulang untuk engine apa pun yang Anda pakai: sepuluh format,
masing-masing hanya diberi apa yang bisa ditampungnya.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Lembar sprite karakter ditampilkan satu halaman penuh, salah satu animasinya diputar di samping tag dan format unduhannya" src="../img/sheet-light.webp">
</picture>

### Suara yang bisa Anda lihat

Setiap suara mendapat bentuk gelombang yang diwarnai menurut seberapa cerah bunyinya, sehingga pukulan tajam dan
ambience panjang terlihat berbeda sebelum Anda memutarnya. Metadata pustaka suara dibaca (kategori UCS, kolom Soundminer
dan BaseHead, titik loop, tempo, nada dasar), dan musik MIDI serta tracker dirender agar bisa diputar seperti suara
lainnya.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Kisi efek suara yang digambar sebagai bentuk gelombang berwarna, dengan satu yang terbuka menampilkan pemutar, tag, dan take-nya" src="../img/sound-light.webp">
</picture>

### Pencarian yang tahu apa itu apa

Hoard memberi tag pada semuanya sendiri, secara offline: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`,
`license:cc0`, dan sebuah kategori dari pohon aset game. Cari dengan kata, dengan warna, atau dengan apa yang
ditampilkan sebuah gambar, dan minta “Lainnya yang mirip ini” untuk tekstur atau suara apa pun. Arahkan ke model apa pun
yang kompatibel dengan OpenAI, lokal atau dihosting, dan Hoard juga menuliskan nama dan deskripsi.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Pencarian wood: meja kayu, kulit kayu, papan, dan permukaan kayu bersama-sama, dengan filter jenis dan tag di sampingnya" src="../img/search-light.webp">
</picture>

### Langsung ke engine Anda

- **Plugin engine** untuk Godot 4, Unity, Unreal Engine 5, dan Lumina: jelajahi pustaka di dalam editor lalu tekan Tambahkan ke
  proyek. Model datang dengan teksturnya, di tempat yang tepat, sudah diimpor.
- **`hoard sync`** menarik tepat berkas yang disebutkan sebuah proyek ke dalam proyek itu, dikunci dalam lockfile,
  sehingga setiap rekan tim dan mesin build mendapat byte yang sama.
- **Unduh sebagai** GLB, PNG, WAV, MP3, atau format lembar sprite, dikonversi seketika, dengan nama tekstur mengikuti
  konvensi studio Anda.
- **Agen AI** mencari, memeriksa, dan mengambil aset melalui MCP, dan dapat melakukan apa pun yang dilakukan
  portal, dengan izin akun atau token yang mereka pakai untuk masuk.

### Disimpan sekali, dijaga tetap aman

Setiap berkas disimpan sekali berdasarkan hash BLAKE3-nya, sehingga tekstur yang sama di lima bundel hanya memakan ruang
satu tekstur, dan kerusakan data tidak mungkin luput dari perhatian. Simpan di disk lokal atau bucket S3 mana pun.
Folder yang Anda tunjukkan ke Hoard hanya dibaca, tidak pernah diubah. Akun, token hanya-baca, single sign-on, HTTPS,
dan HTTP/3 sudah tersedia bawaan.

### Atau cukup di komputer Anda

Tidak menjalankan server? Aplikasi desktop untuk Windows, macOS, dan Linux adalah pustaka yang sama dalam jendelanya
sendiri. Pasang, pilih sebuah folder, dan aplikasi itu bekerja secara offline: tanpa akun, kata sandi, atau pengaturan
server, tidak ada yang bisa dijangkau dari bagian lain jaringan, dan kunci yang Anda ketikkan disimpan di keychain
sistem. Versi baru diunduh di latar belakang dan dipasang saat aplikasi ditutup.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Aplikasi desktop Hoard di jendela Windows: model-model pustaka dalam kisi, dengan Littlest Tokyo yang dibuka di pratinjau 3D di samping tag dan unduhannya" src="../img/desktop-light.webp">
</picture>

<sub>Pustaka demo sebagian besar berisi karya CC0: model dari [Poly Haven](https://polyhaven.com) (glTF dan USD), hasil
pindaian dari [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) dan
[Smithsonian](https://3d.si.edu), Flight Helmet dari
[sampel glTF Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets), permukaan dari
[ambientCG](https://ambientcg.com), suara, lembar sprite, dan font dari [Kenney](https://kenney.nl), serta karakter
beranimasi dari [Quaternius](https://quaternius.com). Juga [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX)
karya Glen Fox (CC BY 4.0), dan orang-orang beserta data motion capture mereka dari
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT).
`node web/scripts/readme-images.mts` membuat gambar-gambar ini dan kartu media sosialnya.</sub>

<a id="installation"></a>

## Instalasi

- [Memasang aplikasi desktop](#desktop) (Windows, macOS, Linux)
- [Memasang dengan Docker](#docker)
- [Membangun dari sumber](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Memasang aplikasi desktop

Unduh dari [rilis terbaru](https://github.com/Azazel-Labs/Hoard/releases/latest): `-setup.exe` untuk Windows, `.dmg`
untuk macOS di Apple silicon, `.AppImage` atau `.deb` untuk Linux. Di Windows, aplikasi ini terpasang hanya untuk Anda,
tanpa meminta akses administrator. Penginstalnya belum ditandatangani oleh Apple atau Microsoft, jadi Windows akan
bertanya sebelum menjalankan penginstal (More info → Run anyway) dan macOS sebelum membuka aplikasinya untuk pertama
kali (System Settings → Privacy & Security → Open Anyway).

Saat pertama kali dibuka, aplikasi akan menanyakan di mana pustaka disimpan. Semua hal lainnya ada di Pengaturan, sama
seperti di server.

Setelah itu, aplikasi akan memperbarui dirinya sendiri tanpa perlu Anda mengeklik apa pun: rilis baru diunduh di latar
belakang dan dipasang saat Anda keluar, jadi saat berikutnya Anda membuka Hoard, versinya sudah yang baru. `.deb`
diperbarui dengan memasang versi berikutnya.

<a id="docker"></a>

### Memasang dengan Docker

Simpan ini sebagai `compose.yml`:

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

Setiap volume bisa juga berupa folder di disk mana pun yang cocok: `/mnt/big/hoard:/library` menaruh berkas Anda di
disk besar, sementara database tetap kecil dan mudah dicadangkan. Folder yang Anda mount tidak perlu chown: Hoard
mengambil alih `/config` dan `/cache` dan berjalan sebagai pemilik `/library` (atur `PUID` dan `PGID` untuk memilih
pengguna sendiri).

Lalu jalankan:

```sh
docker compose up -d
```

Buka `http://<host>:4627`, buat akun, pilih `/library` saat penyiapan, lalu tambahkan paket pertama Anda.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Dokumentasi

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Terjemahan

Pesan portal dan server Hoard tersedia dalam 31 bahasa, dipilih di Pengaturan → Tampilan (secara bawaan mengikuti
bahasa browser). Terjemahan pertama dibuat dengan bantuan mesin; koreksi dari penutur asli sangat diterima.
[docs/translations.md](../translations.md) menjelaskan caranya.

## Komunitas

Ada pertanyaan, ide, atau sesuatu untuk dipamerkan? Mampir dan sapa kami di [Discord Azazel Labs](https://discord.gg/bdwPUNwJv7). Bug dan permintaan fitur sebaiknya dilaporkan sebagai [issue GitHub](https://github.com/Azazel-Labs/Hoard/issues), agar tidak hilang.

## Lisensi

[MIT No Attribution](../../LICENSE) (MIT-0): pakai, salin, ubah, dan distribusikan ulang Hoard untuk tujuan apa pun,
tanpa perlu mempertahankan pemberitahuan hak cipta. Paket aset yang Anda simpan di Hoard tetap memakai lisensinya
masing-masing.
