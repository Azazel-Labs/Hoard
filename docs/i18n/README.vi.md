<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Cài đặt](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· Tiếng&nbsp;Việt&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Mọi gói tài nguyên bạn sở hữu, đều tìm kiếm được, xem trước được và chỉ cách game của bạn một cú nhấp.</h3>

Hoard là một thư viện tài nguyên game tự lưu trữ. Hãy thả vào một tệp zip, một gói Unity, một bản tải về từ Fab hay một
thư mục mười nghìn tệp, và Hoard sẽ bắt tay vào việc. Mô hình xoay trong 3D cùng texture của chúng, các map texture rời
trở thành vật liệu, âm thanh vẽ ra dạng sóng, bảng sprite phát hoạt ảnh của chúng, và mọi thứ đều được gắn thẻ, nên chỉ
cần gõ `footsteps gravel` hay `rigged low-poly` là tìm thấy. Rồi nó đi thẳng vào Godot, Unity hoặc Unreal cùng mọi thứ
nó cần.

Không thuê bao, không tải lên đám mây của ai cả, không tính phí theo từng người dùng: một image Docker trên máy chủ của
chính bạn, hoặc một ứng dụng trên máy tính của chính bạn, và nó thuộc về bạn. Hãy nghĩ về nó như một cửa hàng tài nguyên
không có quầy thanh toán.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Thư viện Hoard: các mô hình 3D xếp thành lưới từ lớn đến nhỏ (một vách đá được quét 3D, khoang tàu Apollo 11, các con tàu, Littlest Tokyo), với xe tự hành Perseverance của NASA đang mở trong bản xem trước 3D bên cạnh thẻ và các lựa chọn tải xuống của nó" src="../img/hero-light.webp">
</picture>

### Xem mọi thứ trước khi dùng

Mô hình mở ra trong 3D cùng texture, vật liệu và hoạt ảnh của chúng. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL và voxel
được chính Hoard đọc, không cần cài ứng dụng 3D nào; tệp Blender đi qua Blender chạy headless (không giao diện), còn gói
Unreal hiển thị những gì trình biên tập đã lưu về chúng, mà không cần Unreal. Ảnh thu nhỏ được vẽ trên máy chủ, đóng
khung giống nhau mọi lần, nên có thể lướt qua cả một gói chỉ trong nháy mắt.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Một chiếc mũ phi công hiển thị toàn trang: khung xem 3D lớn bên cạnh thông tin, thẻ, vật liệu và các lựa chọn tải xuống của nó" src="../img/page-light.webp">
</picture>

Trình khám phá lưới bày mọi mô hình mà một lần tìm kiếm tìm được lên cùng một mặt sàn để bạn bay qua: những mô hình ở
gần được tải dưới dạng 3D, nhân vật có hoạt ảnh thì chuyển động, còn những mô hình ở xa được thay bằng ảnh thu nhỏ của
chúng. Mỗi hoạt ảnh trong một tệp trở thành một tài nguyên riêng, có ảnh thu nhỏ chuyển động, và phát trên nhân vật của
nó.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Trình khám phá lưới: các mô hình và nhân vật có hoạt ảnh đứng thành hàng trên mặt sàn, mỗi cái đều được gắn nhãn tên" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Một lưới hoạt ảnh hiển thị dưới dạng ảnh thu nhỏ chuyển động của nhân vật, với một điệu nhảy được ghi bằng motion capture đang mở và phát trên một người phụ nữ mặc vest bên cạnh thẻ và các lựa chọn tải xuống của nó" src="../img/animation-light.webp">
</picture>

### Map texture rời trở thành vật liệu

`Rock_BaseColor.png`, `Rock_Normal.png` và `Rock_Roughness.png` trở thành một vật liệu Rock duy nhất trên một quả cầu
được chiếu sáng. Hoard hiểu cách đặt tên của Megascans, Poly Haven, ambientCG, Substance và Unreal, kể cả các map được
đóng gói chung, và cả tệp `.mat` của Unity. Trình xem toàn màn hình hiển thị vật liệu trên hình cầu, hình lập phương
hoặc mặt phẳng, theo tỉ lệ thực, và từng map có thể bật hoặc tắt.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Một vật liệu gạch trong trình xem toàn màn hình, trên hình cầu, với các công tắc cho map màu, normal, độ nhám và độ cao" src="../img/material-light.webp">
</picture>

### Bảng sprite phát được hoạt ảnh

Atlas từ TexturePacker, Starling, libGDX, Cocos2d và Godot trở thành một bảng sprite duy nhất phát hoạt ảnh và liệt kê
các sprite của nó. Tải xuống bản đóng gói lại cho engine bạn đang dùng: mười định dạng, mỗi định dạng chỉ nhận những gì
nó có thể chứa.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Một bảng sprite nhân vật hiển thị toàn trang, một hoạt ảnh của nó đang phát bên cạnh thẻ và các định dạng tải xuống" src="../img/sheet-light.webp">
</picture>

### Âm thanh bạn nhìn thấy được

Mỗi âm thanh có một dạng sóng được tô màu theo độ sáng của âm, nên một cú đánh sắc gọn và một đoạn âm thanh nền dài
trông khác nhau trước cả khi bạn phát chúng. Siêu dữ liệu của thư viện âm thanh được đọc (danh mục UCS, các trường của
Soundminer và BaseHead, điểm lặp, tempo, nốt gốc), còn nhạc MIDI và tracker được kết xuất để phát như mọi âm thanh khác.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Một lưới hiệu ứng âm thanh vẽ thành các dạng sóng có màu, với một hiệu ứng đang mở hiển thị trình phát, thẻ và các bản thu của nó" src="../img/sound-light.webp">
</picture>

### Tìm kiếm hiểu mọi thứ là gì

Hoard tự gắn thẻ mọi thứ, ngoại tuyến: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0`, và
một danh mục từ cây phân loại tài nguyên game. Tìm theo từ khóa, theo màu sắc hoặc theo những gì một bức ảnh thể hiện,
và yêu cầu bất kỳ texture hay âm thanh nào cho “Thêm nữa giống thế này”. Trỏ Hoard tới bất kỳ mô hình AI tương thích
OpenAI nào, chạy cục bộ hay được lưu trữ, và nó cũng sẽ viết tên và mô tả.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Tìm kiếm gỗ: một chiếc bàn gỗ, vỏ cây, ván gỗ và một bề mặt gỗ cùng hiện ra, với bộ lọc theo loại và thẻ bên cạnh" src="../img/search-light.webp">
</picture>

### Thẳng vào engine của bạn

- **Plugin engine** cho Godot 4, Unity, Unreal Engine 5 và Lumina: duyệt thư viện ngay trong trình biên tập và nhấn Thêm vào dự
  án. Mô hình đến cùng texture của nó, đúng chỗ, đã được nhập.
- **`hoard sync`** kéo đúng những tệp mà một dự án chỉ định vào dự án đó, được ghim trong lockfile, để mọi đồng đội và
  máy build đều nhận được đúng những byte giống nhau.
- **Tải xuống dưới dạng** GLB, PNG, WAV, MP3 hoặc một định dạng bảng sprite, chuyển đổi tức thì, với tên texture theo
  quy ước của studio bạn.
- **Agent AI** tìm kiếm, kiểm tra và lấy tài nguyên qua MCP, và làm được mọi việc khác mà cổng web làm, với quyền
  của tài khoản hoặc token mà chúng dùng để đăng nhập.

### Lưu một lần, giữ an toàn

Mỗi tệp được lưu một lần theo mã băm BLAKE3, nên cùng một texture trong năm gói chỉ chiếm chỗ của một, và dữ liệu hỏng
không thể lọt qua mà không bị phát hiện. Hãy lưu trên ổ đĩa cục bộ hoặc bất kỳ bucket S3 nào. Các thư mục bạn trỏ Hoard
tới chỉ được đọc, không bao giờ bị thay đổi. Tài khoản, token chỉ đọc, đăng nhập một lần (SSO), HTTPS và HTTP/3 đều có
sẵn.

### Hoặc chỉ trên máy tính của bạn

Không chạy máy chủ? Ứng dụng desktop cho Windows, macOS và Linux là cùng một thư viện trong cửa sổ riêng. Hãy cài đặt,
chọn một thư mục, và nó hoạt động ngoại tuyến: không tài khoản, mật khẩu hay cài đặt máy chủ, không có gì mà phần còn
lại của mạng có thể truy cập, và các khóa bạn nhập được giữ trong kho mật khẩu của hệ thống. Phiên bản mới được tải về ở
chế độ nền và cài đặt khi bạn thoát ứng dụng.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Ứng dụng desktop Hoard trong một cửa sổ Windows: các mô hình của thư viện xếp thành lưới, với Littlest Tokyo đang mở trong bản xem trước 3D bên cạnh thẻ và các lựa chọn tải xuống của nó" src="../img/desktop-light.webp">
</picture>

<sub>Thư viện demo phần lớn là tác phẩm CC0: mô hình từ [Poly Haven](https://polyhaven.com) (glTF và USD), bản quét từ
[NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) và [Smithsonian](https://3d.si.edu), Flight
Helmet từ [các mẫu glTF của Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets), bề mặt từ
[ambientCG](https://ambientcg.com), âm thanh, bảng sprite cùng phông chữ từ [Kenney](https://kenney.nl), và nhân vật có
hoạt ảnh từ [Quaternius](https://quaternius.com). Ngoài ra còn có
[Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) của Glen Fox (CC BY 4.0), cùng các nhân vật người và dữ liệu
motion capture của họ từ [Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT).
`node web/scripts/readme-images.mts` tạo ra những hình này và thẻ mạng xã hội.</sub>

<a id="installation"></a>

## Cài đặt

- [Cài đặt ứng dụng desktop](#desktop) (Windows, macOS, Linux)
- [Cài đặt bằng Docker](#docker)
- [Build từ mã nguồn](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Cài đặt ứng dụng desktop

Tải về từ [bản phát hành mới nhất](https://github.com/Azazel-Labs/Hoard/releases/latest): `-setup.exe` cho Windows,
`.dmg` cho macOS trên Apple silicon, `.AppImage` hoặc `.deb` cho Linux. Trên Windows, ứng dụng chỉ cài cho riêng bạn và
không cần quyền quản trị viên. Các trình cài đặt chưa được Apple hay Microsoft ký, nên Windows sẽ hỏi trước khi chạy
trình cài đặt (Thông tin thêm → Vẫn chạy) và macOS sẽ hỏi trước khi mở ứng dụng lần đầu (Cài đặt hệ thống → Quyền riêng
tư & Bảo mật → Vẫn mở).

Lần đầu mở, ứng dụng sẽ hỏi bạn muốn đặt thư viện ở đâu. Mọi thứ khác nằm trong Cài đặt, như trên máy chủ.

Sau đó ứng dụng tự cập nhật mà bạn không cần bấm gì: bản phát hành mới được tải về ở chế độ nền và được cài khi bạn
thoát, nên lần sau mở Hoard, bạn đã có phiên bản mới. Gói `.deb` được cập nhật bằng cách cài bản tiếp theo.

<a id="docker"></a>

### Cài đặt bằng Docker

Lưu nội dung này thành `compose.yml`:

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

Thay vào đó, mỗi volume có thể là một thư mục trên bất kỳ ổ đĩa nào phù hợp với nó: `/mnt/big/hoard:/library` đặt
tệp của bạn lên ổ đĩa lớn, còn cơ sở dữ liệu vẫn nhỏ và dễ sao lưu. Các thư mục bạn gắn vào không cần chown: Hoard tiếp
quản `/config` và `/cache` và chạy dưới quyền chủ sở hữu của `/library` (đặt `PUID` và `PGID` để tự chọn người dùng).

Sau đó khởi động nó:

```sh
docker compose up -d
```

Mở `http://<host>:4627`, tạo tài khoản, chọn `/library` khi thiết lập và thêm gói đầu tiên của bạn.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Tài liệu

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Bản dịch

Thông báo của cổng web và máy chủ Hoard có ở 31 ngôn ngữ, chọn trong Cài đặt → Giao diện (mặc định là ngôn ngữ của
trình duyệt). Các bản dịch đầu tiên có sự hỗ trợ của máy; chúng tôi hoan nghênh người bản ngữ góp ý sửa lỗi.
[docs/translations.md](../translations.md) giải thích cách làm.

## Cộng đồng

Có câu hỏi, ý tưởng hay muốn khoe gì đó? Ghé chào chúng tôi trên [Discord của Azazel Labs](https://discord.gg/bdwPUNwJv7). Lỗi và yêu cầu tính năng tốt nhất nên gửi thành [issue trên GitHub](https://github.com/Azazel-Labs/Hoard/issues) để không bị thất lạc.

## Giấy phép

[MIT No Attribution](../../LICENSE) (MIT-0): dùng, sao chép, sửa đổi và phân phối lại Hoard cho bất kỳ mục đích nào,
không cần giữ thông báo bản quyền. Các gói tài nguyên bạn lưu trong Hoard giữ giấy phép riêng của chúng.
