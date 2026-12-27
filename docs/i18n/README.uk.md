<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Встановлення](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· [Português&nbsp;(Brasil)](README.pt-BR.md)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· Українська&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Кожен ваш пакет ресурсів: з пошуком, попереднім переглядом і за один клік від вашої гри.</h3>

Hoard — це бібліотека ігрових ресурсів, яку ви розгортаєте на власному сервері. Додайте zip, пакет Unity, завантаження з
Fab або теку з десятьма тисячами файлів, і Hoard візьметься до роботи. Моделі обертаються в 3D разом зі своїми
текстурами, розрізнені текстурні карти стають матеріалами, звуки малюють свої хвильові форми, аркуші спрайтів програють
свої анімації, а все разом отримує теги, тож щоб знайти потрібне, достатньо ввести `footsteps gravel` або
`rigged low-poly`. Потім ресурс потрапляє в Godot, Unity чи Unreal з усім необхідним.

Жодної підписки, жодного завантаження в чиюсь хмару, жодної оплати за робоче місце: один образ Docker на вашому власному
сервері або застосунок на вашому власному комп’ютері — і він ваш. Це як магазин ресурсів, тільки без каси.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="Бібліотека Hoard: 3D-моделі в сітці, спершу найбільші (відсканована скеля, капсула Apollo 11, кораблі, Littlest Tokyo), а поруч у 3D-перегляді відкритий марсохід NASA Perseverance, його теги й варіанти завантаження" src="../img/hero-light.webp">
</picture>

### Побачте все, перш ніж використовувати

Моделі відкриваються в 3D разом із текстурами, матеріалами й анімаціями. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL і
воксельні моделі Hoard читає сам, без жодної встановленої 3D-програми; файли Blender проходять через Blender без
графічного інтерфейсу, а пакети Unreal показують те, що редактор про них зберіг, — без Unreal. Мініатюри малюються на
сервері й щоразу кадруються однаково, тож увесь пакет можна охопити одним поглядом.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Льотний шолом на всю сторінку: великий 3D-перегляд поруч із його даними, тегами, матеріалами й варіантами завантаження" src="../img/page-light.webp">
</picture>

Оглядач мешів розставляє всі моделі, які знайшов пошук, на одній підлозі, щоб між ними літати: ближні завантажуються в
3D, анімовані персонажі рухаються, а далекі показано їхніми мініатюрами. Кожна анімація у файлі стає окремим ресурсом із
рухомою мініатюрою і відтворюється на своєму персонажі.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="Оглядач мешів: моделі й анімовані персонажі стоять рядами на підлозі, кожен підписаний своїм ім’ям" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Сітка анімацій у вигляді рухомих мініатюр їхніх персонажів; поруч відкритий танець, записаний за допомогою захоплення рухів, що відтворюється на жінці в костюмі, з його тегами й варіантами завантаження" src="../img/animation-light.webp">
</picture>

### Розрізнені текстурні карти стають матеріалами

`Rock_BaseColor.png`, `Rock_Normal.png` і `Rock_Roughness.png` стають одним матеріалом Rock на освітленій сфері. Hoard
розуміє схеми іменування Megascans, Poly Haven, ambientCG, Substance і Unreal, зокрема впаковані карти, а також файли
Unity `.mat`. Повноекранний переглядач показує матеріал на сфері, кубі чи площині, у його реальному масштабі, і кожну
карту можна вмикати й вимикати.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Цегляний матеріал у повноекранному переглядачі, на сфері, з перемикачами для карт кольору, нормалей, шорсткості й висоти" src="../img/material-light.webp">
</picture>

### Аркуші спрайтів, що оживають

Атласи з TexturePacker, Starling, libGDX, Cocos2d і Godot стають одним аркушем спрайтів, який програє свої анімації й
показує список своїх спрайтів. Завантажте його перепакованим для рушія, яким користуєтеся: десять форматів, і кожному
передається лише те, що він здатен вмістити.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Аркуш спрайтів персонажа на всю сторінку: одна з його анімацій програється поруч із тегами й форматами завантаження" src="../img/sheet-light.webp">
</picture>

### Звуки, які видно

Кожен звук отримує хвильову форму, забарвлену залежно від того, наскільки яскраво він звучить, тож різкий удар і довгий
ембієнт виглядають по-різному ще до того, як ви їх увімкнете. Hoard читає метадані звукових бібліотек (категорії UCS,
поля Soundminer і BaseHead, точки циклу, темп, основну ноту), а MIDI й трекерну музику рендерить, щоб вона
відтворювалася, як будь-який інший звук.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Сітка звукових ефектів, намальованих кольоровими хвильовими формами; один із них відкритий і показує свій програвач, теги й дублі" src="../img/sound-light.webp">
</picture>

### Пошук, який знає, що є що

Hoard сам, без мережі, позначає все тегами: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`, `license:cc0`,
а також призначає категорію з дерева ігрових ресурсів. Шукайте словами, за кольором або за тим, що зображено на картинці, і
попросіть будь-яку текстуру чи звук показати «Більше схожого». Під’єднайте будь-яку OpenAI-сумісну модель, локальну чи
хмарну, і вона також писатиме назви й описи.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Пошук за словом «дерево»: дерев’яний стіл, кора, дошки й дерев’яна поверхня разом, а поруч фільтри за типом і тегом" src="../img/search-light.webp">
</picture>

### Прямо у ваш рушій

- **Плагіни для рушіїв** Godot 4, Unity, Unreal Engine 5 і Lumina: переглядайте бібліотеку просто в редакторі й натисніть
  «Додати до проєкту». Модель прибуде разом із текстурами, у потрібне місце, уже імпортована.
- **`hoard sync`** завантажує в проєкт саме ті файли, які він називає, закріплені в lock-файлі, тож кожен учасник
  команди й кожна машина збирання отримують ті самі байти.
- **Завантажити як** GLB, PNG, WAV, MP3 або у форматі аркуша спрайтів, з перетворенням на льоту й назвами текстур за
  правилами вашої студії.
- **ШІ-агенти** шукають, переглядають і отримують ресурси через MCP і можуть робити все інше, що вміє портал, з
  правами облікового запису чи токена, з якими входять.

### Зберігається один раз, лишається в безпеці

Кожен файл зберігається один раз за своїм хешем BLAKE3, тож та сама текстура в п’яти наборах займає місце однієї, а
пошкодження не залишиться непоміченим. Тримайте все на локальному диску або в будь-якому бакеті S3. Теки, на які ви
вказуєте Hoard, лише читаються й ніколи не змінюються. Облікові записи, токени лише для читання, єдиний вхід (SSO),
HTTPS і HTTP/3 вбудовано.

### Або просто на вашому комп’ютері

Не маєте сервера? Настільний застосунок для Windows, macOS і Linux — це та сама бібліотека, тільки у власному вікні.
Встановіть його, виберіть теку, і він працює офлайн: жодних облікових записів, паролів і налаштувань сервера, нічого, до
чого могла б дістатися решта мережі, а введені вами ключі зберігаються в системному сховищі паролів. Нові версії
завантажуються у фоні й встановлюються, коли ви виходите із застосунку.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="Настільний застосунок Hoard у вікні Windows: моделі бібліотеки в сітці, а поруч у 3D-перегляді відкрита модель Littlest Tokyo, її теги й варіанти завантаження" src="../img/desktop-light.webp">
</picture>

<sub>Демонстраційна бібліотека здебільшого складається з робіт під CC0: моделі з [Poly Haven](https://polyhaven.com)
(glTF і USD), 3D-скани від [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) і
[Смітсонівського інституту](https://3d.si.edu), шолом Flight Helmet із
[прикладів glTF від Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets), поверхні з
[ambientCG](https://ambientcg.com), звуки, аркуші спрайтів і шрифти з [Kenney](https://kenney.nl), а анімовані персонажі
з [Quaternius](https://quaternius.com). Крім того, [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX) від Glen
Fox (CC BY 4.0) та люди разом із записами їхніх рухів з
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT). `node web/scripts/readme-images.mts`
створює ці зображення й картку для соцмереж.</sub>

<a id="installation"></a>

## Встановлення

- [Встановлення настільного застосунку](#desktop) (Windows, macOS, Linux)
- [Встановлення через Docker](#docker)
- [Збирання з вихідного коду](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Встановлення настільного застосунку

Завантажте його з [найновішого випуску](https://github.com/Azazel-Labs/Hoard/releases/latest): `-setup.exe` для Windows,
`.dmg` для macOS на Apple silicon, `.AppImage` або `.deb` для Linux. У Windows він встановлюється лише для вас, без
запиту прав адміністратора. Інсталятори поки не підписані Apple чи Microsoft, тому Windows перепитає перед запуском
інсталятора (Докладніше → Усе одно запустити), а macOS — перед першим відкриттям застосунку (Системні параметри →
Приватність і безпека → Усе одно відкрити).

Під час першого запуску він запитає, де буде бібліотека. Усе інше — в налаштуваннях, як і на сервері.

Далі він оновлюється сам, нічого натискати не треба: новий випуск завантажується у фоні й встановлюється, коли ви
закриваєте застосунок, тож наступного разу Hoard відкриється вже в новій версії. `.deb` оновлюється встановленням
наступного.

<a id="docker"></a>

### Встановлення через Docker

Збережіть це як `compose.yml`:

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

Натомість кожен том може бути текою на тому диску, який йому найкраще підходить: `/mnt/big/hoard:/library` кладе ваші
файли на великий диск, а база даних залишається маленькою, і її легко зберігати в резервній копії. Теки, які ви
монтуєте, не потребують chown: Hoard бере на себе `/config` і `/cache` і працює від імені власника `/library` (задайте
`PUID` і `PGID`, щоб вибрати користувача самостійно).

Потім запустіть його:

```sh
docker compose up -d
```

Відкрийте `http://<host>:4627`, створіть обліковий запис, виберіть `/library` під час налаштування та додайте перший пакунок.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Документація

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Переклади

Повідомлення порталу й сервера Hoard доступні 31 мовою; мову можна вибрати в «Налаштування → Вигляд» (типово — мова
браузера). Перші переклади зроблено за допомогою машинного перекладу; виправлення від носіїв мови вітаються.
[docs/translations.md](../translations.md) пояснює, як це зробити.

## Спільнота

Маєте запитання, ідеї чи хочете щось показати? Заходьте привітатися в [Discord Azazel Labs](https://discord.gg/bdwPUNwJv7). Про помилки й побажання краще писати в [issues на GitHub](https://github.com/Azazel-Labs/Hoard/issues): там вони не загубляться.

## Ліцензія

[MIT No Attribution](../../LICENSE) (MIT-0): використовуйте, копіюйте, змінюйте й поширюйте Hoard для будь-якої мети без
потреби зберігати повідомлення про авторські права. Пакети ресурсів, які ви зберігаєте в Hoard, мають власні ліцензії.
