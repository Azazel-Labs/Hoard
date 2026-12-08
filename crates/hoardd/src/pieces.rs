//! A model file of many separate pieces (a kit: a pack's props side by side, a dumpster with its lids as pieces of
//! their own) has each piece as a model of its own, so each can be found, looked at, measured and downloaded alone.
//! A piece is one of the file's top-level nodes that draws something, looking through a lone wrapper node at the top
//! (the way `hoard_render::measured` counts them). Each is a GLB of just that piece, its meshes, materials and
//! textures, where it stands in the file, kept beside the file as `<file>/<piece>.glb` (so browsing by folder shows a
//! file's pieces inside it), and marked with the file it came from (`piece_of`). The file stays as it is.
//!
//! A file whose pieces are too many to be worth it ([`MAX_PIECES`]: a whole level, say) is left whole, and so is one
//! whose pieces mostly have the names a modeling tool gives a new shape (`Cube.001`, `Cylinder`): that's one thing
//! modeled from parts never grouped, not a kit someone named the pieces of.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

use anyhow::{Context, Result, bail};
use hoard_core::{AssetKind, TagSource};
use rusqlite::{OptionalExtension, params};
use serde_json::{Map, Value, json};

use crate::{AppState, db};

/// An asset that is one piece of a file of many.
pub(crate) const IS_PIECE: &str = "(json_extract(a.meta, '$.piece_of') IS NOT NULL)";

/// The most pieces a file is split into; more, and it's taken for a scene, not a kit.
const MAX_PIECES: usize = 400;

/// What made a piece, for its origin record. Raised with [`REVISION`].
const MADE_BY: &str =
    "hoard pieces r8: one top-level node of the file, its meshes and materials, pointing at the textures it shares";
/// What made a texture a file's pieces share, for its origin record.
const TEXTURE_MADE_BY: &str = "hoard pieces r8: an image the file holds, beside its pieces for them to share";
/// Which cut of [`MADE_BY`] is current: files read before by another are read again. r1 to r6 were cut by builds of
/// Hoard from before pieces were released, some of which drew pieces' thumbnails otherwise than Hoard does now; r7
/// kept a copy of every texture in each piece that used it, where r8 keeps each once beside them, which they share.
const REVISION: u32 = 8;

/// What a file's pieces, or its being whole, were read from: its contents, the cut, and the drawing of models'
/// thumbnails ([`crate::thumbs::drawn`]). A piece has no file of its own in the pack to draw it from again, so the
/// background redraw of models' thumbnails leaves pieces be: a fix to how models are drawn has their file cut again
/// instead, which draws them afresh.
fn stamp(blob: &str) -> String {
    format!("{blob}{}", stamp_suffix())
}

/// What [`stamp`] puts after the file's contents.
fn stamp_suffix() -> String {
    format!("{} d{}", whole_suffix(), crate::thumbs::drawn("model"))
}

/// What [`whole_mark`] puts after the file's contents: the cut, and not the drawing, as there are no pieces to draw.
fn whole_suffix() -> String {
    format!(" r{REVISION}")
}

/// What a file read and found whole is marked with (`pieces_checked`): its contents and the cut that found it so.
fn whole_mark(blob: &str) -> String {
    format!("{blob}{}", whole_suffix())
}

/// What a file that couldn't be read is marked with: it's left whole until its contents change or its pack is read
/// again, rather than read at every start.
fn unread_mark(blob: &str) -> String {
    format!("{} unread", whole_mark(blob))
}

/// Whether `mark` says the file was found whole at contents `blob` by this cut. A mark from before carried the
/// drawing's revision too, as [`stamp`] does.
fn found_whole(mark: Option<&str>, blob: &str) -> bool {
    mark.and_then(|m| m.strip_prefix(&whole_mark(blob))).is_some_and(|rest| rest.is_empty() || rest.starts_with(" d"))
}

/// Whether `mark` says the file at contents `blob` couldn't be read by this cut.
fn found_unread(mark: Option<&str>, blob: &str) -> bool {
    mark == Some(unread_mark(blob).as_str())
}

/// A piece's path: inside its file, as though the file were a folder (`Props/kit.glb/Chair.glb`).
fn piece_path(file: &str, piece: &str) -> String {
    format!("{file}/{}.glb", safe_name(piece))
}

/// A shared texture's path: in the textures folder beside its file's pieces (`Props/kit.glb/textures/Atlas.png`).
fn texture_path(file: &str, texture: &str) -> String {
    format!("{file}/{TEXTURES}/{texture}")
}

/// A piece's name as its path holds it: what a path can't hold made `_`, and trimmed.
fn safe_name(piece: &str) -> String {
    let piece: String =
        piece.chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { '_' } else { c }).collect();
    piece.trim().to_owned()
}

fn list<'a>(doc: &'a Map<String, Value>, key: &str) -> &'a [Value] {
    doc.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn index(v: &Value, key: &str) -> Option<usize> {
    v.get(key).and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok())
}

fn children(nodes: &[Value], n: usize) -> Vec<usize> {
    nodes
        .get(n)
        .and_then(|n| n.get("children"))
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |c| c.iter().filter_map(Value::as_u64).filter_map(|i| usize::try_from(i).ok()).collect())
}

fn draws(nodes: &[Value], n: usize, depth: usize) -> bool {
    depth < 256
        && (nodes.get(n).is_some_and(|v| v.get("mesh").is_some())
            || children(nodes, n).into_iter().any(|c| draws(nodes, c, depth + 1)))
}

/// Whether a glTF document is a kit: whether it has [`pieces`].
fn is_kit(doc: &Map<String, Value>) -> bool {
    !pieces(doc).1.is_empty()
}

/// The pieces of a GLB, named as `hoard_render::measured` names them (a name twice gets a number): the wrapper nodes
/// above them and each piece's top node. None for a file of fewer than two, or more than [`MAX_PIECES`], and none for
/// a file with a skin: a character's body, hair and eyes are one thing, posed by one skeleton, not a kit.
fn pieces(doc: &Map<String, Value>) -> (Vec<usize>, Vec<(String, usize)>) {
    let nodes = list(doc, "nodes");
    if !list(doc, "skins").is_empty() {
        return (Vec::new(), Vec::new());
    }
    let scene = doc.get("scene").and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok()).unwrap_or(0);
    let mut top: Vec<usize> = list(doc, "scenes")
        .get(scene)
        .and_then(|s| s.get("nodes"))
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |n| {
            n.iter().filter_map(Value::as_u64).filter_map(|i| usize::try_from(i).ok()).collect()
        });
    let mut wrappers = Vec::new();
    while let [only] = top.as_slice()
        && nodes.get(*only).is_some_and(|n| n.get("mesh").is_none())
        && !children(nodes, *only).is_empty()
        && wrappers.len() < 64
    {
        wrappers.push(*only);
        top = children(nodes, *only);
    }
    top.retain(|&n| draws(nodes, n, 0));
    if top.len() < 2 || top.len() > MAX_PIECES {
        return (wrappers, Vec::new());
    }
    let generic = top.iter().filter(|&&n| nodes[n].get("name").and_then(Value::as_str).is_none_or(is_default_name));
    if generic.count() * 2 > top.len() {
        return (wrappers, Vec::new());
    }
    let mut seen: HashSet<String> = HashSet::new();
    let named = top
        .iter()
        .enumerate()
        .map(|(at, &n)| {
            let node = &nodes[n];
            let mesh_name = index(node, "mesh").and_then(|m| list(doc, "meshes").get(m)?.get("name")?.as_str());
            let name = node
                .get("name")
                .and_then(Value::as_str)
                .or(mesh_name)
                .map_or_else(|| format!("object {}", at + 1), str::to_owned);
            // A name twice gets a number, and so do names that only differ by what a path can't hold (`a/b`, `a_b`),
            // which would otherwise be the same piece's path.
            let mut named = name.clone();
            let mut k = 1;
            while !seen.insert(safe_name(&named).to_lowercase()) {
                k += 1;
                named = format!("{name} {k}");
            }
            (named, n)
        })
        .collect();
    (wrappers, named)
}

/// Whether a node's name is one a modeling tool gives a new shape or object (`Cube.003`, `pCylinder1`, `Object_12`,
/// `mesh 2`), not one a person chose.
fn is_default_name(name: &str) -> bool {
    const DEFAULTS: &[&str] = &[
        "cube",
        "cylinder",
        "sphere",
        "uvsphere",
        "icosphere",
        "plane",
        "circle",
        "cone",
        "torus",
        "mesh",
        "object",
        "node",
        "box",
        "group",
        "geometry",
        "default",
        "polysurface",
        "pcube",
        "pcylinder",
        "psphere",
        "pplane",
        "ptorus",
        "pcone",
        "primitive",
        "shape",
    ];
    let lower = name.trim().to_ascii_lowercase();
    let stem = lower.trim_end_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '_' | '-' | ' '));
    stem.is_empty() || DEFAULTS.contains(&stem)
}

/// Each piece of a GLB (see the module's docs) as a GLB of its own, with its name, and the textures they share as
/// files beside them (a kit's one atlas is kept once, not in every piece). None for a file that isn't a kit.
pub(crate) fn split(glb: &[u8]) -> Result<Split> {
    let (json, bin) = crate::formats::read_glb(glb)?;
    let doc = json.as_object().context("glTF JSON is not an object")?;
    let (wrappers, named) = pieces(doc);
    if named.is_empty() {
        return Ok(Split::default());
    }
    if list(doc, "buffers").iter().any(|b| b.get("uri").is_some())
        || list(doc, "bufferViews").iter().any(|v| index(v, "buffer").unwrap_or(0) != 0)
    {
        bail!("its data is in more than one buffer");
    }
    let (shared, textures) = shareable(doc, &bin);
    let mut drawn = HashSet::new();
    let mut pieces = Vec::with_capacity(named.len());
    for (name, top) in named {
        let (glb, uses) = subset(doc, &bin, &wrappers, top, &shared)?;
        drawn.extend(uses.iter().cloned());
        pieces.push(Cut { name, glb, textures: uses });
    }
    // Only what some piece uses: an image of the file that no piece draws (a thumbnail it carries) isn't kept.
    let textures = textures.into_iter().filter(|t| drawn.contains(&t.file)).collect();
    Ok(Split { pieces, textures })
}

/// Which items of one of the document's lists are kept, in their old order, and where each old one went.
#[derive(Default)]
struct Kept {
    old: Vec<usize>,
    new: BTreeMap<usize, usize>,
}

impl Kept {
    fn from(set: &HashSet<usize>) -> Self {
        let mut old: Vec<usize> = set.iter().copied().collect();
        old.sort_unstable();
        let new = old.iter().enumerate().map(|(n, &o)| (o, n)).collect();
        Self { old, new }
    }
    /// `v[key]`, an index into this list, pointed at where it went (or removed when it went).
    fn remap(&self, v: &mut Value, key: &str) {
        let Some(o) = v.as_object_mut() else { return };
        let Some(i) = o.get(key).and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok()) else { return };
        if let Some(&n) = self.new.get(&i) {
            o.insert(key.into(), n.into());
        } else {
            o.remove(key);
        }
    }
    fn take(&self, all: &[Value]) -> Vec<Value> {
        self.old.iter().map(|&i| all.get(i).cloned().unwrap_or(Value::Null)).collect()
    }
}

/// The texture indexes a material uses: every `index` in an object whose key ends in `Texture` (`baseColorTexture`,
/// `normalTexture`, and the extensions' own: `clearcoatTexture`…).
fn texture_refs(v: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    match v {
        Value::Object(o) => {
            for (k, v) in o.iter_mut() {
                if k.ends_with("Texture") && v.get("index").is_some() {
                    f(v);
                }
                texture_refs(v, f);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|v| texture_refs(v, f)),
        _ => {}
    }
}

/// The GLB of one piece: the wrappers above it with only it below them, its nodes, and only what they use, pointing
/// at the `shared` images (by their index in the file) as files in [`TEXTURES`]. With the shared files it uses.
#[expect(clippy::too_many_lines, reason = "each of glTF's lists in turn: what's kept, then where each index went")]
fn subset(
    doc: &Map<String, Value>,
    bin: &[u8],
    wrappers: &[usize],
    top: usize,
    shared: &HashMap<usize, String>,
) -> Result<(Vec<u8>, Vec<String>)> {
    let nodes = list(doc, "nodes");
    let mut node_set: HashSet<usize> = wrappers.iter().copied().collect();
    let mut stack = vec![top];
    while let Some(n) = stack.pop() {
        if n < nodes.len() && node_set.insert(n) {
            stack.extend(children(nodes, n));
        }
    }
    // A skin's joints are kept with it, wherever they hang.
    let skins_used: HashSet<usize> = node_set.iter().filter_map(|&n| index(&nodes[n], "skin")).collect();
    for &s in &skins_used {
        if let Some(skin) = list(doc, "skins").get(s) {
            for j in skin.get("joints").and_then(Value::as_array).into_iter().flatten() {
                if let Some(j) = j.as_u64().and_then(|j| usize::try_from(j).ok()).filter(|&j| j < nodes.len()) {
                    node_set.insert(j);
                }
            }
        }
    }
    let node_k = Kept::from(&node_set);
    let mesh_k = Kept::from(&node_set.iter().filter_map(|&n| index(&nodes[n], "mesh")).collect());
    let skin_k = Kept::from(&skins_used);
    let camera_k = Kept::from(&node_set.iter().filter_map(|&n| index(&nodes[n], "camera")).collect());

    let mut materials = HashSet::new();
    let mut accessors = HashSet::new();
    for &m in &mesh_k.old {
        for p in
            list(doc, "meshes").get(m).and_then(|m| m.get("primitives")).and_then(Value::as_array).into_iter().flatten()
        {
            materials.extend(index(p, "material"));
            accessors.extend(index(p, "indices"));
            let mut sets: Vec<&Value> = p.get("attributes").into_iter().collect();
            sets.extend(p.get("targets").and_then(Value::as_array).into_iter().flatten());
            for set in sets {
                accessors
                    .extend(set.as_object().into_iter().flatten().filter_map(|(_, a)| a.as_u64()).map(|a| a as usize));
            }
        }
    }
    for &s in &skin_k.old {
        accessors.extend(list(doc, "skins").get(s).and_then(|s| index(s, "inverseBindMatrices")));
    }
    // A node drawn many times over (`EXT_mesh_gpu_instancing`) keeps where each copy goes.
    for &n in &node_set {
        accessors
            .extend(instancing(&nodes[n]).into_iter().flatten().filter_map(|(_, a)| a.as_u64()).map(|a| a as usize));
    }
    // Clips go with the piece where they move its nodes, and only those channels.
    let mut animations: Vec<Value> = Vec::new();
    for anim in list(doc, "animations") {
        let mut anim = anim.clone();
        let channels: Vec<Value> = anim
            .get("channels")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|c| c.get("target").and_then(|t| index(t, "node")).is_some_and(|n| node_set.contains(&n)))
            .cloned()
            .collect();
        if channels.is_empty() {
            continue;
        }
        let used: HashSet<usize> = channels.iter().filter_map(|c| index(c, "sampler")).collect();
        let sampler_k = Kept::from(&used);
        let samplers = sampler_k.take(anim.get("samplers").and_then(Value::as_array).map_or(&[], Vec::as_slice));
        for s in &samplers {
            accessors.extend(index(s, "input"));
            accessors.extend(index(s, "output"));
        }
        let mut channels = channels;
        for c in &mut channels {
            sampler_k.remap(c, "sampler");
        }
        anim["channels"] = Value::Array(channels);
        anim["samplers"] = Value::Array(samplers);
        animations.push(anim);
    }

    let material_k = Kept::from(&materials);
    let mut textures = HashSet::new();
    let mut kept_materials = material_k.take(list(doc, "materials"));
    for m in &mut kept_materials {
        texture_refs(m, &mut |t| textures.extend(index(t, "index")));
    }
    let texture_k = Kept::from(&textures);
    let mut images = HashSet::new();
    let mut samplers = HashSet::new();
    let mut kept_textures = texture_k.take(list(doc, "textures"));
    for t in &kept_textures {
        images.extend(index(t, "source"));
        samplers.extend(index(t, "sampler"));
        for e in t.get("extensions").and_then(Value::as_object).into_iter().flatten().map(|(_, e)| e) {
            images.extend(index(e, "source"));
        }
    }
    let image_k = Kept::from(&images);
    let sampler_k = Kept::from(&samplers);
    let accessor_k = Kept::from(&accessors);
    let mut kept_accessors = accessor_k.take(list(doc, "accessors"));
    let mut kept_images = image_k.take(list(doc, "images"));
    // An image the file's pieces share is a file beside them, which the piece points at, rather than a copy in it.
    let mut uses = Vec::new();
    for (image, &old) in kept_images.iter_mut().zip(&image_k.old) {
        if let (Some(file), Some(o)) = (shared.get(&old), image.as_object_mut()) {
            o.remove("bufferView");
            o.remove("mimeType");
            o.insert("uri".into(), format!("{TEXTURES}/{}", uri_encode(file)).into());
            uses.push(file.clone());
        }
    }
    let mut views = HashSet::new();
    for a in &kept_accessors {
        views.extend(index(a, "bufferView"));
        if let Some(sparse) = a.get("sparse") {
            views.extend(sparse.get("indices").and_then(|i| index(i, "bufferView")));
            views.extend(sparse.get("values").and_then(|v| index(v, "bufferView")));
        }
    }
    views.extend(kept_images.iter().filter_map(|i| index(i, "bufferView")));
    let view_k = Kept::from(&views);

    // The binary chunk again, with only the kept views' bytes.
    let mut out_bin = Vec::new();
    let mut kept_views = view_k.take(list(doc, "bufferViews"));
    for v in &mut kept_views {
        let start = index(v, "byteOffset").unwrap_or(0);
        let len = index(v, "byteLength").context("a buffer view has no length")?;
        let bytes = bin.get(start..start + len).context("a buffer view runs past the data")?;
        out_bin.resize(out_bin.len().next_multiple_of(4), 0);
        v["byteOffset"] = out_bin.len().into();
        v["buffer"] = 0.into();
        out_bin.extend_from_slice(bytes);
    }

    // Every index pointed at where its item went.
    let mut kept_nodes = node_k.take(nodes);
    for n in &mut kept_nodes {
        mesh_k.remap(n, "mesh");
        skin_k.remap(n, "skin");
        camera_k.remap(n, "camera");
        if let Some(e) = n.get_mut("extensions").and_then(Value::as_object_mut) {
            // Levels of detail name nodes of the whole file, which the piece may not have: it keeps its own mesh.
            e.remove("MSFT_lod");
            if let Some(attrs) = e
                .get_mut("EXT_mesh_gpu_instancing")
                .and_then(|i| i.get_mut("attributes"))
                .and_then(Value::as_object_mut)
            {
                for a in attrs.values_mut() {
                    remap_value(a, &accessor_k);
                }
            }
        }
        if let Some(c) = n.get_mut("children").and_then(Value::as_array_mut) {
            *c = c
                .iter()
                .filter_map(|c| c.as_u64().and_then(|c| usize::try_from(c).ok()).and_then(|c| node_k.new.get(&c)))
                .map(|&c| c.into())
                .collect();
        }
    }
    let mut kept_meshes = mesh_k.take(list(doc, "meshes"));
    for m in &mut kept_meshes {
        for p in m.get_mut("primitives").and_then(Value::as_array_mut).into_iter().flatten() {
            material_k.remap(p, "material");
            accessor_k.remap(p, "indices");
            if let Some(attrs) = p.get_mut("attributes").and_then(Value::as_object_mut) {
                for a in attrs.values_mut() {
                    remap_value(a, &accessor_k);
                }
            }
            for t in p.get_mut("targets").and_then(Value::as_array_mut).into_iter().flatten() {
                for a in t.as_object_mut().into_iter().flat_map(|t| t.values_mut()) {
                    remap_value(a, &accessor_k);
                }
            }
            // Variants name materials of the whole file.
            if let Some(e) = p.get_mut("extensions").and_then(Value::as_object_mut) {
                e.remove("KHR_materials_variants");
            }
        }
    }
    let mut kept_skins = skin_k.take(list(doc, "skins"));
    for s in &mut kept_skins {
        accessor_k.remap(s, "inverseBindMatrices");
        node_k.remap(s, "skeleton");
        if let Some(j) = s.get_mut("joints").and_then(Value::as_array_mut) {
            for j in j {
                remap_value(j, &node_k);
            }
        }
    }
    for a in &mut animations {
        for c in a.get_mut("channels").and_then(Value::as_array_mut).into_iter().flatten() {
            if let Some(t) = c.get_mut("target") {
                node_k.remap(t, "node");
            }
        }
        for s in a.get_mut("samplers").and_then(Value::as_array_mut).into_iter().flatten() {
            accessor_k.remap(s, "input");
            accessor_k.remap(s, "output");
        }
    }
    for m in &mut kept_materials {
        texture_refs(m, &mut |t| texture_k.remap(t, "index"));
    }
    for t in &mut kept_textures {
        image_k.remap(t, "source");
        sampler_k.remap(t, "sampler");
        for e in t.get_mut("extensions").and_then(Value::as_object_mut).into_iter().flat_map(|e| e.values_mut()) {
            image_k.remap(e, "source");
        }
    }
    for i in &mut kept_images {
        view_k.remap(i, "bufferView");
    }
    for a in &mut kept_accessors {
        view_k.remap(a, "bufferView");
        if let Some(sparse) = a.get_mut("sparse") {
            for part in ["indices", "values"] {
                if let Some(p) = sparse.get_mut(part) {
                    view_k.remap(p, "bufferView");
                }
            }
        }
    }

    let root = wrappers.first().copied().unwrap_or(top);
    let mut out = doc.clone();
    let mut set = |k: &str, v: Vec<Value>| {
        if v.is_empty() {
            out.remove(k);
        } else {
            out.insert(k.into(), Value::Array(v));
        }
    };
    set("nodes", kept_nodes);
    set("meshes", kept_meshes);
    set("skins", kept_skins);
    set("cameras", camera_k.take(list(doc, "cameras")));
    set("materials", kept_materials);
    set("textures", kept_textures);
    set("images", kept_images);
    set("samplers", sampler_k.take(list(doc, "samplers")));
    set("accessors", kept_accessors);
    set("bufferViews", kept_views);
    set("animations", animations);
    let scene_root = node_k.new.get(&root).copied().context("the piece's top node went")?;
    out.insert("scenes".into(), json!([{ "nodes": [scene_root] }]));
    out.insert("scene".into(), 0.into());
    out.insert("buffers".into(), json!([{ "byteLength": out_bin.len() }]));
    Ok((crate::webglb::write_glb(&Value::Object(out), &out_bin)?, uses))
}

/// The folder beside a file's pieces that holds the textures they share: `kit.glb/textures/Atlas.png`.
const TEXTURES: &str = "textures";

/// A file name as a glTF `uri` gives it: percent-encoded but for what a URI leaves as it is.
fn uri_encode(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// The images of a file its pieces can share, each once, with the file name each is shared as: those kept in the
/// file's own data as PNG, JPEG or WebP (what any glTF reader reads as a file of its own). Images alike byte for byte
/// are one file; a name twice gets a number.
fn shareable(doc: &Map<String, Value>, bin: &[u8]) -> (HashMap<usize, String>, Vec<Texture>) {
    let mut by_bytes: HashMap<blake3::Hash, String> = HashMap::new();
    let mut names: HashSet<String> = HashSet::new();
    let mut shared = HashMap::new();
    let mut files = Vec::new();
    for (i, image) in list(doc, "images").iter().enumerate() {
        let ext = match image.get("mimeType").and_then(Value::as_str) {
            Some("image/png") => "png",
            Some("image/jpeg") => "jpg",
            Some("image/webp") => "webp",
            _ => continue,
        };
        let Some(view) = index(image, "bufferView").and_then(|v| list(doc, "bufferViews").get(v)) else { continue };
        let start = index(view, "byteOffset").unwrap_or(0);
        let Some(bytes) = index(view, "byteLength").and_then(|len| bin.get(start..start + len)) else { continue };
        let hash = blake3::hash(bytes);
        if let Some(file) = by_bytes.get(&hash) {
            shared.insert(i, file.clone());
            continue;
        }
        let stem = image
            .get("name")
            .and_then(Value::as_str)
            .map(|n| n.rsplit_once('.').filter(|(_, e)| e.len() <= 4).map_or(n, |(s, _)| s))
            .map(safe_name)
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| format!("texture {}", i + 1));
        let mut file = format!("{stem}.{ext}");
        let mut k = 1;
        while !names.insert(file.to_lowercase()) {
            k += 1;
            file = format!("{stem} {k}.{ext}");
        }
        by_bytes.insert(hash, file.clone());
        shared.insert(i, file.clone());
        files.push(Texture { file, bytes: bytes.to_vec() });
    }
    (shared, files)
}

/// An image a file's pieces share, as a file beside them.
#[derive(Debug, PartialEq)]
pub(crate) struct Texture {
    /// Its name in the textures folder (`Atlas.png`).
    pub(crate) file: String,
    pub(crate) bytes: Vec<u8>,
}

/// One piece cut out of a file: its name, its GLB, and the shared textures it points at (their names in [`TEXTURES`]).
#[derive(Debug, PartialEq)]
pub(crate) struct Cut {
    pub(crate) name: String,
    pub(crate) glb: Vec<u8>,
    pub(crate) textures: Vec<String>,
}

/// A file cut into its pieces, and the textures they share.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Split {
    pub(crate) pieces: Vec<Cut>,
    pub(crate) textures: Vec<Texture>,
}

/// The accessors of a node's `EXT_mesh_gpu_instancing`: where each copy of it goes.
fn instancing(node: &Value) -> Option<&Map<String, Value>> {
    node.get("extensions")?.get("EXT_mesh_gpu_instancing")?.get("attributes")?.as_object()
}

fn remap_value(v: &mut Value, k: &Kept) {
    if let Some(n) = v.as_u64().and_then(|i| usize::try_from(i).ok()).and_then(|i| k.new.get(&i)) {
        *v = (*n).into();
    }
}

/// A file with pieces, as found in the pack.
struct File {
    id: String,
    path: String,
    blob: String,
    ext: String,
    category: Option<String>,
    /// The contents it was last read at and found whole.
    checked: Option<String>,
}

/// A piece already made: its id, blob, the file and the file's contents it was made from.
struct Made {
    id: String,
    blob: String,
    of: String,
    from: String,
}

/// A piece to write, or a texture its file's pieces share.
struct Piece {
    of: String,
    from: String,
    file: String,
    category: Option<String>,
    name: String,
    path: String,
    kind: AssetKind,
    ext: String,
    blob: crate::blobs::StoredBlob,
    meta: Map<String, Value>,
    thumb: Option<crate::blobs::StoredBlob>,
    /// The paths of the shared textures a piece points at.
    textures: Vec<String>,
}

/// A file cut, with what reading each piece and texture found (its facts and its picture).
type Read = (Vec<(Cut, crate::analyze::Analysis)>, Vec<(Texture, crate::analyze::Analysis)>);

/// A pack's models that may hold pieces (by how many top-level nodes the file has), the pieces made already (by path),
/// and the paths of its other assets.
/// A pack's files that may hold pieces, the pieces made already (by path), and the paths of its other assets.
type Found = (Vec<File>, HashMap<String, Made>, HashSet<String>);

fn find(c: &rusqlite::Connection, pack_id: &str) -> Result<Found> {
    // Another format's copy of a file (the FBX beside its GLB) would only make the same pieces again. An archived
    // file is still read, as a file of takes is: its pieces stay with it, to come back when it does.
    let mut stmt = c.prepare(&format!(
        "SELECT a.id, a.path, a.blob_hash, a.category, json_extract(a.meta, '$.pieces_checked'), a.ext FROM assets a
          WHERE a.pack_id = ?1 AND a.kind = 'model' AND NOT {IS_PIECE} AND NOT {take}
            AND COALESCE(json_extract(a.meta, '$.nodes'), 2) >= 2
            AND NOT EXISTS (SELECT 1 FROM asset_links l WHERE l.to_id = a.id AND l.rel = 'format')
          ORDER BY a.path",
        take = crate::takes::IS_TAKE
    ))?;
    let files = stmt
        .query_map([pack_id], |r| {
            Ok(File {
                id: r.get(0)?,
                path: r.get(1)?,
                blob: r.get(2)?,
                category: r.get(3)?,
                checked: r.get(4)?,
                ext: r.get::<_, String>(5)?.to_ascii_lowercase(),
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let made = c
        .prepare(&format!(
            "SELECT a.path, a.id, a.blob_hash, json_extract(a.meta, '$.piece_of'),
                    COALESCE(json_extract(a.meta, '$.piece_from'), '')
               FROM assets a WHERE a.pack_id = ?1 AND {IS_PIECE}"
        ))?
        .query_map([pack_id], |r| {
            Ok((r.get(0)?, Made { id: r.get(1)?, blob: r.get(2)?, of: r.get(3)?, from: r.get(4)? }))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let paths = c
        .prepare(&format!("SELECT a.path FROM assets a WHERE a.pack_id = ?1 AND NOT {IS_PIECE}"))?
        .query_map([pack_id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok((files, made, paths))
}

/// A model file read and cut into its pieces: none when its scene shows it isn't a kit, which is told without decoding
/// its textures.
fn cut_file(path: &std::path::Path, ext: &str, root: &std::path::Path) -> Result<Split> {
    if !is_kit(&crate::meshes::scene_json(path, ext, root)?) {
        return Ok(Split::default());
    }
    split(&crate::meshes::decoded_glb(path, ext, root)?)
}

/// The length of a GLB's JSON chunk, from the first 20 bytes of the file.
fn glb_json_len(head: &[u8]) -> Option<u64> {
    if head.get(0..4)? != b"glTF" || head.get(16..20)? != b"JSON" {
        return None;
    }
    Some(u64::from(u32::from_le_bytes(head.get(12..16)?.try_into().ok()?)))
}

/// The glTF JSON of a stored .glb (its first chunk alone) or .gltf, read without the rest of the file or the files it
/// points at; `None` for another format or one not read so.
async fn stored_json(state: &AppState, blob: &str, ext: &str) -> Option<Map<String, Value>> {
    let json = match ext {
        "glb" | "vrm" => {
            let len = glb_json_len(&state.blobs.head(blob, 20).await.ok()?)?;
            state.blobs.head(blob, 20 + len).await.ok()?.split_off(20)
        }
        "gltf" => state.blobs.read_all(blob).await.ok()?.to_vec(),
        _ => return None,
    };
    match serde_json::from_slice(&json).ok()? {
        Value::Object(doc) => Some(doc),
        _ => None,
    }
}

/// Read file `f` and cut it into its pieces, working in `work`: read (`Ok(Ok)`), read and found unreadable (`Ok(Err)`),
/// or not read this time (`Err`: not converted yet, the storage or the machine out of room).
async fn read_pieces(state: &AppState, f: &File, work: &std::path::Path) -> Result<Result<Read>> {
    // A glTF's scene says whether it's a kit, before what it needs is fetched and decoded.
    if let Some(doc) = stored_json(state, &f.blob, &f.ext).await
        && !is_kit(&doc)
    {
        return Ok(Ok((Vec::new(), Vec::new())));
    }
    let local = crate::motion::fetch(state, &f.id, work).await?;
    let dir = work.join("pieces");
    crate::heavy::run("pieces", move || -> Result<Result<Read>> {
        // A file the reader panics on is as unreadable as one it refuses, and would panic again next start.
        let read =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cut_file(&local.path, &local.ext, &local.root)));
        let cut = match read {
            Ok(Ok(cut)) => cut,
            Ok(Err(e)) if crate::pause::ran_out(&e).is_some() => return Err(e),
            Ok(Err(e)) => return Ok(Err(e)),
            Err(_) => return Ok(Err(anyhow::anyhow!("the model reader panicked"))),
        };
        // The shared textures first, where the pieces point, so each piece is drawn with them.
        std::fs::create_dir_all(dir.join(TEXTURES))?;
        let mut textures = Vec::new();
        for t in cut.textures {
            let at = dir.join(TEXTURES).join(&t.file);
            std::fs::write(&at, &t.bytes)?;
            let a = crate::analyze::analyze(&at, &dir, AssetKind::Texture, &crate::ingest::ext_of(&t.file));
            textures.push((t, a));
        }
        let mut pieces = Vec::new();
        for (i, c) in cut.pieces.into_iter().enumerate() {
            // Read as any model is: its facts and its picture.
            let at = dir.join(format!("{i}.glb"));
            std::fs::write(&at, &c.glb)?;
            let a = crate::analyze::analyze(&at, &dir, AssetKind::Model, "glb");
            pieces.push((c, a));
        }
        Ok(Ok((pieces, textures)))
    })
    .await?
}

/// Make a pack's files of many pieces into a model each, again for a file that changed, and drop the pieces of files
/// gone or no longer in pieces. Returns whether anything changed.
///
/// A file that couldn't be read is left whole: with `retry_unread` (its pack read again, which may have brought what it
/// was missing) it's read again, and otherwise (the sweep at startup) it's left until its contents change.
pub(crate) async fn make(state: &AppState, pack_id: &str, retry_unread: bool) -> Result<bool> {
    // One pass over a pack at a time: the sweep at startup and the pack read again would cut the same files together.
    let _turn = crate::api::measured::InFlight::wait(pack_id, "pieces").await;
    let pid = pack_id.to_owned();
    let (files, made, paths) = db::call(&state.pool, move |c| find(c, &pid)).await?;
    if files.is_empty() && made.is_empty() {
        return Ok(false);
    }
    let mut made_of: HashMap<&str, Vec<&String>> = HashMap::new();
    for (path, m) in &made {
        made_of.entry(m.of.as_str()).or_default().push(path);
    }
    let mut keep: HashSet<String> = HashSet::new();
    let mut fresh: Vec<Piece> = Vec::new();
    // Files read and found whole (or unreadable), with the contents they were read at, so they're not read again.
    let mut whole: Vec<(String, String)> = Vec::new();
    for f in &files {
        let mine: Vec<&String> = made_of.get(f.id.as_str()).cloned().unwrap_or_default();
        let checked = found_whole(f.checked.as_deref(), &f.blob)
            || (!retry_unread && found_unread(f.checked.as_deref(), &f.blob));
        if checked || (!mine.is_empty() && mine.iter().all(|p| made[*p].from == stamp(&f.blob))) {
            keep.extend(mine.into_iter().cloned());
            continue;
        }
        let work = state.cfg.tmp_dir().join(format!("pieces-{}", uuid::Uuid::now_v7()));
        let split = read_pieces(state, f, &work).await;
        tokio::fs::remove_dir_all(&work).await.ok();
        // The file read is the one the library has now, which may have changed since this pass found it (a watched
        // file saved again while it ran): its pieces would be marked as cut from contents they weren't. The pass that
        // the change starts cuts them from the new contents; this one leaves them be.
        let (id, blob) = (f.id.clone(), f.blob.clone());
        let same: bool = db::call(&state.pool, move |c| {
            Ok(c.query_row("SELECT blob_hash = ?2 FROM assets WHERE id = ?1", params![id, blob], |r| r.get(0))
                .optional()?
                .unwrap_or(false))
        })
        .await?;
        if !same {
            keep.extend(mine.into_iter().cloned());
            continue;
        }
        let split = match split {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => {
                // Its pieces from before stay, and it's read again when its contents change or its pack is read
                // again, not at every start.
                tracing::info!(path = %f.path, error = %format!("{e:#}"), "couldn't read a file to cut into pieces");
                keep.extend(mine.into_iter().cloned());
                whole.push((f.id.clone(), unread_mark(&f.blob)));
                continue;
            }
            Err(e) => {
                // Its pieces from before stay until it can be read, and it's tried again next time: a .blend read
                // before Blender made its GLB, or a full disk, is read once it can be.
                tracing::info!(path = %f.path, error = %format!("{e:#}"), "couldn't split a file into its pieces");
                keep.extend(mine.into_iter().cloned());
                continue;
            }
        };
        let (cut, textures) = split;
        if cut.is_empty() {
            whole.push((f.id.clone(), whole_mark(&f.blob)));
        }
        // The textures first: the pieces after them link to them.
        let mut shared: HashSet<String> = HashSet::new();
        for (t, a) in textures {
            let path = texture_path(&f.path, &t.file);
            if paths.contains(&path) {
                continue;
            }
            let ext = crate::ingest::ext_of(&t.file);
            let blob = state.blobs.put_bytes(t.bytes, AssetKind::Texture).await?;
            let thumb = match a.thumb {
                Some(t) => Some(state.blobs.put_cache_bytes(t).await?),
                None => None,
            };
            keep.insert(path.clone());
            shared.insert(t.file.clone());
            let name = t.file.rsplit_once('.').map_or(t.file.as_str(), |(s, _)| s).to_owned();
            fresh.push(Piece {
                of: f.id.clone(),
                from: f.blob.clone(),
                file: f.path.clone(),
                category: None,
                name,
                path,
                kind: AssetKind::Texture,
                ext,
                blob,
                meta: a.meta,
                thumb,
                textures: Vec::new(),
            });
        }
        for (c, a) in cut {
            let path = piece_path(&f.path, &c.name);
            if paths.contains(&path) {
                continue;
            }
            let blob = state.blobs.put_bytes(c.glb, AssetKind::Model).await?;
            let thumb = match a.thumb {
                Some(t) => Some(state.blobs.put_cache_bytes(t).await?),
                None => None,
            };
            keep.insert(path.clone());
            let textures =
                c.textures.iter().filter(|t| shared.contains(*t)).map(|t| texture_path(&f.path, t)).collect();
            fresh.push(Piece {
                of: f.id.clone(),
                from: f.blob.clone(),
                file: f.path.clone(),
                category: f.category.clone(),
                name: c.name,
                path,
                kind: AssetKind::Model,
                ext: "glb".into(),
                blob,
                meta: a.meta,
                thumb,
                textures,
            });
        }
    }
    let gone: Vec<(String, String)> =
        made.iter().filter(|(p, _)| !keep.contains(*p)).map(|(_, m)| (m.id.clone(), m.blob.clone())).collect();
    if !whole.is_empty() {
        db::call(&state.pool, move |c| {
            let tx = db::transaction(c, "pieces::checked")?;
            for (id, blob) in &whole {
                tx.prepare_cached("UPDATE assets SET meta = json_set(meta, '$.pieces_checked', ?2) WHERE id = ?1")?
                    .execute(params![id, blob])?;
            }
            tx.commit()?;
            Ok(())
        })
        .await?;
    }
    if fresh.is_empty() && gone.is_empty() {
        return Ok(false);
    }
    let pid = pack_id.to_owned();
    let replaced =
        db::call(&state.pool, move |c| write(c, &pid, &fresh, &gone)).await.context("writing a pack's pieces")?;
    crate::jobs::delete_unused(state, replaced).await?;
    Ok(true)
}

/// Write a pack's pieces made (again), and delete those gone, returning the blobs no longer theirs.
fn write(
    c: &mut rusqlite::Connection,
    pack_id: &str,
    fresh: &[Piece],
    gone: &[(String, String)],
) -> Result<Vec<(String, i64)>> {
    let now = db::now();
    // A slice at a time (see `db::Slices`): each piece is written whole, and a pass cut short leaves pieces whose
    // stamps say to cut the file again.
    let mut slices = db::Slices::new(c, "pieces::write");
    let mut replaced: Vec<(String, i64)> = Vec::new();
    let size_of = |tx: &rusqlite::Transaction<'_>, hash: &str| -> rusqlite::Result<i64> {
        tx.prepare_cached("SELECT COALESCE((SELECT size FROM blobs WHERE hash = ?1), 0)")?
            .query_row([hash], |r| r.get(0))
    };
    for p in fresh {
        let tx = slices.tx()?;
        for b in std::iter::once(&p.blob).chain(p.thumb.as_ref()) {
            tx.prepare_cached(
                "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT (hash) DO NOTHING",
            )?
            .execute(params![b.hash, i64::try_from(b.size).unwrap_or(i64::MAX), now])?;
        }
        let old: Option<(String, String)> = tx
            .prepare_cached("SELECT id, blob_hash FROM assets WHERE pack_id = ?1 AND path = ?2")?
            .query_row(params![pack_id, p.path], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        let id = old.as_ref().map_or_else(|| uuid::Uuid::now_v7().to_string(), |(id, _)| id.clone());
        let mut meta = p.meta.clone();
        meta.insert("piece_of".into(), p.of.clone().into());
        meta.insert("piece".into(), p.name.clone().into());
        meta.insert("piece_from".into(), stamp(&p.from).into());
        meta.insert("piece_file".into(), p.file.clone().into());
        tx.prepare_cached(
            "INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, category, meta, words, thumb_hash,
                                 created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?11, ?12, ?6, ?7, ?8, ?9, ?10, ?10)
             ON CONFLICT (pack_id, path) DO UPDATE SET
                 meta = excluded.meta, words = excluded.words,
                 category = excluded.category, updated_at = excluded.updated_at,
                 -- A thumbnail a browser drew stays while the piece is what it drew; a piece cut from changed
                 -- contents is drawn afresh, as a file that changed is (see `scan`).
                 thumb_hash = CASE WHEN thumb_source IS NULL OR blob_hash IS NOT excluded.blob_hash
                                   THEN excluded.thumb_hash ELSE thumb_hash END,
                 thumb_source = CASE WHEN blob_hash IS NOT excluded.blob_hash THEN NULL ELSE thumb_source END,
                 blob_hash = excluded.blob_hash,
                 name = CASE WHEN human_edited THEN name ELSE excluded.name END",
        )?
        .execute(params![
            id,
            pack_id,
            p.blob.hash,
            p.path,
            crate::tagger::display_name(&p.name),
            p.category,
            Value::Object(meta).to_string(),
            crate::tagger::fts_words(&p.path),
            p.thumb.as_ref().map(|t| t.hash.clone()),
            now,
            p.ext,
            p.kind.as_str()
        ])?;
        // Where it came from, for good (see AGENTS.md): the file's contents and what cut it out.
        let made_by = if p.kind == AssetKind::Texture { TEXTURE_MADE_BY } else { MADE_BY };
        tx.prepare_cached(
            "INSERT INTO asset_origin (asset_id, path, ext, orig_hash, method, converter, converted_at)
             VALUES (?1, ?2, ?3, ?4, 'piece', ?5, ?6)
             ON CONFLICT (asset_id) DO UPDATE SET path = excluded.path, ext = excluded.ext,
                 orig_hash = excluded.orig_hash, converter = excluded.converter, converted_at = excluded.converted_at",
        )?
        .execute(params![id, p.file, crate::ingest::ext_of(&p.file), p.from, made_by, now])?;
        if let Some((_, was)) = old.filter(|(_, was)| *was != p.blob.hash) {
            // Made again from changed contents: what was made from the old piece goes, to be made again.
            let drawn: Vec<(String, i64)> = tx
                .prepare(
                    "SELECT d.blob_hash, b.size FROM derivatives d JOIN blobs b ON b.hash = d.blob_hash
                      WHERE d.asset_id = ?1",
                )?
                .query_map([&id], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?;
            replaced.extend(drawn);
            tx.prepare_cached("DELETE FROM derivatives WHERE asset_id = ?1")?.execute([&id])?;
            replaced.push((was.clone(), size_of(tx, &was)?));
        }
        // A piece's tags are its file's, but for what it alone is. A texture's are only what it is.
        tx.prepare_cached("DELETE FROM asset_tags WHERE asset_id = ?1 AND source <> 'human'")?.execute([&id])?;
        if p.kind == AssetKind::Model {
            tx.prepare_cached(
                "INSERT INTO asset_tags (asset_id, tag, source, confidence)
                 SELECT ?1, tag, source, confidence FROM asset_tags WHERE asset_id = ?2
                    AND tag NOT LIKE 'poly:%' AND tag NOT LIKE 'size:%' AND tag NOT LIKE 'kind:%'
                 ON CONFLICT DO NOTHING",
            )?
            .execute(params![id, p.of])?;
        }
        db::upsert_tag(tx, &id, &format!("kind:{}", p.kind.as_str()), TagSource::Meta, 1.0)?;
        // The textures it points at, which go with it (a download, the viewer): those of the file, shared.
        if p.kind == AssetKind::Model {
            tx.prepare_cached("DELETE FROM asset_links WHERE from_id = ?1 AND rel = 'texture'")?.execute([&id])?;
            for t in &p.textures {
                tx.prepare_cached(
                    "INSERT INTO asset_links (from_id, to_id, rel)
                     SELECT ?1, id, 'texture' FROM assets WHERE pack_id = ?2 AND path = ?3
                     ON CONFLICT DO NOTHING",
                )?
                .execute(params![id, pack_id, t])?;
            }
        }
        db::reindex_asset(tx, &id)?;
    }
    for (id, blob) in gone {
        let tx = slices.tx()?;
        tx.prepare_cached("DELETE FROM assets WHERE id = ?1")?.execute([id])?;
        replaced.push((blob.clone(), size_of(tx, blob)?));
    }
    slices.commit()?;
    Ok(replaced)
}

/// [`make`], with a failure logged rather than failing what called it.
pub(crate) async fn make_logged(state: &AppState, pack_id: &str) {
    if let Err(e) = make(state, pack_id, true).await {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "couldn't make the pack's pieces");
    }
}

/// Make the pieces of every ready pack with models that may hold some and none made yet: the library as it was before
/// pieces were made, in the background.
pub(crate) async fn backfill(state: &AppState) {
    let (suffix, whole) = (stamp_suffix(), whole_suffix());
    let packs = db::call(&state.pool, move |c| {
        // Found whole by this cut, or unreadable by it (see `found_whole` and `found_unread`), a file is left be.
        let mut stmt = c.prepare(&format!(
            "SELECT DISTINCT a.pack_id FROM assets a
              WHERE a.kind = 'model' AND NOT {IS_PIECE} AND COALESCE(json_extract(a.meta, '$.nodes'), 2) >= 2
                AND NOT (COALESCE(json_extract(a.meta, '$.pieces_checked'), '') = a.blob_hash || ?2
                         OR COALESCE(json_extract(a.meta, '$.pieces_checked'), '') LIKE a.blob_hash || ?2 || ' %')
                AND NOT EXISTS (SELECT 1 FROM assets p WHERE json_extract(p.meta, '$.piece_of') = +a.id
                                   AND json_extract(p.meta, '$.piece_from') = a.blob_hash || ?1)
                AND a.pack_id IN (SELECT id FROM packs WHERE status = 'ready')"
        ))?;
        Ok(stmt.query_map([&suffix, &whole], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?)
    })
    .await;
    let packs = match packs {
        Ok(p) => p,
        Err(e) => {
            tracing::warn!(error = %format!("{e:#}"), "couldn't look for files of many pieces");
            return;
        }
    };
    for p in &packs {
        loop {
            wait_for_room().await;
            match make(state, p, false).await {
                Ok(_) => break,
                // Out of disk or memory is the machine, not the pack: the sweep stops with everything else, and this
                // pack is cut again once someone has made room and resumed.
                Err(e) => {
                    let msg = format!("{e:#}");
                    if let Some(short) = crate::pause::ran_out(&e) {
                        crate::pause::pause(short, msg.clone());
                        tracing::warn!(pack = %p, error = %msg, "pieces wait for room");
                    } else {
                        tracing::warn!(pack = %p, error = %msg, "couldn't make the pack's pieces");
                        break;
                    }
                }
            }
        }
    }
}

/// How often the sweep looks again while background work is paused.
const PAUSED_LOOK: std::time::Duration = std::time::Duration::from_secs(30);

/// Until background work may go on: the sweep over the whole library is background work, so it waits while the disk
/// or memory has run out (see `pause`), as queued jobs do, and a nearly full disk or a full cache pauses it before it
/// starts a pack.
async fn wait_for_room() {
    loop {
        crate::pause::look_at_disk();
        if !crate::pause::is_paused() {
            return;
        }
        tokio::time::sleep(PAUSED_LOOK).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces of a GLB, by name.
    fn cut(glb: &[u8]) -> Vec<(String, Vec<u8>)> {
        split(glb).unwrap().pieces.into_iter().map(|c| (c.name, c.glb)).collect()
    }

    /// A GLB of `n` one-triangle pieces under a wrapper, each its own mesh and material.
    fn kit(n: usize) -> Vec<u8> {
        let mut bin = Vec::new();
        for i in 0..n {
            for v in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0 + i as f32, 0.0]] {
                for c in v {
                    bin.extend_from_slice(&c.to_le_bytes());
                }
            }
        }
        let nodes: Vec<Value> = std::iter::once(json!({ "name": "Root", "children": (1..=n).collect::<Vec<_>>() }))
            .chain(
                (0..n)
                    .map(|i| json!({ "name": format!("piece{i}"), "mesh": i, "translation": [i as f32 * 2.0, 0, 0] })),
            )
            .collect();
        let doc = json!({
            "asset": { "version": "2.0" },
            "scene": 0,
            "scenes": [{ "nodes": [0] }],
            "nodes": nodes,
            "meshes": (0..n).map(|i| json!({ "primitives": [{ "attributes": { "POSITION": i }, "material": i }] })).collect::<Vec<_>>(),
            "materials": (0..n).map(|i| json!({ "name": format!("m{i}") })).collect::<Vec<_>>(),
            "accessors": (0..n).map(|i| json!({ "bufferView": i, "componentType": 5126, "count": 3, "type": "VEC3",
                "min": [0, 0, 0], "max": [1, 1 + i, 0] })).collect::<Vec<_>>(),
            "bufferViews": (0..n).map(|i| json!({ "buffer": 0, "byteOffset": i * 36, "byteLength": 36 })).collect::<Vec<_>>(),
            "buffers": [{ "byteLength": bin.len() }],
        });
        crate::webglb::write_glb(&doc, &bin).unwrap()
    }

    #[test]
    fn a_kit_splits_into_its_pieces_each_with_only_its_own() {
        let pieces = cut(&kit(3));
        let names: Vec<&str> = pieces.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["piece0", "piece1", "piece2"]);
        let (json, bin) = crate::formats::read_glb(&pieces[2].1).unwrap();
        // The wrapper and the one piece; one mesh, material, accessor and view, and only its bytes.
        assert_eq!(json["nodes"].as_array().unwrap().len(), 2);
        assert_eq!(json["nodes"][0]["children"], json!([1]));
        assert_eq!(json["nodes"][1]["mesh"], 0);
        assert_eq!(json["nodes"][1]["translation"], json!([4.0, 0, 0]));
        assert_eq!(json["materials"], json!([{ "name": "m2" }]));
        assert_eq!(json["accessors"][0]["max"], json!([1, 3, 0]));
        assert_eq!(json["bufferViews"], json!([{ "buffer": 0, "byteOffset": 0, "byteLength": 36 }]));
        assert_eq!(bin.len(), 36);
        assert_eq!(f32::from_le_bytes(bin[28..32].try_into().unwrap()), 3.0);
        // It reads back as a model.
        let read = polysmelt::read(pieces[2].1.clone(), "piece.glb").map(|d| d.counts().triangles);
        assert_eq!(read.unwrap(), 1);
    }

    #[test]
    fn parts_left_with_their_default_names_are_one_thing() {
        assert!(is_default_name("Cube.003") && is_default_name("pCylinder1") && is_default_name("Object_12"));
        assert!(!is_default_name("dumpster_lid_left") && !is_default_name("Cube rack"));
        let (json, bin) = crate::formats::read_glb(&kit(3)).unwrap();
        let mut json = json;
        for (i, name) in ["Cylinder", "Cube.001", "wheel"].into_iter().enumerate() {
            json["nodes"][i + 1]["name"] = name.into();
        }
        assert_eq!(cut(&crate::webglb::write_glb(&json, &bin).unwrap()), Vec::new());
    }

    #[test]
    fn a_skinned_file_is_one_character() {
        let (mut json, bin) = crate::formats::read_glb(&kit(3)).unwrap();
        json["skins"] = json!([{ "joints": [1] }]);
        assert_eq!(cut(&crate::webglb::write_glb(&json, &bin).unwrap()), Vec::new());
    }

    #[test]
    fn names_a_path_holds_alike_are_numbered() {
        let (mut json, bin) = crate::formats::read_glb(&kit(3)).unwrap();
        for (i, name) in ["a/b", "a_b", "A_B"].into_iter().enumerate() {
            json["nodes"][i + 1]["name"] = name.into();
        }
        let pieces = cut(&crate::webglb::write_glb(&json, &bin).unwrap());
        let paths: Vec<String> = pieces.iter().map(|(n, _)| piece_path("kit.glb", n)).collect();
        assert_eq!(paths, ["kit.glb/a_b.glb", "kit.glb/a_b 2.glb", "kit.glb/A_B 3.glb"]);
    }

    #[test]
    fn an_instanced_piece_keeps_where_its_copies_go() {
        let (mut json, mut bin) = crate::formats::read_glb(&kit(2)).unwrap();
        // Piece 1's copies' places: one more accessor and view, after the others.
        let at = bin.len();
        bin.extend((0..6).flat_map(|i| (i as f32).to_le_bytes()));
        json["bufferViews"].as_array_mut().unwrap().push(json!({ "buffer": 0, "byteOffset": at, "byteLength": 24 }));
        json["accessors"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "bufferView": 2, "componentType": 5126, "count": 2, "type": "VEC3" }));
        json["buffers"][0]["byteLength"] = bin.len().into();
        json["nodes"][2]["extensions"] =
            json!({ "EXT_mesh_gpu_instancing": { "attributes": { "TRANSLATION": 2 } }, "MSFT_lod": { "ids": [1] } });
        let pieces = cut(&crate::webglb::write_glb(&json, &bin).unwrap());
        let (json, bin) = crate::formats::read_glb(&pieces[1].1).unwrap();
        let ext = &json["nodes"][1]["extensions"];
        assert_eq!(ext["EXT_mesh_gpu_instancing"]["attributes"]["TRANSLATION"], 1);
        assert!(ext.get("MSFT_lod").is_none());
        assert_eq!(json["accessors"].as_array().unwrap().len(), 2);
        assert_eq!(bin.len(), 36 + 24);
    }

    #[test]
    fn the_viewer_finds_a_shared_texture_beside_its_piece() {
        let (mut json, mut bin) = crate::formats::read_glb(&kit(2)).unwrap();
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(4, 4, image::Rgba([200, 30, 30, 255]))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        bin.resize(bin.len().next_multiple_of(4), 0);
        json["bufferViews"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "buffer": 0, "byteOffset": bin.len(), "byteLength": png.len() }));
        bin.extend_from_slice(&png);
        json["buffers"][0]["byteLength"] = bin.len().into();
        let view = json["bufferViews"].as_array().unwrap().len() - 1;
        json["images"] = json!([{ "name": "Red paint #1.png", "bufferView": view, "mimeType": "image/png" }]);
        json["textures"] = json!([{ "source": 0 }]);
        for m in 0..2 {
            json["materials"][m]["pbrMetallicRoughness"] = json!({ "baseColorTexture": { "index": 0 } });
        }
        let cut = split(&crate::webglb::write_glb(&json, &bin).unwrap()).unwrap();
        // Laid out as a download or the viewer's conversion lays out a piece and what it links to.
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("kit.glb");
        std::fs::create_dir_all(file.join(TEXTURES)).unwrap();
        std::fs::write(file.join(TEXTURES).join(&cut.textures[0].file), &cut.textures[0].bytes).unwrap();
        let piece = file.join("a.glb");
        std::fs::write(&piece, &cut.pieces[0].glb).unwrap();
        let (json, _) = crate::formats::read_glb(&crate::meshes::view_glb(&piece, "glb", dir.path()).unwrap()).unwrap();
        let image = &json["images"][0];
        assert!(image.get("bufferView").is_some() && image.get("uri").is_none(), "taken in: {image}");
        assert_eq!(json["asset"]["extras"].get("missing_textures"), None);
    }

    #[test]
    fn pieces_share_one_copy_of_the_textures_they_use() {
        let (mut json, mut bin) = crate::formats::read_glb(&kit(3)).unwrap();
        // One atlas, in the file twice over (byte for byte), used by pieces 0 and 1; piece 2 has no texture.
        let png = b"\x89PNG\r\n\x1a\n not really a picture".to_vec();
        let mut views = Vec::new();
        for _ in 0..2 {
            bin.resize(bin.len().next_multiple_of(4), 0);
            views.push(json!({ "buffer": 0, "byteOffset": bin.len(), "byteLength": png.len() }));
            bin.extend_from_slice(&png);
        }
        json["bufferViews"].as_array_mut().unwrap().extend(views);
        json["buffers"][0]["byteLength"] = bin.len().into();
        json["images"] = json!([
            { "name": "Atlas.png", "bufferView": 3, "mimeType": "image/png" },
            { "name": "Atlas copy", "bufferView": 4, "mimeType": "image/png" },
        ]);
        json["textures"] = json!([{ "source": 0 }, { "source": 1 }]);
        json["materials"][0]["pbrMetallicRoughness"] = json!({ "baseColorTexture": { "index": 0 } });
        json["materials"][1]["pbrMetallicRoughness"] = json!({ "baseColorTexture": { "index": 1 } });
        let cut = split(&crate::webglb::write_glb(&json, &bin).unwrap()).unwrap();
        assert_eq!(cut.textures, [Texture { file: "Atlas.png".into(), bytes: png }]);
        let uses: Vec<&[String]> = cut.pieces.iter().map(|c| c.textures.as_slice()).collect();
        assert_eq!(uses, [&["Atlas.png".to_owned()][..], &["Atlas.png".to_owned()][..], &[][..]]);
        for c in &cut.pieces[..2] {
            let (json, bin) = crate::formats::read_glb(&c.glb).unwrap();
            assert_eq!(json["images"], json!([{ "name": json["images"][0]["name"], "uri": "textures/Atlas.png" }]));
            // Only the triangle's bytes: the picture is beside it, not in it.
            assert_eq!(bin.len(), 36);
        }
        assert_eq!(uri_encode("Wood floor #2.png"), "Wood%20floor%20%232.png");
        assert_eq!(texture_path("Props/kit.glb", "Atlas.png"), "Props/kit.glb/textures/Atlas.png");
    }

    #[test]
    fn one_piece_is_the_file_itself() {
        assert_eq!(cut(&kit(1)), Vec::new());
    }

    #[test]
    fn pieces_go_inside_their_file() {
        assert_eq!(piece_path("Props/kit.glb", "Chair"), "Props/kit.glb/Chair.glb");
        assert_eq!(piece_path("kit.glb", "a/b:c"), "kit.glb/a_b_c.glb");
    }

    #[test]
    fn a_file_found_whole_or_unreadable_is_left_until_its_contents_or_the_cut_change() {
        let r = REVISION;
        assert!(found_whole(Some(&whole_mark("abc")), "abc"));
        // As marked before, with the drawing's revision: nothing to draw in a whole file, so any drawing will do.
        assert!(found_whole(Some(&format!("abc r{r} d2")), "abc") && found_whole(Some(&stamp("abc")), "abc"));
        assert!(!found_whole(Some(&format!("abc r{r}0 d2")), "abc"), "another cut");
        assert!(!found_whole(Some(&format!("abc r{} d2", r - 1)), "abc"), "an older cut");
        assert!(!found_whole(Some(&whole_mark("abd")), "abc") && !found_whole(None, "abc"));
        assert!(!found_whole(Some(&unread_mark("abc")), "abc"));
        assert!(found_unread(Some(&unread_mark("abc")), "abc"));
        assert!(!found_unread(Some(&unread_mark("abd")), "abc") && !found_unread(Some(&whole_mark("abc")), "abc"));
    }

    #[test]
    fn a_glb_is_told_a_kit_from_its_json_chunk_alone() {
        let glb = kit(3);
        let len = usize::try_from(glb_json_len(&glb[..20]).unwrap()).unwrap();
        let Value::Object(doc) = serde_json::from_slice(&glb[20..20 + len]).unwrap() else { panic!("not an object") };
        assert!(is_kit(&doc));
        assert_eq!(glb_json_len(b"glTF          BIN "), None, "a chunk that isn't JSON");
        assert_eq!(glb_json_len(b"glTF"), None);
        let mut skinned = doc.clone();
        skinned.insert("skins".into(), json!([{ "joints": [1] }]));
        assert!(!is_kit(&skinned));
    }

    #[test]
    fn a_file_read_light_is_cut_only_when_its_scene_is_a_kit() {
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path().join("kit.glb");
        std::fs::write(&at, kit(3)).unwrap();
        assert_eq!(cut_file(&at, "glb", dir.path()).unwrap().pieces.len(), 3);
        let (mut json, bin) = crate::formats::read_glb(&kit(3)).unwrap();
        json["skins"] = json!([{ "joints": [1] }]);
        std::fs::write(&at, crate::webglb::write_glb(&json, &bin).unwrap()).unwrap();
        assert_eq!(cut_file(&at, "glb", dir.path()).unwrap(), Split::default());
    }
}
