<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[安装 Hoard](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· 简&#8288;体&#8288;中&#8288;文&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">你拥有的每一个资源包，都可搜索、可预览，离你的游戏只有一键之遥。</h3>

Hoard 是一个自托管的游戏资源库。丢进一个 zip、一个 Unity 包、一份 Fab 下载或一个装着上万个文件的文件夹，Hoard
就会开始工作。模型带着纹理在 3D 中旋转，零散的纹理贴图变成材质，声音画出自己的波形，精灵图集播放自己的动画，
一切都会被打上标签，所以输入 `footsteps gravel` 或 `rigged low-poly` 就能找到。然后它会带着所需的一切进入 Godot、Unity
或 Unreal。

没有订阅，不上传到任何人的云端，不按席位收费：在你自己的服务器上运行一个 Docker 镜像，或在你自己的电脑上运行一个应用，
它就完全属于你。可以把它看作一个无需结账的资源商店。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Hoard 资源库：3D 模型以网格排列，最大的排在前面（一处扫描的悬崖、Apollo 11 太空舱、几艘船、Littlest Tokyo），旁边的 3D 预览中打开着 NASA 的 Perseverance 火星车，并显示其标签和下载选项" src="../img/hero-light.webp">
</picture>

### 用之前先看个清楚

模型在 3D 中打开，带有纹理、材质和动画。FBX、glTF、OBJ、USD、SketchUp、Collada、X3D、VRM、3MF、STL 和体素由 Hoard 自己读取，无需安装任何 3D
软件；Blender 文件通过无界面（headless）的 Blender 导入，Unreal 包则无需 Unreal 就能显示编辑器为它们保存的信息。
缩略图在服务器上绘制，每次都以同样的方式取景，因此整个资源包一眼就能浏览完。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="整页显示的一顶飞行头盔：大幅 3D 视图旁边是它的信息、标签、材质和下载选项" src="../img/page-light.webp">
</picture>

网格浏览器把一次搜索找到的所有模型摆在同一片地面上，供你在其间飞行：近处的模型以 3D 加载，带动画的角色会动起来，远处的则
以缩略图代替。文件中的每个动画都会成为一个独立的资源，拥有会动的缩略图，并在它的角色身上播放。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="网格浏览器：模型和带动画的角色成排站在地面上，每个都标着自己的名字" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="动画以其角色的动态缩略图排成网格，一段动作捕捉的舞蹈已打开，正在一位穿西装的女性身上播放，旁边是它的标签和下载选项" src="../img/animation-light.webp">
</picture>

### 零散的纹理贴图变成材质

`Rock_BaseColor.png`、`Rock_Normal.png` 和 `Rock_Roughness.png` 会合成一个 Rock 材质，显示在一个受光照的球体上。Hoard
能读懂 Megascans、Poly Haven、ambientCG、Substance 和 Unreal 的命名方式（包括打包贴图），也能读取 Unity 的 `.mat` 文件。
全屏查看器可将材质显示在球体、立方体或平面上，按真实世界尺寸呈现，每张贴图都可单独开关。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="全屏查看器中的一种砖块材质，显示在球体上，并带有颜色、法线、粗糙度和高度贴图的开关" src="../img/material-light.webp">
</picture>

### 会播放的精灵图集

来自 TexturePacker、Starling、libGDX、Cocos2d、Godot 和 DragonBones 的图集、Tiled 图块集、切分为精灵的 Unity 图片，以及仅标注网格规格的图块表，都会变成一个精灵图集，可播放其中的动画并列出其中的精灵。你可以为所用的引擎下载重新打包后的版本：共十种格式，每种格式只写入它能容纳的内容。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="整页显示的一个角色精灵图集，其中一段动画正在播放，旁边是它的标签和下载格式" src="../img/sheet-light.webp">
</picture>

### 看得见的声音

每个声音都有一条按音色明亮程度着色的波形，所以清脆的打击声和绵长的环境声在播放之前看起来就不一样。Hoard 会读取音效库元数据（UCS 分类、Soundminer 和 BaseHead 字段、循环点、速度、根音），将 MIDI、tracker 音乐、芯片音乐以及游戏音频库（FMOD、Wwise）渲染出来，让它们像其他声音一样播放，乐器音色（SFZ、SF2）也会试奏几个音符。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="以彩色波形呈现的音效网格，其中一个已打开，显示其播放器、标签和各个录音版本" src="../img/sound-light.webp">
</picture>

### 知道内容是什么的搜索

Hoard 会离线自动为一切打标签：`tileable`、`res:2k`、`poly:low`、`rigged`、`loop`、`bpm:120`、`license:cc0`，
以及来自游戏资源分类树的类别。可以按文字、按颜色或按图片内容搜索，还能让任意纹理或声音给出“更多类似内容”。接入任何兼容
OpenAI 的模型，无论是本地的还是托管的，它还能撰写名称和描述。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="搜索木材：木桌、树皮、木板和木质表面同时出现，旁边是按种类和标签筛选的选项" src="../img/search-light.webp">
</picture>

### 直接进入你的引擎

- **引擎插件**支持 Godot 4、Unity、Unreal Engine 5 和 Lumina：在编辑器中浏览资源库，按下“添加到项目”即可。
  模型会连同纹理一起放到正确的位置并完成导入。
- **`hoard sync`** 会把项目指定的文件精确拉取到项目中，并锁定在锁文件里，让每位队友和每台构建机器得到完全相同的字节。
- **下载为** GLB、PNG、WAV、MP3 或某种精灵图集格式，实时转换，纹理名称遵循你工作室的命名约定。
- **AI 智能体**可通过 MCP 搜索、检查和获取资源，还能以其登录所用账户或令牌的权限，完成门户能做的其他任何操作。

### 只存一次，安全保管

每个文件按其 BLAKE3 哈希只存储一次，因此五个资源包中的同一张纹理只占一份空间，而且任何损坏都不会被忽视。
可以存放在本地磁盘或任意 S3 存储桶中。你指向 Hoard 的文件夹只会被读取，绝不会被修改。账户、只读令牌、单点登录、HTTPS 和
HTTP/3 均为内置功能。

### 或者，就在你的电脑上

没有运行服务器？适用于 Windows、macOS 和 Linux 的桌面应用就是同一个资源库，只是在它自己的窗口里。安装它，选一个文件夹，
它就能离线工作：没有账户、密码或服务器设置，网络中的其他设备访问不到它，你输入的密钥也保存在系统钥匙串中。
新版本会在后台下载，并在你退出时安装。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Windows 窗口中的 Hoard 桌面应用：资源库中的模型以网格排列，旁边的 3D 预览中打开着 Littlest Tokyo，并显示其标签和下载选项" src="../img/desktop-light.webp">
</picture>

<sub>演示资源库中大多是 CC0 作品：模型来自 [Poly Haven](https://polyhaven.com)（glTF 和 USD），扫描模型来自
[NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) 和 [史密森学会](https://3d.si.edu)，Flight Helmet 来自
[Khronos glTF 示例](https://github.com/KhronosGroup/glTF-Sample-Assets)，表面材质来自
[ambientCG](https://ambientcg.com)，声音、精灵图集和字体来自 [Kenney](https://kenney.nl)，动画角色来自
[Quaternius](https://quaternius.com)。另有 Glen Fox 的 [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX)（CC BY 4.0），以及来自
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) 的人物及其动作捕捉数据（MIT）。这些图片和社交卡片由
`node web/scripts/readme-images.mts` 生成。</sub>

<a id="installation"></a>

## 安装

选择适合你的 Hoard 运行方式：

- **[桌面应用](#desktop)** — 在 Windows、macOS 或 Linux 上运行你自己的资源库。
- **[Docker](#docker)** — 在你的服务器或 NAS 上运行共享资源库。
- **[从源代码构建](../DEVELOPMENT.md#build-from-source)** — 用于开发或自定义构建。

<a id="desktop"></a>

### 桌面应用

从[最新版本](https://github.com/Azazel-Labs/Hoard/releases/latest)下载：Windows 用 `-setup.exe`，Apple 芯片的 macOS 用 `.dmg`，Linux 用 `.AppImage` 或 `.deb`。安装后选择一个资源库文件夹即可。

<a id="docker"></a>

### Docker

安装好 Docker 和 Docker Compose 后，将以下最小配置保存为 `compose.yml`。该镜像支持 amd64 和 arm64：

```yaml
services:
  hoard:
    container_name: hoard
    image: ghcr.io/azazel-labs/hoard:latest
    restart: unless-stopped
    volumes:
      - hoard-config:/config      # 数据库、设置、备份：体积小，请定期备份
      - hoard-library:/library    # 你的文件：体积大，请放在空间充足的磁盘上
      - hoard-cache:/cache        # 缩略图、上传中的文件、Blender/ffmpeg：高速磁盘，可重建
    ports:
      - "4627:4627"

volumes:
  hoard-config:
  hoard-library:
  hoard-cache:
```

在包含 `compose.yml` 的文件夹中运行：

```sh
docker compose up -d
```

打开 `http://<host>:4627`，创建账户，在设置中选择 `/library`，然后拖入你的第一个资源包。如果 Docker 运行在本机，请打开 `http://localhost:4627`。

这三个卷分别存放你的设置和数据库（`/config`）、资源文件（`/library`）以及可重建的缓存（`/cache`）。如果想把资源放到指定磁盘，可将 `hoard-library:/library` 替换为文件夹映射，例如 `/mnt/big/hoard:/library`。

如需可选的本地 AI 服务器，请使用 [deploy/compose.yml](../../deploy/compose.yml)。[安装与更新（英文）](../INSTALLATION.md) 涵盖安装程序详情和 GPU 配置；[部署指南（英文）](../DEPLOYMENT.md) 涵盖 NAS 存储、远程访问和备份。

## 文档

详细文档以英文维护：

- [用户参考](../REFERENCE.md)：导入、搜索、转换以及在引擎中使用资源。
- [商店同步](../STORE-SYNC.md)：将你的 Fab 资源库导入 Hoard，包括可移植的 Unreal 导出。
- [API 参考](../API.md)：供集成与脚本使用的 HTTP 端点。
- [部署指南](../DEPLOYMENT.md)：Docker、远程访问、存储与备份。
- [开发指南](../DEVELOPMENT.md)：构建、测试与参与贡献。
- [路线图](../roadmap.md)：接下来的开发计划。

## 翻译

Hoard 的门户和服务器消息提供 31 种语言，可在“设置 → 外观”中选择（默认使用浏览器的
语言）。最初的翻译借助了机器翻译；欢迎母语使用者提出更正。[docs/translations.md](../translations.md) 介绍了具体方法。

## 社区

有问题、想法，或者想展示点什么？欢迎来 [Azazel Labs 的 Discord](https://discord.gg/bdwPUNwJv7) 打个招呼。Bug 和功能请求最好提交为 [GitHub issue](https://github.com/Azazel-Labs/Hoard/issues)，这样不会被遗漏。

## 许可证

[MIT No Attribution](../../LICENSE)（MIT-0）：可出于任何目的使用、复制、修改和再分发 Hoard，无需
保留版权声明。你存储在 Hoard 中的资源包仍遵循其各自的许可证。
