//! Models read natively, by [polysmelt]: STL, PLY, `MagicaVoxel` `.vox`, OBJ (with its MTL materials and textures),
//! FBX (binary and ASCII), 3DS, 3MF, USD, SketchUp `.skp`, Collada (`.dae`, `.zae`), X3D and VRML, OFF, VRM avatars
//! and their clips, BVH motion capture and Gaussian splats (`.splat`, `.spz`). Each becomes a GLB, which feeds the thumbnail renderer
//! and "download as GLB"; textures are embedded so the GLB stands on its own, re-encoded as PNG from anything Hoard
//! can decode. glTF and GLB are read too, for the triangles they draw, and decoded into plain glTF when compressed or quantized
//! so the thumbnail renderer can draw them; their download GLB is packed from the file as it is. Every one of them
//! reaches the 3D viewer as a plain GLB with web-ready textures ([`view_glb`]).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use hoard_core::Facing;
use polysmelt::assets::{Assets, Folder};
use polysmelt::document::{Keep, Pose};
use serde_json::{Map, Value};

pub(crate) use polysmelt::mesh::{Image, Material, Mesh};

/// The formats (lowercase, without the dot) Hoard reads models in itself, without Blender. polysmelt reads more;
/// each one Hoard takes on is added here deliberately, since it then counts files with that extension as models.
pub(crate) const READS: &[&str] = &[
    "stl", "ply", "vox", "obj", "fbx", "3ds", "3mf", "usd", "usda", "usdc", "usdz", "gltf", "glb", "skp", "bvh", "dae",
    "zae", "kmz", "off", "vrm", "vrma", "x3d", "x3dv", "x3dz", "wrl", "wrz", "dxf", "splat", "spz",
];

/// Whether Hoard reads models in this format (lowercase, without the dot) itself, without Blender.
pub(crate) fn reads(ext: &str) -> bool {
    READS.contains(&ext)
}

/// SQL for whether asset `a` can be read as a model: its format is one Hoard reads, or it has been converted to a GLB.
pub(crate) fn readable_sql() -> String {
    format!(
        "(lower(a.ext) IN ('{}')
          OR EXISTS (SELECT 1 FROM derivatives g WHERE g.asset_id = a.id AND g.kind = 'glb'))",
        READS.join("', '")
    )
}

/// Whether a model in this format becomes a GLB by being read into a mesh. A glTF is packed as it is instead,
/// keeping what a mesh leaves out (animation, skins, compression).
pub(crate) fn rebuilt_as_glb(ext: &str) -> bool {
    reads(ext) && !matches!(ext, "gltf" | "glb")
}

/// The biggest model file read here. Reading one takes many times its size in memory, and the steps of a pack's
/// reading each read its models again, several at once: a 436 MB FBX holding a whole pack's animations took Hoard's
/// memory past 40 GB until it ran out, three times over. None other in a library of 370,000 assets was half as big.
const MAX_MODEL_BYTES: u64 = 256 << 20;

/// Read a model with polysmelt.
fn open(path: &Path, ext: &str, assets: &dyn Assets, keep: Keep) -> Result<polysmelt::Document> {
    let size = std::fs::metadata(path).map_or(0, |m| m.len());
    anyhow::ensure!(
        size <= MAX_MODEL_BYTES,
        "the model is too big to read ({} MB, at most {} MB)",
        size >> 20,
        MAX_MODEL_BYTES >> 20
    );
    let mut loader = polysmelt::Loader::new().keep(keep);
    // The file's own name may not say: a stored copy is read as the format it was added as.
    if let Some(format) = polysmelt::Format::from_extension(ext) {
        loader = loader.format(format);
    }
    if matches!(ext, "usd" | "usda" | "usdc" | "usdz") {
        // Whole, as polysmelt does with the other formats, under a name without brackets.
        let path = std::path::absolute(path)?;
        if let Some(name) = path.to_str().filter(|p| p.contains('[')) {
            let bytes = std::fs::read(&path).with_context(|| format!("reading {name}"))?;
            return loader
                .read_with(bytes, &Unbracketed::hide(name), &Unbracketed(assets))
                .with_context(|| name.to_owned());
        }
    }
    Ok(loader.open_with(path, assets)?)
}

/// The assets of a USD model whose path has brackets in it. USD writes a file inside a package in brackets
/// (`cat.usdz[cat.usdc]`) and has no way to write a bracket that's only part of a name, so a `.usdz` in a folder like
/// `Neko Cat [69bcb07a]` is looked for at `Neko Cat `. The model is read from memory under a name with other characters
/// in their place, and they're put back in every path polysmelt asks for by it.
struct Unbracketed<'a>(&'a dyn Assets);

impl Unbracketed<'_> {
    /// What stands for `[` and `]`: private-use characters, which no file is named with.
    const STAND_INS: [char; 2] = ['\u{f85b}', '\u{f85d}'];

    fn hide(path: &str) -> String {
        let [open, close] = Self::STAND_INS;
        path.replace('[', &open.to_string()).replace(']', &close.to_string())
    }

    fn real(path: &Path) -> PathBuf {
        let [open, close] = Self::STAND_INS;
        path.to_string_lossy().replace(open, "[").replace(close, "]").into()
    }
}

impl Assets for Unbracketed<'_> {
    fn find(&self, reference: &str, model_dir: &Path) -> Option<PathBuf> {
        self.0.find(reference, &Self::real(model_dir))
    }

    fn read(&self, path: &Path) -> Option<std::borrow::Cow<'_, [u8]>> {
        // A layer's path comes without the slash it starts with on Unix; a drive's is whole, and stays as it is.
        self.0.read(&Path::new("/").join(Self::real(path)))
    }

    fn image(&self, bytes: &[u8], name: &Path) -> Option<Image> {
        self.0.image(bytes, &Self::real(name))
    }

    fn color_texture_for(&self, model: &Path) -> Option<PathBuf> {
        self.0.color_texture_for(&Self::real(model))
    }
}

/// A pack laid out in a folder: polysmelt finds the files a model points at, and Hoard decodes the textures.
struct Pack {
    folder: Folder,
    /// Whether a model naming no color texture takes one named after it.
    guess: bool,
    /// Image files looked up, by lowercase file name: whether each was found.
    images: RefCell<BTreeMap<String, (String, bool)>>,
    /// The file each texture came from, by its bytes as written into the model.
    names: RefCell<crate::glbfiles::Found>,
}

impl Pack {
    fn new(root: &Path) -> Self {
        Self { folder: Folder::new(root), guess: true, images: RefCell::default(), names: RefCell::default() }
    }

    /// The image files the model named that aren't in the pack. A reader may try a texture under several names (an
    /// FBX's relative and absolute paths): one found under the same file name counts.
    fn missing(&self) -> Vec<String> {
        self.images.borrow().values().filter(|(_, found)| !found).map(|(name, _)| name.clone()).collect()
    }
}

impl Assets for Pack {
    fn find(&self, reference: &str, model_dir: &Path) -> Option<PathBuf> {
        let found = self.folder.find(reference, model_dir);
        let name = reference.trim().rsplit(['/', '\\']).next().unwrap_or_default();
        let ext = name.rsplit_once('.').map_or_default(|(_, e)| e.to_ascii_lowercase());
        if crate::formats::IMAGE_IN.contains(&ext.as_str()) || ext == "tga" {
            let mut images = self.images.borrow_mut();
            let seen = images.entry(name.to_lowercase()).or_insert_with(|| (name.to_owned(), false));
            seen.1 |= found.is_some();
        }
        found
    }

    fn image(&self, bytes: &[u8], name: &Path) -> Option<Image> {
        let img = image_from_bytes(bytes, name)?;
        if name.file_stem().is_some() {
            self.names.borrow_mut().entry(*blake3::hash(&img.bytes).as_bytes()).or_insert_with(|| name.to_path_buf());
        }
        Some(img)
    }

    fn color_texture_for(&self, model: &Path) -> Option<PathBuf> {
        self.guess.then(|| self.folder.color_texture_for(model)).flatten()
    }
}

/// Load a model and the facts worth recording about it. Point clouds (PLY without faces) give no mesh. `root` is
/// the folder laid out like the pack, searched for textures the model points at by bare name or a foreign path.
pub(crate) fn load(path: &Path, ext: &str, root: &Path) -> Result<(Option<Mesh>, Map<String, Value>)> {
    // What a rest-pose mesh needs: animations, cameras and lights are skipped.
    let doc = open(path, ext, &Pack::new(root), Keep::MESHES)?;
    let facts = facts_of(&doc, ext);
    Ok((doc.flatten(Pose::Rest)?, facts))
}

/// What a read model says of itself worth recording: polysmelt's facts and the program that wrote it (a slicer, a
/// modeler). A glTF's own program is its generator, which is kept apart.
fn facts_of(doc: &polysmelt::Document, ext: &str) -> Map<String, Value> {
    let mut facts = doc.facts.clone();
    if !matches!(ext, "gltf" | "glb" | "vrm" | "vrma")
        && let Some(tool) = doc.source_info().tool.filter(|t| !t.trim().is_empty())
    {
        facts.entry("application").or_insert(Value::String(tool));
    }
    if let Some(size) = dimensions(doc.json()) {
        facts.insert("dimensions".into(), serde_json::json!(size));
    }
    facts
}

/// The width, height and depth in meters of the box around what a glTF document's default scene draws, in its own
/// space (Y up, unturned), rounded to the millimeter: what the mesh explorer lays a model out by before it loads it.
/// It's read from the JSON alone, from each position accessor's `min` and `max`, which glTF requires and which
/// Draco and meshopt leave in place, so no buffer is read or decoded. A skinned mesh is measured where its node
/// puts it rather than where its bones would, which is close enough to choose a grid cell. `None` when nothing
/// draws or the numbers aren't finite.
fn dimensions(json: &Map<String, Value>) -> Option<[f64; 3]> {
    let list = |key: &str| json.get(key).and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    let index = |v: Option<&Value>| v.and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok());
    let (nodes, meshes, accessors) = (list("nodes"), list("meshes"), list("accessors"));
    // The scene a viewer shows: the one `scene` names, else the first. A file without scenes draws every node
    // nothing else holds.
    let roots: Vec<usize> = match list("scenes") {
        [] => {
            let held: HashSet<usize> = nodes.iter().flat_map(children).filter_map(|c| index(Some(c))).collect();
            (0..nodes.len()).filter(|i| !held.contains(i)).collect()
        }
        scenes => {
            let scene = scenes.get(index(json.get("scene")).unwrap_or(0))?;
            scene.get("nodes").and_then(Value::as_array)?.iter().filter_map(|n| index(Some(n))).collect()
        }
    };
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    // A node is visited once, so a file whose nodes hold each other in a loop still ends.
    let mut seen = vec![false; nodes.len()];
    let mut todo: Vec<(usize, [f64; 16])> = roots.into_iter().map(|r| (r, IDENTITY)).collect();
    while let Some((n, parent)) = todo.pop() {
        let Some(node) = nodes.get(n).filter(|_| !std::mem::replace(&mut seen[n], true)) else { continue };
        let world = multiply(&parent, &local_matrix(node));
        let primitives = index(node.get("mesh"))
            .and_then(|m| meshes.get(m))
            .and_then(|m| m.get("primitives"))
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        for p in primitives {
            let Some((min, max)) = position_bounds(accessors, index(p.pointer("/attributes/POSITION"))) else {
                continue;
            };
            for corner in 0..8 {
                let local = std::array::from_fn(|k| if corner & (1 << k) == 0 { min[k] } else { max[k] });
                let at = transform(&world, local);
                for k in 0..3 {
                    lo[k] = lo[k].min(at[k]);
                    hi[k] = hi[k].max(at[k]);
                }
            }
        }
        todo.extend(children(node).iter().filter_map(|c| index(Some(c))).map(|c| (c, world)));
    }
    let size: [f64; 3] = std::array::from_fn(|k| ((hi[k] - lo[k]) * 1000.0).round() / 1000.0);
    size.iter().all(|s| s.is_finite()).then_some(size)
}

/// A glTF node's `children`.
fn children(node: &Value) -> &[Value] {
    node.get("children").and_then(Value::as_array).map_or(&[][..], Vec::as_slice)
}

/// A position accessor's `min` and `max` as the numbers they stand for: a quantized one's
/// (`KHR_mesh_quantization`) are stored integers, which a normalized accessor scales to -1..1 or 0..1.
fn position_bounds(accessors: &[Value], accessor: Option<usize>) -> Option<([f64; 3], [f64; 3])> {
    let acc = accessors.get(accessor?)?;
    let scale = match (acc.get("normalized").and_then(Value::as_bool), acc.get("componentType").and_then(Value::as_u64))
    {
        (Some(true), Some(5120)) => 127.0,
        (Some(true), Some(5121)) => 255.0,
        (Some(true), Some(5122)) => 32767.0,
        (Some(true), Some(5123)) => 65535.0,
        _ => 1.0,
    };
    let three = |key: &str| -> Option<[f64; 3]> {
        let v = acc.get(key)?.as_array()?;
        let mut out = [0.0; 3];
        for (o, x) in out.iter_mut().zip(v) {
            let x = x.as_f64()? / scale;
            // A signed normalized value's smallest integer stands for -1, as the one above it does.
            *o = if scale > 1.0 { x.max(-1.0) } else { x };
        }
        (v.len() >= 3).then_some(out)
    };
    Some((three("min")?, three("max")?))
}

/// The 4×4 identity, column by column as glTF writes matrices.
const IDENTITY: [f64; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// A node's transform relative to its parent: its `matrix`, or its translation, rotation and scale put together.
fn local_matrix(node: &Value) -> [f64; 16] {
    let floats = |key: &str, n: usize| -> Option<Vec<f64>> {
        let v: Vec<f64> = node.get(key)?.as_array()?.iter().map(Value::as_f64).collect::<Option<_>>()?;
        (v.len() == n).then_some(v)
    };
    if let Some(m) = floats("matrix", 16) {
        return std::array::from_fn(|i| m[i]);
    }
    let shift = floats("translation", 3).unwrap_or_else(|| vec![0.0; 3]);
    let [qx, qy, qz, qw] = floats("rotation", 4).map_or([0.0, 0.0, 0.0, 1.0], |q| [q[0], q[1], q[2], q[3]]);
    let size = floats("scale", 3).unwrap_or_else(|| vec![1.0; 3]);
    // The rotation's columns, each then scaled, with the translation as the last column.
    let turn = [
        [1.0 - 2.0 * (qy * qy + qz * qz), 2.0 * (qx * qy + qz * qw), 2.0 * (qx * qz - qy * qw)],
        [2.0 * (qx * qy - qz * qw), 1.0 - 2.0 * (qx * qx + qz * qz), 2.0 * (qy * qz + qx * qw)],
        [2.0 * (qx * qz + qy * qw), 2.0 * (qy * qz - qx * qw), 1.0 - 2.0 * (qx * qx + qy * qy)],
    ];
    let mut out = IDENTITY;
    for col in 0..3 {
        for row in 0..3 {
            out[col * 4 + row] = turn[col][row] * size[col];
        }
        out[12 + col] = shift[col];
    }
    out
}

/// The column-major product `a × b`: `b` applied first, then `a`, as a parent's transform takes its child's.
fn multiply(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    std::array::from_fn(|i| {
        let (c, row) = (i / 4, i % 4);
        (0..4).map(|k| a[k * 4 + row] * b[c * 4 + k]).sum()
    })
}

/// A point moved by a column-major transform.
fn transform(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| m[row] * p[0] + m[4 + row] * p[1] + m[8 + row] * p[2] + m[12 + row])
}

/// A model as analysis takes it in: its rest-pose mesh and facts, as [`load`] gives them, and its skeleton and clips
/// (see [`crate::animations`]).
pub(crate) struct Rigged {
    pub(crate) mesh: Option<Mesh>,
    pub(crate) facts: Map<String, Value>,
    pub(crate) rig: Option<crate::animations::Rig>,
}

/// A model's mesh, facts, skeleton and clips, read once.
pub(crate) fn load_rigged(path: &Path, ext: &str, root: &Path) -> Result<Rigged> {
    let doc = open(path, ext, &Pack::new(root), Keep::MESHES.with_animations(true))?;
    let rig = crate::animations::rig(&Value::Object(doc.json().clone()));
    let facts = facts_of(&doc, ext);
    Ok(Rigged { mesh: doc.flatten(Pose::Rest)?, facts, rig })
}

/// A model's document to pose: its meshes, skins, materials, textures and clips, any compression decoded.
pub(crate) fn posable(path: &Path, ext: &str, root: &Path) -> Result<polysmelt::Document> {
    let mut doc = open(path, ext, &Pack::new(root), Keep::MESHES.with_animations(true))?;
    doc.decode()?;
    Ok(doc)
}

/// The facts about a model without drawing its mesh. A glTF's are counted from its JSON, so nothing in its buffers
/// (Draco, meshopt, textures) is decoded.
pub(crate) fn facts(path: &Path, ext: &str, root: &Path) -> Result<Map<String, Value>> {
    let nothing = Keep::ALL
        .with_animations(false)
        .with_skins(false)
        .with_morph_targets(false)
        .with_materials(false)
        .with_textures(false)
        .with_image_bytes(false)
        .with_cameras(false)
        .with_lights(false)
        .with_extras(false);
    Ok(facts_of(&open(path, ext, &Pack::new(root), nothing)?, ext))
}

/// The names of a model's materials, in its order, each once: what an engine's materials are matched to (Unity
/// gives an FBX's material slots the `.mat` files of their names). Textures aren't looked for.
pub(crate) fn material_names(path: &Path, ext: &str) -> Result<Vec<String>> {
    let names_only = Keep::ALL
        .with_animations(false)
        .with_skins(false)
        .with_morph_targets(false)
        .with_materials(true)
        .with_textures(false)
        .with_image_bytes(false)
        .with_cameras(false)
        .with_lights(false)
        .with_extras(false);
    let folder = path.parent().unwrap_or(Path::new("."));
    let pack = Pack { guess: false, ..Pack::new(folder) };
    let doc = open(path, ext, &pack, names_only)?;
    let mut names: Vec<String> = Vec::new();
    for m in doc.json().get("materials").and_then(Value::as_array).into_iter().flatten() {
        let Some(name) = m.get("name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()) else {
            continue;
        };
        if !names.iter().any(|n| n == name) {
            names.push(name.to_owned());
        }
    }
    Ok(names)
}

/// A pack's textures by name alone, for seeing whether a model's materials have any without reading them. The other files
/// a model refers to (an OBJ's MTL) are in `folder`.
struct Textured<'a> {
    folder: Folder,
    has: &'a dyn Fn(&str) -> bool,
}

impl Textured<'_> {
    /// Stands for every texture the pack has.
    const FOUND: &'static str = "hoard-texture";
}

impl Assets for Textured<'_> {
    fn find(&self, reference: &str, model_dir: &Path) -> Option<PathBuf> {
        let name = reference.trim().rsplit(['/', '\\']).next().unwrap_or_default();
        if (self.has)(name) { Some(PathBuf::from(Self::FOUND)) } else { self.folder.find(reference, model_dir) }
    }

    fn read(&self, path: &Path) -> Option<std::borrow::Cow<'_, [u8]>> {
        if path == Path::new(Self::FOUND) { Some(Vec::new().into()) } else { self.folder.read(path) }
    }

    fn image(&self, _: &[u8], _: &Path) -> Option<Image> {
        // Never decoded, only there.
        Some(Image { bytes: vec![0; 4].into(), mime: "image/png" })
    }
}

/// The names of a model's materials that say nothing of how they look: no color texture, neither in the file nor one the
/// pack `has` (by file name), no color but a gray, and no colors painted on the vertices that wear it (glTF's
/// `COLOR_0`, which a plain white material is often there only to show). Each once, in the file's order. A GLB with a
/// texture on any of its materials has none: what it leaves plain is meant to be.
pub(crate) fn bare_materials(path: &Path, ext: &str, has: &dyn Fn(&str) -> bool) -> Result<Vec<String>> {
    let keep = Keep::ALL
        .with_animations(false)
        .with_skins(false)
        .with_morph_targets(false)
        .with_cameras(false)
        .with_lights(false);
    // Extras kept: a material an engine's, or one the server marked unknown, says so there, and its vertex colors
    // aren't paint (see `hoard_render::painted_materials`).
    let folder = path.parent().unwrap_or(Path::new("."));
    let doc = open(path, ext, &Textured { folder: Folder::new(folder), has }, keep)?;
    let materials = doc.json().get("materials").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    let textured = |m: &Value| {
        m.pointer("/pbrMetallicRoughness/baseColorTexture").is_some()
            || m.pointer("/extensions/KHR_materials_pbrSpecularGlossiness/diffuseTexture").is_some()
    };
    if ext == "glb" && materials.iter().any(textured) {
        return Ok(Vec::new());
    }
    let gray = |m: &Value| {
        let color = m.pointer("/pbrMetallicRoughness/baseColorFactor").and_then(Value::as_array);
        let rgb: Vec<f64> = color.into_iter().flatten().take(3).filter_map(Value::as_f64).collect();
        rgb.iter().all(|c| (c - rgb[0]).abs() < 0.03)
    };
    // Read only where some surface has vertex colors: a model without has none painted.
    let colored = doc.json().get("meshes").and_then(Value::as_array).into_iter().flatten().any(|m| {
        m.get("primitives")
            .and_then(Value::as_array)
            .is_some_and(|p| p.iter().any(|p| p.pointer("/attributes/COLOR_0").is_some()))
    });
    let painted = if colored { hoard_render::painted_materials(&doc.to_glb()?)? } else { HashSet::new() };
    let mut names: Vec<String> = Vec::new();
    for (_, m) in materials.iter().enumerate().filter(|(i, m)| !textured(m) && gray(m) && !painted.contains(i)) {
        let Some(name) = m.get("name").and_then(Value::as_str).filter(|n| !n.trim().is_empty()) else { continue };
        if !names.iter().any(|n| n == name) {
            names.push(name.to_owned());
        }
    }
    Ok(names)
}

/// A model in another format as a GLB for download: its whole document (hierarchy, skins, morph targets, animation,
/// materials and embedded textures), not just the mesh it draws, with the file each texture came from.
pub(crate) fn glb(path: &Path, ext: &str, root: &Path) -> Result<(Vec<u8>, crate::glbfiles::Found)> {
    let pack = Pack::new(root);
    let doc = open(path, ext, &pack, Keep::ALL)?;
    anyhow::ensure!(doc.counts().triangles > 0, "this model has no surfaces to export");
    Ok((doc.to_glb()?, pack.names.into_inner()))
}

/// A glTF rewritten as plain glTF in a GLB, for a reader without meshopt, Draco or quantization (the thumbnail
/// renderer): polysmelt decodes those and takes the images in, and its scene is turned by `facing`. Animations,
/// cameras and lights are left out.
pub(crate) fn plain_glb(path: &Path, ext: &str, facing: Facing) -> Result<Vec<u8>> {
    let folder = path.parent().unwrap_or(Path::new("."));
    let mut doc = open(path, ext, &Pack::new(folder), Keep::MESHES)?;
    doc.decode()?;
    turn(doc.json_mut(), facing);
    Ok(doc.to_glb()?)
}

thread_local! {
    /// How the models this thread draws are turned: their pack's [`Facing`], while [`facing`] runs.
    static FACING: Cell<Facing> = const { Cell::new(Facing { turn: 0, tilt: 0 }) };
}

/// Run `f` with the models this thread draws turned by `facing` (their pack's), as thumbnails show them.
pub(crate) fn facing<R>(facing: Facing, f: impl FnOnce() -> R) -> R {
    struct Restore(Facing);
    impl Drop for Restore {
        fn drop(&mut self) {
            FACING.set(self.0);
        }
    }
    let _restore = Restore(FACING.replace(facing));
    f()
}

/// How the models this thread draws are turned.
pub(crate) fn current_facing() -> Facing {
    FACING.get()
}

/// Turn a glTF's scenes by `facing`: each scene's root nodes go under one node that turns them.
pub(crate) fn turn(gltf: &mut Map<String, Value>, facing: Facing) {
    if facing.is_upright() {
        return;
    }
    let scenes = gltf.get("scenes").and_then(Value::as_array).map_or(0, Vec::len);
    for s in 0..scenes {
        let roots = gltf["scenes"][s]["nodes"].take();
        if roots.as_array().is_none_or(Vec::is_empty) {
            gltf["scenes"][s]["nodes"] = roots;
            continue;
        }
        let Some(nodes) = gltf.entry("nodes").or_insert_with(|| Value::Array(Vec::new())).as_array_mut() else {
            return;
        };
        nodes.push(serde_json::json!({ "name": "Facing", "children": roots, "rotation": facing.quaternion() }));
        let root = nodes.len() - 1;
        gltf["scenes"][s]["nodes"] = serde_json::json!([root]);
    }
}

/// A model as the 3D viewer shows it: its whole document as a plain GLB, Draco, meshopt and quantization decoded,
/// with web-ready textures (see [`crate::webglb`]). Nothing is guessed: the viewer tries textures named after a
/// model on itself, where it can tell whether the model is colored already. The image files it names that the pack
/// lacks are listed in `asset.extras.missing_textures`.
pub(crate) fn view_glb(path: &Path, ext: &str, root: &Path) -> Result<Vec<u8>> {
    crate::webglb::repack(&viewable(path, ext, root)?)
}

/// The mesh explorer's copy of a model a way off: [`view_glb`] with each mesh reduced to a share of a few thousand
/// triangles and its textures smaller (see [`crate::farcopy`]).
pub(crate) fn far_glb(path: &Path, ext: &str, root: &Path) -> Result<Vec<u8>> {
    let (glb, _) = crate::farcopy::reduce(&viewable(path, ext, root)?)?;
    crate::webglb::repack_to(&glb, crate::farcopy::TEXTURE_SIDE)
}

/// [`view_glb`] before its textures are made web-ready.
pub(crate) fn viewable(path: &Path, ext: &str, root: &Path) -> Result<Vec<u8>> {
    let pack = Pack { guess: false, ..Pack::new(root) };
    let mut doc = open(path, ext, &pack, Keep::ALL)?;
    doc.decode()?;
    let c = doc.counts();
    // A file of clips with no mesh is an animation: the viewer plays it on a character it fits.
    let clips = doc.json().get("animations").and_then(Value::as_array).is_some_and(|a| !a.is_empty());
    anyhow::ensure!(clips || c.triangles + c.points + c.lines > 0, "this model draws nothing");
    let missing = pack.missing();
    if !missing.is_empty()
        && let Some(asset) = doc.json_mut().get_mut("asset").and_then(Value::as_object_mut)
    {
        let extras = asset.entry("extras").or_insert_with(|| Value::Object(Map::new()));
        if let Some(extras) = extras.as_object_mut() {
            extras.insert("missing_textures".into(), missing.into());
        }
    }
    Ok(doc.to_glb()?)
}

/// An animation's skeleton and clips as a GLB without its meshes, materials or textures: a clip saved on a copy of its
/// character ("Download as" → Clip only), to put on another character, or a clip file read into a GLB.
pub(crate) fn clip_glb(path: &Path, ext: &str, root: &Path) -> Result<Vec<u8>> {
    let pack = Pack { guess: false, ..Pack::new(root) };
    let mut doc = open(path, ext, &pack, Keep::ALL)?;
    doc.decode()?;
    strip_to_clips(doc.json_mut())?;
    // Repacking drops the bytes only the meshes and images used.
    crate::webglb::repack(&doc.to_glb()?)
}

/// A model as one GLB with plain buffers (compression decoded, embedded images read in), as it is otherwise: for
/// cutting pieces out of ([`crate::pieces::split`]).
pub(crate) fn decoded_glb(path: &Path, ext: &str, root: &Path) -> Result<Vec<u8>> {
    let pack = Pack { guess: false, ..Pack::new(root) };
    let mut doc = open(path, ext, &pack, Keep::ALL)?;
    doc.decode()?;
    Ok(doc.to_glb()?)
}

/// Each take of a model (each clip that isn't a pose) as a GLB of its own, with its name: the nodes and that one clip,
/// as [`clip_glb`] keeps them all. The file is written out once, and each take copies only its clip's bytes out of it:
/// a reader may keep every clip's keys in one buffer view, so a take that kept the views it reads carried the whole
/// file, and a file of 197 takes came to 24 GB.
pub(crate) fn take_glbs(path: &Path, ext: &str, root: &Path) -> Result<Vec<(String, Vec<u8>)>> {
    let pack = Pack { guess: false, ..Pack::new(root) };
    let mut doc = open(path, ext, &pack, Keep::ALL)?;
    doc.decode()?;
    let (whole, bin) = crate::formats::read_glb(&doc.to_glb()?)?;
    drop(doc);
    let Value::Object(whole) = whole else { anyhow::bail!("glTF JSON is not an object") };
    let rig =
        crate::animations::rig(&Value::Object(whole.clone())).ok_or_else(|| anyhow::anyhow!("it has no clips"))?;
    let mut out = Vec::new();
    for (i, clip) in rig.clips.iter().enumerate() {
        if clip.secs < crate::animations::POSE_SECS {
            continue;
        }
        let mut json = whole.clone();
        if let Some(Value::Array(clips)) = json.get_mut("animations") {
            let one = clips.swap_remove(i);
            *clips = vec![one];
        }
        strip_to_clips(&mut json)?;
        let own = own_bytes(&mut json, &bin)?;
        let glb = crate::webglb::write_glb(&Value::Object(json), &own)?;
        out.push((clip.name.clone(), crate::webglb::repack(&glb)?));
    }
    Ok(out)
}

/// The bytes `json`'s accessors read and its images hold, copied out of `bin` into a buffer of their own, a view for
/// each accessor (or sparse part) and image, which they're pointed at. Views a converter shares, overlaps or makes
/// larger than what reads them aren't copied whole, which can make a small part of a file carry all of it many times.
pub(crate) fn own_bytes(json: &mut Map<String, Value>, bin: &[u8]) -> Result<Vec<u8>> {
    let views = json.get("bufferViews").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut out: Vec<u8> = Vec::new();
    let mut made: Vec<Value> = Vec::new();
    let mut copy = |view: usize, start: u64, len: u64| -> Result<usize> {
        let v = views.get(view).with_context(|| format!("no buffer view {view}"))?;
        anyhow::ensure!(v.get("buffer").and_then(Value::as_u64).unwrap_or(0) == 0, "a buffer view is outside the GLB");
        let at = usize::try_from(v.get("byteOffset").and_then(Value::as_u64).unwrap_or(0) + start)?;
        let bytes = bin.get(at..at + usize::try_from(len)?).context("an accessor runs past the binary chunk")?;
        out.resize(out.len().next_multiple_of(4), 0);
        let mut own = serde_json::json!({ "buffer": 0, "byteOffset": out.len(), "byteLength": len });
        if let Some(stride) = v.get("byteStride") {
            own["byteStride"] = stride.clone();
        }
        out.extend_from_slice(bytes);
        made.push(own);
        Ok(made.len() - 1)
    };
    let view_of = |slot: Option<&Value>| slot.and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok());
    for accessor in json.get_mut("accessors").and_then(Value::as_array_mut).into_iter().flatten() {
        if let Some(view) = view_of(accessor.get("bufferView")) {
            let count = accessor.get("count").and_then(Value::as_u64).unwrap_or(0);
            let size = element_size(accessor)?;
            let stride = views.get(view).and_then(|v| v.get("byteStride")).and_then(Value::as_u64);
            let len = match stride {
                Some(stride) if count > 0 => (count - 1) * stride + size,
                _ => count * size,
            };
            let start = accessor.get("byteOffset").and_then(Value::as_u64).unwrap_or(0);
            accessor["bufferView"] = Value::from(copy(view, start, len)?);
            if let Some(a) = accessor.as_object_mut() {
                a.remove("byteOffset");
            }
        }
        // A sparse part's view is copied whole, its own offset into it kept.
        for part in ["indices", "values"] {
            let pointer = format!("/sparse/{part}/bufferView");
            if let Some(view) = view_of(accessor.pointer(&pointer)) {
                let len = views.get(view).and_then(|v| v.get("byteLength")).and_then(Value::as_u64).unwrap_or(0);
                let own = copy(view, 0, len)?;
                if let Some(slot) = accessor.pointer_mut(&pointer) {
                    *slot = Value::from(own);
                }
            }
        }
    }
    for image in json.get_mut("images").and_then(Value::as_array_mut).into_iter().flatten() {
        if let Some(view) = view_of(image.get("bufferView")) {
            let len = views.get(view).and_then(|v| v.get("byteLength")).and_then(Value::as_u64).unwrap_or(0);
            image["bufferView"] = Value::from(copy(view, 0, len)?);
        }
    }
    json.insert("bufferViews".into(), Value::Array(made));
    json.insert("buffers".into(), serde_json::json!([{ "byteLength": out.len() }]));
    Ok(out)
}

/// The bytes one element of an accessor takes.
fn element_size(accessor: &Value) -> Result<u64> {
    let component = match accessor.get("componentType").and_then(Value::as_u64) {
        Some(5120 | 5121) => 1,
        Some(5122 | 5123) => 2,
        Some(5125 | 5126) => 4,
        other => anyhow::bail!("an accessor has an unknown component type {other:?}"),
    };
    let components = match accessor.get("type").and_then(Value::as_str) {
        Some("SCALAR") => 1,
        Some("VEC2") => 2,
        Some("VEC3") => 3,
        Some("VEC4" | "MAT2") => 4,
        Some("MAT3") => 9,
        Some("MAT4") => 16,
        other => anyhow::bail!("an accessor has an unknown type {other:?}"),
    };
    Ok(component * components)
}

/// Extensions only a mesh, material or texture uses.
const DRAWING_EXTENSIONS: &[&str] = &["KHR_materials_", "KHR_texture_", "EXT_texture_", "KHR_draco_", "EXT_mesh_"];

/// Drop everything but the nodes and the clips: what draws (meshes, skins, materials, textures, images, cameras),
/// every accessor no clip reads and every buffer view no accessor left reads, the rest renumbered.
fn strip_to_clips(json: &mut Map<String, Value>) -> Result<()> {
    anyhow::ensure!(json.get("animations").and_then(Value::as_array).is_some_and(|a| !a.is_empty()), "it has no clips");
    for k in ["meshes", "skins", "materials", "textures", "images", "samplers", "cameras"] {
        json.remove(k);
    }
    for node in json.get_mut("nodes").and_then(Value::as_array_mut).into_iter().flatten() {
        if let Some(n) = node.as_object_mut() {
            for k in ["mesh", "skin", "camera", "weights"] {
                n.remove(k);
            }
        }
    }
    let accessors = json.remove("accessors").and_then(|a| if let Value::Array(a) = a { Some(a) } else { None });
    let accessors = accessors.unwrap_or_default();
    let mut moved = BTreeMap::new();
    let mut kept = Vec::new();
    for anim in json.get_mut("animations").and_then(Value::as_array_mut).into_iter().flatten() {
        for sampler in anim.get_mut("samplers").and_then(Value::as_array_mut).into_iter().flatten() {
            for key in ["input", "output"] {
                let Some(i) = sampler.get(key).and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok()) else {
                    continue;
                };
                let to = *moved.entry(i).or_insert_with(|| {
                    kept.push(accessors.get(i).cloned().unwrap_or(Value::Null));
                    kept.len() - 1
                });
                sampler[key] = Value::from(to);
            }
        }
    }
    // Only the buffer views those accessors read: the repacked GLB keeps every byte a view points at, so a take
    // that kept them all carried the whole file's data, and a file of 197 takes came to 24 GB.
    let views = json.remove("bufferViews").and_then(|v| if let Value::Array(v) = v { Some(v) } else { None });
    let views = views.unwrap_or_default();
    let mut moved_views = BTreeMap::new();
    let mut kept_views = Vec::new();
    let mut view_of = |slot: &mut Value| {
        let Some(i) = slot.as_u64().and_then(|i| usize::try_from(i).ok()) else { return };
        let to = *moved_views.entry(i).or_insert_with(|| {
            kept_views.push(views.get(i).cloned().unwrap_or(Value::Null));
            kept_views.len() - 1
        });
        *slot = Value::from(to);
    };
    for accessor in &mut kept {
        if let Some(slot) = accessor.get_mut("bufferView") {
            view_of(slot);
        }
        for part in ["indices", "values"] {
            if let Some(slot) = accessor.pointer_mut(&format!("/sparse/{part}/bufferView")) {
                view_of(slot);
            }
        }
    }
    json.insert("accessors".into(), Value::Array(kept));
    json.insert("bufferViews".into(), Value::Array(kept_views));
    for list in ["extensionsUsed", "extensionsRequired"] {
        if let Some(a) = json.get_mut(list).and_then(Value::as_array_mut) {
            a.retain(|n| !n.as_str().is_some_and(|n| DRAWING_EXTENSIONS.iter().any(|p| n.starts_with(p))));
            if a.is_empty() {
                json.remove(list);
            }
        }
    }
    Ok(())
}

/// Texture bytes (a file, or embedded in an FBX) as PNG or JPEG: those as they are, anything else Hoard can
/// decode (TGA, BMP, DDS, PSD, …) re-encoded as PNG.
fn image_from_bytes(bytes: &[u8], hint: &Path) -> Option<Image> {
    if let Some(img) = Image::png_or_jpeg(bytes) {
        return Some(img);
    }
    let ext = hint.extension().map_or_default(|e| e.to_string_lossy().to_lowercase());
    let img = if crate::textures::handles(&ext) {
        let dir = tempfile::tempdir().ok()?;
        let p = dir.path().join(format!("t.{ext}"));
        std::fs::write(&p, bytes).ok()?;
        crate::textures::decode(&p, &ext).ok()?.image
    } else if ext == "psd" {
        let dir = tempfile::tempdir().ok()?;
        let p = dir.path().join("t.psd");
        std::fs::write(&p, bytes).ok()?;
        crate::sources::psd_composite(&p).ok()?
    } else {
        image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .ok()
            .and_then(|r| r.decode().ok())
            .or_else(|| image::load_from_memory_with_format(bytes, image::ImageFormat::Tga).ok())?
    };
    let mut png = Vec::new();
    image::DynamicImage::ImageRgba8(img.to_rgba8())
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .ok()?;
    Some(Image { bytes: png.into(), mime: "image/png" })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every format polysmelt reads is filed as a model or a clip, so each gets a thumbnail and a GLB copy; KMZ is a map
    /// first and DXF a drawing, which stay as they are.
    #[test]
    fn what_polysmelt_reads_is_a_model_or_a_clip() {
        for ext in READS.iter().filter(|e| !matches!(**e, "kmz" | "dxf")) {
            let kind = hoard_core::AssetKind::from_ext(ext);
            assert!(
                matches!(kind, hoard_core::AssetKind::Model | hoard_core::AssetKind::Animation),
                "{ext} is filed as {kind:?}"
            );
        }
    }

    /// A 3MF's facts say which program wrote it.
    #[test]
    fn facts_name_the_program_that_wrote_the_model() {
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cube.3mf");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("_rels/.rels", options).unwrap();
        zip.write_all(br#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Target="/3D/3dmodel.model" Id="rel-1" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>"#).unwrap();
        zip.start_file("3D/3dmodel.model", options).unwrap();
        zip.write_all(br#"<?xml version="1.0" encoding="UTF-8"?><model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02"><metadata name="Application">BambuStudio-01.10.00.00</metadata><resources><object id="1" type="model"><mesh><vertices><vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/></vertices><triangles><triangle v1="0" v2="1" v3="2"/></triangles></mesh></object></resources><build><item objectid="1"/></build></model>"#).unwrap();
        zip.finish().unwrap();
        // Each way a model is read: for its facts alone, for its mesh, and for its mesh and rig as analysis does.
        let read = [
            facts(&path, "3mf", dir.path()).unwrap(),
            load(&path, "3mf", dir.path()).unwrap().1,
            load_rigged(&path, "3mf", dir.path()).unwrap().facts,
        ];
        for facts in read {
            assert_eq!(facts.get("application"), Some(&Value::from("BambuStudio-01.10.00.00")), "{facts:?}");
        }
    }

    /// A one-mesh glTF whose position accessor is `accessor` and whose nodes are `nodes`, the mesh being 0.
    fn sized(nodes: Value, accessor: Value) -> Map<String, Value> {
        let mut doc = Map::new();
        doc.insert("nodes".into(), nodes);
        doc.insert("meshes".into(), serde_json::json!([{ "primitives": [{ "attributes": { "POSITION": 0 } }] }]));
        doc.insert("accessors".into(), Value::Array(vec![accessor]));
        doc
    }

    /// A unit cube's position accessor, centered on the origin.
    fn unit_cube() -> Value {
        serde_json::json!({ "componentType": 5126, "count": 8, "type": "VEC3", "min": [-0.5, -0.5, -0.5], "max": [0.5, 0.5, 0.5] })
    }

    /// A node's scale sizes what it draws and its translation moves it without changing its size, whether given apart
    /// or as a matrix.
    #[test]
    fn a_models_size_takes_its_nodes_translation_and_scale() {
        let trs = sized(serde_json::json!([{ "mesh": 0, "translation": [5, -3, 2], "scale": [2, 3, 4] }]), unit_cube());
        assert_eq!(dimensions(&trs), Some([2.0, 3.0, 4.0]));
        let matrix = sized(
            serde_json::json!([{ "mesh": 0, "matrix": [2, 0, 0, 0, 0, 3, 0, 0, 0, 0, 4, 0, 5, -3, 2, 1] }]),
            unit_cube(),
        );
        assert_eq!(dimensions(&matrix), Some([2.0, 3.0, 4.0]));
    }

    /// A nested node is placed by its parents' transforms as well as its own, and every mesh the scene draws counts:
    /// here a 1 × 2 × 3 box turned a quarter about Y under a parent scaled by 2, beside a unit cube moved 10 m along X.
    #[test]
    fn a_nested_node_is_measured_where_its_parents_put_it() {
        let half = std::f64::consts::FRAC_1_SQRT_2;
        let doc = serde_json::json!({
            "scene": 0,
            "scenes": [{ "nodes": [0, 2] }],
            "nodes": [
                { "scale": [2, 2, 2], "children": [1] },
                { "mesh": 0, "rotation": [0, half, 0, half] },
                { "mesh": 1, "translation": [10, 0, 0] },
                // Not in the scene: it isn't drawn.
                { "mesh": 1, "translation": [0, 100, 0] },
            ],
            "meshes": [
                { "primitives": [{ "attributes": { "POSITION": 0 } }] },
                { "primitives": [{ "attributes": { "POSITION": 1 } }] },
            ],
            "accessors": [
                { "componentType": 5126, "count": 8, "type": "VEC3", "min": [0, 0, 0], "max": [1, 2, 3] },
                unit_cube(),
            ],
        });
        // The box spans x 0..6 (its depth, doubled), y 0..4 and z -2..0; the cube x 9.5..10.5, y and z -0.5..0.5.
        assert_eq!(dimensions(doc.as_object().unwrap()), Some([10.5, 4.5, 2.5]));
    }

    /// A quantized model's integer bounds stand for what they're scaled to: a normalized accessor's to 0..1 or -1..1,
    /// which its node then sizes, and a plain integer accessor's as they are.
    #[test]
    fn quantized_positions_are_measured_as_the_numbers_they_stand_for() {
        let normalized = serde_json::json!({
            "componentType": 5123, "normalized": true, "count": 8, "type": "VEC3",
            "min": [0, 0, 0], "max": [65535, 32767.5, 0],
        });
        let doc = sized(serde_json::json!([{ "mesh": 0, "scale": [2, 2, 2] }]), normalized);
        assert_eq!(dimensions(&doc), Some([2.0, 1.0, 0.0]));
        let signed = serde_json::json!({
            "componentType": 5120, "normalized": true, "count": 8, "type": "VEC3",
            "min": [-128, -127, 0], "max": [127, 127, 127],
        });
        assert_eq!(dimensions(&sized(serde_json::json!([{ "mesh": 0 }]), signed)), Some([2.0, 2.0, 1.0]));
        let plain = serde_json::json!({
            "componentType": 5122, "count": 8, "type": "VEC3", "min": [-10, 0, 0], "max": [10, 5, 1],
        });
        let doc = sized(serde_json::json!([{ "mesh": 0, "scale": [0.01, 0.01, 0.01] }]), plain);
        assert_eq!(dimensions(&doc), Some([0.2, 0.05, 0.01]));
    }

    /// A document that draws nothing, or whose bounds aren't there, has no size.
    #[test]
    fn a_model_without_meshes_has_no_size() {
        let empty = serde_json::json!({ "asset": { "version": "2.0" } });
        assert_eq!(dimensions(empty.as_object().unwrap()), None);
        let bones = serde_json::json!({ "scenes": [{ "nodes": [0] }], "nodes": [{ "children": [1] }, {}] });
        assert_eq!(dimensions(bones.as_object().unwrap()), None);
        let unbounded = serde_json::json!({ "componentType": 5126, "count": 8, "type": "VEC3" });
        assert_eq!(dimensions(&sized(serde_json::json!([{ "mesh": 0 }]), unbounded)), None);
    }

    /// The size reaches the facts each way a model is read: a glTF counted from its JSON, and a model polysmelt
    /// builds (an OBJ here), whose positions it gives bounds of its own.
    #[test]
    fn facts_carry_the_models_size() {
        let dir = tempfile::tempdir().unwrap();
        let floats: [f32; 9] = [0., 0., 0., 1., 0., 0., 0., 2., 0.];
        let bin: Vec<u8> = floats.iter().flat_map(|f| f.to_le_bytes()).collect();
        std::fs::write(dir.path().join("t.bin"), &bin).unwrap();
        let gltf = serde_json::json!({
            "asset": { "version": "2.0" },
            "scene": 0,
            "scenes": [{ "nodes": [0] }],
            "nodes": [{ "mesh": 0, "scale": [3, 3, 3] }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "buffers": [{ "byteLength": bin.len(), "uri": "t.bin" }],
            "bufferViews": [{ "buffer": 0, "byteOffset": 0, "byteLength": 36 }],
            "accessors": [
                { "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [1, 2, 0] },
            ],
        });
        let path = dir.path().join("t.gltf");
        std::fs::write(&path, gltf.to_string()).unwrap();
        let read = facts(&path, "gltf", dir.path()).unwrap();
        assert_eq!(read.get("dimensions"), Some(&serde_json::json!([3.0, 6.0, 0.0])), "{read:?}");

        let obj = dir.path().join("t.obj");
        std::fs::write(&obj, "v 0 0 0\nv 1 0 0\nv 0 2 0.5\nf 1 2 3\n").unwrap();
        for read in [facts(&obj, "obj", dir.path()).unwrap(), load_rigged(&obj, "obj", dir.path()).unwrap().facts] {
            assert_eq!(read.get("dimensions"), Some(&serde_json::json!([1.0, 2.0, 0.5])), "{read:?}");
        }
    }

    #[test]
    fn clip_only_keeps_the_skeleton_and_clips() {
        let dir = tempfile::tempdir().unwrap();
        // A triangle, two keyframe times, two turns.
        let floats: [f32; 19] = [0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 1., 0., 0., 0., 1., 0., 0.38, 0., 0.92];
        let bin: Vec<u8> = floats.iter().flat_map(|f| f.to_le_bytes()).collect();
        std::fs::write(dir.path().join("m.bin"), &bin).unwrap();
        let gltf = serde_json::json!({
            "asset": { "version": "2.0" },
            "scene": 0,
            "scenes": [{ "nodes": [0] }],
            "nodes": [{ "name": "Hips", "children": [1] }, { "name": "Body", "mesh": 0 }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "buffers": [{ "byteLength": bin.len(), "uri": "m.bin" }],
            "bufferViews": [
                { "buffer": 0, "byteOffset": 0, "byteLength": 36 },
                { "buffer": 0, "byteOffset": 36, "byteLength": 8 },
                { "buffer": 0, "byteOffset": 44, "byteLength": 32 },
            ],
            "accessors": [
                { "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0] },
                { "bufferView": 1, "componentType": 5126, "count": 2, "type": "SCALAR", "min": [0], "max": [1] },
                { "bufferView": 2, "componentType": 5126, "count": 2, "type": "VEC4" },
            ],
            "animations": [{
                "name": "Run",
                "samplers": [{ "input": 1, "output": 2 }],
                "channels": [{ "sampler": 0, "target": { "node": 0, "path": "rotation" } }],
            }],
        });
        let path = dir.path().join("run.gltf");
        std::fs::write(&path, gltf.to_string()).unwrap();
        let glb = clip_glb(&path, "gltf", dir.path()).unwrap();
        let (json, bin) = crate::formats::read_glb(&glb).unwrap();
        assert!(
            json.get("meshes").is_none() && json["nodes"].as_array().unwrap().iter().all(|n| n.get("mesh").is_none())
        );
        assert_eq!(json["accessors"].as_array().unwrap().len(), 2, "only what the clip reads");
        assert_eq!(json["animations"][0]["samplers"][0], serde_json::json!({ "input": 0, "output": 1 }));
        assert!(bin.len() < 48, "the triangle's bytes are gone: {}", bin.len());
    }

    /// A file of many takes keeps each one's keys in views of their own: a take keeps only its clip's views, or each
    /// carries the whole file.
    #[test]
    fn a_take_keeps_only_the_buffer_views_its_clip_reads() {
        let mut json = serde_json::json!({
            "nodes": [{ "name": "Hips", "mesh": 0 }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "bufferViews": [
                { "buffer": 0, "byteOffset": 0, "byteLength": 36 },
                { "buffer": 0, "byteOffset": 36, "byteLength": 1000 },
                { "buffer": 0, "byteOffset": 1036, "byteLength": 8 },
                { "buffer": 0, "byteOffset": 1044, "byteLength": 32 },
            ],
            "accessors": [
                { "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3" },
                { "bufferView": 2, "componentType": 5126, "count": 2, "type": "SCALAR" },
                { "bufferView": 3, "componentType": 5126, "count": 2, "type": "VEC4",
                  "sparse": { "count": 1, "indices": { "bufferView": 1, "componentType": 5125 },
                              "values": { "bufferView": 3 } } },
            ],
            "animations": [{ "samplers": [{ "input": 1, "output": 2 }], "channels": [] }],
        });
        strip_to_clips(json.as_object_mut().unwrap()).unwrap();
        let views: Vec<u64> =
            json["bufferViews"].as_array().unwrap().iter().map(|v| v["byteOffset"].as_u64().unwrap()).collect();
        assert_eq!(views, [1036, 1044, 36], "the mesh's view is gone, the rest renumbered in the order read");
        assert_eq!(json["accessors"][0]["bufferView"], 0);
        assert_eq!(json["accessors"][1]["bufferView"], 1);
        assert_eq!(json["accessors"][1]["sparse"]["indices"]["bufferView"], 2);
        assert_eq!(json["accessors"][1]["sparse"]["values"]["bufferView"], 1);
    }

    #[test]
    fn textures_polysmelt_wont_embed_are_converted_to_png() {
        let dir = tempfile::tempdir().unwrap();
        let obj = dir.path().join("rock.obj");
        std::fs::write(
            &obj,
            "mtllib rock.mtl\nv 0 0 0\nv 1 0 0\nv 1 1 0\nvt 0 0\nvt 1 0\nvt 1 1\nusemtl Rock\nf 1/1 2/2 3/3\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("rock.mtl"), "newmtl Rock\nKd 1 1 1\nmap_Kd rock.tga\n").unwrap();
        image::RgbaImage::from_pixel(4, 4, image::Rgba([200, 40, 30, 255]))
            .save_with_format(dir.path().join("rock.tga"), image::ImageFormat::Tga)
            .unwrap();
        let (Some(mesh), facts) = load(&obj, "obj", dir.path()).unwrap() else { panic!("no mesh") };
        assert_eq!(facts["triangles"], 1);
        assert_eq!(mesh.images.len(), 1);
        assert_eq!(mesh.images[0].mime, "image/png");
        assert_eq!(mesh.materials[0].color_image, Some(0));
        assert!(mesh.to_glb().unwrap().starts_with(b"glTF"));
    }

    #[test]
    fn turning_puts_each_scenes_roots_under_one_turned_node() {
        let mut gltf = serde_json::json!({
            "scenes": [{ "nodes": [0, 1] }, { "nodes": [] }],
            "nodes": [{ "mesh": 0 }, { "mesh": 1 }],
        });
        let map = gltf.as_object_mut().unwrap();
        turn(map, Facing::default());
        assert_eq!(map["scenes"][0]["nodes"], serde_json::json!([0, 1]));
        turn(map, Facing::new(180, 0));
        assert_eq!(map["scenes"][0]["nodes"], serde_json::json!([2]));
        assert_eq!(map["nodes"][2]["children"], serde_json::json!([0, 1]));
        assert_eq!(map["nodes"][2]["rotation"], serde_json::json!([0.0, 1.0, 0.0, 0.0]));
        assert_eq!(map["scenes"][1]["nodes"], serde_json::json!([]));
        assert_eq!(map["nodes"].as_array().unwrap().len(), 3);
        assert_eq!(facing(Facing::new(90, 0), current_facing), Facing::new(90, 0));
        assert!(current_facing().is_upright());
    }

    #[test]
    fn the_viewer_glb_has_web_textures_and_names_the_missing_ones() {
        let dir = tempfile::tempdir().unwrap();
        let obj = dir.path().join("rock.obj");
        std::fs::write(
            &obj,
            "mtllib rock.mtl\nv 0 0 0\nv 1 0 0\nv 1 1 0\nvt 0 0\nvt 1 0\nvt 1 1\nusemtl Rock\nf 1/1 2/2 3/3\n\
             usemtl Moss\nf 3/3 2/2 1/1\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rock.mtl"),
            "newmtl Rock\nKd 1 1 1\nmap_Kd C:\\art\\rock.tga\nnewmtl Moss\nKd 1 1 1\nmap_Kd moss.png\n",
        )
        .unwrap();
        image::RgbaImage::from_pixel(4, 4, image::Rgba([200, 40, 30, 255]))
            .save_with_format(dir.path().join("rock.tga"), image::ImageFormat::Tga)
            .unwrap();
        let (json, _) = crate::formats::read_glb(&view_glb(&obj, "obj", dir.path()).unwrap()).unwrap();
        assert_eq!(json["images"][0]["mimeType"], "image/jpeg");
        assert_eq!(json["asset"]["extras"]["missing_textures"], serde_json::json!(["moss.png"]));
    }

    /// A file of clips and no mesh reaches the viewer, which plays it on a character; a file of nothing doesn't.
    #[test]
    fn the_viewer_gets_clips_without_a_mesh() {
        let dir = tempfile::tempdir().unwrap();
        let clip = dir.path().join("run.gltf");
        // Two key times, and a translation at each.
        let data = "data:application/octet-stream;base64,AAAAAAAAgD8AAAAAAAAAAAAAAAAAAAAAAACAPwAAAAA=";
        let doc = |animations: &str| {
            format!(
                r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"name":"Root"}}],
                "buffers":[{{"byteLength":32,"uri":"{data}"}}],
                "bufferViews":[{{"buffer":0,"byteLength":8}},{{"buffer":0,"byteOffset":8,"byteLength":24}}],
                "accessors":[{{"bufferView":0,"componentType":5126,"count":2,"type":"SCALAR","min":[0],"max":[1]}},
                {{"bufferView":1,"componentType":5126,"count":2,"type":"VEC3"}}],"animations":{animations}}}"#
            )
        };
        let run = r#"[{"name":"Run","samplers":[{"input":0,"output":1}],
            "channels":[{"sampler":0,"target":{"node":0,"path":"translation"}}]}]"#;
        std::fs::write(&clip, doc(run)).unwrap();
        let (json, _) = crate::formats::read_glb(&view_glb(&clip, "gltf", dir.path()).unwrap()).unwrap();
        assert_eq!(json["animations"][0]["name"], "Run");
        std::fs::write(&clip, doc("[]")).unwrap();
        assert!(view_glb(&clip, "gltf", dir.path()).is_err());
    }

    /// A cube in ASCII FBX with two materials, `Paint` on two faces and `Steel` on the rest.
    pub(crate) const TWO_MATERIAL_FBX: &str = r#"; FBX 7.5.0 project file
FBXHeaderExtension:  {
	FBXHeaderVersion: 1003
	FBXVersion: 7400
}
Objects:  {
	Geometry: 1, "Geometry::Cube", "Mesh" {
		Vertices: *24 {
			a: 0,0,0,100,0,0,0,100,0,100,100,0,0,0,100,100,0,100,0,100,100,100,100,100
		}
		PolygonVertexIndex: *24 {
			a: 0,2,3,-2,4,5,7,-7,0,1,5,-5,2,6,7,-4,0,4,6,-3,1,3,7,-6
		}
		LayerElementMaterial: 0 {
			Version: 101
			Name: ""
			MappingInformationType: "ByPolygon"
			ReferenceInformationType: "IndexToDirect"
			Materials: *6 {
				a: 0,0,1,1,1,1
			}
		}
		Layer: 0 {
			Version: 100
			LayerElement:  {
				Type: "LayerElementMaterial"
				TypedIndex: 0
			}
		}
	}
	Model: 10, "Model::Cube", "Mesh" {
		Version: 232
	}
	Material: 20, "Material::Paint", "" {
		Version: 102
		ShadingModel: "lambert"
	}
	Material: 21, "Material::Steel", "" {
		Version: 102
		ShadingModel: "lambert"
	}
}
Connections:  {
	C: "OO", 10, 0
	C: "OO", 1, 10
	C: "OO", 20, 10
	C: "OO", 21, 10
}
"#;

    #[test]
    fn a_model_too_big_to_read_is_refused_before_reading() {
        let dir = tempfile::tempdir().unwrap();
        let big = dir.path().join("all_animations.fbx");
        std::fs::File::create(&big).unwrap().set_len(MAX_MODEL_BYTES + 1).unwrap();
        let error = load(&big, "fbx", dir.path()).unwrap_err().to_string();
        assert!(error.contains("too big to read"), "{error}");
    }

    #[test]
    fn an_fbxs_material_names() {
        let dir = tempfile::tempdir().unwrap();
        let fbx = dir.path().join("crate.fbx");
        std::fs::write(&fbx, TWO_MATERIAL_FBX).unwrap();
        assert_eq!(material_names(&fbx, "fbx").unwrap(), ["Paint", "Steel"]);
        let (Some(mesh), _) = load(&fbx, "fbx", dir.path()).unwrap() else { panic!("no mesh") };
        let names: Vec<&str> = mesh.materials.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["Paint", "Steel"], "the mesh's materials keep the names the slots are matched by");
    }

    #[test]
    fn materials_with_neither_a_texture_nor_a_color_are_bare() {
        let dir = tempfile::tempdir().unwrap();
        let obj = dir.path().join("girl.obj");
        let face = "v 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0 0\nusemtl Hair\nf 1/1 2/1 3/1\nusemtl Red\nf 1/1 2/1 3/1\n\
                    usemtl Body\nf 1/1 2/1 3/1\nusemtl Lost\nf 1/1 2/1 3/1\n";
        std::fs::write(&obj, format!("mtllib girl.mtl\n{face}")).unwrap();
        let mtl = "newmtl Hair\nKd 0.8 0.8 0.8\nnewmtl Red\nKd 1 0 0\nnewmtl Body\nKd 1 1 1\nmap_Kd C:\\art\\skin.psd\n\
                   newmtl Lost\nKd 1 1 1\nmap_Kd lost.png\n";
        std::fs::write(dir.path().join("girl.mtl"), mtl).unwrap();
        // The pack has the skin, in another format, and not the lost one.
        let has = |name: &str| name.starts_with("skin.");
        assert_eq!(bare_materials(&obj, "obj", &has).unwrap(), ["Hair", "Lost"]);
        let glb = dir.path().join("girl.glb");
        let prim = |material| polysmelt::mesh::Prim {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0]; 3],
            uvs: vec![[0.0, 0.0]; 3],
            indices: vec![0, 1, 2],
            material,
            ..polysmelt::mesh::Prim::default()
        };
        let mut mesh = Mesh {
            prims: vec![prim(0), prim(1)],
            materials: vec![
                Material::plain("table", [0.8, 0.8, 0.8, 1.0]),
                Material::plain("rug", [0.9, 0.2, 0.1, 1.0]),
            ],
            images: Vec::new(),
            skeleton: Vec::new(),
        };
        std::fs::write(&glb, mesh.to_glb().unwrap()).unwrap();
        assert_eq!(bare_materials(&glb, "glb", &has).unwrap(), ["table"]);
        // Painted through its vertices, the white table has a look of its own: no texture is guessed for it. A white
        // or black color layer (an exporter's empty one) says nothing of how it looks.
        for (color, bare) in [([0.6, 0.3, 0.1, 1.0], false), ([1.0; 4], true), ([0.0, 0.0, 0.0, 1.0], true)] {
            let mut painted = mesh.clone();
            painted.prims[0].colors = vec![color; 3];
            std::fs::write(&glb, painted.to_glb().unwrap()).unwrap();
            let want: &[&str] = if bare { &["table"] } else { &[] };
            assert_eq!(bare_materials(&glb, "glb", &has).unwrap(), want, "{color:?}");
        }
        std::fs::write(&glb, mesh.to_glb().unwrap()).unwrap();
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbaImage::new(1, 1).write_to(&mut png, image::ImageFormat::Png).unwrap();
        mesh.images.push(Image { bytes: png.into_inner().into(), mime: "image/png" });
        mesh.materials[1].color_image = Some(0);
        std::fs::write(&glb, mesh.to_glb().unwrap()).unwrap();
        assert_eq!(bare_materials(&glb, "glb", &has).unwrap(), [""; 0], "one is textured, so the other is plain");
    }

    /// A SketchUp model is read like the formats polysmelt reads: facts, a mesh with its texture, the viewer's GLB
    /// and the download's.
    #[test]
    fn a_sketchup_model_reads_like_any_other() {
        let dir = tempfile::tempdir().unwrap();
        let skp = dir.path().join("box.skp");
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/legacy_v3_textured.skp");
        std::fs::copy(fixture, &skp).unwrap();
        assert!(reads("skp") && rebuilt_as_glb("skp"));
        let facts = facts(&skp, "skp", dir.path()).unwrap();
        assert!(facts["triangles"].as_u64().unwrap() > 0, "{facts:?}");
        let (Some(mesh), _) = load(&skp, "skp", dir.path()).unwrap() else { panic!("no mesh") };
        assert_eq!(mesh.images.len(), 1, "its texture is inside it");
        assert!(view_glb(&skp, "skp", dir.path()).unwrap().starts_with(b"glTF"));
        let (glb, _) = glb(&skp, "skp", dir.path()).unwrap();
        let (json, _) = crate::formats::read_glb(&glb).unwrap();
        assert_eq!(json["images"].as_array().map(Vec::len), Some(1));
    }

    /// A Fab download's folder ends in its listing's id in brackets, which is how USD writes a file inside a `.usdz`:
    /// the package was looked for at what comes before the first bracket.
    #[test]
    fn a_usd_model_in_a_folder_with_brackets_is_read() {
        use std::io::Write as _;
        const QUAD: &str = r#"#usda 1.0
(
    defaultPrim = "Quad"
)
def Mesh "Quad" (prepend apiSchemas = ["MaterialBindingAPI"])
{
    point3f[] points = [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)]
    int[] faceVertexCounts = [4]
    int[] faceVertexIndices = [0, 1, 2, 3]
    uniform token subdivisionScheme = "none"
    texCoord2f[] primvars:st = [(0, 0), (1, 0), (1, 1), (0, 1)] (interpolation = "faceVarying")
    rel material:binding = </Quad/Red>
    def Material "Red"
    {
        token outputs:surface.connect = </Quad/Red/Surface.outputs:surface>
        def Shader "Surface"
        {
            uniform token info:id = "UsdPreviewSurface"
            color3f inputs:diffuseColor.connect = </Quad/Red/Map.outputs:rgb>
            token outputs:surface
        }
        def Shader "Map"
        {
            uniform token info:id = "UsdUVTexture"
            asset inputs:file = @Textures/red.png@
            float3 outputs:rgb
        }
    }
}
"#;
        // Stands on the layer beside it, and one up a folder.
        const SCENE: &str = "#usda 1.0\n(\n    subLayers = [@./quad.usda@]\n)\n";
        const OUTER: &str = "#usda 1.0\n(\n    subLayers = [@../layers [v2]/quad.usda@]\n)\n";
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(2, 2, image::Rgba([200, 20, 20, 255]))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let png = png.into_inner();
        let mut package = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for (name, bytes) in [("quad.usda", QUAD.as_bytes()), ("Textures/red.png", &png)] {
            package.start_file(name, stored).unwrap();
            package.write_all(bytes).unwrap();
        }
        let package = package.finish().unwrap().into_inner();

        let root = tempfile::tempdir().unwrap();
        for folder in ["plain", "Neko Cat [69bcb07a]", "a [b] c [d]"] {
            let layers = root.path().join(folder).join("layers [v2]");
            let shots = root.path().join(folder).join("shots");
            std::fs::create_dir_all(layers.join("Textures")).unwrap();
            std::fs::create_dir_all(&shots).unwrap();
            std::fs::write(layers.join("quad.usda"), QUAD).unwrap();
            std::fs::write(layers.join("scene.usda"), SCENE).unwrap();
            std::fs::write(layers.join("Textures/red.png"), &png).unwrap();
            std::fs::write(shots.join("outer.usda"), OUTER).unwrap();
            std::fs::write(layers.join("cat [1].usdz"), &package).unwrap();
            for (file, ext) in [
                (layers.join("quad.usda"), "usda"),
                (layers.join("scene.usda"), "usda"),
                (layers.join("cat [1].usdz"), "usdz"),
                (shots.join("outer.usda"), "usda"),
            ] {
                let (mesh, facts) =
                    load(&file, ext, root.path()).unwrap_or_else(|e| panic!("{}: {e:#}", file.display()));
                let mesh = mesh.unwrap_or_else(|| panic!("{}: no mesh", file.display()));
                assert_eq!(facts["triangles"], 2, "{}", file.display());
                assert_eq!(mesh.images.len(), 1, "{}: its texture", file.display());
            }
        }
    }

    #[test]
    fn png_and_jpeg_pass_through() {
        let png = b"\x89PNG\r\n\x1a\nrest".to_vec();
        assert_eq!(image_from_bytes(&png, Path::new("x.png")).unwrap().bytes, png);
        assert!(image_from_bytes(b"not an image", Path::new("x.bin")).is_none());
    }
}
