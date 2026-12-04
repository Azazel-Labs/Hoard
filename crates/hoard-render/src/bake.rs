//! A glTF document baked into draws: every mesh primitive of the default scene in world space, with its material.

use glam::{Mat3, Mat4, Vec3};

use super::{Alpha, Draw, Vertex};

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

/// Flatten the default scene into world-space triangle lists.
pub(super) fn bake(doc: &gltf::Document, buffers: &[gltf::buffer::Data]) -> Vec<Draw> {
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
        // The surface has one set of coordinates for its textures: the color texture's (or else the
        // metallic-roughness one's), with that texture's `KHR_texture_transform` (a fabric repeated five times
        // over, say) applied here, once, rather than in the shader.
        let place = pbr
            .base_color_texture()
            .map(|t| uv_place(&t))
            .or_else(|| pbr.metallic_roughness_texture().map(|t| uv_place(&t)));
        let (set, place) = place.unwrap_or((0, UvPlace::IDENTITY));
        let uvs: Vec<[f32; 2]> = reader
            .read_tex_coords(set)
            .or_else(|| reader.read_tex_coords(0))
            .map_or_else(|| vec![[0.0, 0.0]; positions.len()], |t| t.into_f32().map(|uv| place.apply(uv)).collect());
        let vertices = positions
            .iter()
            .enumerate()
            .map(|(i, p)| Vertex {
                pos: p.to_array(),
                normal: normals.get(i).copied().unwrap_or(Vec3::Y).to_array(),
                uv: uvs.get(i).copied().unwrap_or([0.0, 0.0]),
            })
            .collect();
        out.push(Draw {
            vertices,
            indices,
            color: pbr.base_color_factor(),
            texture: pbr.base_color_texture().map(|t| t.texture().source().index()),
            alpha: match material.alpha_mode() {
                gltf::material::AlphaMode::Opaque => Alpha::Opaque,
                gltf::material::AlphaMode::Mask => Alpha::Mask(material.alpha_cutoff().unwrap_or(0.5)),
                gltf::material::AlphaMode::Blend => Alpha::Blend,
            },
            transmission: material.transmission().map_or(0.0, |t| t.transmission_factor().clamp(0.0, 1.0)),
            metallic: pbr.metallic_factor(),
            roughness: pbr.roughness_factor(),
            metallic_roughness: pbr.metallic_roughness_texture().map(|t| t.texture().source().index()),
            normal_map: material.normal_texture().map(|t| t.texture().source().index()),
            normal_scale: material.normal_texture().map_or(1.0, |t| t.scale()),
        });
    }
}

/// Where a texture sits on a surface: glTF's `KHR_texture_transform` (offset, rotation, scale), as a 2×3 matrix.
#[derive(Clone, Copy)]
struct UvPlace([[f32; 3]; 2]);

impl UvPlace {
    const IDENTITY: Self = Self([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);

    fn apply(self, [u, v]: [f32; 2]) -> [f32; 2] {
        let [a, b] = self.0;
        [a[0] * u + a[1] * v + a[2], b[0] * u + b[1] * v + b[2]]
    }
}

/// The coordinate set a texture reads and where it sits on them. A transform's own `texCoord` wins over the
/// texture's, as the extension says.
fn uv_place(info: &gltf::texture::Info<'_>) -> (u32, UvPlace) {
    let Some(t) = info.texture_transform() else { return (info.tex_coord(), UvPlace::IDENTITY) };
    let [ox, oy] = t.offset();
    let [sx, sy] = t.scale();
    let (sin, cos) = t.rotation().sin_cos();
    // Translation × rotation × scale, as the extension's spec writes it.
    let place = UvPlace([[cos * sx, sin * sy, ox], [-sin * sx, cos * sy, oy]]);
    (t.tex_coord().unwrap_or(info.tex_coord()), place)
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
    use super::UvPlace;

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
