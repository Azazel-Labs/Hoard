<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[インストール](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· 日&#8288;本&#8288;語&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">持っているすべてのアセットパックを、検索でき、プレビューでき、ワンクリックでゲームへ。</h3>

Hoard はゲームアセットのためのセルフホスト型ライブラリです。zip、Unity パッケージ、Fab のダウンロード、
1 万個のファイルが入ったフォルダーを放り込めば、Hoard が作業に取りかかります。モデルはテクスチャ付きの 3D で回転し、
バラバラのテクスチャマップはマテリアルにまとまり、サウンドは波形を描き、スプライトシートはアニメーションを再生し、
すべてにタグが付くので、`footsteps gravel` や `rigged low-poly` と入力すれば見つかります。
そして必要なものをすべて揃えて Godot、Unity、Unreal に届きます。

サブスクリプションも、誰かのクラウドへのアップロードも、シート単位の料金もありません。
自分のサーバー上の Docker イメージ 1 つ、または自分のコンピューター上のアプリ 1 つだけで、それはあなたのものです。
チェックアウトのないアセットストアだと考えてください。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Hoard のライブラリ: 3D モデルが大きい順にグリッドに並び（スキャンした崖、Apollo 11 のカプセル、船、Littlest Tokyo）、3D プレビューには開いた NASA の探査車 Perseverance と、そのタグとダウンロードが表示されています" src="../img/hero-light.webp">
</picture>

### 使う前にすべてを確認

モデルはテクスチャ、マテリアル、アニメーション付きの 3D で開きます。FBX、glTF、OBJ、USD、SketchUp、Collada、X3D、VRM、3MF、STL、
ボクセルは、3D アプリをインストールしなくても Hoard 自身が読み込みます。
Blender ファイルはヘッドレスの Blender を通して取り込まれ、Unreal パッケージは Unreal なしでも、
エディターが保存した情報を表示します。サムネイルはサーバー上で毎回同じ構図で描画されるので、
パック全体をひと目で見渡せます。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="フライトヘルメットの全ページ表示: 大きな 3D ビューの横に、その情報、タグ、マテリアル、ダウンロードが並んでいます" src="../img/page-light.webp">
</picture>

メッシュエクスプローラーは、検索で見つかったすべてのモデルをひとつの床に並べ、その間を飛び回れるようにします。
近くのモデルは 3D で読み込まれ、アニメーション付きのキャラクターは動き、遠くのモデルはサムネイルで表示されます。
ファイル内のアニメーションはそれぞれ独立したアセットになり、サムネイルも動き、そのキャラクターの上で再生されます。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="メッシュエクスプローラー: 床の上にモデルとアニメーション付きのキャラクターが列をなして立ち、それぞれに名前のラベルが付いています" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="アニメーションのグリッド: キャラクターが動くサムネイルとして並び、開いたモーションキャプチャのダンスを、スーツ姿の女性がそのタグとダウンロードの横で踊っています" src="../img/animation-light.webp">
</picture>

### バラバラのテクスチャマップがマテリアルに

`Rock_BaseColor.png`、`Rock_Normal.png`、`Rock_Roughness.png` は、
ライティングされた球の上の 1 つの Rock マテリアルになります。Hoard は Megascans、Poly Haven、ambientCG、Substance、
Unreal の命名規則をパック済みマップも含めて読み取り、Unity の `.mat` ファイルにも対応します。
フルスクリーンビューアーでは、マテリアルを球、立方体、平面の上に実寸のスケールで表示し、
各マップのオン・オフを切り替えられます。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="フルスクリーンビューアーで球に適用されたレンガのマテリアル。カラー、ノーマル、ラフネス、ハイトの各マップのスイッチ付き" src="../img/material-light.webp">
</picture>

### 再生できるスプライトシート

TexturePacker、Starling、libGDX、Cocos2d、Godot のアトラスは、アニメーションを再生し、
含まれるスプライトを一覧表示する 1 つのスプライトシートになります。
使っているエンジンに合わせて再パックしてダウンロードできます。形式は 10 種類で、
それぞれにはその形式が保持できる情報だけが渡されます。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="キャラクターのスプライトシートの全ページ表示。アニメーションの 1 つが再生され、その横にタグとダウンロード形式が並んでいます" src="../img/sheet-light.webp">
</picture>

### 目で見えるサウンド

すべてのサウンドには、音の明るさに応じて色付けされた波形が付くので、
鋭い打撃音と長い環境音は再生する前から見た目で区別できます。サウンドライブラリのメタデータ（UCS カテゴリ、
Soundminer と BaseHead のフィールド、ループポイント、テンポ、ルートノート）を読み取り、
MIDI やトラッカー音楽はレンダリングして、ほかのサウンドと同じように再生できるようにします。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="色付きの波形で描かれた効果音のグリッド。1 つが開かれ、プレーヤー、タグ、テイクが表示されています" src="../img/sound-light.webp">
</picture>

### 中身を理解する検索

Hoard はすべてのものにオフラインで自動的にタグを付けます。`tileable`、`res:2k`、`poly:low`、`rigged`、`loop`、
`bpm:120`、`license:cc0` といったタグと、ゲームアセットの分類ツリーに基づくカテゴリです。言葉、色、
画像に写っているもので検索でき、どのテクスチャやサウンドでも「これに似たもの」を探せます。ローカルでもホスト型でも、
OpenAI 互換のモデルを指定すれば、名前と説明も書いてくれます。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="wood の検索結果: 木のテーブル、樹皮、板、木の表面が一緒に並び、横に種類とタグのフィルターがあります" src="../img/search-light.webp">
</picture>

### エンジンへ直接

- **エンジンプラグイン** は Godot 4、Unity、Unreal Engine 5、Lumina に対応しています。エディター内でライブラリを閲覧し、
  「プロジェクトに追加」を押すと、モデルがテクスチャと一緒に正しい場所へインポートされます。
- **`hoard sync`** は、プロジェクトが指定したファイルだけを正確に取り込み、ロックファイルで固定するので、
  チームメンバー全員とビルドマシンが同じバイト列を受け取ります。
- **形式を指定してダウンロード**: GLB、PNG、WAV、MP3、スプライトシート形式にその場で変換し、
  テクスチャ名はスタジオの命名規則に合わせられます。
- **AI エージェント** は MCP を通じてアセットを検索、調査、取得できるほか、ポータルでできることは何でも、サインインに
  使ったアカウントやトークンの権限の範囲で行えます。

### 一度だけ保存し、安全に保管

すべてのファイルは BLAKE3 ハッシュで 1 回だけ保存されるので、
5 つのバンドルに入った同じテクスチャも 1 つ分の容量しか使わず、データの破損も見逃されません。
保存先はローカルディスクでも、任意の S3 バケットでもかまいません。Hoard に指定したフォルダーは読み取るだけで、
決して変更しません。アカウント、読み取り専用トークン、シングルサインオン、HTTPS、HTTP/3 を標準で備えています。

### あるいは自分のコンピューターだけで

サーバーを運用していなくても大丈夫です。
Windows、macOS、Linux 向けのデスクトップアプリは、同じライブラリを専用のウィンドウで開きます。
インストールしてフォルダーを選べば、オフラインで動作します。
アカウントもパスワードもサーバー設定も不要で、ネットワーク上のほかの機器からは何もアクセスできず、
入力したキーはシステムのキーチェーンに保管されます。
新しいバージョンはバックグラウンドでダウンロードされ、終了するときにインストールされます。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Windows のウィンドウで開いた Hoard のデスクトップアプリ: ライブラリのモデルがグリッドに並び、3D プレビューには Littlest Tokyo が開かれ、そのタグとダウンロードが表示されています" src="../img/desktop-light.webp">
</picture>

<sub>デモライブラリの大半は CC0 のアートです。モデルは [Poly Haven](https://polyhaven.com)（glTF と USD）、
スキャンは [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) と [スミソニアン](https://3d.si.edu)、
Flight Helmet は [Khronos glTF サンプル](https://github.com/KhronosGroup/glTF-Sample-Assets)、
サーフェスは [ambientCG](https://ambientcg.com)、サウンド、スプライトシート、
フォントは [Kenney](https://kenney.nl)、アニメーション付きのキャラクターは [Quaternius](https://quaternius.com) のものです。
ほかに Glen Fox の [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX)（CC BY 4.0）と、
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox)（MIT）の人物とそのモーションキャプチャも使っています。
これらの画像とソーシャルカードは `node web/scripts/readme-images.mts` で作成しています。</sub>

<a id="installation"></a>

## インストール

- [デスクトップアプリをインストール](#desktop) (Windows, macOS, Linux)
- [Docker でインストール](#docker)
- [ソースからビルド](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### デスクトップアプリをインストール

[最新リリース](https://github.com/Azazel-Labs/Hoard/releases/latest) からダウンロードしてください。
Windows は `-setup.exe`、Apple シリコン搭載 Mac の macOS は `.dmg`、Linux は `.AppImage` または `.deb` です。
Windows では今のユーザーだけにインストールされ、管理者の許可は求められません。
インストーラーはまだ Apple や Microsoft の署名を受けていないため、
Windows ではインストーラーを実行する前に確認が表示され（詳細情報 → 実行）、
macOS ではアプリを初めて開く前に確認が表示されます（システム設定 → プライバシーとセキュリティ → このまま開く）。

初めて開いたときに、ライブラリの保存場所を尋ねられます。
それ以外はすべて、サーバーと同じく設定にあります。

その後は何もクリックしなくても、自動で最新の状態に保たれます。
新しいリリースはバックグラウンドでダウンロードされ、終了するときにインストールされるので、
次に Hoard を開いたときには新しいバージョンになっています。
`.deb` は次のバージョンをインストールすると更新されます。

<a id="docker"></a>

### Docker でインストール

以下を `compose.yml` として保存します。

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

各ボリュームは、代わりにそれぞれに合ったディスク上のフォルダーにすることもできます。`/mnt/big/hoard:/library` とすればファイルは大きな
ディスクに置かれ、データベースは小さくバックアップしやすいままです。マウントするフォルダーに chown は不要です。Hoard は
`/config` と `/cache` を引き受け、`/library` の所有者として動作します（ユーザーを自分で選ぶには `PUID` と `PGID` を設定します）。

それから起動します:

```sh
docker compose up -d
```

`http://<host>:4627` を開き、アカウントを作成し、セットアップで `/library` を選んで最初のパックを追加してください。

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## ドキュメント

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## 翻訳

Hoard のポータルとサーバーのメッセージは 31 の言語で利用でき、設定 → 外観 で選べます（既定ではブラウザーの
言語）。最初の翻訳は機械の支援を受けて作成されました。ネイティブスピーカーによる修正を歓迎します。方法は [docs/translations.md](../translations.md) で説明しています。

## コミュニティ

質問、アイデア、見せたいものがあれば、[Azazel Labs の Discord](https://discord.gg/bdwPUNwJv7) に気軽にどうぞ。バグや機能の要望は、埋もれないよう [GitHub の Issues](https://github.com/Azazel-Labs/Hoard/issues) に登録してください。

## ライセンス

[MIT No Attribution](../../LICENSE)（MIT-0）: 著作権表示を残す必要なく、どんな目的でも Hoard を使用、コピー、変更、再配布できます。
Hoard に保存するアセットパックには、それぞれのライセンスがそのまま適用されます。
