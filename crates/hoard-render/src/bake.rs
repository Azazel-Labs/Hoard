//! A glTF document baked into draws: every mesh primitive of the default scene in world space, with its material.

use glam::{Mat3, Mat4, Vec3};

use super::{Alpha, Draw, Sampling, Vertex, Wrap};

/// What glTF's core material has no room for, or this renderer leaves out of other models: read from a material's
/// extras, under [`Finish::KEY`], where the server puts it when it dresses a model in one of an engine's materials.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Finish {
    /// How much a surface that isn't metal reflects, on Unreal's scale: 0.5 is the usual 4%.
    pub specular: f32,
    /// How much of the occlusion in the metallic-roughness texture's red channel shows.
    pub occlusion: f32,
    /// Linear color of the light coming through (a leaf), and how solid it is to it: 0 glows evenly, 1 only where it
    /// faces the light.
    pub through: [f32; 3],
    pub solid: f32,
    /// Linear light given off, multiplying the emissive texture.
    pub glow: [f32; 3],
}

impl Finish {
    pub const KEY: &str = "hoard_finish";

    fn of(material: &gltf::Material<'_>) -> Option<Self> {
        let extras: serde_json::Value = serde_json::from_str(material.extras().as_ref()?.get()).ok()?;
        serde_json::from_value(extras.get(Self::KEY)?.clone()).ok()
    }
}

impl Default for Finish {
    fn default() -> Self {
        Self { specular: 0.5, occlusion: 0.0, through: [0.0; 3], solid: 1.0, glow: [0.0; 3] }
    }
}

/// An image as the `gltf` crate decoded it, as RGBA.
pub(super) fn gltf_image(i: &gltf::image::Data) -> Option<image::RgbaImage> {
    to_rgba8(i).and_then(|px| image::RgbaImage::from_raw(i.width, i.height, px))
}

fn to_rgba8(img: &gltf::image::Data) -> Option<Vec<u8>> {
    use gltf::image::Format;
    let px = (img.width * img.height) as usize;
    let p = &img.pixels;
    Some(match img.format {
        Format::R8G8B8A8 => p.clone(),
        Format::R8G8B8 => p.as_chunks::<3>().0.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        Format::R8G8 => p.as_chunks::<2>().0.iter().flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
        Format::R8 => p.iter().flat_map(|&v| [v, v, v, 255]).collect(),
        Format::R16G16B16A16 => p
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| c[1])
            .collect::<Vec<_>>()
            .as_chunks::<4>()
            .0
            .iter()
            .flatten()
            .copied()
            .collect(),
        Format::R16G16B16 => p.as_chunks::<6>().0.iter().flat_map(|c| [c[1], c[3], c[5], 255]).collect(),
        _ => return None,
    })
    .filter(|v: &Vec<u8>| v.len() == px * 4)
}

/// The key in a material's extras by which the server says nobody knows what it is (an Unreal slot whose material
/// wasn't worked out): drawn in a checker, as Unreal draws a slot with no material, rather than plain white. Only when
/// it's left gray, too: a color the export wrote for it (Unreal writes a material's plain color) is better than none.
pub const UNKNOWN: &str = "hoard_unknown";

/// Whether a material is one an exporter put in for want of one (Unreal's `WorldGridMaterial`, FBX's
/// `FBX Default Material`, Maya's `lambert1`), left as it came: no texture and a gray color.
#[must_use]
pub fn stand_in(name: &str, color: [f32; 4]) -> bool {
    stand_in_name(name) && gray(color)
}

/// Whether a material's name is one an exporter gives a material it put in for want of one. A number on the end
/// (`_2`, ` 1`, `.001`) is the same one again.
#[must_use]
pub fn stand_in_name(name: &str) -> bool {
    let name = name.trim().to_lowercase();
    let name = name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches(['_', ' ', '.', '#']);
    matches!(
        name,
        "worldgridmaterial"
            | "defaultmaterial"
            | "default material"
            | "default"
            | "fbx default material"
            | "lambert"
            | "initialshadinggroup"
            | "no name"
            | "none"
    )
}

/// White, or a gray: what's left where nobody chose a color.
fn gray(color: [f32; 4]) -> bool {
    color[..3].iter().all(|c| (c - color[0]).abs() < 0.03)
}

fn unknown(material: &gltf::Material<'_>) -> bool {
    let color = material.pbr_metallic_roughness().base_color_factor();
    let said = material.extras().as_ref().and_then(|e| serde_json::from_str::<serde_json::Value>(e.get()).ok());
    // One the server dressed (it carries a finish) wears a material it found, whatever the slot's name: a Unity
    // model's slot called `default` in a plain gray material isn't a stand-in.
    let dressed = said.as_ref().is_some_and(|e| e.get(Finish::KEY).is_some());
    said.is_some_and(|e| e[UNKNOWN] == true) && gray(color)
        || !dressed && material.name().is_some_and(|n| stand_in(n, color))
}

/// The light a material gives off, when that's all the color it has: an unlit look written as glow over a black base (as
/// converters to USD write one), which is solid black without it. Any other glow a file has of its own is left out, as
/// it always was.
fn glow_alone(material: &gltf::Material<'_>) -> Option<[f32; 3]> {
    let [r, g, b, _] = material.pbr_metallic_roughness().base_color_factor();
    let strength = material.emissive_strength().unwrap_or(1.0);
    let glow = material.emissive_factor().map(|c| c * strength);
    (r.max(g).max(b) < 0.001 && glow.iter().any(|&c| c > 0.0)).then_some(glow)
}

/// The checker's squares sized to what's drawn: a power of two near an eighth of its largest side, so it reads the
/// same on a pebble and on a house, and two models of one kit alike.
fn size_checkers(draws: &mut [Draw]) {
    if !draws.iter().any(|d| d.checker > 0.0) {
        return;
    }
    let (lo, hi) = draws.iter().flat_map(|d| &d.vertices).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| {
        let p = Vec3::from(v.pos);
        (lo.min(p), hi.max(p))
    });
    let side = (hi - lo).max_element().max(1e-6);
    let cell = (side / 8.0).log2().round().exp2();
    for d in draws.iter_mut().filter(|d| d.checker > 0.0) {
        d.checker = cell;
    }
}

/// Flatten the default scene into world-space triangle lists.
pub(super) fn bake(doc: &gltf::Document, buffers: &[gltf::buffer::Data]) -> Vec<Draw> {
    let mut draws = baked(doc, buffers);
    size_checkers(&mut draws);
    draws
}

fn baked(doc: &gltf::Document, buffers: &[gltf::buffer::Data]) -> Vec<Draw> {
    let mut draws = Vec::new();
    let scene = doc.default_scene().or_else(|| doc.scenes().next());
    let Some(scene) = scene else {
        // No scene: draw every mesh once, untransformed.
        for mesh in doc.meshes() {
            bake_mesh(&mesh, Mat4::IDENTITY, buffers, &mut draws);
        }
        return draws;
    };
    let mut stack: Vec<(gltf::Node<'_>, Mat4)> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    while let Some((node, parent)) = stack.pop() {
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        if let Some(mesh) = node.mesh() {
            bake_mesh(&mesh, world, buffers, &mut draws);
        }
        stack.extend(node.children().map(|c| (c, world)));
    }
    draws
}

/// The separate things a file holds: the scene's top-level nodes that draw something, each with the transform above
/// it. A lone wrapper at the top (an exporter's "Scene" or "Root" node with no mesh of its own) is looked through,
/// so a kit of three pieces under one root still counts as three.
pub(super) fn objects<'a>(doc: &'a gltf::Document) -> Vec<(gltf::Node<'a>, Mat4)> {
    let Some(scene) = doc.default_scene().or_else(|| doc.scenes().next()) else { return Vec::new() };
    let mut top: Vec<(gltf::Node<'a>, Mat4)> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    while let [(only, above)] = top.as_slice()
        && only.mesh().is_none()
        && only.children().len() > 0
    {
        let world = *above * Mat4::from_cols_array_2d(&only.transform().matrix());
        top = only.children().map(|c| (c, world)).collect();
    }
    top.retain(|(n, _)| draws_something(n));
    top
}

fn draws_something(node: &gltf::Node<'_>) -> bool {
    node.mesh().is_some() || node.children().any(|c| draws_something(&c))
}

/// One object's name: the node's, or its mesh's, or its place in the list.
pub(super) fn object_name(node: &gltf::Node<'_>, at: usize) -> String {
    node.name()
        .or_else(|| node.mesh().and_then(|m| m.name()))
        .map_or_else(|| format!("object {}", at + 1), str::to_owned)
}

/// One object of [`objects`] baked on its own, where it stands in the file.
pub(super) fn bake_object(node: &gltf::Node<'_>, above: Mat4, buffers: &[gltf::buffer::Data]) -> Vec<Draw> {
    let mut draws = Vec::new();
    let mut stack = vec![(node.clone(), above)];
    while let Some((node, parent)) = stack.pop() {
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        if let Some(mesh) = node.mesh() {
            bake_mesh(&mesh, world, buffers, &mut draws);
        }
        stack.extend(node.children().map(|c| (c, world)));
    }
    size_checkers(&mut draws);
    draws
}

fn bake_mesh(mesh: &gltf::Mesh<'_>, world: Mat4, buffers: &[gltf::buffer::Data], out: &mut Vec<Draw>) {
    let normal_m = Mat3::from_mat4(world).inverse().transpose();
    for prim in mesh.primitives() {
        if prim.mode() != gltf::mesh::Mode::Triangles {
            continue;
        }
        let reader = prim.reader(|b| buffers.get(b.index()).map(|d| &d.0[..]));
        let Some(positions) = reader.read_positions() else { continue };
        let positions: Vec<Vec3> = positions.map(|p| world.transform_point3(Vec3::from(p))).collect();
        let indices: Vec<u32> = match reader.read_indices() {
            Some(i) => i.into_u32().collect(),
            None => (0..positions.len() as u32).collect(),
        };
        if indices.iter().any(|&i| i as usize >= positions.len()) {
            continue;
        }
        let normals: Vec<Vec3> = match reader.read_normals() {
            Some(n) => n.map(|n| (normal_m * Vec3::from(n)).normalize_or_zero()).collect(),
            None => flat_normals(&positions, &indices),
        };
        let material = prim.material();
        let pbr = material.pbr_metallic_roughness();
        let (color, metal_rough, normal) =
            (pbr.base_color_texture(), pbr.metallic_roughness_texture(), material.normal_texture());
        let dressed = Finish::of(&material);
        let glow = if dressed.is_none() { glow_alone(&material) } else { None };
        let glow_map = material.emissive_texture().filter(|_| dressed.is_some() || glow.is_some());
        // The glow map is read where the color texture is. With no color texture, it's read where it says itself.
        let read_by = color.as_ref().or(glow_map.as_ref().filter(|_| glow.is_some()));
        // Each texture reads its own coordinate set, placed by its own `KHR_texture_transform` (a fabric repeated
        // five times over, a detail normal map tiled finer than the color): applied here, once, rather than in the
        // shader. A role with no texture reads the first set as it is.
        let places = [read_by.map(uv_place), metal_rough.as_ref().map(uv_place), normal.as_ref().map(normal_place)]
            .map(|p| p.unwrap_or((0, UvPlace::IDENTITY)));
        let mut sets: Vec<(u32, Option<Vec<[f32; 2]>>)> = Vec::new();
        for (set, _) in places {
            if !sets.iter().any(|(s, _)| *s == set) {
                let read = reader.read_tex_coords(set).or_else(|| reader.read_tex_coords(0));
                sets.push((set, read.map(|t| t.into_f32().collect())));
            }
        }
        let uv = |(set, place): (u32, UvPlace), i: usize| {
            let coords = sets.iter().find(|(s, _)| *s == set).and_then(|(_, c)| c.as_ref());
            coords.and_then(|c| c.get(i)).map_or([0.0, 0.0], |&at| place.apply(at))
        };
        let opaque = material.alpha_mode() == gltf::material::AlphaMode::Opaque;
        let painted = vertex_colors(&reader, positions.len(), opaque);
        let vertices = positions
            .iter()
            .enumerate()
            .map(|(i, p)| Vertex {
                pos: p.to_array(),
                normal: normals.get(i).copied().unwrap_or(Vec3::Y).to_array(),
                uv: places.map(|place| uv(place, i)),
                color: painted.as_ref().and_then(|c| c.get(i)).copied().unwrap_or([1.0; 4]),
            })
            .collect();
        out.push(Draw {
            vertices,
            indices,
            color: pbr.base_color_factor(),
            texture: color.as_ref().map(|t| t.texture().source().index()),
            alpha: match material.alpha_mode() {
                gltf::material::AlphaMode::Opaque => Alpha::Opaque,
                gltf::material::AlphaMode::Mask => Alpha::Mask(material.alpha_cutoff().unwrap_or(0.5)),
                gltf::material::AlphaMode::Blend => Alpha::Blend,
            },
            transmission: material.transmission().map_or(0.0, |t| t.transmission_factor().clamp(0.0, 1.0)),
            metallic: pbr.metallic_factor(),
            roughness: pbr.roughness_factor(),
            metallic_roughness: metal_rough.as_ref().map(|t| t.texture().source().index()),
            normal_map: normal.as_ref().map(|t| t.texture().source().index()),
            normal_scale: normal.as_ref().map_or(1.0, gltf::material::NormalTexture::scale),
            sampling: [
                read_by.map(|t| sampling(&t.texture())),
                metal_rough.as_ref().map(|t| sampling(&t.texture())),
                normal.as_ref().map(|t| sampling(&t.texture())),
            ]
            .map(Option::unwrap_or_default),
            glow_map: glow_map.as_ref().map(|t| t.texture().source().index()),
            finish: dressed.unwrap_or_else(|| Finish { glow: glow.unwrap_or_default(), ..Finish::default() }),
            // Colors painted on the vertices are a look of their own, whatever the material is called.
            checker: f32::from(u8::from(color.is_none() && glow.is_none() && painted.is_none() && unknown(&material))),
        });
    }
}

/// A primitive's own colors, one a vertex, linear, as glTF's `COLOR_0` has them (three or four parts; floats, or bytes
/// or shorts standing for 0 to 1): they multiply the material's color and texture. Only the first set is drawn, as glTF
/// says. On a solid surface (`OPAQUE`) their alpha counts for nothing, and some pipelines keep data of their own
/// there, so it's taken as 1. `None` when there are none, or not one for every vertex.
fn vertex_colors<'a, 's, F>(reader: &gltf::mesh::Reader<'a, 's, F>, count: usize, opaque: bool) -> Option<Vec<[f32; 4]>>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    let colors: Vec<[f32; 4]> = reader
        .read_colors(0)?
        .into_rgba_f32()
        .map(|[r, g, b, a]| {
            [r, g, b, if opaque { 1.0 } else { a }].map(|c| if c.is_finite() { c.max(0.0) } else { 1.0 })
        })
        .collect();
    (colors.len() == count).then_some(colors)
}

/// How a texture is read, as its glTF sampler says.
fn sampling(texture: &gltf::Texture<'_>) -> Sampling {
    use gltf::texture::{MagFilter, WrappingMode};
    let s = texture.sampler();
    let wrap = |m| match m {
        WrappingMode::Repeat => Wrap::Repeat,
        WrappingMode::MirroredRepeat => Wrap::Mirror,
        WrappingMode::ClampToEdge => Wrap::Clamp,
    };
    Sampling { wrap: [wrap(s.wrap_s()), wrap(s.wrap_t())], sharp: s.mag_filter() == Some(MagFilter::Nearest) }
}

/// Where a texture sits on a surface: glTF's `KHR_texture_transform` (offset, rotation, scale), as a 2×3 matrix.
#[derive(Clone, Copy)]
struct UvPlace([[f32; 3]; 2]);

impl UvPlace {
    const IDENTITY: Self = Self([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);

    /// Translation × rotation × scale, as the extension's spec writes it.
    fn new([ox, oy]: [f32; 2], rotation: f32, [sx, sy]: [f32; 2]) -> Self {
        let (sin, cos) = rotation.sin_cos();
        Self([[cos * sx, sin * sy, ox], [-sin * sx, cos * sy, oy]])
    }

    fn apply(self, [u, v]: [f32; 2]) -> [f32; 2] {
        let [a, b] = self.0;
        [a[0] * u + a[1] * v + a[2], b[0] * u + b[1] * v + b[2]]
    }
}

/// The coordinate set a texture reads and where it sits on them. A transform's own `texCoord` wins over the
/// texture's, as the extension says.
fn uv_place(info: &gltf::texture::Info<'_>) -> (u32, UvPlace) {
    let Some(t) = info.texture_transform() else { return (info.tex_coord(), UvPlace::IDENTITY) };
    (t.tex_coord().unwrap_or(info.tex_coord()), UvPlace::new(t.offset(), t.rotation(), t.scale()))
}

/// [`uv_place`] for a normal map, whose transform the `gltf` crate leaves in its raw extensions.
fn normal_place(normal: &gltf::material::NormalTexture<'_>) -> (u32, UvPlace) {
    use gltf::json::extensions::texture::TextureTransform;
    let transform = normal
        .extension_value("KHR_texture_transform")
        .and_then(|v| serde_json::from_value::<TextureTransform>(v.clone()).ok());
    let Some(t) = transform else { return (normal.tex_coord(), UvPlace::IDENTITY) };
    (t.tex_coord.unwrap_or(normal.tex_coord()), UvPlace::new(t.offset.0, t.rotation.0, t.scale.0))
}

fn flat_normals(positions: &[Vec3], indices: &[u32]) -> Vec<Vec3> {
    let mut normals = vec![Vec3::ZERO; positions.len()];
    for tri in indices.as_chunks::<3>().0 {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let n = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        for i in [a, b, c] {
            normals[i] += n;
        }
    }
    normals.into_iter().map(Vec3::normalize_or_zero).collect()
}

#[cfg(test)]
mod tests {
    use super::{Sampling, UvPlace, Wrap, bake};
    use crate::{COLOR, METAL_ROUGH, NORMAL};

    #[test]
    fn each_map_reads_its_own_coordinates_and_sampler() {
        use base64::Engine as _;
        // One triangle with two coordinate sets: the color map tiled twice over set 0, the metallic-roughness map
        // on set 0 as it is, and a normal map on set 1 moved half across, clamped and mirrored, with hard pixels.
        let floats: [f32; 21] = [
            0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, // positions
            0.0, 0.0, 1.0, 0.0, 0.0, 1.0, // TEXCOORD_0
            0.1, 0.2, 0.3, 0.4, 0.5, 0.6, // TEXCOORD_1
        ];
        let data = base64::engine::general_purpose::STANDARD.encode(bytemuck::cast_slice::<f32, u8>(&floats));
        let gltf = format!(
            r#"{{"asset":{{"version":"2.0"}},"extensionsUsed":["KHR_texture_transform"],
            "scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],
            "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"TEXCOORD_0":1,"TEXCOORD_1":2}},"material":0}}]}}],
            "materials":[{{"pbrMetallicRoughness":{{
                "baseColorTexture":{{"index":0,"extensions":{{"KHR_texture_transform":{{"scale":[2,2]}}}}}},
                "metallicRoughnessTexture":{{"index":0}}}},
              "normalTexture":{{"index":1,"texCoord":1,"extensions":{{"KHR_texture_transform":{{"offset":[0.5,0]}}}}}}}}],
            "textures":[{{"source":0}},{{"source":0,"sampler":0}}],
            "samplers":[{{"wrapS":33071,"wrapT":33648,"magFilter":9728}}],
            "images":[{{"uri":"a.png"}}],
            "accessors":[
              {{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
              {{"bufferView":0,"byteOffset":36,"componentType":5126,"count":3,"type":"VEC2"}},
              {{"bufferView":0,"byteOffset":60,"componentType":5126,"count":3,"type":"VEC2"}}],
            "bufferViews":[{{"buffer":0,"byteLength":84}}],
            "buffers":[{{"byteLength":84,"uri":"data:application/octet-stream;base64,{data}"}}]}}"#
        );
        let g = gltf::Gltf::from_slice(gltf.as_bytes()).unwrap();
        let buffers = gltf::import_buffers(&g.document, None, g.blob).unwrap();
        let draws = bake(&g.document, &buffers);
        let uvs = |role: usize| draws[0].vertices.iter().map(|v| v.uv[role]).collect::<Vec<_>>();
        assert_eq!(uvs(COLOR), [[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]]);
        assert_eq!(uvs(METAL_ROUGH), [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
        for (got, want) in uvs(NORMAL).iter().zip([[0.6, 0.2], [0.8, 0.4], [1.0, 0.6]]) {
            assert!(near(*got, want), "{got:?} != {want:?}");
        }
        assert_eq!(draws[0].sampling[COLOR], Sampling::default());
        assert_eq!(draws[0].sampling[NORMAL], Sampling { wrap: [Wrap::Clamp, Wrap::Mirror], sharp: true });
    }

    #[test]
    fn a_dressed_slot_named_default_isnt_a_stand_in() {
        let doc = |extras: &str| {
            let gltf = format!(
                r#"{{"asset":{{"version":"2.0"}},"materials":[{{"name":"default",
                "pbrMetallicRoughness":{{"baseColorFactor":[0.03,0.03,0.03,1]}}{extras}}}]}}"#
            );
            gltf::Gltf::from_slice(gltf.as_bytes()).unwrap().document
        };
        let plain = doc("");
        assert!(super::unknown(&plain.materials().next().unwrap()), "as an exporter left it: a checker");
        let dressed = doc(r#","extras":{"hoard_finish":{"specular":0.5}}"#);
        assert!(!super::unknown(&dressed.materials().next().unwrap()), "the server put a material on it");
    }

    /// A model whose color is all in its glow (an unlit look, as converters to USD write one) glows; one with a color of
    /// its own is drawn without its glow, as ever; and one the server dressed glows as its finish says.
    #[test]
    fn a_black_material_is_colored_by_its_glow() {
        use base64::Engine as _;
        let floats: [f32; 15] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
        let data = base64::engine::general_purpose::STANDARD.encode(bytemuck::cast_slice::<f32, u8>(&floats));
        let draw = |material: &str| {
            let gltf = format!(
                r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],
                "extensionsUsed":["KHR_texture_transform","KHR_materials_emissive_strength"],
                "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"TEXCOORD_0":1}},"material":0}}]}}],
                "materials":[{{"name":"default","emissiveFactor":[1,0.5,0],
                  "emissiveTexture":{{"index":0,"extensions":{{"KHR_texture_transform":{{"scale":[2,2]}}}}}},
                  "extensions":{{"KHR_materials_emissive_strength":{{"emissiveStrength":2}}}},{material}}}],
                "textures":[{{"source":0,"sampler":0}}],"samplers":[{{"wrapS":33071}}],"images":[{{"uri":"a.png"}}],
                "accessors":[
                  {{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
                  {{"bufferView":0,"byteOffset":36,"componentType":5126,"count":3,"type":"VEC2"}}],
                "bufferViews":[{{"buffer":0,"byteLength":60}}],
                "buffers":[{{"byteLength":60,"uri":"data:application/octet-stream;base64,{data}"}}]}}"#
            );
            let g = gltf::Gltf::from_slice(gltf.as_bytes()).unwrap();
            let buffers = gltf::import_buffers(&g.document, None, g.blob).unwrap();
            bake(&g.document, &buffers).remove(0)
        };
        let black = draw(r#""pbrMetallicRoughness":{"baseColorFactor":[0,0,0,1]}"#);
        assert_eq!((black.finish.glow, black.glow_map), ([2.0, 1.0, 0.0], Some(0)));
        assert!(black.checker.abs() < f32::EPSILON, "its glow says what it looks like");
        assert_eq!(black.vertices[1].uv[COLOR], [2.0, 0.0], "read where the glow map says");
        assert_eq!(black.sampling[COLOR].wrap, [Wrap::Clamp, Wrap::Repeat]);
        let colored = draw(r#""pbrMetallicRoughness":{"baseColorFactor":[0.5,0,0,1]}"#);
        assert_eq!((colored.finish.glow, colored.glow_map), ([0.0; 3], None));
        assert_eq!(colored.vertices[1].uv[COLOR], [1.0, 0.0]);
        let dressed = draw(
            r#""pbrMetallicRoughness":{"baseColorFactor":[0,0,0,1]},"extras":{"hoard_finish":{"specular":0.5,
            "occlusion":0,"through":[0,0,0],"solid":1,"glow":[0,0,3]}}"#,
        );
        assert_eq!((dressed.finish.glow, dressed.glow_map), ([0.0, 0.0, 3.0], Some(0)));
    }

    /// One triangle painted through `COLOR_0` alone: a pure red, alpha 0.035 (where a pipeline keeps a code of its
    /// own), in the layout `kind` and `component` say, on a white material named `material` in `mode`.
    fn painted(kind: &str, component: u32, mode: &str, material: &str) -> crate::Draw {
        use base64::Engine as _;
        let positions: [f32; 9] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let mut bin = bytemuck::cast_slice::<f32, u8>(&positions).to_vec();
        let alpha = 0.035_f32;
        let parts = if kind == "VEC3" { 3 } else { 4 };
        // Each vertex's color starts on four bytes, as glTF asks: bytes and shorts are padded.
        let (normalized, stride) = match component {
            5126 => (false, 4 * parts),
            5121 => (true, 4),
            _ => (true, 8),
        };
        for _ in 0..3 {
            let mut one = Vec::new();
            for v in [1.0, 0.0, 0.0, alpha].into_iter().take(parts) {
                match component {
                    5126 => one.extend_from_slice(&v.to_le_bytes()),
                    5121 => one.push((v * 255.0_f32).round() as u8),
                    _ => one.extend_from_slice(&((v * 65535.0_f32).round() as u16).to_le_bytes()),
                }
            }
            one.resize(stride, 0);
            bin.extend_from_slice(&one);
        }
        let len = bin.len();
        let data = base64::engine::general_purpose::STANDARD.encode(&bin);
        let gltf = format!(
            r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],
            "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"COLOR_0":1}},"material":0}}]}}],
            "materials":[{{"name":"{material}","alphaMode":"{mode}","pbrMetallicRoughness":{{"baseColorFactor":[1,1,1,1]}}}}],
            "accessors":[
              {{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
              {{"bufferView":1,"componentType":{component},"normalized":{normalized},"count":3,"type":"{kind}"}}],
            "bufferViews":[{{"buffer":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":{rest},"byteStride":{stride}}}],
            "buffers":[{{"byteLength":{len},"uri":"data:application/octet-stream;base64,{data}"}}]}}"#,
            rest = len - 36,
        );
        let g = gltf::Gltf::from_slice(gltf.as_bytes()).unwrap();
        let buffers = gltf::import_buffers(&g.document, None, g.blob).unwrap();
        bake(&g.document, &buffers).remove(0)
    }

    /// `COLOR_0` is read in every layout glTF allows (Blender writes normalized shorts, three.js floats), and its alpha
    /// is dropped on a solid surface, where it means nothing and a pipeline may keep its own data, but kept where it
    /// cuts out or shows through.
    #[test]
    fn vertex_colors_are_read_in_every_layout() {
        for (kind, component) in
            [("VEC3", 5126), ("VEC4", 5126), ("VEC4", 5121), ("VEC4", 5123), ("VEC3", 5121), ("VEC3", 5123)]
        {
            let solid = painted(kind, component, "OPAQUE", "Material");
            for v in &solid.vertices {
                let [r, g, b, a] = v.color;
                assert!(
                    (r - 1.0).abs() < 1e-3 && g.abs() < 1e-3 && b.abs() < 1e-3,
                    "{kind} {component}: {:?}",
                    v.color
                );
                assert!((a - 1.0).abs() < 1e-6, "{kind} {component}: an opaque surface's alpha is 1, not {a}");
            }
            assert!(solid.painted());
            let want = if kind == "VEC3" { 1.0 } else { 0.035 };
            for mode in ["MASK", "BLEND"] {
                let a = painted(kind, component, mode, "Material").vertices[0].color[3];
                assert!((a - want).abs() < 3e-3, "{kind} {component} {mode}: alpha {a}, not {want}");
            }
        }
    }

    /// A model painted through its vertices on a material an exporter put in (Blender's plain `Material` is not one,
    /// but a `DefaultMaterial` is) shows its paint, not the checker of a material nobody knows.
    #[test]
    fn painted_vertices_are_no_unknown_material() {
        assert!(painted("VEC4", 5123, "OPAQUE", "DefaultMaterial").checker.abs() < f32::EPSILON);
    }

    fn near(a: [f32; 2], b: [f32; 2]) -> bool {
        (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5
    }

    #[test]
    fn a_texture_transform_scales_then_turns_then_moves() {
        // A fabric repeated five times over and moved down four, as Blender writes one.
        let fabric = UvPlace([[5.0, 0.0, 0.0], [0.0, 5.0, -4.0]]);
        assert!(near(fabric.apply([0.2, 1.0]), [1.0, 1.0]));
        // A quarter turn: u' = v, v' = -u (the extension's rotation matrix), then the offset.
        let (sin, cos) = std::f32::consts::FRAC_PI_2.sin_cos();
        let turned = UvPlace([[cos, sin, 0.5], [-sin, cos, 0.0]]);
        assert!(near(turned.apply([1.0, 0.0]), [0.5, -1.0]));
        assert!(near(UvPlace::IDENTITY.apply([0.3, 0.7]), [0.3, 0.7]));
    }
}
