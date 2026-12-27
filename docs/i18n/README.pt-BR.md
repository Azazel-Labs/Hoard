<div align="center">

# <img src="../../web/public/favicon.svg" alt="" height="32" align="absmiddle"> Hoard

[![CI](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Azazel-Labs/Hoard/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Azazel-Labs/Hoard)](https://github.com/Azazel-Labs/Hoard/releases/latest)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT-0](https://img.shields.io/badge/license-MIT--0-blue)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/bdwPUNwJv7)
[![Demo](https://img.shields.io/badge/demo-try_it_online-e8a33d)](https://azazel-labs.github.io/Hoard/)

**[Instalação](#installation)**

[English](../../README.md)&nbsp;· [Afrikaans](README.af.md)&nbsp;· [Català](README.ca.md)&nbsp;· [Čeština](README.cs.md)&nbsp;· [Dansk](README.da.md)&nbsp;· [Deutsch](README.de.md)&nbsp;· [Ελληνικά](README.el.md)&nbsp;· [Español&nbsp;(Latinoamérica)](README.es-419.md)&nbsp;· [Español&nbsp;(España)](README.es-ES.md)&nbsp;· [Suomi](README.fi.md)&nbsp;· [Français](README.fr.md)&nbsp;· [Magyar](README.hu.md)&nbsp;· [Bahasa&nbsp;Indonesia](README.id.md)&nbsp;· [Italiano](README.it.md)&nbsp;· [日&#8288;本&#8288;語](README.ja.md)&nbsp;· [한&#8288;국&#8288;어](README.ko.md)&nbsp;· [Norsk&nbsp;bokmål](README.nb.md)&nbsp;· [Nederlands](README.nl.md)&nbsp;· [Polski](README.pl.md)&nbsp;· Português&nbsp;(Brasil)&nbsp;· [Português&nbsp;(Portugal)](README.pt-PT.md)&nbsp;· [Română](README.ro.md)&nbsp;· [Русский](README.ru.md)&nbsp;· [Српски](README.sr-Cyrl.md)&nbsp;· [Svenska](README.sv.md)&nbsp;· [ไ&#8288;ท&#8288;ย](README.th.md)&nbsp;· [Türkçe](README.tr.md)&nbsp;· [Українська](README.uk.md)&nbsp;· [Tiếng&nbsp;Việt](README.vi.md)&nbsp;· [简&#8288;体&#8288;中&#8288;文](README.zh-Hans.md)&nbsp;· [繁&#8288;體&#8288;中&#8288;文](README.zh-Hant.md)

</div>

<h3 align="center">Todo pacote de assets que você tem, pesquisável, com prévia e a um clique do seu jogo.</h3>

O Hoard é uma biblioteca de assets para jogos que você mesmo hospeda. Solte um zip, um pacote do Unity, um download da
Fab ou uma pasta com dez mil arquivos, e o Hoard começa a trabalhar. Os modelos giram em 3D com suas texturas, mapas de
textura soltos viram materiais, os sons desenham suas formas de onda, as folhas de sprites tocam suas animações e tudo
ganha tags, então digitar `footsteps gravel` ou `rigged low-poly` encontra o que você procura. Depois, cada asset chega
ao Godot, ao Unity ou ao Unreal com tudo de que precisa.

Sem assinatura, sem upload para a nuvem de ninguém, sem preço por usuário: uma imagem Docker no seu próprio servidor, ou
um app no seu próprio computador, e ele é seu. Pense nele como uma loja de assets sem caixa.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/hero-dark.webp">
  <img alt="A biblioteca do Hoard: modelos 3D em uma grade, dos maiores para os menores (um penhasco escaneado, a cápsula da Apollo 11, navios, Littlest Tokyo), com o rover Perseverance da NASA aberto na prévia 3D ao lado das tags e dos downloads dele" src="../img/hero-light.webp">
</picture>

### Veja tudo antes de usar

Os modelos abrem em 3D com suas texturas, materiais e animações. FBX, glTF, OBJ, USD, SketchUp, Collada, X3D, VRM, 3MF, STL e voxels são
lidos pelo próprio Hoard, sem nenhum app 3D instalado; arquivos do Blender entram pelo Blender em modo headless, e
pacotes do Unreal mostram o que o editor salvou sobre eles, sem o Unreal. As miniaturas são desenhadas no servidor,
enquadradas sempre do mesmo jeito, para que um pacote inteiro possa ser visto de relance.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/page-dark.webp">
  <img alt="Um capacete de piloto em página inteira: uma grande visualização 3D ao lado dos dados, das tags, dos materiais e dos downloads dele" src="../img/page-light.webp">
</picture>

O explorador de malhas coloca todos os modelos que uma busca encontra em um único piso para você voar entre eles: os que
estão perto carregam em 3D, os personagens animados se mexem e os que estão longe aparecem como suas miniaturas. Cada
animação de um arquivo vira um asset próprio, com uma miniatura que se mexe, e é reproduzida no seu personagem.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/explorer-dark.webp">
  <img alt="O explorador de malhas: modelos e personagens animados em fileiras sobre um piso, cada um identificado pelo nome" src="../img/explorer-light.webp">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/animation-dark.webp">
  <img alt="Uma grade de animações como miniaturas animadas dos seus personagens, com uma dança em captura de movimento aberta e sendo reproduzida em uma mulher de terno ao lado das tags e dos downloads dela" src="../img/animation-light.webp">
</picture>

### Mapas de textura soltos viram materiais

`Rock_BaseColor.png`, `Rock_Normal.png` e `Rock_Roughness.png` viram um único material Rock em uma esfera iluminada. O
Hoard entende a nomenclatura de Megascans, Poly Haven, ambientCG, Substance e Unreal, incluindo mapas empacotados, e
também os arquivos `.mat` do Unity. O visualizador em tela cheia mostra um material em uma esfera, cubo ou plano, na
escala real, com cada mapa podendo ser ligado e desligado.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/material-dark.webp">
  <img alt="Um material de tijolos no visualizador em tela cheia, em uma esfera, com chaves para os mapas de cor, normal, rugosidade e altura" src="../img/material-light.webp">
</picture>

### Folhas de sprites que tocam

Atlas do TexturePacker, Starling, libGDX, Cocos2d e Godot viram uma única folha de sprites que toca suas animações e
lista seus sprites. Baixe-a reempacotada para a engine que você estiver usando: dez formatos, cada um recebendo só o
que consegue guardar.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sheet-dark.webp">
  <img alt="Uma folha de sprites de personagem em página inteira, com uma das animações tocando ao lado das tags e dos formatos de download" src="../img/sheet-light.webp">
</picture>

### Sons que você pode ver

Cada som ganha uma forma de onda colorida conforme o brilho do seu timbre, então um golpe seco e uma ambiência longa
parecem diferentes antes mesmo de você tocá-los. Os metadados de bibliotecas de som são lidos (categorias UCS, campos
do Soundminer e do BaseHead, pontos de loop, andamento, nota fundamental), e músicas MIDI e de tracker são renderizadas
para tocar como qualquer outro som.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/sound-dark.webp">
  <img alt="Uma grade de efeitos sonoros desenhados como formas de onda coloridas, com um aberto mostrando o player, as tags e os takes" src="../img/sound-light.webp">
</picture>

### Uma busca que sabe o que as coisas são

O Hoard marca tudo com tags sozinho, offline: `tileable`, `res:2k`, `poly:low`, `rigged`, `loop`, `bpm:120`,
`license:cc0` e uma categoria de uma árvore de assets de jogos. Pesquise por palavras, por cor ou pelo que uma imagem
mostra, e peça “Mais como este” a qualquer textura ou som. Aponte-o para qualquer modelo compatível com a OpenAI, local
ou hospedado, e ele também escreve nomes e descrições.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/search-dark.webp">
  <img alt="Uma busca por madeira: uma mesa de madeira, casca de árvore, tábuas e uma superfície de madeira juntas, com filtros por tipo e tag ao lado" src="../img/search-light.webp">
</picture>

### Direto para a sua engine

- **Plugins de engine** para Godot 4, Unity, Unreal Engine 5 e Lumina: navegue pela biblioteca dentro do editor e clique em
  Adicionar ao projeto. O modelo vem com as texturas, no lugar certo, já importado.
- **`hoard sync`** traz para um projeto exatamente os arquivos que ele cita, fixados em um lockfile, para que cada
  colega de equipe e cada máquina de build receba os mesmos bytes.
- **Baixar como** GLB, PNG, WAV, MP3 ou um formato de folha de sprites, convertido na hora, com os nomes das texturas
  na convenção do seu estúdio.
- **Agentes de IA** buscam, inspecionam e baixam assets via MCP, e podem fazer qualquer outra coisa que o portal
  faz, com as permissões da conta ou do token com que entram.

### Guardado uma vez, mantido em segurança

Cada arquivo é guardado uma única vez pelo seu hash BLAKE3, então a mesma textura em cinco pacotes ocupa o espaço de
uma só, e nenhuma corrupção passa despercebida. Mantenha tudo em disco local ou em qualquer bucket S3. As pastas para
as quais você aponta o Hoard são lidas, nunca alteradas. Contas, tokens somente leitura, login único (single sign-on),
HTTPS e HTTP/3 já vêm embutidos.

### Ou só no seu computador

Não roda um servidor? O app de desktop para Windows, macOS e Linux é a mesma biblioteca em uma janela própria. Instale,
escolha uma pasta e ele funciona offline: sem contas, senhas ou configurações de servidor, nada que o resto da rede
consiga alcançar, e as chaves que você digita guardadas no chaveiro do sistema. Novas versões são baixadas em segundo
plano e instaladas quando você o fecha.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/desktop-dark.webp">
  <img alt="O app de desktop do Hoard em uma janela do Windows: os modelos da biblioteca em uma grade, com Littlest Tokyo aberto na prévia 3D ao lado das tags e dos downloads dele" src="../img/desktop-light.webp">
</picture>

<sub>A biblioteca de demonstração é quase toda arte CC0: modelos do [Poly Haven](https://polyhaven.com) (glTF e USD),
escaneamentos da [NASA](https://science.nasa.gov/resource/mars-perseverance-rover-3d-model/) e do
[Smithsonian](https://3d.si.edu), o Flight Helmet dos
[exemplos de glTF da Khronos](https://github.com/KhronosGroup/glTF-Sample-Assets), superfícies do
[ambientCG](https://ambientcg.com), sons, folhas de sprites e fontes do [Kenney](https://kenney.nl) e personagens
animados do [Quaternius](https://quaternius.com). Também [Littlest Tokyo](https://www.artstation.com/artwork/1AGwX), de
Glen Fox (CC BY 4.0), e pessoas com suas capturas de movimento do
[Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox) (MIT).
`node web/scripts/readme-images.mts` gera estas imagens e o cartão social.</sub>

<a id="installation"></a>

## Instalação

- [Instalar o app de desktop](#desktop) (Windows, macOS, Linux)
- [Instalar com Docker](#docker)
- [Compilar a partir do código-fonte](../DEVELOPMENT.md#build-from-source)

<a id="desktop"></a>

### Instalar o app de desktop

Baixe na [versão mais recente](https://github.com/Azazel-Labs/Hoard/releases/latest): o `-setup.exe` para Windows, o
`.dmg` para macOS em Macs com Apple silicon, o `.AppImage` ou o `.deb` para Linux. No Windows, ele é instalado só para
você, sem pedir permissão de administrador. Os instaladores ainda não são assinados pela Apple nem pela Microsoft, então
o Windows pergunta antes de executar o instalador (Mais informações → Executar assim mesmo) e o macOS antes de abrir o
app pela primeira vez (Ajustes do Sistema → Privacidade e Segurança → Abrir Mesmo Assim).

Na primeira vez que abre, ele pergunta onde a biblioteca vai ficar. Todo o resto fica em Configurações, como em um
servidor.

Depois disso, ele se mantém atualizado sozinho, sem você precisar clicar em nada: uma nova versão é baixada em segundo
plano e instalada quando você fecha o app, então da próxima vez que abrir o Hoard, já é a nova versão. Um `.deb` é
atualizado instalando o próximo.

<a id="docker"></a>

### Instalar com Docker

Salve isto como `compose.yml`:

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

Cada volume pode ser, em vez disso, uma pasta no disco que for mais adequado: `/mnt/big/hoard:/library` coloca os seus
arquivos no disco grande, enquanto o banco de dados continua pequeno e fácil de copiar para backup. As pastas que você
monta não precisam de chown: o Hoard assume `/config` e `/cache` e roda como o dono de `/library` (defina `PUID` e
`PGID` para escolher um usuário você mesmo).

Depois, inicie-o:

```sh
docker compose up -d
```

Abra `http://<host>:4627`, crie sua conta, escolha `/library` na configuração e adicione seu primeiro pacote.

[Docker + AI](../../deploy/compose.yml) · [Installation (English)](../INSTALLATION.md) · [Deployment (English)](../DEPLOYMENT.md)

## Documentação

[Reference (English)](../REFERENCE.md) · [Installation (English)](../INSTALLATION.md) · [API (English)](../API.md) · [Development (English)](../DEVELOPMENT.md) · [Store sync (English)](../STORE-SYNC.md)

## Traduções

O portal e as mensagens do servidor do Hoard estão disponíveis em 31 idiomas, escolhidos em Configurações → Aparência
(por padrão, o idioma do navegador). As primeiras traduções foram feitas com ajuda de máquina; correções de falantes
nativos são bem-vindas. O [docs/translations.md](../translations.md) explica como.

## Comunidade

Dúvidas, ideias ou algo para mostrar? Passe para dar um oi no [Discord da Azazel Labs](https://discord.gg/bdwPUNwJv7). Bugs e pedidos de recursos ficam melhor como [issues no GitHub](https://github.com/Azazel-Labs/Hoard/issues), onde não se perdem.

## Licença

[MIT No Attribution](../../LICENSE) (MIT-0): use, copie, modifique e redistribua o Hoard para qualquer finalidade, sem
precisar manter o aviso de copyright. Os pacotes de assets que você guarda no Hoard mantêm as próprias licenças.
