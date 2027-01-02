<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[安裝 Hoard](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· 繁&#8288;體&#8288;中&#8288;文

</div>

<h3 align="center">你擁有的每一個素材包，都能搜尋、預覽，而且離你的遊戲只差一次點擊。</h3>

Hoard 是一套自行架設的遊戲素材庫。放入一個 zip、一個 Unity 套件、一份 Fab 下載內容，或一個裝著上萬個檔案的資料夾，Hoard 就會開始工作。模型帶著貼圖在 3D 中旋轉，零散的貼圖檔會組成材質，聲音會畫出自己的波形，精靈圖集會播放自己的動畫，而一切都會加上標籤，所以輸入 `footsteps gravel` 或 `rigged low-poly` 就能找到。接著它就會帶著所需的一切進入 Godot、Unity 或 Unreal。

不用訂閱，不必上傳到任何人的雲端，也不按席次計價：在你自己的伺服器上跑一個 Docker 映像檔，或在你自己的電腦上裝一個應用程式，它就完全屬於你。你可以把它想成一個不用結帳的素材商店。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Hoard 素材庫：格狀排列的 3D 模型，最大的排在最前面（一座掃描的懸崖、Apollo 11 太空艙、幾艘船、Littlest Tokyo），旁邊的 3D 預覽中開啟著 NASA 的 Perseverance 火星車，並列出它的標籤與下載選項" src="../img/hero-light.webp">
</picture>

### 使用之前，先看個清楚

模型會連同貼圖、材質與動畫一起在 3D 中開啟。FBX、glTF、OBJ、USD、SketchUp、Collada、X3D、VRM、3MF、STL 與體素由 Hoard 自行讀取，不需安裝任何 3D 應用程式；Blender 檔案透過無介面（headless）的 Blender 匯入，Unreal 套件則不需要 Unreal，就能顯示編輯器為它們儲存的資訊。縮圖在伺服器上繪製，每次都以相同方式取景，整個素材包一眼就能瀏覽完畢。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="以整頁顯示的飛行頭盔：大型 3D 檢視旁列出它的資訊、標籤、材質與下載選項" src="../img/page-light.webp">
</picture>

網格瀏覽器會把一次搜尋找到的所有模型擺在同一片地面上，讓你在其間飛行：近處的模型以 3D 載入，含動畫的角色會動起來，遠處的則以縮圖代替。檔案中的每段動畫都會成為獨立的素材，擁有會動的縮圖，並在它的角色身上播放。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="網格瀏覽器：模型與含動畫的角色成排站在地面上，每個都標有名稱" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="以角色動態縮圖排成格狀的動畫，一段動作捕捉的舞蹈已開啟，正在一位穿西裝的女性身上播放，旁邊列出它的標籤與下載選項" src="../img/animation-light.webp">
</picture>

### 零散的貼圖變成材質

`Rock_BaseColor.png`、`Rock_Normal.png` 與 `Rock_Roughness.png` 會合成一個 Rock 材質，呈現在受光照的球體上。Hoard 看得懂 Megascans、Poly Haven、ambientCG、Substance 與 Unreal 的命名方式（包括打包貼圖），也能讀取 Unity 的 `.mat` 檔案。全螢幕檢視器可將材質呈現在球體、立方體或平面上，以真實世界的比例顯示，每張貼圖都能個別開關。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="全螢幕檢視器中的磚牆材質，呈現在球體上，並附有顏色、法線、粗糙度與高度貼圖的開關" src="../img/material-light.webp">
</picture>

### 會播放的精靈圖集

來自 TexturePacker、Starling、libGDX、Cocos2d、Godot 與 DragonBones 的圖集、Tiled 圖塊集、切分為精靈的 Unity 圖片，以及僅附有網格說明的圖塊表，都會變成一份精靈圖集，能播放其中的動畫並列出其中的精靈。你可以下載專為所用引擎重新打包的版本：共十種格式，每種格式只會寫入它能容納的內容。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="以整頁顯示的角色精靈圖集，其中一段動畫正在播放，旁邊是它的標籤與下載格式" src="../img/sheet-light.webp">
</picture>

### 看得見的聲音

每個聲音都有一條依音色明亮程度上色的波形，因此清脆的打擊聲和綿長的環境音在播放之前看起來就不一樣。Hoard 會讀取音效庫的中繼資料（UCS 分類、Soundminer 與 BaseHead 欄位、循環點、速度、根音），將 MIDI、tracker 音樂、晶片音樂以及遊戲音訊庫（FMOD、Wwise）算繪出來，讓它們像其他聲音一樣播放，樂器音色（SFZ、SF2）也會試奏幾個音符。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="以彩色波形呈現的音效格狀列表，其中一個已開啟，顯示它的播放器、標籤與各個錄音版本" src="../img/sound-light.webp">
</picture>

### 懂得東西是什麼的搜尋

Hoard 會離線自動為一切加上標籤：`tileable`、`res:2k`、`poly:low`、`rigged`、`loop`、`bpm:120`、`license:cc0`，以及來自遊戲素材分類樹的類別。可以依文字、依顏色或依圖片內容搜尋，也能請任何貼圖或聲音找出「更多類似項目」。接上任何與 OpenAI 相容的模型，無論是本機執行或雲端託管，它還能撰寫名稱與描述。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="搜尋木頭：木桌、樹皮、木板與木質表面一起出現，旁邊是依種類與標籤篩選的選項" src="../img/search-light.webp">
</picture>

### 直接送進你的引擎

- **引擎外掛**支援 Godot 4、Unity、Unreal Engine 5 與 Lumina：在編輯器中瀏覽素材庫，按下「加入專案」即可。模型會連同貼圖一起放到正確的位置，並完成匯入。
- **`hoard sync`** 會將專案指定的檔案精確拉取到專案中，並固定在鎖定檔裡，讓每位隊友與每台建置機器都拿到完全相同的位元組。
- **下載為** GLB、PNG、WAV、MP3 或某種精靈圖集格式，即時轉換，貼圖名稱也會依照你工作室的命名慣例。
- **AI 代理程式**可透過 MCP 搜尋、檢視與取得素材，還能以其登入所用帳號或權杖的權限，完成入口網站能做的其他任何操作。

### 只存一次，妥善保管

每個檔案依其 BLAKE3 雜湊值只儲存一次，因此五個素材包中的同一張貼圖只佔一份空間，任何損毀也不會被忽略。可以存放在本機磁碟或任何 S3 儲存貯體中。你指定給 Hoard 的資料夾只會被讀取，絕不會被修改。帳號、唯讀權杖、單一登入、HTTPS 與 HTTP/3 都已內建。

### 或者，就在你的電腦上

沒有架設伺服器？適用於 Windows、macOS 與 Linux 的桌面應用程式就是同一個素材庫，只是有自己的視窗。安裝後選一個資料夾，就能離線使用：沒有帳號、密碼或伺服器設定，網路上的其他裝置都存取不到它，你輸入的金鑰也會存放在系統鑰匙圈中。新版本會在背景下載，並在你結束程式時安裝。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Windows 視窗中的 Hoard 桌面應用程式：格狀排列的素材庫模型，旁邊的 3D 預覽中開啟著 Littlest Tokyo，並列出它的標籤與下載選項" src="../img/desktop-light.webp">
</picture>

<sub>示範素材庫中大多是 CC0 作品：模型來自 [Poly Haven](https://polyhaven.com)（glTF 與 USD），掃描模型來自 [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) 與 [史密森尼學會](https://3d.si.edu)，Flight Helmet 來自 [Khronos glTF 範例](https://github.com/KhronosGroup/glTF-Sample-Assets)，表面材質來自 [ambientCG](https://ambientcg.com)，聲音、精靈圖集與字型來自 [Kenney](https://kenney.nl)，動畫角色來自 [Quaternius](https://quaternius.com)。另有 Glen Fox 的 [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX)（CC BY 4.0），以及來自 [Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) 的人物與他們的動作捕捉資料（MIT）。這些圖片與社群預覽卡是由 `node web/scripts/readme-images.mts` 產生的。</sub>

<a id="installation"></a>

## 安裝

選擇適合你的 Hoard 執行方式：

- **[桌面應用程式](#desktop)** — 在 Windows、macOS 或 Linux 上執行你自己的素材庫。
- **[Docker](#docker)** — 在你的伺服器或 NAS 上執行共用素材庫。
- **[從原始碼建置](../DEVELOPMENT.md#build-from-source)** — 用於開發或自訂建置。

<a id="desktop"></a>

### 桌面應用程式

從[最新版本](https://github.com/Azazel-Labs/Hoard/releases/latest)下載：Windows 用 `-setup.exe`，Apple 晶片的 macOS 用 `.dmg`，Linux 用 `.AppImage` 或 `.deb`。安裝後選擇一個素材庫資料夾即可。

<a id="docker"></a>

### Docker

安裝好 Docker 與 Docker Compose 後，將以下最小設定儲存為 `compose.yml`。此映像檔支援 amd64 與 arm64：

```yaml
services:
  hoard:
    container_name: hoard
    image: ghcr.io/azazel-labs/hoard:latest
    restart: unless-stopped
    volumes:
      - hoard-config:/config      # 資料庫、設定、備份：容量小，請定期備份
      - hoard-library:/library    # 你的檔案：容量大，請放在空間充足的磁碟上
      - hoard-cache:/cache        # 縮圖、上傳中的檔案、Blender/ffmpeg：高速磁碟，可重建
    ports:
      - "4627:4627"

volumes:
  hoard-config:
  hoard-library:
  hoard-cache:
```

在包含 `compose.yml` 的資料夾中執行：

```sh
docker compose up -d
```

開啟 `http://<host>:4627`，建立帳號，在設定中選擇 `/library`，然後放入你的第一個素材包。如果 Docker 在這台電腦上執行，請開啟 `http://localhost:4627`。

這三個磁碟區分別存放你的設定與資料庫（`/config`）、素材檔案（`/library`）以及可重建的快取（`/cache`）。如果想將素材放在指定磁碟上，可將 `hoard-library:/library` 替換為資料夾對應，例如 `/mnt/big/hoard:/library`。

如需選用的本機 AI 伺服器，請使用 [deploy/compose.yml](../../deploy/compose.yml)。[安裝與更新（英文）](../INSTALLATION.md) 涵蓋安裝程式細節與 GPU 設定；[部署指南（英文）](../DEPLOYMENT.md) 涵蓋 NAS 儲存空間、遠端存取與備份。

## 文件

詳細文件以英文維護：

- [使用者參考](../REFERENCE.md)：匯入、搜尋、轉換以及在引擎中使用素材。
- [商店同步](../STORE-SYNC.md)：將你的 Fab 素材庫匯入 Hoard，包括可攜式 Unreal 匯出。
- [API 參考](../API.md)：供整合與指令碼使用的 HTTP 端點。
- [部署指南](../DEPLOYMENT.md)：Docker、遠端存取、儲存空間與備份。
- [開發指南](../DEVELOPMENT.md)：建置、測試與參與貢獻。
- [路線圖](../roadmap.md)：接下來的開發計畫。

## 翻譯

Hoard 的入口網頁與伺服器訊息提供 31 種語言，可在「設定 → 外觀」中選擇（預設使用瀏覽器的語言）。最初的翻譯由機器輔助完成；歡迎母語人士提供修正。[docs/translations.md](../translations.md) 說明了如何參與。

## 社群

有問題、想法，或想展示些什麼？歡迎來 [Azazel Labs 的 Discord](https://discord.gg/bdwPUNwJv7) 打聲招呼。Bug 和功能請求最好提交為 [GitHub issue](https://github.com/Azazel-Labs/Hoard/issues)，這樣不會被遺漏。

## 授權

[MIT No Attribution](../../LICENSE)（MIT-0）：你可以為任何目的使用、複製、修改與重新散布 Hoard，而且不需要保留著作權聲明。你存放在 Hoard 中的素材包仍各自保有其授權。
