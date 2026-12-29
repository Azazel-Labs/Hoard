<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Kurulum](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· Türkçe&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Sahip olduğunuz her varlık paketi: aranabilir, önizlenebilir ve oyununuza bir tık uzaklıkta.</h3>

Hoard, oyun varlıkları için kendi sunucunuzda barındırdığınız bir kütüphanedir. Bir zip, bir Unity paketi, bir Fab
indirmesi ya da on bin dosyalık bir klasör bırakın, Hoard hemen işe koyulur. Modeller dokularıyla birlikte 3B olarak
döner, dağınık doku haritaları malzemeye dönüşür, sesler dalga biçimlerini çizer, sprite sayfaları animasyonlarını
oynatır ve her şey etiketlenir; böylece `footsteps gravel` ya da `rigged low-poly` yazmanız onu bulmaya yeter. Ardından
ihtiyaç duyduğu her şeyle birlikte Godot, Unity ya da Unreal projenize iner.

Abonelik yok, kimsenin bulutuna yükleme yok, kullanıcı başına ücret yok: kendi sunucunuzda tek bir Docker imajı ya da
kendi bilgisayarınızda bir uygulama ve tamamen sizin. Onu ödeme adımı olmayan bir varlık mağazası gibi düşünün.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Hoard kütüphanesi: bir ızgarada en büyükten başlayarak 3B modeller (taranmış bir uçurum, Apollo 11 kapsülü, gemiler, Littlest Tokyo); yanda, etiketleri ve indirmeleriyle birlikte 3B önizlemede açık NASA’nın Perseverance keşif aracı" src="../img/hero-light.webp">
</picture>

### Kullanmadan önce her şeyi görün

Modeller dokuları, malzemeleri ve animasyonlarıyla birlikte 3B olarak açılır. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL ve
voksel dosyalarını, hiçbir 3B uygulaması kurulu olmadan Hoard’un kendisi okur; Blender dosyaları arayüzsüz (headless)
Blender aracılığıyla gelir, Unreal paketleri ise Unreal olmadan, düzenleyicinin onlar hakkında kaydettiklerini gösterir.
Küçük resimler sunucuda, her seferinde aynı şekilde çerçevelenerek çizilir; böylece bir paketin tamamına bir bakışta göz
gezdirilebilir.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Tam sayfada gösterilen bir pilot kaskı: bilgilerinin, etiketlerinin, malzemelerinin ve indirmelerinin yanında büyük bir 3B görünüm" src="../img/page-light.webp">
</picture>

Örgü gezgini, bir aramanın bulduğu her modeli aralarında uçabileceğiniz tek bir zemine dizer: yakındakiler 3B olarak
yüklenir, animasyonlu karakterler hareket eder, uzaktakiler ise küçük resimleriyle temsil edilir. Bir dosyadaki her
animasyon, hareket eden bir küçük resmi olan ayrı bir varlığa dönüşür ve kendi karakteri üzerinde oynatılır.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Örgü gezgini: bir zeminde sıralar hâlinde duran, her biri adıyla etiketlenmiş modeller ve animasyonlu karakterler" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Karakterlerinin hareketli küçük resimleri olarak gösterilen bir animasyon ızgarası; yanda hareket yakalamayla kaydedilmiş bir dans, etiketleri ve indirmeleriyle birlikte açık ve takım elbiseli bir kadının üzerinde oynatılıyor" src="../img/animation-light.webp">
</picture>

### Dağınık doku haritaları malzemeye dönüşür

`Rock_BaseColor.png`, `Rock_Normal.png` ve `Rock_Roughness.png`, ışıklandırılmış bir küre üzerinde tek bir Rock
malzemesi olur. Hoard, paketlenmiş haritalar dahil Megascans, Poly Haven, ambientCG, Substance ve Unreal
adlandırmalarını, ayrıca Unity `.mat` dosyalarını da okur. Tam ekran görüntüleyici bir malzemeyi küre, küp ya da düzlem
üzerinde, gerçek dünya ölçeğinde gösterir; her harita ayrı ayrı açılıp kapatılabilir.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Tam ekran görüntüleyicide, bir küre üzerinde tuğla malzemesi; renk, normal, pürüzlülük ve yükseklik haritaları için anahtarlarla" src="../img/material-light.webp">
</picture>

### Oynayan sprite sayfaları

TexturePacker, Starling, libGDX, Cocos2d ve Godot atlasları, animasyonlarını oynatan ve sprite’larını listeleyen tek bir
sprite sayfası olur. Hangi motoru kullanıyorsanız onun için yeniden paketlenmiş olarak indirin: on biçim, her birine
yalnızca taşıyabildiği bilgiler verilir.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Tam sayfada gösterilen bir karakter sprite sayfası; animasyonlarından biri, etiketlerinin ve indirme biçimlerinin yanında oynuyor" src="../img/sheet-light.webp">
</picture>

### Görebileceğiniz sesler

Her ses, kulağa ne kadar parlak geldiğine göre renklendirilmiş bir dalga biçimi alır; böylece keskin bir vuruş ile uzun
bir ortam sesi, siz onları çalmadan önce farklı görünür. Ses kütüphanesi meta verileri okunur (UCS kategorileri,
Soundminer ve BaseHead alanları, döngü noktaları, tempo, kök nota); MIDI ve tracker müziği de diğer her ses gibi
çalınabilmesi için sese dönüştürülür.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Renkli dalga biçimleri olarak çizilmiş ses efektlerinden oluşan bir ızgara; biri açık ve oynatıcısını, etiketlerini ve kayıtlarını gösteriyor" src="../img/sound-light.webp">
</picture>

### Neyin ne olduğunu bilen arama

Hoard her şeyi kendisi, çevrimdışı olarak etiketler: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`,
`license:cc0` ve oyun varlıklarına özgü bir ağaçtan bir kategori. Kelimelerle, renge göre ya da bir resmin ne
gösterdiğine göre arayın ve herhangi bir doku ya da sesten “Buna benzerler”i isteyin. Hoard’u yerel ya da barındırılan,
OpenAI uyumlu herhangi bir modele yönlendirin; adları ve açıklamaları da o yazsın.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Ahşap için bir arama: ahşap bir masa, ağaç kabuğu, kalaslar ve bir ahşap yüzey bir arada; yanlarında türe ve etikete göre filtreler" src="../img/search-light.webp">
</picture>

### Doğrudan motorunuza

- **Motor eklentileri** Godot 4, Unity, Unreal Engine 5 ve Lumina için: kütüphaneye düzenleyicinin içinden göz atın ve Projeye
  ekle’ye basın. Model, dokularıyla birlikte, doğru yere ve içe aktarılmış olarak gelir.
- **`hoard sync`**, bir projenin adını verdiği dosyaları tam olarak projeye çeker ve bir kilit dosyasına sabitler;
  böylece her ekip arkadaşı ve derleme makinesi aynı baytları alır.
- **Farklı indir**: GLB, PNG, WAV, MP3 ya da bir sprite sayfası biçimi; anında dönüştürülür, doku adları stüdyonuzun
  adlandırma kuralına uyar.
- **Yapay zekâ ajanları** MCP üzerinden varlıkları arar, inceler ve getirir; portalın yaptığı her şeyi de, oturum
  açtıkları hesabın ya da belirtecin yetkileriyle yapabilir.

### Bir kez saklanır, güvende tutulur

Her dosya BLAKE3 karmasına göre bir kez saklanır; böylece beş pakette bulunan aynı doku tek bir dokunun yerini kaplar ve
bozulma fark edilmeden kalamaz. Kütüphaneyi yerel diskte ya da herhangi bir S3 kovasında tutun. Hoard’u yönlendirdiğiniz
klasörler okunur, asla değiştirilmez. Hesaplar, salt okunur erişim belirteçleri, tek oturum açma (SSO), HTTPS ve HTTP/3
yerleşik olarak gelir.

### Ya da yalnızca bilgisayarınızda

Sunucu çalıştırmıyor musunuz? Windows, macOS ve Linux için masaüstü uygulaması, kendi penceresinde aynı kütüphanedir.
Kurup bir klasör seçtiğinizde çevrimdışı çalışır: hesap, parola ya da sunucu ayarı yok, ağın geri kalanının
erişebileceği hiçbir şey yok ve girdiğiniz anahtarlar sistemin anahtar zincirinde saklanır. Yeni sürümler arka planda
iner ve uygulamadan çıktığınızda kurulur.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Bir Windows penceresinde Hoard masaüstü uygulaması: bir ızgarada kütüphanenin modelleri; yanda, etiketleri ve indirmeleriyle birlikte 3B önizlemede açık Littlest Tokyo" src="../img/desktop-light.webp">
</picture>

<sub>Tanıtım kütüphanesi çoğunlukla CC0 çizimlerden oluşur: [Poly Haven](https://polyhaven.com)’den modeller (glTF
ve USD), [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) ve
[Smithsonian](https://3d.si.edu)’dan taramalar,
[Khronos glTF örneklerinden](https://github.com/KhronosGroup/glTF-Sample-Assets) Flight Helmet,
[ambientCG](https://ambientcg.com)’den yüzeyler, [Kenney](https://kenney.nl)’den sesler, sprite sayfaları ile yazı
tipleri ve [Quaternius](https://quaternius.com)’tan animasyonlu karakterler. Ayrıca Glen Fox’un
[Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) çalışması (CC BY 4.0) ile
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox)’tan insanlar ve hareket yakalama kayıtları
(MIT). Bu resimleri ve sosyal medya kartını `node web/scripts/readme-images.mts` oluşturur.</sub>

<a id="installation"></a>

## Kurulum

- [Masaüstü uygulamasının kurulumu](#desktop) (Windows, macOS, Linux)
- [Docker ile kurulum](#docker)
- [Kaynaktan derleme](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Masaüstü uygulamasının kurulumu

Uygulamayı [en son sürümden](https://github.com/Azazel-Labs/Hoard/releases/latest) indirin: Windows için `-setup.exe`,
Apple silicon’lı macOS için `.dmg`, Linux için `.AppImage` ya da `.deb`. Windows’ta yalnızca sizin için kurulur ve
yönetici izni istemez. Kurulum dosyaları henüz Apple ya da Microsoft tarafından imzalanmadığı için Windows kurulum
dosyasını çalıştırmadan önce (Ek bilgi → Yine de çalıştır), macOS ise uygulamayı ilk kez açmadan önce (Sistem Ayarları →
Gizlilik ve Güvenlik → Yine de Aç) sorar.

İlk açıldığında kütüphanenin nereye konacağını sorar. Geri kalan her şey, sunucuda olduğu gibi Ayarlar’dadır.

Sonrasında hiçbir şeye tıklamanıza gerek kalmadan kendini güncel tutar: yeni sürüm arka planda indirilir ve uygulamadan
çıktığınızda kurulur, böylece Hoard’u bir sonraki açışınızda yeni sürüm karşınızda olur. `.deb` paketi ise bir sonrakini
kurarak güncellenir.

<a id="docker"></a>

### Docker ile kurulum

Bunu `compose.yml` olarak kaydedin:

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

Her birim bunun yerine kendisine uygun diskteki bir klasör olabilir: `/mnt/big/hoard:/library` dosyalarınızı büyük
diske koyar, veritabanı ise küçük ve yedeklemesi kolay kalır. Bağladığınız klasörler chown gerektirmez: Hoard
`/config` ve `/cache` klasörlerini sahiplenir ve `/library` kimin sahipliğindeyse onun olarak çalışır (bir kullanıcıyı
kendiniz seçmek için `PUID` ve `PGID` ayarlayın).

Ardından başlatın:

```sh
docker compose up -d
```

`http://<host>:4627` adresini açın, hesabınızı oluşturun, kurulumda `/library` seçin ve ilk paketinizi ekleyin.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Belgeler

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Çeviriler

Hoard’un portalı ve sunucu iletileri 31 dilde gelir; dil Ayarlar → Görünüm bölümünden seçilir (varsayılan olarak
tarayıcının dili). İlk çeviriler makine desteğiyle yapıldı; ana dili konuşanlardan gelen düzeltmeler memnuniyetle karşılanır. Nasıl yapılacağını [docs/translations.md](../translations.md) anlatır.

## Topluluk

Sorularınız, fikirleriniz ya da göstermek istediğiniz bir şey mi var? [Azazel Labs Discord’una](https://discord.gg/bdwPUNwJv7) gelip merhaba deyin. Hataları ve özellik isteklerini kaybolmasınlar diye [GitHub issue](https://github.com/Azazel-Labs/Hoard/issues) olarak açmanız en iyisi.

## Lisans

[MIT No Attribution](../../LICENSE) (MIT-0): Hoard’u herhangi bir amaçla kullanın, kopyalayın, değiştirin ve yeniden
dağıtın; telif hakkı bildirimini korumanız gerekmez. Hoard’da sakladığınız varlık paketleri kendi lisanslarını korur.
