<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[การติดตั้ง](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· ไ&#8288;ท&#8288;ย&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">แพ็กแอสเซ็ตทุกแพ็กที่คุณมี ค้นหาได้ ดูตัวอย่างได้ และห่างจากเกมของคุณเพียงคลิกเดียว</h3>

Hoard คือคลังแอสเซ็ตเกมที่คุณโฮสต์เอง วางไฟล์ zip, แพ็กเกจ Unity, ไฟล์ที่ดาวน์โหลดจาก Fab หรือโฟลเดอร์ที่มีไฟล์นับหมื่นลงไป แล้ว Hoard จะเริ่มทำงานทันที โมเดลหมุนดูได้ในแบบ 3 มิติพร้อมเท็กซ์เจอร์ แมปเท็กซ์เจอร์ที่กระจัดกระจายกลายเป็นแมทีเรียล เสียงวาดรูปคลื่นของตัวเอง แผ่นสไปรต์เล่นแอนิเมชันของตัวเอง และทุกอย่างถูกติดแท็ก เพียงพิมพ์ `footsteps gravel` หรือ `rigged low-poly` ก็เจอ จากนั้นแอสเซ็ตก็ส่งเข้า Godot, Unity หรือ Unreal พร้อมทุกอย่างที่ต้องใช้

ไม่มีค่าสมาชิก ไม่ต้องอัปโหลดขึ้นคลาวด์ของใคร ไม่คิดราคาต่อผู้ใช้: อิมเมจ Docker เพียงตัวเดียวบนเซิร์ฟเวอร์ของคุณเอง หรือแอปบนคอมพิวเตอร์ของคุณเอง แล้วมันก็เป็นของคุณ ลองนึกภาพว่าเป็นร้านค้าแอสเซ็ตที่ไม่ต้องชำระเงิน

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="คลังของ Hoard: โมเดล 3 มิติเรียงเป็นตาราง เริ่มจากชิ้นที่ใหญ่ที่สุด (หน้าผาที่สแกนมา แคปซูล Apollo 11 เรือ Littlest Tokyo) พร้อมยานสำรวจ Perseverance ของ NASA ที่เปิดอยู่ในตัวอย่าง 3 มิติ ข้างแท็กและการดาวน์โหลดของยานนั้น" src="../img/hero-light.webp">
</picture>

### ดูทุกอย่างก่อนนำไปใช้

โมเดลเปิดในแบบ 3 มิติพร้อมเท็กซ์เจอร์ แมทีเรียล และแอนิเมชัน Hoard อ่านไฟล์ FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL และวอกเซลได้เอง โดยไม่ต้องติดตั้งแอป 3 มิติใดๆ ไฟล์ Blender นำเข้าผ่าน Blender แบบ headless ส่วนแพ็กเกจ Unreal จะแสดงสิ่งที่เอดิเตอร์บันทึกไว้เกี่ยวกับแพ็กเกจนั้นโดยไม่ต้องมี Unreal ภาพย่อวาดบนเซิร์ฟเวอร์และจัดเฟรมแบบเดียวกันทุกครั้ง จึงกวาดตาดูทั้งแพ็กได้ในพริบตา

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="หมวกนักบินที่แสดงเต็มหน้า: มุมมอง 3 มิติขนาดใหญ่ข้างข้อมูล แท็ก แมทีเรียล และการดาวน์โหลดของหมวกนั้น" src="../img/page-light.webp">
</picture>

ตัวสำรวจเมชวางโมเดลทุกตัวที่ค้นเจอไว้บนพื้นเดียวกันให้บินชมได้ โมเดลที่อยู่ใกล้จะโหลดเป็น 3 มิติ ตัวละครที่มีแอนิเมชันจะขยับไปมา ส่วนโมเดลที่อยู่ไกลจะแสดงเป็นภาพย่อแทน แอนิเมชันแต่ละรายการในไฟล์จะกลายเป็นแอสเซ็ตของตัวเอง มีภาพย่อที่เคลื่อนไหวได้ และเล่นบนตัวละครของมัน

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="ตัวสำรวจเมช: โมเดลและตัวละครที่มีแอนิเมชันยืนเรียงเป็นแถวบนพื้น แต่ละตัวมีป้ายชื่อกำกับ" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="ตารางแอนิเมชันที่แสดงเป็นภาพย่อเคลื่อนไหวของตัวละคร พร้อมท่าเต้นที่บันทึกด้วยโมชันแคปเจอร์ซึ่งเปิดเล่นอยู่บนผู้หญิงในชุดสูท ข้างแท็กและการดาวน์โหลดของท่านั้น" src="../img/animation-light.webp">
</picture>

### แมปเท็กซ์เจอร์ที่กระจัดกระจายกลายเป็นแมทีเรียล

`Rock_BaseColor.png`, `Rock_Normal.png` และ `Rock_Roughness.png` กลายเป็นแมทีเรียล Rock หนึ่งเดียวบนทรงกลมที่มีแสงส่อง Hoard อ่านรูปแบบการตั้งชื่อของ Megascans, Poly Haven, ambientCG, Substance และ Unreal ได้ รวมถึงแมปที่แพ็กรวมกัน และอ่านไฟล์ `.mat` ของ Unity ได้ด้วย ตัวดูแบบเต็มจอแสดงแมทีเรียลบนทรงกลม ลูกบาศก์ หรือระนาบ ในสเกลจริง โดยเปิดและปิดแต่ละแมปได้

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="แมทีเรียลอิฐในตัวดูแบบเต็มจอ บนทรงกลม พร้อมสวิตช์สำหรับแมปสี นอร์มัล ความหยาบ และความสูง" src="../img/material-light.webp">
</picture>

### แผ่นสไปรต์ที่เล่นได้

แอตลาสจาก TexturePacker, Starling, libGDX, Cocos2d และ Godot กลายเป็นแผ่นสไปรต์หนึ่งเดียวที่เล่นแอนิเมชันและแสดงรายการสไปรต์ของตัวเอง ดาวน์โหลดแบบแพ็กใหม่สำหรับเอนจินที่คุณใช้อยู่ได้: สิบรูปแบบ แต่ละรูปแบบได้รับเฉพาะสิ่งที่รูปแบบนั้นรองรับได้

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="แผ่นสไปรต์ตัวละครที่แสดงเต็มหน้า โดยมีแอนิเมชันหนึ่งกำลังเล่นอยู่ข้างแท็กและรูปแบบการดาวน์โหลด" src="../img/sheet-light.webp">
</picture>

### เสียงที่มองเห็นได้

เสียงทุกเสียงได้รูปคลื่นที่ลงสีตามความสว่างของเสียง เสียงกระแทกที่คมและเสียงบรรยากาศยาวๆ จึงดูต่างกันตั้งแต่ก่อนกดเล่น Hoard อ่านเมทาดาทาของคลังเสียง (หมวดหมู่ UCS, ฟิลด์ของ Soundminer และ BaseHead, จุดวนซ้ำ, เทมโป, โน้ตราก) และเรนเดอร์เพลง MIDI และเพลง tracker ให้เล่นได้เหมือนเสียงอื่นๆ

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="ตารางเอฟเฟกต์เสียงที่วาดเป็นรูปคลื่นสีต่างๆ โดยมีเสียงหนึ่งเปิดอยู่ แสดงตัวเล่น แท็ก และเทคต่างๆ ของเสียงนั้น" src="../img/sound-light.webp">
</picture>

### การค้นหาที่รู้ว่าแต่ละอย่างคืออะไร

Hoard ติดแท็กทุกอย่างเองแบบออฟไลน์: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0` และหมวดหมู่จากแผนผังหมวดหมู่แอสเซ็ตเกม ค้นหาด้วยคำ ด้วยสี หรือด้วยสิ่งที่อยู่ในภาพ และขอ “เพิ่มเติมที่คล้ายกัน” จากเท็กซ์เจอร์หรือเสียงใดก็ได้ เชื่อม Hoard กับโมเดลที่เข้ากันได้กับ OpenAI ตัวใดก็ได้ ทั้งที่รันในเครื่องหรือบนบริการโฮสต์ แล้วมันจะเขียนชื่อและคำอธิบายให้ด้วย

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="การค้นหาไม้: โต๊ะไม้ เปลือกไม้ แผ่นไม้กระดาน และพื้นผิวไม้อยู่ด้วยกัน พร้อมตัวกรองตามชนิดและแท็กอยู่ข้างๆ" src="../img/search-light.webp">
</picture>

### ส่งตรงเข้าเอนจินของคุณ

- **ปลั๊กอินเอนจิน** สำหรับ Godot 4, Unity, Unreal Engine 5 และ Lumina: เรียกดูคลังได้ในเอดิเตอร์แล้วกด “เพิ่มลงในโปรเจกต์” โมเดลจะมาพร้อมเท็กซ์เจอร์ วางไว้ในตำแหน่งที่ถูกต้อง และนำเข้าเรียบร้อย
- **`hoard sync`** ดึงเฉพาะไฟล์ที่โปรเจกต์ระบุไว้เข้าสู่โปรเจกต์นั้น โดยตรึงไว้ใน lockfile เพื่อให้เพื่อนร่วมทีมและเครื่องบิลด์ทุกเครื่องได้ข้อมูลไบต์เดียวกัน
- **ดาวน์โหลดเป็น** GLB, PNG, WAV, MP3 หรือรูปแบบแผ่นสไปรต์ แปลงให้ทันที พร้อมตั้งชื่อเท็กซ์เจอร์ตามแบบแผนของสตูดิโอคุณ
- **เอเจนต์ AI** ค้นหา ตรวจดู และดึงแอสเซ็ตผ่าน MCP และทำทุกอย่างที่พอร์ทัลทำได้ ด้วยสิทธิ์ของบัญชีหรือโทเค็นที่ใช้ลงชื่อเข้า

### จัดเก็บครั้งเดียว ปลอดภัยเสมอ

ทุกไฟล์จัดเก็บเพียงครั้งเดียวตามแฮช BLAKE3 เท็กซ์เจอร์เดียวกันในห้าบันเดิลจึงกินพื้นที่เท่าหนึ่งไฟล์ และความเสียหายของข้อมูลจะไม่มีทางรอดพ้นการตรวจพบ เก็บไว้บนดิสก์ในเครื่องหรือบัคเก็ต S3 ใดก็ได้ โฟลเดอร์ที่คุณชี้ให้ Hoard ใช้จะถูกอ่านเท่านั้น ไม่มีการแก้ไขเลย บัญชี โทเค็นแบบอ่านอย่างเดียว การลงชื่อเข้าใช้ครั้งเดียว (SSO), HTTPS และ HTTP/3 มีมาให้ในตัว

### หรือใช้แค่บนคอมพิวเตอร์ของคุณ

ไม่ได้รันเซิร์ฟเวอร์ใช่ไหม แอปเดสก์ท็อปสำหรับ Windows, macOS และ Linux คือคลังเดียวกันในหน้าต่างของตัวเอง ติดตั้ง เลือกโฟลเดอร์ แล้วใช้งานแบบออฟไลน์ได้เลย ไม่มีบัญชี รหัสผ่าน หรือการตั้งค่าเซิร์ฟเวอร์ ไม่มีอะไรที่เครื่องอื่นในเครือข่ายเข้าถึงได้ และคีย์ที่คุณพิมพ์ลงไปจะเก็บไว้ในที่เก็บรหัสผ่านของระบบ รุ่นใหม่จะดาวน์โหลดไว้เบื้องหลังและติดตั้งเมื่อคุณปิดโปรแกรม

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="แอปเดสก์ท็อป Hoard ในหน้าต่าง Windows: โมเดลในคลังเรียงเป็นตาราง พร้อม Littlest Tokyo ที่เปิดอยู่ในตัวอย่าง 3 มิติ ข้างแท็กและการดาวน์โหลดของโมเดลนั้น" src="../img/desktop-light.webp">
</picture>

<sub>คลังตัวอย่างส่วนใหญ่เป็นงานศิลป์ CC0: โมเดลจาก [Poly Haven](https://polyhaven.com) (glTF และ USD) งานสแกนจาก [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) และ [Smithsonian](https://3d.si.edu) Flight Helmet จาก [ตัวอย่าง glTF ของ Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets) พื้นผิวจาก [ambientCG](https://ambientcg.com) เสียง แผ่นสไปรต์ และฟอนต์จาก [Kenney](https://kenney.nl) และตัวละครที่มีแอนิเมชันจาก [Quaternius](https://quaternius.com) นอกจากนี้ยังมี [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) โดย Glen Fox (CC BY 4.0) และโมเดลคนพร้อมข้อมูลโมชันแคปเจอร์จาก [Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT) คำสั่ง `node web/scripts/readme-images.mts` ใช้สร้างภาพเหล่านี้และการ์ดโซเชียล</sub>

<a id="installation"></a>

## การติดตั้ง

- [ติดตั้งแอปเดสก์ท็อป](#desktop) (Windows, macOS, Linux)
- [ติดตั้งด้วย Docker](#docker)
- [บิลด์จากซอร์สโค้ด](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### ติดตั้งแอปเดสก์ท็อป

ดาวน์โหลดได้จาก[รุ่นล่าสุด](https://github.com/Azazel-Labs/Hoard/releases/latest): ไฟล์ `-setup.exe` สำหรับ Windows, `.dmg` สำหรับ macOS บน Apple silicon และ `.AppImage` หรือ `.deb` สำหรับ Linux บน Windows แอปจะติดตั้งให้เฉพาะคุณคนเดียว โดยไม่ต้องขอสิทธิ์ผู้ดูแลระบบ ตัวติดตั้งยังไม่ได้เซ็นโดย Apple หรือ Microsoft ดังนั้น Windows จะถามก่อนเรียกใช้ตัวติดตั้ง (More info → Run anyway) และ macOS จะถามก่อนเปิดแอปครั้งแรก (System Settings → Privacy & Security → Open Anyway)

เมื่อเปิดครั้งแรก แอปจะถามว่าจะให้คลังอยู่ที่ไหน ส่วนอย่างอื่นทั้งหมดอยู่ในการตั้งค่า เหมือนบนเซิร์ฟเวอร์

หลังจากนั้นแอปจะอัปเดตตัวเองโดยที่คุณไม่ต้องกดอะไรเลย รุ่นใหม่จะดาวน์โหลดอยู่เบื้องหลังและติดตั้งเมื่อคุณปิดแอป ครั้งต่อไปที่คุณเปิด Hoard ก็จะเป็นรุ่นใหม่แล้ว ส่วน `.deb` อัปเดตได้ด้วยการติดตั้งไฟล์รุ่นถัดไป

<a id="docker"></a>

### ติดตั้งด้วย Docker

บันทึกเนื้อหานี้เป็น `compose.yml`:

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

แต่ละวอลุ่มจะเป็นโฟลเดอร์บนดิสก์ที่เหมาะกับวอลุ่มนั้นแทนก็ได้: `/mnt/big/hoard:/library` จะวางไฟล์ของคุณไว้บนดิสก์ขนาดใหญ่ ขณะที่ฐานข้อมูลยังเล็กและสำรองได้ง่าย โฟลเดอร์ที่คุณเมานต์ไม่ต้อง chown: Hoard จะดูแล `/config` และ `/cache` เอง และทำงานในนามของเจ้าของ `/library` (ตั้ง `PUID` และ `PGID` เพื่อเลือกผู้ใช้เอง)

จากนั้นเริ่มการทำงาน:

```sh
docker compose up -d
```

เปิด `http://<host>:4627` สร้างบัญชี เลือก `/library` ระหว่างการตั้งค่า แล้วเพิ่มแพ็กแรกของคุณ

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## เอกสาร

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## คำแปล

ข้อความของพอร์ทัลและเซิร์ฟเวอร์ของ Hoard มีให้เลือก 31 ภาษา โดยเลือกได้ที่ การตั้งค่า → รูปลักษณ์ (ค่าเริ่มต้นคือภาษาของเบราว์เซอร์) คำแปลชุดแรกทำโดยมีเครื่องช่วย ยินดีรับการแก้ไขจากเจ้าของภาษา [docs/translations.md](../translations.md) อธิบายวิธีการไว้

## ชุมชน

มีคำถาม ไอเดีย หรืออยากอวดผลงาน? แวะมาทักทายกันได้ที่ [Discord ของ Azazel Labs](https://discord.gg/bdwPUNwJv7) ส่วนบั๊กและคำขอฟีเจอร์ แจ้งเป็น [issue บน GitHub](https://github.com/Azazel-Labs/Hoard/issues) จะดีที่สุด จะได้ไม่ตกหล่น

## สัญญาอนุญาต

[MIT No Attribution](../../LICENSE) (MIT-0): ใช้ คัดลอก แก้ไข และแจกจ่าย Hoard ซ้ำได้เพื่อวัตถุประสงค์ใดก็ได้ โดยไม่จำเป็นต้องคงประกาศลิขสิทธิ์ไว้ แพ็กแอสเซ็ตที่คุณจัดเก็บใน Hoard ยังคงใช้สัญญาอนุญาตของตัวเอง
