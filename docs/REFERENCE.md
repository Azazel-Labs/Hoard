# Hoard reference

This reference is maintained in English. [Overview](../README.md) · [Installation](INSTALLATION.md) · [API](API.md) · [Development](DEVELOPMENT.md)

For selecting items from Fab and other stores, see [Store imports](STORE-SYNC.md).

## Library data and server diagnostics

File bytes are in blob storage. `hoard.db` keeps related library metadata, accounts, settings, and job state together.
`hoard.diagnostics.db`, beside it in the data directory (`/config` in Docker), keeps **Settings > Issues > Server errors**
independently. A library write lock cannot block saving or dismissing those diagnostics. Metadata backups cover
`hoard.db`; include the data directory in your own backups if you also want the diagnostic history.

Server ERROR logs, operational WARN logs with an error outside pack/job processing, and explicitly marked server
warnings are captured with their request/job context. Lock incidents also identify the operation holding the writer.
Recorded pack/job failures stay in their actionable Issues groups. Secrets are scrubbed, repeat log sites are counted,
and the diagnostics store retains the latest 512 groups until dismissed or displaced by newer groups. Logging queues
records in memory and a worker saves them about once a second; an abrupt process exit can lose unsaved records.

SQLite WAL allows concurrent readers and one writer per database file; it does not provide row-level write locks.
See [SQLite's WAL documentation](https://www.sqlite.org/wal.html). Splitting independent diagnostics avoids contention
without splitting library updates that must commit together. Infrequently changed configuration can use a text file,
but concurrent counters, histories, and dismissals benefit from database transactions rather than rewriting TOML.

## What happens to a pack

1. **Unpack.** Archives are expanded server-side (zip, tar, tar.gz, and Unity's `.unitypackage`; nested ones too,
   3 levels deep), with `..`/absolute-path rejection and limits on expanded size and file count. A `.unitypackage`
   is rebuilt into its original `Assets/…` tree. `__MACOSX` and `.DS_Store` are dropped; Unity `.meta` files are read
   for their GUIDs and a model's material slots (so materials, prefabs and models link to theirs) and then dropped,
   along with Godot `.import` files. A Kiwicat model's import options (`crate.glb.import` beside `crate.glb`, a JSON
   object, where Godot's is INI-style text) are kept instead: linked to the model, hidden from the grid, shown in its
   details and sent wherever it goes, beside it under their own name, except by `hoard sync` and the Godot plugin into
   a Godot project, where Godot keeps its own. The model's listed size, the 3D views, its measured views, turntable
   and placement use their `scale`, along the file's own axes, and so do the pieces cut from it (the file itself is
   sent as it is). Wrapper folders are collapsed and the innermost folder's name becomes the pack name. A `.gltf`
   becomes a `.glb` with its `.bin` packed in when nothing is lost (no other glTF reads that `.bin`, and no import
   options name the `.gltf`), meshopt compression and all; its textures stay files beside it. Watched folders are
   never changed.
2. **Store.** Each file's BLAKE3 hash is its name in blob storage, so a file shared by ten packs is stored once,
   corruption is detectable, and blobs never change (cache them forever, back them up with any sync tool).
3. **Analyze.**
   - Images: dimensions, alpha, a thumbnail, dominant color, seamless tiling on each axis (edge-continuity test),
     pixel-art detection (few colors, small, upscaled crisply), tangent-space normal map detection. Images over
     2048 px, and any format browsers can't draw (TGA, DDS, EXR, PSD…), also get a light preview of at most 2048 px
     (JPEG, or lossless WebP when there's transparency) for the image and 3D viewers.
   - AI provenance: an image that says it was made or edited with generative AI is tagged `ai-generated` or
     `ai-edited`, with what made it where the file names it. Read from C2PA Content Credentials (OpenAI, Adobe
     Firefly, Google and others sign their images), the IPTC digital source type in XMP (Google, Midjourney, Adobe,
     Meta), and the settings Stable Diffusion front ends keep in PNGs (AUTOMATIC1111, Forge, ComfyUI, InvokeAI,
     NovelAI, Fooocus). It's what the file declares: metadata can be stripped, and invisible watermarks such as
     Google's SynthID can only be read by their maker's detector.
   - GPU textures, decoded in pure Rust by [pixelsmelt](https://github.com/Azazel-Labs/pixelsmelt): DDS (BC1-7, raw
     RGBA/BGRA, float, legacy DXT and bitmask formats) and KTX2 (BCn, ETC2/EAC, ASTC, raw, with zstd or zlib
     supercompression), with their GPU format and mip count, and so are KTX 1, PowerVR (`.pvr`, with PVRTC and ETC1
     too) and Valve's VTF. HDR ones (BC6H, float) are tone mapped as EXR is. Basis Universal (KTX2 with BasisLZ/ETC1S
     or UASTC, and `.basis` files) is transcoded in pure Rust too. Aseprite files show their first frame with frame,
     layer and animation-tag counts. Icons and cursors (ICO, CUR), QOI, PNM (`.ppm`, `.pgm`, `.pbm`) and PCX are
     pictures too, and so is JPEG XL, decoded in pure Rust. AVIF and HEIC (iPhone photos) are read by ffmpeg once
     it's ready.
   - Vector art (SVG, Illustrator, Affinity Designer, EPS) is a kind of its own, filtered apart from pictures made of
     pixels, and goes wherever a library location takes textures. SVGs render with their text (system fonts, DejaVu
     in the Docker image). Illustrator files (`.ai`) render their first artboard from the PDF inside them, or show
     the preview they carry when they have none (Illustrator 8 and earlier, or saved without PDF content).
     Lottie animations (Bodymovin's `.json`, and dotLottie's `.lottie`) are vector art too, with their size, frame
     rate, length and layer count, and play in their details, images and all; the browser draws their thumbnails.
     So are Rive files (`.riv`), with their first artboard's name and size; they play in their details with Rive's
     web runtime, any artboard's state machine or animation picked from a list, and answer pointing and clicking as
     they would in an app. Images or fonts a file leaves on Rive's servers aren't fetched.
   - Pictures that move: an animated GIF, PNG or WebP says how many frames it has and how long it plays (`frames`,
     `duration_ms`), and plays in its details (up to 16 MB) and on its tile while the pointer is over it (up to
     4 MB). An Aseprite file of more than one frame plays in its details too, at each frame's own time and through
     any of its tags (forward, reverse or ping-pong), from a sheet of its frames made on first request. A sprite
     sheet tagged `spritesheet` or `frames` plays when asked, cut into the frame size its name gives (`coin_16x16.png`)
     or where the see-through gutters between its frames are, skipping empty cells; the columns, rows and speed can be
     changed. With reduced motion asked for, they wait to be played.
   - DragonBones skeletons (`_ske.json`) are animations, with their armature, bones, slots, meshes, animations, frame
     rate and size. Each is linked to its atlas (`_tex.json` and its image), so they're downloaded together, and plays
     in its details on that atlas, meshes, IK and the armatures nested in it included: any armature's animation is
     picked from a list, and paused it steps frame by frame. The browser draws its thumbnail.
   - Spine skeletons (`.json` from Spine 3.8 on and Spine 4.2 `.skel` up to 8 MiB) are animations too, with their Spine version,
     bones, slots, skins, meshes, animations, frame rate and size. Each is linked to its libGDX atlas (`hero.atlas`,
     or the one atlas in its folder) so they download together. In the details, pick a skin and an animation to
     play on that atlas. Hoard's own player supports meshes, weights, IK and transform constraints, clipping, deform
     keys, draw order and blend modes. The browser draws the thumbnail.
     Hoard keeps the original `.skel` for download and reads a JSON preview for playback. For packs already in the
     library, choose **Re-run offline tagger** to make the previews. Other binary versions remain available as files.
   - Sprite sheets (Starling/Sparrow XML, TexturePacker JSON including multipack, libGDX `.atlas`, Cocos2d `.plist`,
     DragonBones texture atlases (`_tex.json`),
     Godot `.tres` `SpriteFrames` and `TileSet` resources, and Tiled tilesets, `.tsx` or JSON, their empty tiles left
     out and their tiles' animations kept, and the `.meta` of a Unity image cut into sprites, which the pack keeps
     when other `.meta` files are left out): the atlas file becomes a sprite sheet,
     kept as a Hoard sheet (`.hoardsheet`, JSON) that names its pages, where each sprite is on them, how it's turned
     and trimmed, and its animations (the file's own, or numbered names such as `walk_0`, `walk_1`). The pages stay
     textures in the pack, hidden with the sheet, and the sprites aren't assets of their own. Loose images in the pack
     with a sprite's name and picture (Kenney's `PNG/` folders beside each sheet) are linked from the sheet and hidden
     with it too, listed in its details under "Also as separate files". A tile sheet that comes with only a note of
     its grid (Kenney's `Tilesheet.txt` or `Instructions.txt`: "Tile size 16px × 16px, space between tiles 1px") is a
     sprite sheet too: the note becomes the sheet, every image beside or below it on that grid is a page (with the
     space between tiles, packed without it, or twice the size), its cells are its sprites (`tile_0000`, empty cells
     left out), and the kit's loose tiles are kept with it by name or, when they're named otherwise, by picture. A
     note that doesn't count its tiles only takes images in a folder of sheets or named as one. A sheet's details
     show its animations playing
     and its sprites, which a name narrows down, each drawn upright on its whole canvas. It downloads as a Hoard
     sheet, TexturePacker JSON (hash or array), Starling XML, libGDX `.atlas`, Cocos2d `.plist`, Godot
     `SpriteFrames` or `TileSet`, a grid image or a PNG per sprite, each a zip with its images. A format gets what it
     can say: sprites stay turned only in a format that turns them the same way (TexturePacker, Starling and Cocos2d
     clockwise, libGDX counter-clockwise, a Hoard sheet any right angle), and are otherwise packed again upright;
     trims stay only where the format keeps them, and animations only where it has them.
   - Fonts (TTF, OTF, TTC, WOFF, WOFF2): family and style (used as the name), designer, license, weight, italic, monospace,
     variable axes, glyph count and the writing systems covered, with an "Aa" specimen as the thumbnail. Symbol
     fonts show their first glyphs. Tagged `weight:bold`, `script:cyrillic`, `monospace`, `variable-font`, `icons`.
   - Audio: duration, sample rate, channels, embedded title/artist/genre, the program a WAV says it was made with, peak and RMS level (and clipping), plus a
     waveform thumbnail so a sharp hit and a sustained loop look different in the grid: mirrored bars with a solid
     core at the loudness and a halo to the peak, colored by how bright each moment sounds (azure bass, violet and
     orchid mids, orange hiss and cymbals). Formats Hoard doesn't decode
     itself (WMA, CAF, AAC/M4A, WavPack, APE, …) are decoded through ffmpeg (see below) for the same treatment.
   - Music: tracker modules (MOD, XM, S3M, IT, OpenMPT's MPTM, and the module inside an Unreal UMX package), MIDI and
     chiptunes (NES NSF and NSFe, VGM and VGZ) are rendered to audio, so they get a waveform, a duration and an MP3
     preview that plays in the grid like any other sound. Modules list their title, channels, patterns and
     instruments; MIDI lists tempo, key, tracks and General MIDI instruments. MIDI plays through a SoundFont
     (the one picked in Settings, a path or a file sent from the browser and kept in the data folder's
     `soundfonts`, or a GM SoundFont found in the usual system places), falling back to a simple built-in synth.
   - Chiptunes: an NSF runs the game's own music code on an emulated NES, cartridge sound chips included, and plays
     its first song (for two and a half minutes when the file doesn't say how long). A VGM replays the writes a game
     made to its sound chips: Yamaha's FM chips (Mega Drive, arcade boards, MSX, PC-88/98, AdLib and Sound Blaster
     cards), the SN76489 and the AY-3-8910. Other chips are listed but stay silent. Both list the title, game,
     composer and the chips used.
   - Game audio banks: FMOD sound banks (`.fsb`, and the FSB inside an FMOD Studio `.bank`), Wwise sounds (`.wem`) and
     Wwise sound banks (`.bnk`) play their sounds one after another, with a short gap between them, for the waveform
     and preview, and list the codec, how many sounds there are and, for FMOD, their names. PCM, Vorbis, MP3 and
     FMOD's ADPCM play from FMOD banks; PCM, Vorbis and Wwise's two ADPCM codecs from Wwise. Console codecs (XMA,
     ATRAC9, DSP and the like), Wwise's Opus and encrypted banks are named but don't play, and a Wwise bank that only
     holds events (its sounds streamed from `.wem` files) says so.
   - Instruments: an SFZ (a text file mapping samples to keys) or an SF2 SoundFont plays a rising arpeggio and a chord
     (a beat, for a drum kit), for its waveform and preview, and lists the keys it covers, its regions or presets and
     its velocity layers. An SFZ's samples are linked to it, so they're downloaded with it and stay out of the grid.
   - Metadata inside WAVs, as sound libraries ship it: BWF `bext` descriptions, `LIST/INFO` titles and keywords, iXML
     from Soundminer/BaseHead with Universal Category System (UCS) category, subcategory and CatID, `smpl` loop
     points, ACID tempo, root note and one-shot flag, cue markers, and RF64 for files over 4 GB. Embedded titles
     become the asset's name, and embedded descriptions show as "From the file".
   - Models: glTF/GLB mesh, material, animation and skin counts, vertex/triangle counts; OBJ counts; FBX version
     plus skin and animation detection; a wgpu-rendered thumbnail for glTF/GLB/OBJ/FBX, and for STL, PLY, 3DS and
     MagicaVoxel `.vox`, Collada, X3D, VRML, OFF, VRM and Gaussian splats, which Hoard reads itself (voxels keep their
     palette colors, and STL is stood up from the Z up of 3D printing). Thumbnails are drawn the way the 3D viewer shows the model: textures from the file, an OBJ's
     MTL, or found in the pack by name; tone mapping; cut-outs and see-through surfaces, glass included (glTF's
     transmission, where the metal parts of the same material stay solid); framed tightly from the same angle every
     time. glTF and GLB compressed with meshopt
     (`EXT_meshopt_compression`, `KHR_meshopt_compression`) are decoded for the thumbnail and the 3D viewer. The 3D
     viewer is handed every model as a plain GLB Hoard makes of it: the whole scene (hierarchy, skins, morph targets,
     animation, materials) with any compression decoded, and its textures as JPEG, or PNG where they're see-through,
     at most 2048 px a side, so the browser reads nothing but GLB. A model only Blender reads shows from Blender's GLB
     of it. Texture files a model names that its pack lacks are named under the viewer. FBX
     geometry, node transforms, materials and embedded or nearby textures are read natively (axis and unit settings
     become glTF's Y-up meters), from binary FBX and from the text form (ASCII FBX 7) that Asset Forge and some exporters write.
     3DS meshes, materials, smoothing groups and
     textures are read natively too, since Blender stopped shipping its 3DS importer in 4.2.
   - 3D-print files (`.3mf`): meshes, components and build plates, read natively, with their colors: the 3MF
     materials extension's base materials and color groups, and from Bambu Studio, OrcaSlicer and PrusaSlicer
     projects the filament colors, which filament each object and part prints in, and filaments painted onto the
     model. Facts: triangles, objects, colors and the application that wrote it. The 3D viewer shows the GLB Hoard
     makes from it, so the colors match the thumbnail.
   - USD (`.usd`, `.usda`, `.usdc`, `.usdz`): meshes, instances, transforms, units and up axis, read natively, with
     their UsdPreviewSurface materials and textures (from beside the file or inside the `.usdz`), or their display
     colors. Guides, proxies and hidden meshes are left out; a file of materials alone has no thumbnail. The 3D viewer
     shows the GLB Hoard makes from it.
   - SketchUp (`.skp`), from SketchUp 3 through today's: faces, groups and components, layers and tags (hidden ones
     left out), colors and textures, read natively by polysmelt's port of the MIT-licensed
     [openskp](https://github.com/iamahsanmehmood/openskp) reader, since SketchUp's SDK has no Linux build. Edges without a face, guides, text and dimensions aren't drawn. The thumbnail, the 3D viewer and
     "download as GLB" all use the GLB Hoard makes from it, in meters with Y up.
   - Collada (`.dae`, and zipped as `.zae`), X3D and VRML (`.x3d`, `.x3dv`, `.wrl` and their gzipped `.x3dz`, `.wrz`),
     OFF, VRM avatars, and Gaussian splats (`.splat`, `.spz`, drawn as their points): read natively, with their
     materials, textures, skeletons and clips where the format has them. A Collada file's textures are fetched with
     it when it's added from a URL. BVH motion capture and VRM animations (`.vrma`) are clips, played on a character
     they fit. Collada and X3D files Blender converted before keep the GLB it made.
   - Unreal packages (`.uasset`, `.umap`), read without Unreal: see [Unreal packs](#unreal-packs).
   - Source files:
     - `.blend`: Blender version, compression, and the preview Blender embeds in the file (read directly, gzip
       or zstd, legacy and 5.0 headers, no Blender needed). A preview that is a picture of the Blender window isn't
       used; with Blender switched on, the thumbnail is drawn from the converted model instead.
     - `.psd`/`.psb`: size, bit depth, color mode, layer count, and Photoshop's embedded preview.
     - `.kra`/`.ora`: the flattened image and layer count.
     - `.xcf` (GIMP): the layers composited by Hoard, each with its offset, opacity, mask and visibility, and the
       layer count.
     - `.exr`/`.hdr`: tone-mapped previews.
     - Clip Studio, Procreate, Affinity Photo and Designer, and EPS: the picture of itself the file keeps inside
       (Clip Studio's canvas preview, Procreate's thumbnail, the PNG among Affinity's data, the TIFF preview an EPS
       names in its header).
     - Camera raw photos (DNG, Canon, Nikon, Sony, Fujifilm, Pentax, Olympus, Panasonic, Samsung): the largest JPEG
       the camera kept inside, turned the way the camera was held, with the camera's name.
     - Recognized by kind, without previews yet: Substance, ZBrush, Maya/Max, Houdini, C4D, DAW projects, and video.
   - Text: code, shaders, scripts, JSON and other data, configs, markup and prose are drawn as a silhouette of their
     lines, each a bar from the left edge as indented and as long as the line, colored by what it's made of
     (keywords, strings, numbers, comments, punctuation, keys and tags), so a file reads like a speckled gene
     sequence: its shape shows its indentation and density, its colors what kind of text it is. PDFs are shown by
     their first page. Files added before Hoard drew these get theirs the next time it starts.
   - One asset in several formats: a model, sound or font the pack has more than once under the same name, beside
     itself (`house.skp` and `house.obj`) or in folders named after each format (Kenney's `Models/FBX format/` and
     `Models/OBJ format/`), is shown once, in the format Hoard reads best or that loses least (GLB, then glTF, FBX,
     OBJ…; FLAC and WAV before OGG and MP3; OTF before TTF and WOFF). The others are hidden with it, listed in its
     details under "Other formats", and downloadable as the pack's own files from its "Download as".
4. **Tag (offline).** A deterministic tagger tokenizes paths (`FootstepGrass_01` → `footstep grass`), applies a
   game-asset vocabulary (audio-only words such as "run" only apply to audio), adds measured facts (`res:2k`, `pot`,
   `tileable`, `duration:short`, `poly:low`, `rigged`), groups PBR maps into sets (`Rock_Cliff_Normal.png` →
   `map:normal`, `set:rock-cliff`), detects the pack license from LICENSE/README files (`license:cc0`, `cc-by`, …),
   and picks a category from a fixed tree (`sfx/footsteps`, `textures/pbr`, `models/props`, …). Sounds get a UCS
   category (`ucs:footsteps`, `ucs:swooshes/swish`) from embedded metadata or confident rules, plus `loop`,
   `one-shot`, `bpm:120`, `root:a3`, `level:quiet`/`level:loud` and `clipped` where measured, and tags for how they
   sound: `envelope:hit`, `envelope:swell` or `envelope:sustained`, `tone:bright`/`tone:dark`,
   `tone:noisy`/`tone:tonal` and `pitch:rising`/`pitch:falling`. A sound's genre
   and artist are tags too (`genre:ambient`, `artist:kenney`), and clicking either in the details shows everything
   with it. Words in brackets in a folder or file name are tags: everything in `Audio (Female)/` is tagged `female`
   (a copy number like `(1)`, a year or a whole sentence isn't).
   - **Variants.** Numbered takes (`whoosh_01..12`, `Hit (3)`, `rock_v2`) in one folder form a family. The detail
     panel lists the other takes, and tag or category edits can apply to all of them at once.
   - **Duplicates.** Byte-identical files across packs (the same CC0 texture in five bundles) are stored once and
     listed under "Identical copies".
   - **Near copies.** The same picture at another size or in another format (`rock_4k.png`, `rock_2k.jpg`), the same
     sound at another sample rate or in another format, and the same model in another format (an FBX and a GLB with
     the same triangles and animations, whose renders look alike) are listed under "Near copies". The best of them is
     marked: the biggest, then lossless, then the most complete (a model with its textures and clips), so it's clear
     which to download. Settings → Near copies lists every set in the library, the most space taken by the copies
     that aren't the best first, so a bundle bought twice shows up. It only points them out: nothing is deleted, and
     watched folders are never touched. A recolored texture or another take of a sound isn't a copy; it can be a
     variant.
   - **Megascans files.** The `<id>.json` that comes with each Megascans asset names the pack (unless someone typed
     its name), adds its tags (`wood`, `furniture`, `color:brown`, …) to the pack and the asset, and gives the pack a
     short description: what it is, where it was scanned, its size, its maps and its levels of detail ("LOD0 to LOD5,
     24,000 to 380 triangles"). Its list of maps says what each map is, which beats the file name (a normal map per
     LOD is still one material), its triangle counts fill in a model's when the file doesn't give one, and a
     surface's real size and height go with its material (see the "Real" repeat below). The file goes with the
     whole pack's download, not with a model's or a material's. More → "Read the pack's files again" reads them again,
     for example after the description was deleted.
   - **Fab listings.** The `fab.json` JamFabSync writes into each pack it downloads has the whole Fab listing. The pack
     takes its title (a folder's `Title [8f4e6f03]` becomes `Title`, unless someone typed a name), seller, license, store
     page and description, so nothing is searched for or fetched. Its keywords and categories tag the pack. What its
     license says tags every file too: `unreal-only`, `no-ai-training`, `ai-generated`, `mature`. Uploading the folder
     again goes into the same pack, and a description nobody changed follows the listing's.
   - **Sketchfab files.** The `license.txt` in a Sketchfab download names the model, its author, its license and its
     page, which becomes the pack's store page without a search. Each store's file is described in TOML, not code, so
     reading another store's takes one file and a sample ([docs/store-formats.md](../docs/store-formats.md)). PRs for
     more stores are welcome.
   - **Teaching it a store's file.** Settings → Store files lists files that look like a store's but aren't read. Its
     wizard shows one beside a form: pick a field, click its value in the file, and it writes the format, showing what
     it reads there and in the library's other files like it. "Use it here" saves it and reads those packs again;
     "Share it" downloads a zip of the format and the file as its sample, laid out like this repository, to send in.
   - **Pack context.** README text is kept with the pack, and a store link inside it (Fab, itch.io, Humble Bundle,
     Unity Asset Store, Kenney, …) fills in where the pack came from. "Store details" on the packs page takes the
     store page URL, license tier and listing text. For a pack without a store link it first searches Fab, itch.io,
     Kenney and OpenGameArt and lists likely matches; "Use" fills in the form. Plain names ("Medieval Village" has
     dozens of listings) get help from the pack's files: the README's store links, seller ("Created by", "©") and
     product name ("Thank you for purchasing …"), product folders (`Content/<Product>`, `Assets/<Publisher>/<Product>`),
     the engine, and the mesh and texture counts, which are checked against Fab's technical details. A Megascans
     asset's `<id>.json` gives its exact listing title, which beats a file name like `…_Old_05_xeokah0_Raw`. Pieces of
     the name are searched too, and each match says which clues it fits. Whenever a pack has
     a store link and no text, from either place, Hoard fetches the page's title and description; the asset panel
     shows it as "From the <store> page".
   - **Store lookup.** New packs are looked up in the background, one every few seconds, newest first. When the pack
     names its listing itself (its README or Sketchfab file links to it, the listing has exactly the title in its
     Megascans file, or the listing has exactly the pack's name and is sold by the seller its README or folders name),
     that listing becomes the pack's store page, with its seller and license. Store details says it
     was found automatically, and "Not this one" takes it off. Anything less certain is kept, so Store details lists the likely
     matches at once ("Search again" searches afresh). Turn it off in Settings → Adding packs → "Look up store pages
     automatically".
5. **Link.** glTF buffers/images, OBJ → MTL → textures, FBX texture paths (absolute artist paths are matched by file
   name, the one nearest the model when several share it), DAE images, `.blend` external textures and linked
   libraries (`//` paths resolved relative to the file), animation clips, and name-based guesses for models that
   reference nothing (from the model's own part of the pack: its folder's parent and below, beside or
   above the model or in a folder named for textures, so `Models/` and `Textures/` side by side but never a 2D
   sprite of the same name, and only painted on a model whose materials have no colors of their own). A file of
   clips with no mesh, or a copy of a character saved for one clip (`run.blend` holding "Run"), becomes an animation
   linked to the characters it fits, those whose bones it moves in its part of the pack, where a Unity package's
   copy of a character gets the copies of the clips beside it; so does `Model@Clip.fbx`. Across the library, a
   character's details list the "Animations that fit" it and an animation's the "Characters it fits": those with its
   skeleton (at least ten of the bones it moves, named the same once `mixamorig:` or `Armature|` is off, and not just
   Blender's `Bone.001`), so a Mixamo clip fits every Mixamo character; its own pack's come first. Every animation
   with the same skeleton plays on the same character, in its thumbnail, the 3D viewer and a zip with its character:
   the one Hoard picks for that skeleton (one wearing its textures, then its pack's main character), or the one an
   editor picks in the viewer with Plays on → Use everywhere, which draws their thumbnails again. Plays on also shows
   it on any other character it fits. Its thumbnail is drawn halfway through the clip, and its tile shows its
   length. A character's viewer plays its own clips and, under "Animations that fit", any of those, each fetched when picked. An animation's zip can take its character along ("Include the character":
   one from another pack goes in a folder named for it), and it downloads as "Clip only, no mesh (GLB)", its skeleton
   and clips without the mesh it was saved on. A clip whose root travels (a walk, a run) plays with the character held
   in the frame over a ground grid that scrolls the other way, so it looks different from one made to play in place,
   which gets no grid. A file of many takes (an FBX of a character's every clip) has each take as an animation of
   its own, `hero@Run.glb` beside it, named for the take, found by it, drawn mid-take and downloaded alone; a file of
   clips with no mesh is shown by its takes, and a character keeps its clips as well. A model file of many separate
   pieces (a kit of props, a dumpster with its lids) has each piece as a model of its own too, `kit.glb/Chair.glb`
   inside it, with only its meshes and materials: found, drawn, measured and downloaded alone, and made again whenever
   the file changes. The images its pieces draw with are kept once beside them, `kit.glb/textures/Atlas.png`, shown
   with the pieces, linked from each that uses them and downloaded with it, rather than copied into every piece. The
   file itself is then shown by its pieces, each linking back to it. One modeled
   from parts left with a tool's default names (`Cube.001`) stays whole. With Settings →
   Performance → Thumbnails → "Moving thumbnails for animations" on (it's off: they take space and time to make), each
   animation also gets a three-second looping WebP of it playing on its character, at 12, 24 or 30 frames a second
   (12 unless chosen; changing it makes them all again), which its tile plays while the pointer is over it; turning
   it off deletes them. Game-engine
   and tool files link too: Unity materials,
   prefabs, scenes and controllers through their GUIDs; Tiled maps → tilesets → images;
   LDtk projects; BMFont `.fnt` → page images; sprite sheets → pages; Godot
   `.tres`/`.tscn` resources; and Unreal package imports.
6. **Tag (LLM, optional).** Any OpenAI-compatible endpoint (OpenAI, OpenRouter, Ollama, llama.cpp, vLLM, LM Studio),
   or a ChatGPT plan through "Sign in with ChatGPT", gets the pack context, paths, metadata and rule tags, and returns names, a description of one to three
   sentences (for music: mood, instruments, tempo and where it fits), extra tags, UCS subcategories and
   categories. Each variant family is sent once and the answer applies to every take. With
   thumbnails switched on in Settings, each batch also gets one numbered contact sheet of its thumbnails (one image instead of
   sixteen), and models appear as a 2x2 sheet rendered from four directions. It only adds; it never removes rule tags, never overrides anything a
   person edited, and can't flatten a specific category into a vaguer one.
   - **Descriptions.** Each kind is kept apart: a person's own (written in the asset panel or over MCP), the AI's,
     the file's embedded one and the pack's store page. Search covers all of them, and re-running the AI updates
     its description without touching yours.
7. **Convert (optional).** With Blender switched on (in Settings), the model formats Hoard can't read itself (.blend
   and Alembic) are exported to GLB by headless Blender, with their linked textures laid out beside them. The GLB is stored as a derivative that feeds
   thumbnails, the browser preview and downloads. A file Blender can't convert is listed in Issues with the Blender
   version and the step that failed (opening, importing or exporting) in Blender's own words.

Tags carry their source (`meta`, `rule`, `ai`, `human`). Human tags always win, and re-running the offline
tagger after improving the vocabulary (`POST /api/packs/{id}/retag`) replaces only `rule`/`meta` tags.

A tag is kept lower case with dashes between words, as `prefix:name` or just `name`, and either half can be in any
script: `楽器:ドラム`, `संगीत:ताल-वाद्य` and `звук:барабан` are all tags, kept with the marks written on their letters.
An accent typed as its own character is the same tag as one typed with its letter. A tag is at most 64 characters.

**Tidying tags.** Settings → Tags lists every tag with its count. Pick tags that mean the same thing and merge
them, or pick one to rename it (a rename that leaves off the prefix keeps it, so renaming `set:rock-000` to
"granite" gives `set:granite`). The old names are remembered: when a tagger comes up with one later, the asset gets
the new name instead. "Allow the old name again" undoes that.

**Renaming packs.** More → Rename on the packs page. Filters, links and collections refer to a pack by its id and
rescans match it by its folder, so only the name you see changes.

**Turning a pack's models.** OBJ, STL, PLY, 3DS and Collada files don't say which way is forward, and some don't say
which way is up, so a pack's models can come in facing away or lying down. In the 3D viewer, Facing → Turn a quarter
spins the model about its up axis and Tip a quarter tips its top toward its front; Use for this pack turns every
model in the pack that way. Their thumbnails are drawn again (ones a browser drew too) and the 3D viewer shows them
turned. Downloads stay as they were made.

**Searching.** The search box finds what has every word you type, each as the start of a word (`rock` finds
"rocks"). `rock or stone` finds either, `-moss` leaves out anything with "moss" in it, and `"dry moss"` finds those
words together as they are. A tag searches as itself: `-set:forest` leaves out that set. A pack's name and tags count
for its assets too, alongside a word of their own: `robot forest` finds robots in a pack about forests, and `-sci-fi`
leaves out everything in a pack named or tagged sci-fi. `pack:woodland` looks only at pack names and `-pack:"Robot
Pack"` leaves that pack out. Alt-click a tag in the Filters column or an asset's details, or the name of its pack, to
leave it out. What's left out shows as a chip above the grid, and the search box colors what it understood: what's
left out, `or`, a pack, a tag the library has. Image and sound search look for the words without the marks. Your own fields are searched by name and value (`desert` finds an asset whose biome
is desert). The library can be put in order by rating, best first, and Rated in the Filters column narrows it to
what has at least the stars you pick. A search can be saved under a name in the Filters column, renamed there, updated
with what you've changed since, and made what the library opens to.

**Finding packs.** The packs page searches names, stores, licenses, descriptions and tags (every word has to
match), filters by what a pack holds, its status and its store, and sorts by date, name, size or asset count.

### Materials from texture maps

Texture maps that share a name in one folder become a material: `Rock_BaseColor.png`, `Rock_Normal.png` and
`Rock_Roughness.png` are one "Rock" tile in the grid, with a lit sphere as its thumbnail. Hoard reads the naming of
Megascans, Poly Haven, ambientCG, Substance and Unreal (`T_Rock_N`), and knows base color, normal (OpenGL or
DirectX), roughness, gloss, metalness, ambient occlusion, height, bump, cavity, specular, opacity, emissive and packed
maps (ORM, ARM, MRA, RMA). The same set in several sizes (`Rock_2K_…`, `Rock_4K_…`, or `2K/` and `4K/` folders) is
one material. It takes a color map plus one more, or two other kinds of map.

A Unity material (`.mat`, text or binary) becomes one too: its textures are found through the GUIDs their `.meta` files
give them, and its color, metalness, smoothness, glow, cutout and tiling are kept as the material's look, which the
sphere thumbnail and the 3D viewers draw it with. A `.mat` with only a color (Kenney's kits) is a swatch of that
color. The `.mat` itself is hidden behind the material, and a set of maps found by name that it uses gives way to it.
An FBX, OBJ or 3DS model's material slots wear the Unity materials named after them (`Paint`, or `Crate_Paint` for
`Crate.fbx`; the nearest one when several share a name), or the ones its `.meta` puts in them, each slot drawn in its
own in the thumbnail and the 3D viewer.

Textures converted from Unreal packages are drawn as Unreal reads them. Their normal maps are DirectX style (OpenGL
where the texture has Flip Green Channel on), unless the name says which. Each map is read as sRGB or not as its own
setting says, which the texture's details show as its color space: sRGB or Linear. Where every Unreal material using a
set's color map is masked or translucent, the set is cut out or see-through by its opacity map or its color map's alpha.
Those materials' own numbers are used too, as their nodes are wired: a roughness map times a parameter, Specular, a
glow's color, how often the color map repeats and the light a Subsurface Color lets through. Only textures, constants,
parameters, multiplying and simple blends are followed; an input made any other way is drawn from its map alone, as is
one whose materials disagree. Textures whose names don't make them a set (`WaterTexture`, `WaterTexture_Normal`) are one
when an Unreal material is wired to them, named after that material, and a set found by name also gets any kind of map
it lacks that all its materials use. The converted image's pixels stay as they were imported.

A model exported from Unreal wears the Unreal materials in its slots, in its thumbnail, its spinning tile, its measured
views and the 3D viewers. Each slot is matched by name to a material the model's own package uses, and wears the set that
material draws with, its own way: two materials can share maps and differ in tint, cutout or glow. Where a material's Base
Color can't be followed, it's the set it samples the most maps of, and none when two tie. A slot whose material has no
maps (a plain color) stays as the FBX has it. Vertex colors are left out, as Unreal materials mostly use them as masks.

An OBJ's `.mtl` colors with no maps (as SketchUp exports them) become swatches too, worn by the OBJs whose `.mtl` names
them. The same name and color in several `.mtl` files of a folder is one swatch. The `.mtl` itself shows its materials
side by side as its thumbnail.

- **In the grid**, a material searches, filters, tags and collects like any asset. Its maps are hidden; "Show" next
  to "supporting files hidden" brings them back.
- **In the detail panel**, the material turns in a live preview, with its maps listed by kind and size. Click one to
  open it. Double-click the tile (or the preview) for the full-screen viewer: sphere, cube or plane, how often it
  repeats, how far the height map pushes, each map switched off and on, the environment light and the background.
  A scanned surface whose real size is known ("2 × 2 m" in its Megascans file) starts at "Real": the sphere is 2 m
  across and the surface repeats as often as it would on something that size, and its height map pushes as far as
  the scan was deep.
- **Models** that use a material's maps, by naming them or by sharing its name (`Rock_A.fbx` next to the `Rock_…`
  maps), show the material in their panel with its maps under it by kind. On a model that names no textures, the 3D
  viewers put its maps on by kind.
  A material only one model wears (or only that model's LODs, `Rock_LOD0` … `Rock_LOD3`) is part of it: it leaves the
  grid like its maps and opens from the model's panel. A material several models share stays a tile of its own.
- **Maps are named** after their material and kind: `rock_moss_xeokah0_raw_8K_AO.jpg` shows as "Rock Moss Ambient
  occlusion", with the size only when the set comes in more than one. A name typed in the panel stays.
- **Downloading** a material gives a zip of all its maps. A model that uses one brings the maps along. Maps go out
  named by a convention, `RockMoss_AO.jpg` by default, in downloads, zips, GLB downloads, `hoard sync` and to AI
  assistants; Settings → Downloads switches to short game-engine names (`T_RockMoss_AO.jpg`), takes a pattern of your
  own with your own suffix for each kind of map and each glTF material slot, or turns it off. Endings of your own
  rename the textures that aren't maps: `_diff` → `_BC` sends `rock_diff.png` as `rock_BC.png`. The files in the
  library are never renamed, and a texture that a model or MTL in the same download names by file keeps that name so
  the model still finds it.

New packs are looked through as they come in, and packs already in the library once after an upgrade. A rescan or
"Re-run offline tagger" (packs page, More) looks again.

**Model thumbnails from the browser.** The 3D viewer sometimes finds textures the server's renderer can't. When you're
signed in and open a model, once it's shown with its textures, the viewer's picture (same angle and framing as the
server's) becomes the asset's thumbnail. A picture with every texture is never replaced by one with some missing,
and neither is replaced by the server's, including when the pack is re-analyzed. For a whole pack, More → Make
thumbnails in this browser opens each model out of sight, one at a time, with progress and Cancel. Lottie
animations, Rive files and DragonBones and Spine skeletons, which the server doesn't draw, get their thumbnails the same way.

**Big textures.** The image viewer opens a big texture as its light preview and shows both sizes (pixels and bytes).
Zooming in past the preview's pixels, Full resolution or F loads the file itself. The 3D viewers load light previews
of the textures they put on a model themselves (a material's maps, ones found by name); the full-screen viewer's
Full-res switch (H) loads those files as they are. The detail panel
shows the size of each linked file and of each download.

### Songs in several parts

Music often comes as several files: an intro, a loop and an ending, the same song with and without its singer, a
60-second cut, or its drums and bass on their own. Hoard adds one song for them
(`.dynamicmusic`, in a color of its own), named with its track number, if it has one (in an
album whose files are numbered `MC01_05 - Rabbit`, that's `MC01`). The files themselves stay in the
library beside it.

- **How they're found.** By their names: `Cave_Intro.wav` and `Cave_Loop.wav`, `Title (Instrumental)`, `Title_60s`,
  `Title_noDrums`, `Part A`. Where names leave it open ("Title ACG ver"), Hoard listens for the one recording in the
  other in the background. When it isn't clearly there, the file is only suggested. Numbered series (`Track 01`,
  `Track 02`) and sound effects are left alone. An `End` as long as its loop is the whole song, played once; a shorter
  one, or an `End Stinger`, goes after the loop.
- **Playing one.** The detail panel's graph shows the sections that play back to back, each over its button. They
  follow each other without a gap; click the graph to play from there, or a button to play that section from its start. With **Keep looping** on, a loop repeats until you press **Next**,
  which moves on when the current pass ends. Versions such as vocal and instrumental switch without losing your place; a
  short cut that doesn't have that moment starts from its beginning. In the grid, a song plays its whole recording if it has one, or else its sections once through.
- **Its parts** are listed in the detail panel with what each is, to play or open. Its download is a zip of them.
- **Putting one right.** Edit parts says which section, version or layer each is; × takes one out; Ungroup takes the
  song away and leaves its files. To make a song yourself, or add to one, pick the sounds (and the song) and choose Group as
  a song under More. What you say stays when the pack is updated. Archiving a song archives its files with it.

## Model explorer

In the model explorer, drag with both the left and right mouse buttons held to pan. Either button can be pressed
first, including during a drag. The middle button also pans; releasing one of the two buttons resumes the usual
look or orbit behavior.

With **True size** enabled, loading priority follows estimated screen size, including viewport height and camera
field of view. Larger models load from farther away; wide, flat models count by their extent rather than just their
height. A model starts loading at about 60 pixels across and can stay loaded until it falls below about 42 pixels,
subject to the existing memory and geometry budgets. This gap prevents repeated loads near a boundary. Models whose
size has not been measured use the usual fitted-size estimate. Normal-size mode retains its distance thresholds.

## Measured views

A model's page shows its **measured views** under its color bar: one picture with a 3/4 view, then flat front,
right, back, left and top views, all at one scale over a metric grid that starts at the floor under the middle of
the model (10 cm squares, bolder every 50 cm, for anything up to a few meters; finer or coarser for smaller or
bigger things), labeled with its width, height, depth and grid. They're drawn by the server the first time they're
asked for and kept as a conversion, so an agent can judge a model's shape and size without opening it (`get_asset`
with `include_views` over MCP, or `GET /api/assets/{id}/measured`).

- **Front.** "This is the front" under any view turns the model so that side is its front (the asset field
  `front`: `+z`, `+x`, `-z` or `-x`). glTF's +Z is the front until one is set. The button beside Explore shows
  every model in the library from its front, so one facing the wrong way stands out.
- **Pieces of a file.** A file that holds several separate things (a kit, a dumpster and its lids) lists each by
  name and size, and any one of them can be drawn on its own.
- **Material and weight.** Each model gets a material and a weight: a person's when set (the asset fields `material`
  and `weight_kg`), otherwise guessed and marked as a guess with what it went on. The material comes from whole
  words in its name, path, tags and material names (a typed word such as "oak" is weighed as wood); the weight from
  its volume of solid material or its surface as walls of the material's usual thickness, whichever is lighter
  (nothing says whether a closed model is solid or hollow), times the material's density. Both are in the model's
  `physical` facts.


## What agents learned

An agent that finds something out while using an asset (where a model's pivot is, how much room it needs, that it
must stand against a wall, that its collision box is too big for a doorway) can write it down with `add_observation`
over MCP, so the next agent doesn't have to find it out again. Each observation has a **key**, named like a tag
(`pivot`, `clearance_m`, `placement.needs_wall`; spaces and dashes become `_`, and `list_observation_keys` shows the
ones in use), a **value** (a number, text, true or false, or an object), an optional **scope** (a project's name or an
engine, for what only holds there; none for what holds everywhere), a note, the evidence, and who wrote it and how.

- **Nothing is written over.** Observations only add up. How sure one is comes from how many gave the same value and
  how many gave another: `get_asset` sums them up per key and scope, and search results list the keys known in
  `learned`. With `scope`, an agent sees what holds everywhere and in its own project, not other projects'.
- **Nobody has to review them.** They're there for the next agent as soon as they're written. On the asset's page,
  under "Learned while using it", someone who edits can retract a wrong one (it stays listed, marked) or make one
  the asset's own field: `front`, `material` and `weight_kg` then change how Hoard draws and weighs it.
- The most kept of one key in one scope on one asset is 200; past that the oldest go.

## Placement

For an agent laying out a scene, Hoard works out where a model stands and what can stand on it: `get_placement`
over MCP (or `include_placement` with `get_asset`), `GET /api/assets/{id}/placement`, and "Placement" on a model's
page. It's worked out from the model's triangles on the CPU the first time it's asked for (no GPU needed), kept, and
worked out again when the model's file, its front or its pack's facing changes.

- **Footprint.** Its width and depth on the floor, and where it touches the floor (`contact`: a table's four legs
  are four small rectangles), with `pivot_above_floor_m`, how far the file's origin is above its lowest point.
- **Support surfaces.** Flat places facing up (within 15°) with at least 2 cm of room above, more than 2 cm off the
  floor and at least 5 cm across: a tabletop, each shelf of a bookcase, a seat. Each gives `height_m` above the
  model's lowest point, the biggest rectangle that fits on it (`width_m` by `depth_m`, the longer side running
  `along` x or z), its whole `area_m2`, `clear_m` (the least room above the rectangle; none when nothing is above it)
  and an `id` such as `x0y75z0`, its middle in the file in centimeters (`m` for minus). Nothing is said about what a
  surface is for.
- **Two frames.** Sizes, heights and `center_m` are in the measured views' frame (Y up, the pack's facing applied,
  turned so the front is +Z). `center_file_m` is the same point in the file's own coordinates, as an engine
  importing the file places it. A surface's `id` comes from the file's, so setting a front keeps it. A model with
  import options that scale it is worked out at that size (`frame.import_scale`), but `center_file_m` and the ids stay
  in the file's own, unscaled coordinates.
- **Meters.** Thresholds assume the file is in meters, as glTF says; a model exported 100 times too big is measured
  as it is.
- **Room around it is never guessed.** `clearance` lists only what was written down.

Agents correct it, and add what can't be measured, with [observations](#what-agents-learned) under these keys:

| Key | Value | Meaning |
|---|---|---|
| `hoard.placement.clearance_m.front` (`.back`, `.left`, `.right`, `.top`) | meters | the room it needs on that side (in the measured views' frame) |
| `hoard.placement.surface.<id>` | `false`, or any of `height_m`, `width_m`, `depth_m`, `clear_m` | that surface can't hold anything, or is another size |
| `hoard.placement.surface.added` | `height_m`, `width_m`, `depth_m`, and optionally `clear_m`, `x_m`, `z_m` | a surface Hoard missed |

As with any observation, the latest value given applies at once, marked `contested` when others said otherwise, with
how many agreed; the computed value is kept beside it under `computed`. With `scope`, a project's corrections apply
over those that hold everywhere. An asset field of the same name, typed in or made from an observation, is a
person's and wins (`source: "set"`). A correction naming a surface that's no longer there (the model changed) is
listed under `unmatched`; one of the wrong shape under `invalid`. Other keys, such as `placement.needs_wall` or
`clearance_m`, stay free notes and are never read as corrections.

### Finding by surface

`search_assets` over MCP takes `surface`, `{min_width_m, min_depth_m, height_min_m, height_max_m, min_clear_m}`, and
`GET /api/assets` the same as `surface_min_width_m` and so on: only models with one surface that meets all of them at
once (a counter between 0.8 and 1 m up with 0.3 by 0.2 m free), the longer and shorter side whichever way round
they're asked. Each result lists the surfaces that fit, under `surfaces`. A surface open above meets any
`min_clear_m`. Corrections that hold everywhere count (a surface said to hold nothing isn't found, a resized or added
one is found at its new size); a project's own are left to `get_placement`.

Only models whose placement is worked out are found, so a search by surface also says how many are,
`placement_worked_out: {models, of}`. Nothing is worked out ahead unless asked: someone who edits can run
`work_out_placement` (over MCP with `run_operation`; `POST /api/placement/work-out`) for a pack, or with no pack for the whole library. It runs in
the background like other slow work, can be stopped from the activity list, and skips models already worked out.

## Getting assets into an engine

**Bundles.** Every asset with links has a "Download with N linked files (.zip)" button, built on the fly, that keeps
the original relative layout. Unzip it and `crate.gltf` still finds `crate.bin` and `textures/crate_albedo.png`.
Whole packs download as one zip too, and so does any selection: Ctrl/Cmd-click, Shift-click or press X on tiles
(long-press on a phone). The panel beside the grid then lists what's picked, how many and how big, with a button to
take each out. "Download zip" gets them all with their dependencies, one folder per pack. "Download GLB zip" gets
every model as a GLB standing Y up and facing forward (turned the way its pack's models face), its textures as
separate files in one `textures` folder the models share, each texture once, and everything else as it is. Zips are
streamed as they're written, so even a multi-gigabyte pack starts downloading at once (a GLB zip converts its
models as it goes).

**Download as.** The detail panel's "Download as" converts on request (the first download makes and caches it, so
later ones are instant). Cached conversions are kept up to a limit (Settings → Performance → Converted downloads, 10 GB
unless you change it); past that, the least recently downloaded go first, never one handed out in the last hour. Images, models, fonts, WAV/FLAC and music rendering are Hoard's own code; MP3, OGG Vorbis
and Opus use ffmpeg's reference encoders (LAME, libvorbis, libopus), as do sources only ffmpeg reads:

| From | To |
|---|---|
| PNG, JPEG, WebP, TGA, TIFF, BMP, GIF, EXR, HDR, PSD/PSB (full composite), Krita, OpenRaster, GIMP, DDS, KTX, KTX2, PowerVR, VTF, ICO, QOI, PNM, PCX, JPEG XL, AVIF and HEIC (with ffmpeg), SVG, Illustrator, Aseprite | PNG, JPEG, WebP (lossless), TGA, TIFF, plus EXR for HDR sources; optionally scaled down to 4096…64 px, including in the original format |
| WAV, FLAC, OGG Vorbis, Opus, MP3, AIFF, and with ffmpeg also AAC/M4A, WMA, CAF, WavPack, APE, MKA | WAV (16 or 24-bit, as the source), FLAC, MP3 (VBR ~190 kbps), OGG Vorbis (q5), Opus (128 kbps) |
| MOD, XM, S3M, IT, MPTM, UMX, MIDI, NSF, VGM, FSB, FMOD and Wwise banks, WEM | the same audio formats, rendered |
| glTF, GLB | GLB + textures (zipped) |
| GLB | glTF + .bin (zipped) |
| OBJ (with MTL and textures), FBX (binary and ASCII), 3DS, STL, PLY, MagicaVoxel, 3MF (with its colors), USD, SketchUp, Collada, X3D, VRML, OFF, VRM | GLB + textures (zipped) |
| TTF/OTF | WOFF2, WOFF |
| WOFF, WOFF2 | TTF/OTF and each other |
| .blend and Alembic, once Blender converted them (Settings → Blender) | GLB + textures (zipped) |

A GLB download keeps its textures out of the GLB: the zip holds `<name>.glb` and a `textures` folder it points at.
A texture Hoard knows as a map is named by the convention in Settings → Downloads, and any other keeps the name of the
file it came from, with your own endings swapped. One that was only ever inside a model takes the name it was given
there, or else its material's and the slot it fills, by the same convention (`Wood_BaseColor.png`, `Rock_ORM.png`,
`Paint_ClearcoatNormal.png`, or `Wood_BC.png` with your own suffixes). A model without textures comes as a plain `.glb`.
Models are turned the way their pack's models face (see Facing in the 3D viewer).

`GET /api/assets/{id}/as/{format}[?max=1024]`; the asset detail lists the formats on offer. 16-bit images stay
16-bit; HDR going into an 8-bit format is tone-mapped rather than clipped.

Conversions never hold up the server. They run detached, at most two at a time: a request waits up to `?wait=`
seconds (default 20) and then gets `202` with `{"state": "converting", "progress": 0.4}` and `Retry-After`, while
the conversion carries on even if the client leaves. Requests for the same conversion share it.
`GET /api/assets/{id}/as/{format}/status` starts or checks one without downloading (the portal shows its progress
on the button).

**ffmpeg** is fetched by the server itself: set to Automatic in Settings (the default) Hoard uses a system ffmpeg that
has LAME, libvorbis and libopus, or else downloads a static build in the background into `<data dir>/tools/ffmpeg`
(Martin Riedl's builds for Linux and macOS, BtbN's for Windows), checks it against the publisher's SHA-256, and uses
it from then on. Pick a specific binary there, or turn it off. Until it's ready, or without it
(offline), MP3 and Opus use built-in pure-Rust encoders, and OGG and ffmpeg-only sources aren't offered. ffmpeg only
ever reads uploads with their format forced (no playlists or concat scripts), local files only, under a time
limit. The packs page shows its state.

**Activity.** The pulse icon in the portal's header counts what's running in the background; hover or click it for
the list: store imports, ingestion, tagging, conversions, near-copy matching, streamed zips, and tool downloads,
with progress and queued jobs. Store imports show the current item and file, downloaded bytes, and separate item
and file counts. Work waiting for the external Unreal worker is grouped by pack and labeled as waiting; Hoard
does not infer whether a remote editor is running. `GET /api/activity` returns the same; activity IDs are strings.

Imports, folder scans and moves between locations go first; AI tagging, similar-looks and sound fingerprints, search
embeddings and store lookups wait behind everything else. With more than one background worker, one is always kept
free of those, so a big pack's AI tagging never holds up the next import. An admin can stop work from the list: the ×
takes a waiting job off the queue, or stops background work like AI tagging after what it's doing now (its pack keeps
what it got). Store downloads can be canceled there and stay listed as stopping until cleanup finishes. Packs
already handed to ingestion keep processing; delete the pack to stop its ingestion. "Stop all AI tagging" clears
it all at once after a big import. Store item failures and their reasons remain in Settings → Issues → Imports
until dismissed or resolved by a successful retry; retrying a store item requires selecting it in the import wizard.

The portal has light, dark and "match system" themes (the switch beside it), remembered per browser.

**Responsiveness.** Analysis, conversion, rendering, zipping, ffmpeg and Blender run on their own threads at a
lower CPU priority than request handling (Linux `nice` 10, inherited by child processes), so the portal and API stay
quick while a pack ingests on every core.

**Unity.** Bundles of assets that came from a `.unitypackage` (or a Unity project folder) include a minimal `.meta`
for each file with its original GUID, so materials and prefabs still find their textures when you drop the folder
into a Unity project.

**Browsing.** Sounds play straight from the grid (the play button, or Space), with the played part shaded over the
waveform. Arrow keys move through results, Enter opens one, and with the detail panel open the arrows step through
assets for quick triage. Searches and filters live in the URL, so a search can be bookmarked or shared. Files that
only exist to support a model (glTF buffers, `.mtl` libraries) are hidden from the grid by default; they still come
along in downloads.

**`hoard sync`.** A package manager for art. In your game project:

```sh
hoard init        # writes hoard.toml
hoard sync        # downloads, verifies BLAKE3, writes hoard.lock; run again and it downloads nothing
```

```toml
server = "http://nas.local:4627"
project = "My Game"             # what the server calls this project; the folder's name if not set
engine = "bevy"                 # for hoard credits; Unreal, Unity and Godot projects are recognized without it
out_dir = "assets/hoard"        # Godot: a folder under res://, Unity: Assets/Hoard, Bevy: assets/hoard
layout = "category"             # category | pack | flat
sidecars = true                 # <file>.hoard.json with tags, category, provenance for import scripts
prune = true                    # delete files a previous sync added that nothing selects anymore

[[select]]
query = "footstep"
kind = "audio"
dest = "sfx/footsteps"

[[select]]
tags = ["pbr"]
kind = "texture"

[[select]]
ids = ["0192f0c4-…"]            # pin one model; its textures come along (with_deps = true by default)
with_animations = true
```

Models with dependencies land in their own folder (`models/props/crate/crate.gltf`, `…/crate/textures/…`), so
relative references survive any layout. Commit `hoard.toml` and `hoard.lock`, and teammates get identical,
hash-verified files.

**Where assets are used.** Each sync tells the server what its `hoard.lock` now holds, under the project's name (a
token that can only look is enough). An asset's details list the projects that have it, with the path each put it at
and when it last synced; **Projects** in the filter sidebar shows just one project's assets; and archiving or deleting
something a project uses names the projects and asks first, since their next sync would take it out. A project
renamed or abandoned can be forgotten from the sidebar.

**Manifest API.** Engine plugins can call `POST /api/manifest` with ids and/or a search, plus
`include_deps`, and get a flat list of hashes, sizes, tags, suggested paths and immutable `/api/blobs/{hash}` URLs.

### Engine plugins

A browser for the hoard inside the editor: search, thumbnails, and **Add to project**, which downloads the picked
assets with what they need (a model's textures and buffers), places them exactly where `hoard sync` would, pins them
in `hoard.toml` as a `[[select]] ids = […]` (making the file if there's none), merges `hoard.lock` and tells the server
the project uses them. A later `hoard sync` finds everything already there and downloads nothing; teammates without
the plugin get the same files from it. A token that can only look is enough. The server's address and the token are
kept in your editor's own settings, never in the project (the address falls back to `hoard.toml`'s `server`). Files
are checked by size as they arrive; `hoard sync --verify` checks their BLAKE3 hashes.

Going the other way, the Godot, Unity and Unreal plugins send a project's own assets to Hoard as a new pack, and only what another tool can
open goes:

- **Originals:** the file an asset was imported from, if it's still there. That includes the files a model names: an
  OBJ's material libraries and the pictures they use, and a glTF's buffers and images.
- **Copies of things made in the engine:** a mesh as glTF, FBX or OBJ, and a texture as PNG.
- **Left out:** scenes, materials, prefabs, scripts and Blueprints only the engine reads (what they use still goes),
  and anything Hoard put in the project.

Sending needs a token that can add to the library (an editor's or an admin's). When it's done, the plugin links to the
new pack.

**Godot 4.** Copy [integrations/godot/addons/hoard/](../integrations/godot/addons/hoard/) into your project's
`addons/`, then Project → Project Settings → Plugins → enable Hoard. The dock sits top right; open Settings in it for
the server and token. Assets go under `out_dir` (`assets/hoard` unless `hoard.toml` says otherwise), and the editor
rescans when they land. Double-click a result to add it, or pick several and press Add to project. To send, right-click
files or folders in the FileSystem dock → Send to Hoard… (or select them and press Send… in the dock). It lists what
will go before sending. Meshes and textures made in Godot go as `.glb` and `.png`.

**Unity 2021.3 or later.** Window → Package Manager → + → Add package from git URL:
`https://github.com/Azazel-Labs/Hoard.git?path=integrations/unity/com.hoard.browser` (or Add package from disk, and pick
[integrations/unity/com.hoard.browser/package.json](../integrations/unity/com.hoard.browser/package.json) in a checkout).
Then Window → Hoard; Settings in its toolbar takes the server and token. Assets go under `Assets/Hoard` unless
`hoard.toml` says otherwise, and the editor imports them when they land. Click, Ctrl/Cmd-click and Shift-click pick
results; double-click adds one. To send, right-click assets or folders in the Project window → Send to Hoard… (or
select them and press Send… in the Hoard window). It lists what will go before sending. Meshes and textures made in
Unity go as `.obj` and `.png`.

**Unreal Engine 5** (built and tested with 5.8). Copy [integrations/unreal/Hoard/](../integrations/unreal/Hoard/) into
your project's `Plugins/` and open the project; Unreal offers to build it (a C++ toolchain is needed, as for any code
plugin), or build it once with `RunUAT BuildPlugin -Plugin=…/Hoard.uplugin -Package=…` and copy the result. Then
Window → Hoard; the gear takes the server and token, kept in the editor's own settings. Files go under `Hoard/` beside
`Content/`, not in it (unless `hoard.toml` says otherwise), so Unreal never imports them twice; what was just
downloaded is then imported into `/Game/Hoard`, in the same folders: models bring their materials and textures, and
pictures, sounds and fonts come in on their own. Click, Ctrl-click and Shift-click pick results; double-click adds one. To send,
right-click assets or folders in the Content Browser → Send to Hoard… (or select them and press Send… in the Hoard
tab). It lists what will go before sending. Meshes, textures and sounds made in Unreal go as `.fbx`, `.png` and `.wav`.

**Lumina.** Copy [integrations/lumina/Hoard/](../integrations/lumina/Hoard/) into your project's `Plugins/` and build the
project as usual; the plugin is C++ like the engine, and uses WinHTTP on Windows and libcurl on Linux. Then open the
Hoard drawer from the editor's tools; the gear takes the server and token, kept in your own settings
(`Hoard/lumina.json` under `%APPDATA%`, or `~/.config`), never in the project. Files go under `Hoard/` beside the
`.lproject` (unless `hoard.toml` says otherwise), and what was just downloaded is imported into `/Game/Content/Hoard`,
in the same folders: models bring their materials and textures, and pictures, sounds and fonts come in on their own.
Adding again updates those assets in place, so what uses them still does. Click, Ctrl-click and Shift-click pick
results; double-click adds one. It only adds: Lumina projects aren't sent to Hoard.

## Unreal packs

Fab and Unreal Marketplace packs often arrive as Unreal content (`Content/<Pack>/…/*.uasset`) rather than FBX, PNG
and WAV. Hoard reads editor packages from UE 4.x through 5.7 directly, without Unreal installed:

- **What it is:** the asset's class (`StaticMesh`, `Texture2D`, `SoundWave`, `MaterialInstanceConstant`, …) sets
  its kind, so a mesh files under models and a sound under audio. Tagged `unreal`, `ue:static-mesh`,
  `engine:ue5.3`.
- **Preview:** the thumbnail the editor saved for its Content Browser (PNG in UE4, JPEG in UE5).
- **Facts:** the asset registry tags the editor writes (texture dimensions, triangle and vertex counts, durations,
  material domains, …), shown in the detail panel and used for the usual tags (`poly:low`, `res:2k`).
- **Links:** each package's imports (`/Game/Pack/Materials/MI_Rock`) are resolved to the pack's own files, so a
  mesh links to its material instance and that to its textures, and a bundle download pulls them all.
- **Names:** naming-convention prefixes are dropped (`SM_TreeStump` → "Tree stump", `T_Rock_N` → "Rock normal").
- **Source files, where Unreal kept them:** a `SoundWave` stores the WAV it was imported from, and UE4-era
  textures keep their source as PNG. Hoard pulls those out: the sound gets a real waveform and plays in the grid,
  the texture gets analyzed like any PNG, and "Download .wav/.png" (or "Recovered WAV/PNG instead of .uasset" on a
  selection zip) gives you the original file.

### Converting to common formats

Hoard can take the content out of the packages and keep it as ordinary files, so a Fab pack ends up as PNGs, WAVs
and FBX like any other pack. It runs after every ingest (Settings → Adding packs → Unreal packages, default keep the originals) or on demand from
the pack page (More → Convert Unreal content) and `POST /api/packs/{id}/unreal/convert`.

| Package | Becomes | Done by |
|---|---|---|
| `Texture2D` imported from PNG/JPEG | that PNG/JPEG, byte for byte | Hoard |
| `Texture2D` imported uncompressed (TGA, PSD, EXR…) | PNG (8/16-bit) or EXR (HDR) when the pixels are stored plain or LZ4; FBX/PNG/EXR export when Oodle | Hoard, or Unreal Editor |
| `SoundWave` | the imported WAV, byte for byte | Hoard |
| `Material`, `MaterialInstanceConstant` | `material.json`: parent, texture/scalar/vector parameters, PBR slot guesses | Hoard |
| `DataTable` | JSON rows | Hoard |
| `StaticMesh`, `SkeletalMesh`, animations | FBX | Unreal Editor, via `hoard unreal-worker` |
| Blueprints, levels, … | stays a package (nothing to convert it to) | – |

Hoard's reader (`crates/hoard-unreal`) is its own safe Rust, no engine libraries: package summary, tagged
properties (UE 4.x, 5.0-5.3 and 5.4+ layouts), UE4 bulk data and the UE5 package trailer with uncompressed and LZ4
payloads. UE5 compresses raw source data with Oodle by default, which only Unreal decodes, so textures imported
from uncompressed formats usually go to the editor worker. Sources that were compressed when imported (PNG, JPEG)
don't shrink, so Unreal stores them as they are, and Hoard converts those itself.

The converted file takes over the asset: same id, tags, links, collections and family. `GET /api/assets/{id}`
gains an `origin` (original path, class, engine, how it was converted), the Unreal tags stay, and other packages'
references keep resolving to it. With `keep` the original `.uasset` stays downloadable
(`GET /api/assets/{id}/original`); with `replace`, or "Discard the original .uasset files" in the portal, it's
deleted once its content is out. Unreal-only data (material graphs, Blueprint logic) goes with it.

**Meshes and animations** need Unreal itself. In Linux x86-64 Docker, connect Epic under Settings → Adding packs →
Fab and enable Automatic under Settings → Tools → Unreal Editor. Hoard downloads the precompiled editor and runs
exports automatically. Alternatively, run the worker on any machine with Unreal Editor installed:

```sh
hoard --server https://hoard.example.com unreal-worker --editor "C:/Program Files/Epic Games/UE_5.4/Engine/Binaries/Win64/UnrealEditor-Cmd.exe"
```

It polls `GET /api/unreal/pending`, lays each pack out as a throwaway project with every package at its
`/Game/...` path (inferring the mount when an upload lost the `Content/` folder), runs the bundled export script
headless, uploads each FBX file as it's made (`POST /api/assets/{id}/replace`) and has the server re-analyze the pack.
Skeletal meshes get a run of their own with rendering on, which Unreal 5.8 needs to export them; the first one can take
several minutes while Unreal builds its shaders. If the editor crashes, what it exported is kept and it's started again
for the rest. The file it crashed on gets one more try the other way (with rendering on, or off), then counts as failed.
`--once` works through the queue and exits, `--keep-originals` keeps the packages, and `--dry-run` shows the
layout without starting the editor. For an editor compiled for one project, `--project <name or .uproject>` uses that
project's plugin choices (in the portal: Settings → Tools → Unreal Editor).
`cargo xtask unreal-export <pack>/Content --editor …` still exports a local Content folder directly, with the same
separate runs, the same recovery from crashes and the same `--project`. Cooked packages from shipped games are recognized but carry no
editor data to convert.

Check the license before moving content between engines: Fab's Standard License allows use in other engines and
tools, but some Epic-made content is licensed for Unreal Engine only.

## Conversion rules

Conversion rules make a library all alike: every OBJ, FBX, 3DS, USD, STL, PLY, SketchUp, glTF, Collada, X3D or Blender
file converted to GLB, say, and turned upright (Y up, facing +Z) on the way. Set them in Settings → Adding packs → Conversion rules
(admins only, none by default). Each rule names the formats it converts and what to; a format can be in one rule.

A rule converts files in packs Hoard keeps. Files in watched folders are never changed, and neither are files
something else finds by name: a scene or model that names them, a Unity project's `.meta` file, or a GLB of the same
name beside them. Each converted file takes the original's place, with its id, name (`tree.obj` becomes
`tree.glb`), tags, collections, links and family. Its textures aren't copied into it: the GLB points at the image
files beside it in the pack, so they're stored once. An OBJ's `.mtl` and a glTF's `.bin` stay as they were.

Rules apply to packs added from then on, after analysis. When saving rules that match files already in the
library, Settings says how many files in how many packs they'd convert, lists them, says what's left alone and why,
and converts them only on "Save and convert". "Convert files already in the library" asks the same at any time.
Formats only Blender reads (`.blend`, `.abc`) wait for Blender's conversion (Settings → Tools).

The original is kept for 30 days (1 to 365 in Settings). Until then a converted asset's page shows where it came
from, offers the original for download, and can put it back, after which rules leave that file alone. A file a rule
can't convert is listed under Settings → Issues and stays as it was.

## Collections

A collection is a hand-picked set of assets from any packs, like everything chosen for one level. Select tiles
and use "Add to collection" (typing a new name creates one), or add from an asset's detail panel. Collections sit
at the top of the filter sidebar and on the packs page, download as one zip with their dependencies, and work in
`hoard.toml`:

```toml
[[select]]
collection = "Forest level"
dest = "levels/forest"
```

## Units

A unit is one thing, like a character called Bob or a soda can, and the assets that make it up, from any packs. Each
member has one role: `main` (the thing itself; a unit has one at most), `look`, `rig`, `animation`, `part`, `skin`,
`variant`, `sound` or `extra`. A skin or variant carries a label (`red`, `winter`), so each skin's textures go
together. An asset can be in many units: one walk cycle can belong to several characters.

Make one from an asset's details ("Make a unit from this", which becomes its main member) or from selected tiles
("Make a unit from selection"), and put an asset in one from the Units section of its details, picking its role.
Units are listed in the filter sidebar below Collections; choosing one shows its members by role above the results
and narrows the results to them. Searches take `unit` and `roles` too: `roles=main` alone finds every unit's main
asset.

Every change to a unit's members is written in each asset's history, and can be undone there. When a member's file is
deleted (with its pack, say), the unit keeps a note of what it was, by its bytes and path, for 90 days; taking a member
out by hand leaves none. An archived member stays in its units but is left out of searches until it's restored.
Collections, links, families, fits and `hoard.toml` work as they did.

## Favorites and saved searches

Everyone signed in has their own: star a tile (or press F on it, or star its details), and Favorites, under
**Yours** at the top of the filter sidebar, shows just those, with every other filter still working. "Save search"
beside the active filters keeps what you're looking at under a name, there and in the command palette (Ctrl K);
saving the same name again replaces it. An account that can only look has them too, and an access token or a
connected app uses its maker's.

To send someone an asset, the share button beside the star in its details copies a link that opens it (on a phone or
tablet it brings up the share sheet instead). Whoever opens it signs in to Hoard first.

## The archive

Archiving a pack or an asset (from its menu, its details, or a selection) takes it out of search, the counts and the
tag list without deleting anything: the **Archive** (the button in the header, or `#archive`) lists it, searchable, until it's restored
or deleted for good. If a project's last `hoard sync` had any of it, archiving and deleting say which projects
and ask first. Deleting for good frees its space at the next clean-up, and a watched folder's pack deleted that
way isn't read in again (the folder itself is never touched). Archiving and restoring need an account that can change
the library; deleting for good, an admin.

## Search by color, by what pictures show, by how things sound, and More like this

Hoard looks at the thumbnail of every texture, model, material, animation, video and sprite, and works out its main
colors and what its surface looks like. A background job does this for new packs and, once, for everything already
in the library. Activity shows it as "Working out colors and looks".

- **Color.** The Color swatches in the filter sidebar (or the picker beside them, for any color) show assets with
  much of that color, the ones it covers most first. A slightly different shade still counts, because colors are
  compared the way eyes see them (in OKLab). Color works together with words, kind, tags, pack and collection. An
  asset's detail panel shows its colors as a strip sized by how much of the picture each covers. Click one to search
  the whole library for it.
- **More like this.** The button in the detail panel, or the overlapping squares on a tile's corner, shows assets that
  look like this one, across every pack, most alike first. You might get other rocks for a rock texture, the same
  texture at another size, or renders of similar models. The results are an ordinary search, so you can scroll, select
  and narrow them by kind, tags or words. "Newest" in the sort menu sets the ranking aside.

What counts as alike is the colors (a color histogram), the grain and edges of the surface (edge directions,
contrast and local binary patterns, measured in a way that ignores which way a texture is turned), and a perceptual
hash that catches near-copies. It is all computed on the server from the thumbnail, needs no model download and works
offline. On its own, nothing in it knows what a picture shows. Two brown, rough textures can count as alike even when
one is bark and the other is rock. Fonts, documents and shaders take no part.

A sound's **More like this** listens instead of looking: it brings up other sounds that sound like it, whatever their
files are called, so one footstep finds the other footsteps and one laser the other lasers. A background job,
"Listening to sounds", works through every WAV, Ogg, FLAC, MP3 and AIFF (the first 30 seconds of each) and keeps up
with new packs. It compares the spectrum's shape, how the sound rises and dies away, and its character: how long,
bright, noisy, busy and bass-heavy it is and how much it changes. How loud a file is, the silence around it and the
rate it was recorded at don't count. Like the pictures, it all runs on the server and needs no model.

The same listening measures each sound, and its details show what it found: its envelope (a hit, a swell or a
sustained sound, with how fast it starts and how long its tail rings), its tone (how bright and how noisy it is),
whether its pitch rises or falls and by how many octaves, and whether it loops cleanly. These are kept in the sound's
metadata in the API and become the tags above, so `pitch:falling tone:tonal` finds falling zaps.

With **Kind** set to Audio, a word in the search field also finds sounds by the noise they make, written the way you'd
spell it: `WHOOOM`, `pew`, `krssh`. The word is read as the shape of a sound. A start like b, p, k or t is a sharp attack, and wh or h a soft one.
Drawn-out letters make it longer. "oo" and "u" are low and dark, "ee" and "i" high and bright, and vowels that move
from one to the other make the pitch rise or fall. s, sh and f are hiss. An m or n at the end rings on, and a k, t or p
cuts it off. Capitals are loud. Sounds whose measurements fit that shape best come first, so `pew` finds falling
lasers and `shhhhhh` long hiss, after the sounds whose names, tags or sound match the word. It's a reading of English
spelling, not a model, and works with a pack, a folder or other filters set. With no Kind set, a word spelled like a
noise does the same: one everyone knows (`whoosh`, `boom`), a letter drawn out (`whooom`, `aaah`), or a hiss or hum
with no vowel (`pfft`, `hmm`); the sounds shaped like it come after whatever its name finds. In the API it's
`imitation=<word>` for the shape alone.

The microphone button in the search field takes the noise itself: make it, up to six seconds, and press it again. The
browser asks for the microphone first, and only gives it to a page on HTTPS or this computer. Hoard measures the
recording the way it measures every sound, without the room's noise either side, and finds the sounds shaped like
it. The recording isn't kept. In the API, `POST /api/imitation` with a WAV file answers with the `imitation` value
to search with.

### Tempo and key of music

Music and loops get a tempo and a key, worked out by the same listening. The tempo comes from where notes and beats
start, and the beat that fits them best, between 50 and 220 BPM with 70 to 180 preferred. Half or double the real
tempo is the usual mistake, so the other reading is kept too: the details say "about 70 BPM (or 140), as heard", and
a tempo search finds it either way. A loop whose length is a whole number of bars at that tempo gets it exactly, and
its length in bars (`bars:8`, in 4/4). The key comes from how much of each of the 12 notes is heard, matched against
major and minor key profiles, with its place on the Camelot wheel beside it, as DJs write keys: "A minor (8A)". A tempo
or key the file states (a WAV's ACID chunk, an MP3's or FLAC's BPM and key fields, a MIDI file's tempo and key
signature) wins over what's heard. MIDI files get their key from their notes, and tracker music from its rendering.
Sounds that die away at once and are shorter than four seconds are skipped, so a footstep doesn't get a key, and so is
anything under two seconds; a key needs eight seconds unless there's a beat. The first 30 seconds are what's listened
to, so a track whose tempo or key changes partway gets the one it starts with, or the one there most of that time.

They become tags, `bpm:120` and `key:a-minor`, and the sidebar's **Music** section searches by them: a tempo range,
and a key, which also finds the keys that mix with it (its relative major or minor, and the keys a fifth either side)
unless that's unticked. In the API they're `bpm_min`, `bpm_max`, `key` (written any way: `a-minor`, `Am`, `A minor`,
`8A`) and `compatible_keys=true`; over MCP, the same arguments to `search_sounds`.

### Image search

Settings → Search adds a model that knows what pictures show (Google's SigLIP 2, base size, 32-pixel
patches). It's off until an admin turns it on, because the model is a 1.5 GB download (from Hugging Face, pinned to
one revision and checked against its SHA-256, into the cache folder's `models`). It runs on the server's processor, and nothing leaves
the server. A background job, "Learning what pictures show", then works through every thumbnail at low priority, at
roughly 5–10 pictures a second, and keeps up with new packs. Settings shows how far it has got.

- **Words.** The main search box finds pictures that show what you typed ("mossy rock", "brick wall", "ceiling
  lamp") beside the assets whose names, tags or descriptions have the words. A name match still ranks above a weak
  picture match. Words with nothing to show return only the name matches.
- **More like this** weighs what the pictures show above their colors and grain, so a barrel brings up barrels
  rather than anything brown.

The model takes 350–750 MB of memory while it works: the picture half during the job, the words half from the first
search until 15 minutes after the last. Turning image search off deletes the model and keeps what it learned, so
turning it back on only downloads the model again.

A library that learned its pictures with OpenAI's CLIP, the model Hoard used before, keeps searching with what CLIP
learned while SigLIP 2 learns every picture again in the background. Then CLIP's embeddings and model files are
deleted.

A server too small to run the model can send the work to a hosted service instead: under "Runs on", pick "A hosted
service", then Voyage AI, Cohere or Jina AI, and paste its API key. Nothing is downloaded or run on the server then,
but **pictures leave it**: a thumbnail of every picture in the library, and the words of every image search, go to the
service, which charges for them and keeps them as its terms say. Settings says so before anything is saved. The
service learns every picture a batch at a time; if it says no (a wrong key, an outage), the job tries again every
hour. Another service or model learns every picture again, and what each one learned is kept, so switching back is
instant. The key stays on the server and is never sent to the browser.

### Sound search

Settings → Search has a second model, for sounds (LAION's CLAP, HTSAT unfused). Like image search,
it's off until an admin turns it on: the model is a 614 MB download (Apache-2.0, from Hugging Face, pinned and
checked the same way), and it runs on the server's processor. A background job, "Learning what sounds sound like",
listens to the first ten seconds of every sound at low priority, about one a second, and keeps up with new packs.

- **Words.** The main search box finds sounds that sound like what you typed ("an explosion", "a laser gun",
  "distant thunder roll", "glassy UI blip"), beside pictures that show it and assets named for it. A name match
  still ranks first. Words with nothing to hear return only the name and picture matches, though a sound that comes
  close now and then gets in.
- **Agents.** `search_sounds` over MCP with only a `query` searches the same way.

The model takes up to about 1 GB of memory while it works: the listening half during the job, the words half from
the first search until 15 minutes after the last. Turning sound search off deletes the model and keeps what it
learned.

## Credits

Hoard writes a `CREDITS.md` for whatever you ship: one row per pack with its seller, store page, license and
whether the license asks for credit, then the credit lines to paste into your game's credits and any terms worth
knowing ("Non-commercial use only."). The license comes from the pack's own license file, then the license on its
store page, then the store itself (a Fab pack without one is under Fab's Standard License). Each pack says
**Required**, **Not required**, **Keep the license notice** (MIT, GPL, OFL) or **Not known**. Nothing is guessed:
when Hoard doesn't know a license, the file says how many packs to check by hand.

- **Packs page:** More → Download credits on a pack, and Credits on a collection.
- **A selection:** select tiles, then Credits beside "Download zip". It covers the packs of everything selected
  and what it needs.
- **Zips:** every pack, collection and selection zip has `CREDITS.md` at its root.
- **Your game project:** `hoard credits` covers what `hoard.toml` selects (`--pack` and `--collection` name others
  instead, `--json` for JSON, `--out CREDITS.md` to write a file).
- **Agents:** the `get_credits` MCP tool.

**Packs for Unreal Engine only.** Some packs on Fab, mostly Epic's own, may only be used with Unreal Engine, even under
Fab's Standard License. JamFabSync's `fab.json` says whether a pack is one, and the credits of a project made with
another engine say so:

| `unrealEngineOnly` | The credits |
|---|---|
| `yes`, or `likely` (Epic's own, when its store page couldn't be read) | a warning, under "Licensed for another engine" |
| `unknown`, or a Fab pack without a `fab.json` | a note, under "Also" |
| `no` | nothing |

`hoard credits` takes the engine from `--engine`, then `engine` in `hoard.toml`, then the files beside it (a `.uproject`,
Unity's `ProjectSettings`, `project.godot`). Over the API and MCP it's `engine`, any name; the JSON has `warnings` and
`notes`. Where nobody says which engine, as in a zip's `CREDITS.md`, a pack known or likely to be for Unreal Engine only
gets a note. If you've found out yourself, put the `unreal-only` tag on the pack's files, or take it off them: the tag
decides, file by file in a ship check.

### Ship check

Hoard doesn't track your projects. Whatever builds them asks instead: send the BLAKE3 hashes of the files you ship
(`b3sum`, or the `blake3` library) to `POST /api/check` (`{"hashes": [...], "engine": "godot"}`, up to 20,000 hashes,
with the engine the project is made with; `?format=md` for Markdown) or the `check_files` MCP tool. A hash matches a file as Hoard keeps it, as it was uploaded before Hoard
converted it, or a format Hoard made from it. The answer lists each file Hoard knows with its asset, path and pack,
the credits for those packs, the hashes Hoard doesn't know, and which files need a look before shipping:

| Warning | Means |
|---|---|
| `license_unknown` | Hoard doesn't know the pack's license, or can't read the one it has |
| `non_commercial` | CC BY-NC: can't be sold |
| `share_alike` | CC BY-SA or GPL: what's made from it shares the license |
| `keep_notice` | MIT, OFL, GPL: ship the license notice with it |
| `fab_personal` | bought under Fab's Personal tier, which has a revenue cap |
| `unreal_only`, `unreal_only_likely` | licensed for Unreal Engine only, or probably, and `engine` is another ([which packs](#credits)) |
| `ai_generated`, `ai_edited` | the image says it was made or edited with generative AI; stores such as Steam ask you to disclose it |

A file is clear when any pack it's in covers it: the same bytes in a CC0 pack and an unknown one are fine.

A file can also have `notes`, which are worth knowing but don't make it need a look: `unreal_only_unknown` when Hoard
doesn't know whether its license is for Unreal Engine only, and `unreal_only` or `unreal_only_likely` when no `engine` was
given.

## MCP for agents

`POST /mcp` is a stateless Streamable HTTP MCP endpoint. It speaks both the 2026-07-28 protocol (per-request `_meta`,
`server/discover`) and the older `initialize` handshake (2025-11-25 back to 2025-03-26), so current and older clients
both connect.

| Tool | What it does |
|---|---|
| `search_assets` | full-text + kind/tag/pack filters (`observed` for assets with an observation under a key, `surface` for models with a [support surface](#finding-by-surface) of a size and height), with thumbnail and download URLs (and a model's `measured_views`, and the observation keys known in `learned`); `include_previews` returns the first 8 thumbnails as images |
| `find_similar` | assets that look like a given one (colors, surface, near-copies), across every pack; same result shape as `search_assets` |
| `find_by_color` | assets with much of a hex color in them, most of it first |
| `search_sounds` | sounds ranked by how well what was measured of them fits a word imitating them (`imitation`: "WHOOOM", "pew") and the agent's own reading of it (`shape`: seconds, a sharp or soft attack, ringing on or cutting off, dark or bright, tonal or noisy, pitch falling or rising, loud), with how Hoard read the word; or by tempo (`bpm_min`, `bpm_max`) and key (`key`, `compatible_keys`); each sound comes with its measurements, the same in words and a link to listen |
| `describe_sound` | what one sound sounds like, as measured, in numbers and words |
| `sounds_like` | the sounds that sound like a given one, described the same way |
| `get_asset` | full detail: metadata, tags with sources, links, what uses it, variants, identical copies, near copies (the best marked), the thumbnail's colors, a summary of [what agents learned](#what-agents-learned) using it (`scope` for one project's); for a model, `include_views` returns its [measured views](#measured-views) as a picture (`object` for one piece of the file) and `include_placement` its [placement](#placement) |
| `get_bundle` | download URLs and save-as paths for an asset and everything it needs, plus a zip URL |
| `list_packs`, `list_tags`, `list_collections` | browse the library, its tag vocabulary and collections (`search_assets` takes `collection` too) |
| `get_credits` | who made the packs behind some packs, collections, assets or a search, their licenses and the credit lines they ask for (`markdown` for a ready `CREDITS.md`) |
| `check_files` | given the BLAKE3 hashes of the files a project ships: which came from Hoard, their credits, and which need a look (unknown or limiting license, AI-made images); see [Ship check](#ship-check) |
| `tag_asset`, `update_asset` | edits, recorded in the asset's history as made over MCP |
| `add_observation`, `list_observations`, `list_observation_keys` | write down and read back what was learned using an asset; see [What agents learned](#what-agents-learned) |
| `get_placement` | where a model stands and what can stand on it: footprint, floor contact and support surfaces, corrected by observations; see [Placement](#placement) |
| `next_to_tag` | the next files nothing has described yet (up to 16, one pack at a time), with facts, the pack's store page and README, and a numbered contact sheet image |
| `save_tags` | names, categories, descriptions and tags for a batch (and the pack), recorded as AI-made exactly like Hoard's own AI tagger: a person's edits always win |
| `find_operations` | every other operation of the [HTTP API](API.md#api-overview) this sign-in may call, found by a few words ("tag parents", "rename pack") or listed by group |
| `describe_operation` | what one takes: its path and query parameters and its body, as JSON Schema read off the handler itself |
| `read_operation`, `run_operation` | call one (GET, or a change) through the same router and permission checks as the portal, with the same sign-in; a file comes back as its URL |

**Everything else, too.** The tools above are the ones worth having at hand; everything else the portal does
(reparenting and merging tags, renaming packs, collections, the archive, projects, locations, Settings, maintenance) is
an operation of the HTTP API, and every operation is declared once, in one catalog, that the router is built from. So
`find_operations` → `describe_operation` → `read_operation`/`run_operation` reaches all of it, a new route is there for
agents the moment it's added, and an agent can do exactly what its account or token may, no more: one that can only
look isn't offered `run_operation`, and only an admin's finds the admin operations. A few are left for a person to do
themselves and aren't offered over MCP: passwords, access tokens, accounts, sign-in and HTTPS settings, signing in to
ChatGPT or GitHub, and letting apps in.

The `tag_pack` prompt (in Claude Code: `/mcp__hoard__tag_pack <pack name>`) tells the agent to loop `next_to_tag` →
look → `save_tags` until the pack is done, with the same naming, category and tag rules Hoard's built-in tagger uses.

**Connecting Claude.** Settings → Account → *Claude and other AI apps* has the address and the steps. Apps sign in to
Hoard over OAuth the first time (Hoard opens in your browser and asks you to allow it), and Settings → Account lists
them and disconnects them.

- **Claude Code:** `claude mcp add --transport http --scope user hoard https://your-host/mcp`, then `/mcp` to sign in.
- **claude.ai, Claude Desktop and Cowork:** Settings → Connectors → Add custom connector, paste
  `https://your-host/mcp`, then Connect. These connect from Anthropic's servers, so Hoard has to be reachable from the
  internet over HTTPS with a certificate browsers trust (Settings → Connection with your own certificate, or a reverse
  proxy, Tailscale Funnel or a Cloudflare tunnel), and its Public address (Settings → Connection) set to that URL.

**Tagging with your Claude subscription.** Hoard can't sign in to Claude for you (Anthropic doesn't allow other apps to
use a Claude login), but Claude can come to Hoard: connect it and run `/mcp__hoard__tag_pack Medieval Village` (or ask
"tag the untagged packs in Hoard"). It looks at each contact sheet and saves its descriptions, on your plan.

Other MCP clients can sign in the same way (OAuth 2.1 with PKCE and dynamic client registration; the 401 from `/mcp`
points at `/.well-known/oauth-protected-resource/mcp`), or send an access token from Settings → Account as
`Authorization: Bearer <token>`. `/mcp` always needs one or the other, even with guest browsing on: asking is what makes
apps offer to sign in. Browser-originated requests from other origins are rejected (DNS-rebinding guard). Set the public
address in Settings → Connection so returned links are absolute.

## Storage, and splitting it from the web server

Each library location Hoard keeps is a folder, or an S3-compatible bucket: in Settings → Library locations, Add a
location… asks which, and for a bucket takes the service's address, its keys and the bucket's name (it's kept as
`s3://<bucket>`, and the S3 storage card there changes the address and keys later). The `HOARD_S3_*` variables are the
defaults until something is saved there. The bucket can be Garage, RustFS, SeaweedFS or VersityGW on
a NAS, or R2/B2/AWS. Downloads are streamed through the server with HTTP Range support (audio and video seek), and
immutable caching headers let the browser keep them (and a CDN too, when guest browsing is on: otherwise they're marked
private, so a shared cache never hands them out). Extra headers go on every storage request, e.g. Cloudflare Access
service-token headers when the NAS's S3 endpoint sits behind Access. A folder that Dropbox, Google Drive, OneDrive or
iCloud Drive keeps in sync is a folder like any other.

The keys, headers and other secrets typed into Settings are kept with the server's settings. The desktop app seals them
with a key it keeps in the system's keychain (Windows Credential Manager, the macOS keychain, the Secret Service on
Linux), so a copy of the library folder doesn't carry them readable.

[docs/DEPLOYMENT.md](../docs/DEPLOYMENT.md) covers the setups. The recommended one is everything on the NAS, reachable
from anywhere only through Cloudflare One private routing (or Tailscale), with no public hostname
(`deploy/compose.private.yml`). It also covers a public hostname via Cloudflare Tunnel, web on a VPS with blobs on the
NAS, and a Cloudflare-native plan.

## HTTPS, HTTP/2 and HTTP/3

A library page loads hundreds of thumbnails, so connection reuse matters. Over plain HTTP, `hoardd` speaks HTTP/1.1
and cleartext HTTP/2 (h2c), but browsers only use HTTP/2 over HTTPS, where the whole grid shares one multiplexed
connection. Browsers also keep some things for HTTPS pages: 3D with WebGPU, the modern clipboard, installing Hoard as
an app, and Claude connectors. When the portal is opened over plain `http://` from another device, a dismissible line
under the header says so and links to the setup.

**Settings → Connection** turns it on. HTTPS is served on the same port as `http://` (4627 unless `--listen` says
otherwise): Hoard tells the two apart by the first byte a client sends. So there's no extra port to open, and a change
applies at once, without a restart. Choose one of:

- **Hoard's own certificate.** Hoard makes a certificate authority once (kept in the data folder, under `tls/`) and
  issues the server's certificate from it, for the addresses it finds (this computer's name and LAN addresses, the
  public address from Settings → Connection) and any you add. The address you're using is added for you, which matters in
  Docker, where Hoard can't see the host's addresses. Download `hoard-ca.crt` from the same page and install it once on
  each device (the page has the steps for Windows, macOS, iPhone and iPad, Android, Linux and Firefox); its browsers
  then trust Hoard, now and after every renewal. The server certificate is renewed and re-issued by itself. Give the
  `hoard` CLI the same file with `--ca-cert hoard-ca.crt`.
- **My certificate.** Paste or upload a PEM certificate chain and its private key. Hoard checks that the key belongs to
  the certificate and that it's in date, and shows the names it covers and when it runs out. On a tailnet with HTTPS
  turned on, `tailscale cert <machine>.<tailnet>.ts.net` gives you one browsers trust (for 90 days, so upload the new
  one before then); for a domain you own, use any ACME client (certbot, acme.sh, lego) and upload `fullchain.pem` and
  `privkey.pem`.
- **Off.** Plain `http://` only. The right choice behind a reverse proxy (Caddy, Traefik, nginx, Cloudflare Tunnel,
  Tailscale Serve or Funnel) that has the certificate: let it send plain `http://` to Hoard. Hoard reads
  `X-Forwarded-Proto` from it, so sign-in cookies and MCP links still say `https`.

Hoard tries a new certificate in a test connection before switching to it, and keeps what it had if that fails.

**Plain `http://` once HTTPS is on.** It keeps working on the same port. Browsers on other devices that load a page
over `http://` are sent to `https://` (a temporary redirect, and Hoard never sends HSTS, so turning HTTPS off again
just works); a switch on the page turns that off. Everything else is served as before: the `hoard` CLI, the Unreal
worker, scripts, MCP apps, anything going through a reverse proxy, and `http://localhost` on the server itself. If a
certificate ever locks you out, open `http://localhost:4627` on the server, or run `hoardd --https-off` (in Docker:
`docker compose exec hoard hoardd --https-off`) and restart Hoard.

**HTTP/3** (a switch on the same page) adds QUIC on the same port number over UDP, advertised with `Alt-Svc`, so
browsers move to it after the first page load. Open UDP 4627 as well as TCP (the compose files map both). Browsers only
use HTTP/3 with a certificate they trust.

Responses are compressed with Brotli/zstd/gzip where it helps (not for images, audio, models or zips), the built
portal's hashed assets are cached as immutable, and blob downloads carry ETags and Range support.

## Configuration

Where the server keeps things, how it listens and how it's protected are set when it starts, with a flag or env var
(`hoardd --help` lists them). Everything else (the server's name, AI tagging, Blender, ffmpeg, Unreal conversion,
thumbnails, the update check, workers, limits, the public address, HTTPS, sign-in, the SoundFont) is changed in
**Settings** in the portal header (by an admin), takes effect at once, and is kept in the database, so it survives restarts and backups.

**Settings** opens on Appearance: for an admin, the server's name first (shown in the top bar, the browser tab and
on the sign-in page, for telling several hoards apart), then this browser's light and dark themes. The box above the
list of pages finds a setting: every page with settings is shown at once, with only its sections that have the words
typed, and they can be changed right there.

**Settings → Dragon** is your dragon's hoard: every asset in the library is a piece of treasure (gold for
textures and materials, gems for models, weapons for sounds, bones for animations, rune tablets for fonts, paintings
for vector art and video, potions for sprite sheets, books for the rest). Each account keeps its own pile: what's been
added since you last looked is loot to collect, and **Collect** pours it in. The hoard is seen through an arcade screen
(the button in its corner turns that off, for this browser) and can fill the screen. Under it are the library's totals.

**The cache limit.** Settings → Performance → Cache limit (200 GB unless you change it) is the most room Hoard's
cache may take: everything it keeps besides the library and the database, which is thumbnails and previews, imports
being unpacked, conversions' scratch, the Unreal export's throwaway projects, and the programs and models it
downloads, the Unreal Editor it installed included. It's measured in the background, and the page shows how full it
is and what takes the room. At the limit no new work starts, and the queue starts again by itself once the cache is
back under it. Work under way (unpacking, Unreal conversion and export, installing Unreal Editor) stops at the limit
and goes back in the queue, which waits for an admin to raise the limit or make room; raising it resumes the queue
and retries an editor installation that didn't fit. An Unreal Editor download that can't fit isn't started, and a
downloaded editor archive kept to install again is removed when the cache is over. Work also stops, new or under
way, when a disk Hoard writes to, the library's included, has less than 2 GiB free.

Set before starting (these need a restart):

| Env | Default | |
|---|---|---|
| `HOARD_LISTEN` | `127.0.0.1:4627` | bind address |
| `HOARD_DATA_DIR` | `./hoard-data` | the database (with Settings), its backups, the HTTPS certificates |
| `HOARD_FILES_DIR` | – | the folder the first-run setup suggests (`/library` in the image) |
| `HOARD_CACHE_DIR` | `<data dir>` | thumbnails and previews, uploads in progress, scratch space, downloaded Blender/ffmpeg/Unreal Editor (kept under the cache limit, below) |
| `HOARD_WEB_DIR` | `./web/dist` | built portal |
| `HOARD_LOCAL_LLM_URL` | `http://llm:8080/v1` | where the local model server listens (Settings → AI tagging → Local model) |
| `HOARD_S3_ENDPOINT` / `_BUCKET` / `_REGION` / `_ACCESS_KEY` / `_SECRET_KEY` / `_HEADERS` | – | the S3 service for `s3://` library locations |
| `HOARD_SETUP_CODE` | – | a code whoever makes the first account has to give; without it, the first visitor makes it |

## Keeping it safe

**Settings → Maintenance** has a button for each job that looks after the library, with progress while it runs and a history of past runs:
back up the database, check files for damage, re-analyze every pack (thumbnails, previews and rule tags made afresh;
your edits stay, the AI isn't asked again), shrink thumbnails, convert thumbnails to AVIF, clear cached "Download as" conversions and leftovers,
and delete unused files. One of each runs at a time. Checking files, re-analyzing, shrinking thumbnails and
converting them to AVIF can be stopped partway: the button turns to Stop while they run, and they stop after the item
they're on, saying how far they got. Backup, scrub and gc can also be run from cron (below) and show up in the
history the same way.

The database looks after itself, a little at a time so nothing waits on it for more than a few milliseconds. Deleting
a pack or purging the archive goes a batch of assets at a time, with other changes let through in between. Every
hour, finished jobs older than a month are deleted and the room deleted rows left in the database is given back to
the disk a megabyte at a time. The write-ahead log (`hoard.db-wal`) is cut back to 64 MB whenever it's reused, rather
than staying at the size the biggest import grew it to. A library made before this is rewritten once as Hoard starts,
before it takes requests (a few seconds for a big one), so it can give room back this way. Nothing else is needed to
keep it quick: on a library of 300,000 assets SQLite's planner statistics (`ANALYZE`) made no search faster, and the
search index stays in few enough pieces on its own however much it's edited.

**Settings → Issues** lists what went wrong opening or processing files, most serious first: packs that failed to
ingest, damaged or missing files, watched folders that can't be read or have vanished (an unmounted drive), jobs that
gave up, archives that wouldn't unpack, files that couldn't be opened or made sense of, models the thumbnail renderer
failed on, failed conversions and Unreal packages, material detection and store files that couldn't be read. Each
links to its pack or file, and says how often it happened and when. Fix the cause, then try it again from there
(scan the folder again, re-analyze the pack, retry the job), one at a time or a whole kind at once, or dismiss it.
An issue that's fixed by the next scan or analysis goes away on its own. `GET /api/admin/issues` has the same list.

**Profiler.** The top of Settings → Performance shows what Hoard has been doing over the last ten minutes, updated
every two seconds while you watch: how much of the processors Hoard and the whole machine are using, and its memory;
what it's working on (each ingest, thumbnail run, analysis or other job as a lane across the same clock); and the time
spent serving requests, ten seconds to a bar, split into the database, reading from disk, sending to the browser and
everything else. Below that each route has its count, average, slowest 5%, where its time went and how much it sent.
It's kept in memory only and starts over when Hoard restarts. `GET /api/admin/profile?after=` has the same samples.

**Thumbnails.** Settings → Performance → Thumbnails picks how thumbnails and model views are stored: Smaller, Balanced
(the default) or Sharper JPEG, or Lossless PNG. Anything with transparency (model renders, waveforms, font
specimens, cut-out sprites) and pixel art always stays PNG, and so does a picture whose PNG is about as small as the
JPEG would be. For photo-like textures Balanced is roughly an eighth of the PNG. Changing it affects new thumbnails;
Maintenance → Shrink thumbnails re-stores the existing PNG ones. Its Format switch sends them to browsers as JPEG or
AVIF, often half the size at the same sharpness: each AVIF is made from the stored thumbnail the first time it's
shown, or all at once with Convert all now (Maintenance → Convert thumbnails to AVIF).

- Content addressing: every byte is verifiable. `POST /api/admin/scrub` re-hashes all blobs (local or S3) and flags
  corrupt or missing ones; the portal shows the count. It answers 202 and runs in the background.
- Write-once blobs (read-only on disk), fsync before rename on local storage.
- `POST /api/admin/backup` writes a consistent SQLite snapshot (`VACUUM INTO`) to `backups/` next to the database
  and answers `{"summary": "Saved <path> (<size>)"}`. Back up that file plus the blob store; blobs never change, so
  incremental sync is trivial.
- Settings → Maintenance → Scheduled backups makes one every day or every week without cron (`hoard-auto-<time>.db`),
  keeps the newest few (7 unless you change it; only scheduled ones are removed) and can copy each to another folder on
  the server, such as another disk or one a sync app backs up. Each shows in the Maintenance history.
- `POST /api/admin/gc` deletes blobs no asset, thumbnail, derivative or kept original references (after deleting
  packs).
- Uploads: path traversal rejected, archive expansion capped, symlinks in tarballs ignored. A file opened on its own
  is served sandboxed (no scripts, nothing loaded from elsewhere) unless it's a picture, sound, video or PDF, so an SVG
  or HTML page in a pack can't act as whoever opened it.
- Store pages and store searches are only fetched from the internet, never this machine or the local network, however
  the address is written or wherever it redirects.

## Accounts and access tokens

The first visit to a new server makes its first account, an admin. If a new server is reachable by people you don't
know, set `HOARD_SETUP_CODE` in its environment before starting it, and that account can only be made by someone who
gives the code. Add accounts for other people, change your password, and make access tokens in **Settings → Account**. Each
account has a role:

| Role | Can |
|---|---|
| Can look | search, preview and download; sync a project; make tokens that only look |
| Can change | also add packs, rename, describe, tag, collect, archive and restore (new accounts get this) |
| Admin | also Settings, library locations, maintenance, accounts and everyone's tokens, and deleting for good |

An admin changes another account's role in its row; nobody changes their own, so there's always an admin. The portal
only shows what an account may do: one that can look has no Add files button or tag editing, and only the Appearance,
Library and Account pages of Settings.

- **Signing in** gives the browser a session cookie (HttpOnly, SameSite=Lax) that lasts until you sign out or don't
  visit for 30 days, or for a set time from signing in if Settings → Authentication says so. Repeated wrong passwords
  for a name are slowed down. Removing an account signs it out everywhere and revokes its tokens and connected apps.
- **Access tokens** are for everything that isn't a browser: the `hoard` CLI (`--token` or `HOARD_TOKEN`), scripts and
  cron, MCP clients and the Unreal worker. They're sent as `Authorization: Bearer <token>`, shown once when made, and
  can be revoked; the list shows when each was last used. A token has a role too, up to its maker's (and lowered with
  it if the maker's is), and never manages accounts or tokens. Each account sees and revokes its own; admins see all.
- **Connected apps** (Claude, other MCP clients) sign in over OAuth: you allow each one in the browser, it acts as
  you with your role (one that can look isn't offered the tools that change things), and Settings → Account
  disconnects it.
- **Guest browsing** (off by default) lets anyone who can reach the server search, preview and download without
  signing in. Changing anything still needs an account or a token.
- **Forgot your password?** On the server, `hoardd --reset-password <name>` prints a new one and signs that account out
  everywhere. In Docker: `docker compose exec hoard hoardd --reset-password <name>`.

### Quick links

Settings → Account → **Access tokens** offers two ways to make a token, side by side: a **quick link** and a
**long-lived token**. **Make a quick link** creates a copyable, single-use claim link in one click, with the defaults
it states: what you can do or less (Can look by default), a claim window of 15 minutes and an inactivity limit of
7 days. **Options** changes its name, permissions, claim window and inactivity limit. Creating the link allocates no
access token. Opening it does not consume it: the recipient presses **Claim token**, then copies the token shown once,
along with Hoard's MCP address, a Claude Code command that connects with the token, and the `hoard` CLI options.
Links waiting to be claimed are listed above the tokens and can be revoked there; claimed tokens join the token list
and can be revoked there too.

For a script or assistant, take the code after `#` in the link and send JSON `{"code":"<code>"}` to
`POST /api/auth/quicky/claim` at the same Hoard origin. No existing authentication is required: possession of the
claim code grants the chosen access. The response contains `token`, `role`, and `idle_days`. A second claim,
an expired link, or a revoked link is refused. The fragment keeps the code out of ordinary HTTP URL logs.

A claimed quicky token expires after its configured period without authenticated use, measured from creation
until first use and from last use thereafter. Expiry is checked before allowing each request, independently of
the background collector, which removes expired tokens and unclaimed links in small batches every minute.
Existing ordinary access tokens have no new expiry. Only hashes of claim codes and access tokens are stored.

### Signing in with a directory or OAuth

**Settings → Authentication** chooses how people sign in besides Hoard's own accounts, which always work (so a
directory that's down can't lock out the admin):

- **LDAP**: the name and password typed on the sign-in page are checked against a directory: OpenLDAP (or FreeIPA,
  LLDAP and the like) or a custom setup. List one or more servers (the next is tried when one can't be reached), choose
  StartTLS, LDAPS or none, and give a certificate authority if the directory's certificate isn't one the system trusts.
  Hoard finds the person's entry as a reader account (or anonymously) under *People are under*, matching the name
  attribute and an optional filter, then signs in as them with their password. Their groups come from `memberOf` and,
  if *Groups are under* is set, a search there (`{dn}` and `{user}` stand for the person).
- **Microsoft Active Directory**: the same, with Active Directory's defaults (`sAMAccountName`, nested groups).
- **OAuth**: a *Sign in with…* button on the sign-in page goes to the provider and back, with PKCE. Presets fill in
  Google, Microsoft Entra ID, GitHub and GitLab; for anything else (Keycloak, Authentik, Authelia, Okta…) give the issuer
  and *Discover* reads its OpenID configuration. Give the provider the redirect address shown there (it's built from
  the public address in Settings → Connection). The name comes from a claim (`preferred_username` unless you say), and
  so do groups.

*Test connectivity* reaches each LDAP server, signs in as the reader account and, given a name and password, as that
person, and shows their groups and the role they'd get, without saving anything.

People from a directory or provider get a Hoard account the first time they sign in (unless that's turned off: then an
admin adds them in Settings → Account, choosing how they sign in), with the default role. Under *Roles from groups*,
list the groups whose members are admins, can change or can look: the highest that matches wins and is checked at
every sign-in, and with groups listed under *Can look*, people in none of the listed groups are turned away. Their
passwords are the directory's or provider's, so Hoard has none to change or reset for them, and a Hoard account of the
same name that signs in another way is never taken over. An OAuth account belongs to who the provider says signed in
(its issuer and `sub`), not the name: it follows them when they're renamed there, and someone else given their old name
is turned away.

Directory and OAuth accounts, with their sessions, tokens and connected apps, only work while that's how people sign
in. An OAuth sign-in lasts a day unless Settings → Authentication sets a time. People from a directory are asked about
again every 15 minutes: someone it no longer has (or, in Active Directory, has disabled), or who's left every group
under *Can look*, is signed out everywhere, and everyone else's role follows their groups. A saved reader password or
client secret is only sent where it was given: change the servers, how they're reached or the token address, and it's
asked for again.

From cron, with a token made for it:

```sh
curl -fsS -X POST -H "Authorization: Bearer $HOARD_TOKEN" http://localhost:4627/api/admin/backup
```
