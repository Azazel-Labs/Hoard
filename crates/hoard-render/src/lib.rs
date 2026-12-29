//! Headless wgpu renderer for model thumbnails: glTF/GLB in, RGBA image out. (Other formats reach it as a GLB
//! the server makes.)
//!
//! Deliberately small: bakes every mesh primitive of the default scene into world space, frames the model tightly
//! from a 3/4 angle, and shades with base color (factor × texture, with alpha cut-outs and blending; glass, glTF's
//! transmission, as a mostly clear surface that shows edges and a highlight), metalness and roughness (metal
//! reflects in its own color) and normal maps, each texture on its own coordinates and sampler, under a soft
//! sky/ground light and a key light over the camera's shoulder, tone mapped like the browser viewer (Khronos PBR
//! Neutral), so a thumbnail looks like the model does when opened. No skinning or morph targets (meshes render in
//! bind pose).
//!
//! On machines without a GPU it runs on Mesa's lavapipe (software Vulkan) or any other adapter wgpu finds,
//! including the fallback adapter.
//!
//! [`sphere`] renders material swatches on the CPU, with no GPU at all.

use std::path::Path;

use anyhow::{Context, Result, bail};
use glam::Vec3;
use wgpu::util::DeviceExt;

use bake::bake;
use framing::{camera, centroid, clip_cameras, draw_trail, room, tiles, trail};

mod bake;
mod framing;
mod load;
pub mod measured;
pub mod placement;
pub mod sphere;
pub mod turntable;

pub use bake::{Finish, UNKNOWN, painted_materials, paints, stand_in, stand_in_name};
pub use measured::{Measured, NoSuchObject, Object};

const RENDER_SIZE: u32 = 512;
const SAMPLES: u32 = 4;
const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

const SHADER: &str = include_str!("shader.wgsl");

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 3],
    normal: [f32; 3],
    /// Where each of the surface's textures reads, by role ([`COLOR`], [`METAL_ROUGH`], [`NORMAL`]): each map has
    /// its own coordinate set and its own `KHR_texture_transform`, applied once when the model is baked.
    uv: [[f32; 2]; 3],
    /// The model's own color here, linear (glTF's `COLOR_0`), multiplying the material's: white where it has none.
    /// Its alpha is already 1 on a surface that's solid (`OPAQUE`), where glTF says it counts for nothing. Sixteen bits a
    /// part, which keeps dark colors smooth in 8 bytes rather than 16, since every vertex of every model carries it.
    color: [u16; 4],
}

impl Vertex {
    /// A vertex whose textures all read the same coordinates, with no color of its own.
    fn new(pos: [f32; 3], normal: [f32; 3], uv: [f32; 2]) -> Self {
        Self { pos, normal, uv: [uv; 3], color: WHITE }
    }
}

/// A vertex with no color of its own.
const WHITE: [u16; 4] = [u16::MAX; 4];

/// A linear color, each part 0 to 1, as [`Vertex::color`] keeps it.
fn unorm16(c: [f32; 4]) -> [u16; 4] {
    c.map(|v| (v.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as u16)
}

/// The texture roles, as indexes into [`Vertex::uv`] and [`Draw::sampling`].
const COLOR: usize = 0;
const METAL_ROUGH: usize = 1;
const NORMAL: usize = 2;

/// How a texture is read where it's drawn, as its glTF sampler says: how it wraps each way, and whether it's
/// enlarged with hard pixel edges (pixel art, `NEAREST`) or smoothly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Sampling {
    wrap: [Wrap; 2],
    sharp: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
enum Wrap {
    #[default]
    Repeat,
    Mirror,
    Clamp,
}

impl Sampling {
    fn sampler(self, device: &wgpu::Device) -> wgpu::Sampler {
        let mode = |w| match w {
            Wrap::Repeat => wgpu::AddressMode::Repeat,
            Wrap::Mirror => wgpu::AddressMode::MirrorRepeat,
            Wrap::Clamp => wgpu::AddressMode::ClampToEdge,
        };
        device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: mode(self.wrap[0]),
            address_mode_v: mode(self.wrap[1]),
            mag_filter: if self.sharp { wgpu::FilterMode::Nearest } else { wgpu::FilterMode::Linear },
            // Textures are scaled down before upload and have no mipmaps: shrinking stays smooth either way.
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        })
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    light_dir: [f32; 4],
    eye: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct MaterialUniform {
    color: [f32; 4],
    flags: [f32; 4],
    glass: [f32; 4],
    finish: [f32; 4],
    through: [f32; 4],
    glow: [f32; 4],
}

/// How a surface's alpha counts, as glTF's `alphaMode` says.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Alpha {
    Opaque,
    /// Cut out below this alpha (leaves, fences).
    Mask(f32),
    /// See-through (glass, water): drawn after everything solid, back to front.
    Blend,
}

/// One draw call's worth of baked geometry.
#[derive(Debug, Clone)]
struct Draw {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    color: [f32; 4],
    texture: Option<usize>,
    alpha: Alpha,
    /// How much light passes through (glTF's `KHR_materials_transmission`): glass, water, clear plastic.
    transmission: f32,
    metallic: f32,
    roughness: f32,
    /// The metallic-roughness texture (roughness in green, metalness in blue), as an image index.
    metallic_roughness: Option<usize>,
    /// The normal map (glTF's `normalTexture`: tangent space, green up), as an image index: the creases, weave and
    /// dents a surface's shape leaves out.
    normal_map: Option<usize>,
    /// How strongly the normal map bends the surface (its `scale`).
    normal_scale: f32,
    /// How each texture is read, by role ([`COLOR`], [`METAL_ROUGH`], [`NORMAL`]).
    sampling: [Sampling; 3],
    /// What the server adds to a material it dresses a model in.
    finish: Finish,
    /// The glow map, as an image index, read where the color texture is (or where it says
    /// itself, with none). Only on a material the server dressed, or one that's black but for its glow.
    glow_map: Option<usize>,
    /// The size of the squares of the checker a surface whose material nobody knows is drawn in, as Unreal draws a
    /// slot with no material: 0 for none (see [`UNKNOWN`] and [`stand_in`]).
    checker: f32,
}

#[cfg(test)]
impl Draw {
    /// Whether its vertices carry colors of their own (glTF's `COLOR_0`), as [`paints`] tells.
    fn painted(&self) -> bool {
        self.vertices.iter().any(|v| v.color[..3] != WHITE[..3])
    }
}

/// How a surface is drawn. One marked see-through (`BLEND`) whose color is solid and whose texture, if it has one,
/// is solid all over is drawn as solid: a see-through surface hides nothing behind it, so a box whose material was
/// exported as `BLEND` by mistake would show its own inside through its walls. Glass (transmission) stays as it is.
fn drawn_alpha(draw: &Draw, images: &[Option<image::RgbaImage>]) -> Alpha {
    let see_through_vertex = draw.vertices.iter().any(|v| v.color[3] < u16::MAX);
    if draw.alpha != Alpha::Blend || draw.color[3] < 1.0 || see_through_vertex || draw.transmission > 0.0 {
        return draw.alpha;
    }
    let solid = match draw.texture {
        None => true,
        Some(i) => images.get(i).and_then(Option::as_ref).is_some_and(|img| img.pixels().all(|p| p.0[3] == 255)),
    };
    if solid { Alpha::Opaque } else { Alpha::Blend }
}

/// Texels at least this opaque, on a see-through surface, are drawn as solid (see `parted` in `render_from`).
const SOLID_ALPHA: f32 = 0.98;

/// A draw's triangles, farthest from `eye` first, so the see-through ones blend over what's behind them.
fn back_to_front(draw: &Draw, eye: Vec3) -> Vec<u32> {
    let tris = draw.indices.as_chunks::<3>().0;
    let far = |t: &[u32; 3]| -> f32 {
        let c = t.iter().map(|&i| Vec3::from(draw.vertices[i as usize].pos)).sum::<Vec3>() / 3.0;
        (c - eye).length_squared()
    };
    let mut order: Vec<(f32, &[u32; 3])> = tris.iter().map(|t| (far(t), t)).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    order.into_iter().flat_map(|(_, t)| *t).collect()
}

/// GPU buffers for one draw.
struct Gpu {
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    count: u32,
    bg: wgpu::BindGroup,
    /// For a glass surface that isn't all glass: its see-through part, drawn with the blended surfaces (`bg` draws
    /// the rest with the solid ones).
    bg_clear: Option<wgpu::BindGroup>,
}

/// The default thumbnail camera: 3/4 view from the front-right, slightly above.
const THREE_QUARTER: Vec3 = Vec3::new(0.75, 0.55, 1.0);
/// Directions for [`Renderer::render_views_file`], in reading order.
const VIEWS: [Vec3; 4] =
    [THREE_QUARTER, Vec3::new(-0.75, 0.45, -1.0), Vec3::new(1.0, 0.12, 0.0), Vec3::new(0.0, 1.0, 0.001)];

/// Reusable GPU state. Create once, render many; `render_*` calls are serialized by the caller.
#[derive(Debug)]
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    /// The same, blending over what's drawn and leaving the depth buffer alone, for see-through surfaces.
    blend_pipeline: wgpu::RenderPipeline,
    globals_layout: wgpu::BindGroupLayout,
    material_layout: wgpu::BindGroupLayout,
    white: wgpu::TextureView,
    adapter_name: String,
    hardware: bool,
    backend: String,
}

impl Renderer {
    /// Find any adapter (hardware, lavapipe, or wgpu's fallback) and build the pipeline.
    pub fn new() -> Result<Self> {
        pollster::block_on(Self::new_async())
    }

    async fn new_async() -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::METAL | wgpu::Backends::DX12 | wgpu::Backends::GL,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = match instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
        {
            Ok(a) => a,
            Err(_) => instance
                .request_adapter(&wgpu::RequestAdapterOptions { force_fallback_adapter: true, ..Default::default() })
                .await
                .context("no GPU adapter found (install a GPU driver or Mesa's lavapipe for software rendering)")?,
        };
        let info = adapter.get_info();
        let adapter_name = info.name.clone();
        // lavapipe/llvmpipe and wgpu's fallback report `Cpu`; anything else is a real (or passed-through) GPU.
        let hardware = matches!(
            info.device_type,
            wgpu::DeviceType::DiscreteGpu | wgpu::DeviceType::IntegratedGpu | wgpu::DeviceType::VirtualGpu
        );
        let backend = info.backend.to_string();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("hoard-render"),
                required_limits: wgpu::Limits::downlevel_defaults(),
                ..Default::default()
            })
            .await?;

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("hoard-render shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let uniform_entry = |binding, visibility| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let sampler_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT)],
        });
        let material_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("material"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::FRAGMENT),
                texture_entry(1),
                sampler_entry(2),
                texture_entry(3),
                texture_entry(4),
                sampler_entry(5),
                sampler_entry(6),
                texture_entry(7),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("hoard-render layout"),
            bind_group_layouts: &[Some(&globals_layout), Some(&material_layout)],
            immediate_size: 0,
        });
        let make_pipeline = |blend: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(if blend { "hoard-render blend pipeline" } else { "hoard-render pipeline" }),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x2, 4 => Float32x2,
                            5 => Unorm16x4
                        ],
                    })],
                },
                primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(!blend),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState { count: SAMPLES, ..Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: COLOR_FORMAT,
                        blend: blend.then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipeline = make_pipeline(false);
        let blend_pipeline = make_pipeline(true);
        let white = upload_rgba(&device, &queue, 1, 1, &[255, 255, 255, 255], true);
        Ok(Self {
            device,
            queue,
            pipeline,
            blend_pipeline,
            globals_layout,
            material_layout,
            white,
            adapter_name,
            hardware,
            backend,
        })
    }

    /// Name of the adapter in use, e.g. "llvmpipe (LLVM 19.1.7, 256 bits)" for lavapipe.
    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    /// Whether the adapter is a GPU (discrete, integrated or virtual) rather than a software rasterizer.
    pub fn is_hardware(&self) -> bool {
        self.hardware
    }

    /// The graphics API in use, e.g. "vulkan".
    pub fn backend(&self) -> &str {
        &self.backend
    }

    /// Render a .gltf/.glb file; external buffers and images resolve relative to its folder.
    pub fn render_file(&self, path: &Path, size: u32) -> Result<image::RgbaImage> {
        let (doc, buffers, images) = load::file(path)?;
        self.render(&bake(&doc, &buffers), &images, size, THREE_QUARTER)
    }

    /// Render a model from four directions (front 3/4, back 3/4, side, top) into a 2x2 sheet of `cell`-sized
    /// tiles. One image a vision model can read in place of four, in the spirit of `Cap3D`'s multi-view captions.
    pub fn render_views_file(&self, path: &Path, cell: u32) -> Result<image::RgbaImage> {
        let (doc, buffers, images) = load::file(path)?;
        let draws = bake(&doc, &buffers);
        let mut sheet = image::RgbaImage::new(cell * 2, cell * 2);
        for (i, dir) in VIEWS.iter().enumerate() {
            let tile = self.render(&draws, &images, cell, *dir)?;
            let (x, y) = ((i as u32 % 2) * cell, (i as u32 / 2) * cell);
            image::imageops::overlay(&mut sheet, &tile, i64::from(x), i64::from(y));
        }
        Ok(sheet)
    }

    /// Render a .gltf/.glb file wearing `color` as its color map, the way the portal shows a model with a material
    /// beside it. `None` when the model has color maps of its own: those are what it shows. Colors painted on its
    /// vertices multiply the one it wears, as glTF has them multiply a texture of its own.
    pub fn render_file_dressed(
        &self,
        path: &Path,
        size: u32,
        color: image::RgbaImage,
    ) -> Result<Option<image::RgbaImage>> {
        let (doc, buffers, images) = load::file(path)?;
        let mut draws = bake(&doc, &buffers);
        if draws.iter().any(|d| d.texture.is_some()) {
            return Ok(None);
        }
        let mut images = images;
        images.push(Some(color));
        for d in &mut draws {
            d.texture = Some(images.len() - 1);
            d.color = [1.0, 1.0, 1.0, d.color[3]];
        }
        self.render(&draws, &images, size, THREE_QUARTER).map(Some)
    }

    /// Render a self-contained GLB (or glTF with embedded data URIs) from memory.
    pub fn render_slice(&self, bytes: &[u8], size: u32) -> Result<image::RgbaImage> {
        let (doc, buffers, images) = load::slice(bytes)?;
        self.render(&bake(&doc, &buffers), &images, size, THREE_QUARTER)
    }

    /// Render the frames of a clip, each a self-contained GLB of the model posed at one moment. A model that stays
    /// where it is gets one camera, so it moves in the picture and the picture doesn't; one that goes somewhere (a
    /// walk, a run, a fall) is followed close in, the room it's drawn in going by behind it.
    /// The frames are one model posed, so they share its textures: those are read from the first.
    pub fn render_frames(&self, frames: &[Vec<u8>], size: u32) -> Result<Vec<image::RgbaImage>> {
        let Some((first, rest)) = frames.split_first() else { return Ok(Vec::new()) };
        let (doc, buffers, images) = load::slice(first)?;
        let mut posed = vec![bake(&doc, &buffers)];
        for f in rest {
            let (doc, buffers) = load::geometry(f)?;
            posed.push(bake(&doc, &buffers));
        }
        let mut images = images;
        let room = room(&posed, THREE_QUARTER, images.len()).context("model has no vertices")?;
        images.push(Some(tiles()));
        let cameras = clip_cameras(&posed, &room, THREE_QUARTER).context("model has no vertices")?;
        let path = trail(&posed);
        posed
            .into_iter()
            .zip(cameras)
            .enumerate()
            .map(|(at, (mut draws, (globals, eye)))| {
                draws.extend(room.iter().cloned());
                let mut img = self.render_from(&draws, &images, size, globals, eye)?;
                if let Some(path) = &path {
                    draw_trail(&mut img, path, at);
                }
                Ok(img)
            })
            .collect()
    }

    fn render(
        &self,
        draws: &[Draw],
        images: &[Option<image::RgbaImage>],
        size: u32,
        dir: Vec3,
    ) -> Result<image::RgbaImage> {
        let all: Vec<&Draw> = draws.iter().collect();
        let (globals, eye) = camera(&all, dir).context("model has no vertices")?;
        self.render_from(draws, images, size, globals, eye)
    }

    #[expect(clippy::too_many_lines, reason = "one linear setup of the frame, its passes and the readback")]
    fn render_from(
        &self,
        draws: &[Draw],
        images: &[Option<image::RgbaImage>],
        size: u32,
        globals: Globals,
        eye: Vec3,
    ) -> Result<image::RgbaImage> {
        if draws.is_empty() {
            bail!("model has no triangle geometry");
        }
        // How each surface is drawn: one marked see-through that nothing on can be is drawn solid.
        let alphas: Vec<Alpha> = draws.iter().map(|d| drawn_alpha(d, images)).collect();

        let d = &self.device;
        let globals_buf = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("globals"),
            contents: bytemuck::bytes_of(&globals),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let globals_bg = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &self.globals_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: globals_buf.as_entire_binding() }],
        });

        // Upload only the images actually used: as base color, and metallic-roughness maps (linear), which set how
        // glossy a surface's reflections are and what of glass lets light through, and normal maps (linear).
        let mut textures: Vec<Option<wgpu::TextureView>> = (0..images.len()).map(|_| None).collect();
        let mut data_textures: Vec<Option<wgpu::TextureView>> = (0..images.len()).map(|_| None).collect();
        let uses = draws.iter().flat_map(|d| {
            [
                d.texture.map(|i| (i, true)),
                d.glow_map.map(|i| (i, true)),
                d.metallic_roughness.map(|i| (i, false)),
                d.normal_map.map(|i| (i, false)),
            ]
        });
        for (i, srgb) in uses.flatten() {
            let slot = if srgb { &mut textures } else { &mut data_textures };
            if slot.get(i).is_some_and(Option::is_none)
                && let Some(Some(img)) = images.get(i)
            {
                // No mipmaps here, and the GPU may take no more than 2048 px: a big texture is scaled down first, which
                // also keeps it from shimmering into noise at thumbnail size.
                let small;
                let img = if img.width().max(img.height()) > MAX_TEXTURE {
                    let k = f64::from(MAX_TEXTURE) / f64::from(img.width().max(img.height()));
                    let (w, h) = (scaled(img.width(), k), scaled(img.height(), k));
                    small = image::imageops::resize(img, w, h, image::imageops::FilterType::Triangle);
                    &small
                } else {
                    img
                };
                slot[i] = Some(upload_rgba(d, &self.queue, img.width(), img.height(), img.as_raw(), srgb));
            }
        }

        // One sampler for each way a texture here is read.
        let mut samplers: std::collections::HashMap<Sampling, wgpu::Sampler> = std::collections::HashMap::new();
        for s in draws.iter().flat_map(|d| d.sampling) {
            samplers.entry(s).or_insert_with(|| s.sampler(d));
        }

        let gpu: Vec<Gpu> = draws
            .iter()
            .zip(&alphas)
            .map(|(draw, &alpha)| {
                let sampler = |role: usize| wgpu::BindingResource::Sampler(&samplers[&draw.sampling[role]]);
                let tex = draw.texture.and_then(|i| textures[i].as_ref());
                let mr = draw.metallic_roughness.and_then(|i| data_textures[i].as_ref());
                let bumps = draw.normal_map.and_then(|i| data_textures[i].as_ref());
                let glow = draw.glow_map.and_then(|i| textures[i].as_ref());
                let finish = &draw.finish;
                let rgb = |[r, g, b]: [f32; 3]| [r, g, b, 0.0];
                let (cutoff, blend) = match alpha {
                    Alpha::Opaque => (0.0, 0.0),
                    Alpha::Mask(c) => (c.max(0.001), 0.0),
                    // Nearly clear texels of a blended surface draw nothing (and so hide nothing behind them).
                    Alpha::Blend => (0.02, 1.0),
                };
                let split = draw.transmission > 0.0 && alpha != Alpha::Blend;
                // A see-through surface that isn't glass (a picture behind a glass pane in one material, a leaf's
                // soft edge): what of it is solid is drawn with the solid surfaces, hiding what's behind it, and only
                // what lets some light through is blended. Blending it all, with nothing hiding anything, would draw
                // its back over its front wherever the triangles came in that order.
                let parted = alpha == Alpha::Blend && draw.transmission <= 0.0;
                let bind = |cutoff: f32, blend: f32, part: f32| {
                    let mat = MaterialUniform {
                        color: draw.color,
                        flags: [f32::from(u8::from(tex.is_some())), cutoff, blend, part],
                        glass: [
                            draw.transmission,
                            draw.roughness,
                            draw.metallic,
                            if bumps.is_some() { draw.normal_scale } else { 0.0 },
                        ],
                        finish: [finish.specular, finish.occlusion, finish.solid.clamp(0.0, 1.0), draw.checker],
                        through: rgb(finish.through),
                        glow: rgb(finish.glow),
                    };
                    let mat_buf = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("material"),
                        contents: bytemuck::bytes_of(&mat),
                        usage: wgpu::BufferUsages::UNIFORM,
                    });
                    d.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("material"),
                        layout: &self.material_layout,
                        entries: &[
                            wgpu::BindGroupEntry { binding: 0, resource: mat_buf.as_entire_binding() },
                            wgpu::BindGroupEntry {
                                binding: 1,
                                resource: wgpu::BindingResource::TextureView(tex.unwrap_or(&self.white)),
                            },
                            wgpu::BindGroupEntry { binding: 2, resource: sampler(COLOR) },
                            wgpu::BindGroupEntry {
                                binding: 3,
                                resource: wgpu::BindingResource::TextureView(mr.unwrap_or(&self.white)),
                            },
                            wgpu::BindGroupEntry {
                                binding: 4,
                                resource: wgpu::BindingResource::TextureView(bumps.unwrap_or(&self.white)),
                            },
                            wgpu::BindGroupEntry { binding: 5, resource: sampler(METAL_ROUGH) },
                            wgpu::BindGroupEntry { binding: 6, resource: sampler(NORMAL) },
                            wgpu::BindGroupEntry {
                                binding: 7,
                                resource: wgpu::BindingResource::TextureView(glow.unwrap_or(&self.white)),
                            },
                        ],
                    })
                };
                Gpu {
                    vb: d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("vertices"),
                        contents: bytemuck::cast_slice(&draw.vertices),
                        usage: wgpu::BufferUsages::VERTEX,
                    }),
                    ib: d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("indices"),
                        contents: bytemuck::cast_slice(&if alpha == Alpha::Blend || split {
                            back_to_front(draw, eye)
                        } else {
                            draw.indices.clone()
                        }),
                        usage: wgpu::BufferUsages::INDEX,
                    }),
                    count: draw.indices.len() as u32,
                    bg: if parted {
                        bind(SOLID_ALPHA, 0.0, 0.0)
                    } else {
                        bind(cutoff, blend, if split { 1.0 } else { 0.0 })
                    },
                    // Glass is see-through whatever its alpha mode says.
                    bg_clear: if parted { Some(bind(0.02, 1.0, 3.0)) } else { split.then(|| bind(0.02, 1.0, 2.0)) },
                }
            })
            .collect();

        let extent = wgpu::Extent3d { width: RENDER_SIZE, height: RENDER_SIZE, depth_or_array_layers: 1 };
        let target = |format, samples, usage| {
            d.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: extent,
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let msaa = target(COLOR_FORMAT, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let resolve = target(COLOR_FORMAT, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let depth = target(DEPTH_FORMAT, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let (msaa_v, resolve_v, depth_v) = (
            msaa.create_view(&wgpu::TextureViewDescriptor::default()),
            resolve.create_view(&wgpu::TextureViewDescriptor::default()),
            depth.create_view(&wgpu::TextureViewDescriptor::default()),
        );

        let bytes_per_row = RENDER_SIZE * 4; // 2048: already a multiple of 256
        let readback = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(bytes_per_row * RENDER_SIZE),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut enc = d.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("thumbnail") });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("thumbnail"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &msaa_v,
                    depth_slice: None,
                    resolve_target: Some(&resolve_v),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_v,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &globals_bg, &[]);
            // Solid surfaces first, then see-through ones, farthest first.
            let solid: Vec<usize> =
                (0..draws.len()).filter(|&i| alphas[i] != Alpha::Blend || gpu[i].bg_clear.is_some()).collect();
            let mut clear: Vec<usize> =
                (0..draws.len()).filter(|&i| alphas[i] == Alpha::Blend || gpu[i].bg_clear.is_some()).collect();
            let nearness = |i: usize| -(centroid(&draws[i]) - eye).length_squared();
            clear.sort_by(|&a, &b| nearness(a).total_cmp(&nearness(b)));
            for (pipeline, list, clear) in [(&self.pipeline, &solid, false), (&self.blend_pipeline, &clear, true)] {
                pass.set_pipeline(pipeline);
                for &i in list {
                    let g = &gpu[i];
                    let bg = if clear { g.bg_clear.as_ref().unwrap_or(&g.bg) } else { &g.bg };
                    pass.set_bind_group(1, bg, &[]);
                    pass.set_vertex_buffer(0, g.vb.slice(..));
                    pass.set_index_buffer(g.ib.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..g.count, 0, 0..1);
                }
            }
        }
        enc.copy_texture_to_buffer(
            resolve.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(RENDER_SIZE),
                },
            },
            extent,
        );
        self.queue.submit([enc.finish()]);

        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        d.poll(wgpu::PollType::wait_indefinitely())?;
        let pixels = slice.get_mapped_range()?.to_vec();
        readback.unmap();

        let img = image::RgbaImage::from_raw(RENDER_SIZE, RENDER_SIZE, pixels).context("readback size mismatch")?;
        // Scale down while still premultiplied (so clear pixels lend no color to the edges), then undo it.
        let mut img = image::imageops::resize(&img, size, size, image::imageops::FilterType::Triangle);
        for p in img.pixels_mut() {
            let a = u32::from(p[3]);
            if a > 0 && a < 255 {
                for c in &mut p.0[..3] {
                    *c = u8::try_from((u32::from(*c) * 255 + a / 2) / a).unwrap_or(255);
                }
            }
        }
        Ok(img)
    }
}

/// The largest texture side uploaded for a render.
const MAX_TEXTURE: u32 = 1024;

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a scaled-down side, between 1 and 1024")]
fn scaled(side: u32, k: f64) -> u32 {
    ((f64::from(side) * k).round() as u32).max(1)
}

/// A texture from 8-bit RGBA: color (`srgb`) or data such as a metallic-roughness map.
fn upload_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    w: u32,
    h: u32,
    rgba: &[u8],
    srgb: bool,
) -> wgpu::TextureView {
    let tex = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some(if srgb { "color" } else { "data" }),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: if srgb { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm },
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        rgba,
    );
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Mat4, Vec2};

    /// A box a unit across and two tall, `y` up from the ground, as one draw.
    /// A jump forward: three units along, one up at the top.
    fn leap(t: f32) -> Vec<Draw> {
        shifted(figure(0.0), Vec3::new(3.0 * t, 4.0 * t * (1.0 - t), 0.0))
    }

    /// A lap of a circle three units across, on the floor.
    fn circle(t: f32) -> Vec<Draw> {
        let a = t * std::f32::consts::TAU;
        shifted(figure(0.0), Vec3::new(1.5 * a.cos(), 0.0, 1.5 * a.sin()))
    }

    #[test]
    fn a_trail_is_drawn_from_the_side_it_goes_most_across_and_not_at_all_when_it_stays_put() {
        let idle: Vec<_> = (0..12).map(|k| figure(0.05 * (k as f32).sin())).collect();
        assert!(trail(&idle).is_none());
        // A fall is seen from the side: straight down.
        let fall = trail(&(0..12).map(|k| figure(-10.0 * k as f32)).collect::<Vec<_>>()).unwrap();
        assert!(fall.iter().all(|p| p.x.abs() < 1e-3));
        assert!(fall[11].y < fall[0].y);
        // A leap from the side, left to right, up and back down.
        let leap = trail(&(0..12).map(|k| leap(k as f32 / 11.0)).collect::<Vec<_>>()).unwrap();
        assert!(leap[11].x > leap[0].x);
        assert!(leap[6].y > leap[0].y && leap[6].y > leap[11].y);
        // A circle on the floor from above: as wide across as along.
        let round = trail(&(0..12).map(|k| circle(k as f32 / 11.0)).collect::<Vec<_>>()).unwrap();
        let span = |f: fn(&Vec2) -> f32| {
            round.iter().map(f).fold(f32::NEG_INFINITY, f32::max) - round.iter().map(f).fold(f32::INFINITY, f32::min)
        };
        assert!(span(|p| p.y) > span(|p| p.x) * 0.8);
    }

    fn figure(y: f32) -> Vec<Draw> {
        let vertices = (0..8)
            .map(|i| {
                Vertex::new(
                    [(i & 1) as f32 - 0.5, y + 2.0 * ((i >> 1) & 1) as f32, ((i >> 2) & 1) as f32 - 0.5],
                    [0.0, 1.0, 0.0],
                    [0.0, 0.0],
                )
            })
            .collect();
        vec![Draw {
            vertices,
            indices: vec![
                0, 1, 3, 0, 3, 2, 4, 6, 7, 4, 7, 5, 0, 4, 5, 0, 5, 1, 2, 3, 7, 2, 7, 6, 0, 2, 6, 0, 6, 4, 1, 5, 7, 1,
                7, 3,
            ],
            color: [0.85, 0.35, 0.25, 1.0],
            texture: None,
            alpha: Alpha::Opaque,
            transmission: 0.0,
            metallic: 0.0,
            roughness: 1.0,
            metallic_roughness: None,
            normal_map: None,
            normal_scale: 1.0,
            sampling: Default::default(),
            finish: Finish::default(),
            glow_map: None,
            checker: 0.0,
        }]
    }

    /// How much of the frame's height the draws take up from this camera.
    fn height_on_screen(draws: &[Draw], globals: &Globals) -> f32 {
        let m = Mat4::from_cols_array_2d(&globals.view_proj);
        let ys = draws.iter().flat_map(|d| &d.vertices).map(|v| m.project_point3(Vec3::from(v.pos)).y);
        let (lo, hi) = ys.fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), y| (lo.min(y), hi.max(y)));
        (hi - lo) / 2.0
    }

    /// Draws a fall and a sway in the room to `HOARD_ROOM_SHOTS` (a folder), to look at: `cargo test -p hoard-render
    /// room_shots -- --ignored`.
    #[test]
    #[ignore = "writes pictures to look at"]
    fn room_shots() {
        let out = std::path::PathBuf::from(std::env::var("HOARD_ROOM_SHOTS").unwrap());
        let r = Renderer::new().unwrap();
        let clips: [(&str, Vec<Vec<Draw>>); 5] = [
            ("fall", (0..12).map(|k| figure(-40.0 * (k as f32 / 11.0).powi(2))).collect()),
            ("walk", (0..12).map(|k| shifted(figure(0.0), Vec3::new(0.6 * k as f32, 0.0, 0.0))).collect()),
            ("leap", (0..12).map(|k| leap(k as f32 / 11.0)).collect()),
            ("circle", (0..12).map(|k| circle(k as f32 / 11.0)).collect()),
            ("idle", (0..12).map(|k| figure(0.05 * (k as f32).sin())).collect()),
        ];
        for (name, frames) in clips {
            let images = vec![Some(tiles())];
            let room = room(&frames, THREE_QUARTER, 0).unwrap();
            let cams = clip_cameras(&frames, &room, THREE_QUARTER).unwrap();
            let path = trail(&frames);
            for (k, (mut f, (g, eye))) in frames.into_iter().zip(cams).enumerate() {
                f.extend(room.iter().cloned());
                let mut img = r.render_from(&f, &images, 256, g, eye).unwrap();
                if let Some(path) = &path {
                    draw_trail(&mut img, path, k);
                }
                img.save(out.join(format!("{name}-{k:02}.png"))).unwrap();
            }
        }
    }

    fn shifted(mut draws: Vec<Draw>, by: Vec3) -> Vec<Draw> {
        for v in draws.iter_mut().flat_map(|d| &mut d.vertices) {
            v.pos = (Vec3::from(v.pos) + by).to_array();
        }
        draws
    }

    #[test]
    fn a_clip_that_stays_put_has_one_camera_and_one_that_travels_is_followed() {
        let standing =
            height_on_screen(&figure(0.0), &camera(&figure(0.0).iter().collect::<Vec<_>>(), THREE_QUARTER).unwrap().0);

        // A hop: one camera for the whole clip, so the picture holds still.
        let hop: Vec<Vec<Draw>> = (0..12).map(|k| figure(0.05 * k as f32)).collect();
        let cams = clip_cameras(&hop, &[], THREE_QUARTER).unwrap();
        assert!(cams.iter().all(|(g, _)| g.view_proj == cams[0].0.view_proj));

        // A fall of twenty times its height, a walk of a little over its height and a lap of a circle: each followed,
        // and drawn nearly as big as standing still rather than framed whole.
        let fall: Vec<Vec<Draw>> = (0..12).map(|k| figure(-40.0 * (k as f32 / 11.0).powi(2))).collect();
        let walk: Vec<Vec<Draw>> =
            (0..12).map(|k| shifted(figure(0.0), Vec3::new(0.25 * k as f32, 0.0, 0.0))).collect();
        let lap: Vec<Vec<Draw>> = (0..12).map(|k| circle(k as f32 / 11.0)).collect();
        for (name, clip) in [("fall", fall), ("walk", walk), ("lap", lap)] {
            let cams = clip_cameras(&clip, &[], THREE_QUARTER).unwrap();
            assert!(cams.iter().any(|(g, _)| g.view_proj != cams[0].0.view_proj), "{name} isn't followed");
            for (frame, (g, _)) in clip.iter().zip(&cams) {
                let h = height_on_screen(frame, g);
                assert!(h > standing * 0.7 && h <= 1.0, "{name}: {h} on screen, {standing} standing");
            }
        }
    }

    #[test]
    fn see_through_triangles_are_drawn_farthest_first() {
        let corner = |z: f32| Vertex::new([0.0, 0.0, z], [0.0, 0.0, 1.0], [0.0, 0.0]);
        let draw = Draw {
            vertices: vec![corner(1.0), corner(1.0), corner(1.0), corner(-1.0), corner(-1.0), corner(-1.0)],
            indices: vec![0, 1, 2, 3, 4, 5],
            color: [1.0; 4],
            texture: None,
            alpha: Alpha::Blend,
            transmission: 0.0,
            metallic: 0.0,
            roughness: 1.0,
            metallic_roughness: None,
            normal_map: None,
            normal_scale: 1.0,
            sampling: Default::default(),
            finish: Finish::default(),
            glow_map: None,
            checker: 0.0,
        };
        assert_eq!(back_to_front(&draw, Vec3::new(0.0, 0.0, 5.0)), [3, 4, 5, 0, 1, 2]);
        assert_eq!(back_to_front(&draw, Vec3::new(0.0, 0.0, -5.0)), [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn glass_is_read_from_transmission() {
        // One triangle, three positions (36 bytes) in an embedded buffer, worn by a glass material.
        let data = "AAAAAAAAAAAAAAAAAACAPwAAAAAAAAAAAAAAAAAAgD8AAAAA";
        let gltf = format!(
            r#"{{"asset":{{"version":"2.0"}},"extensionsUsed":["KHR_materials_transmission"],
            "scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],
            "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"material":0}}]}}],
            "materials":[{{"pbrMetallicRoughness":{{"metallicFactor":0,"roughnessFactor":0.1}},
              "extensions":{{"KHR_materials_transmission":{{"transmissionFactor":0.9}}}}}}],
            "accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3",
              "min":[0,0,0],"max":[1,1,0]}}],
            "bufferViews":[{{"buffer":0,"byteLength":36}}],
            "buffers":[{{"byteLength":36,"uri":"data:application/octet-stream;base64,{data}"}}]}}"#
        );
        let (doc, buffers, _) = gltf::import_slice(gltf.as_bytes()).unwrap();
        let draws = bake(&doc, &buffers);
        assert_eq!(draws.len(), 1);
        let d = &draws[0];
        assert!((d.transmission - 0.9).abs() < 1e-6);
        assert!(d.metallic.abs() < 1e-6 && (d.roughness - 0.1).abs() < 1e-6);
        assert_eq!(d.alpha, Alpha::Opaque, "the alpha mode stays; the renderer splits off the clear part");
    }

    #[test]
    fn a_material_an_exporter_put_in_is_known_by_its_name_and_gray() {
        let gray = [0.8, 0.8, 0.8, 1.0];
        for name in
            ["WorldGridMaterial", "WorldGridMaterial_2", "FBX Default Material 1", "lambert1", "DefaultMaterial"]
        {
            assert!(stand_in(name, gray), "{name}");
        }
        assert!(!stand_in("lambert1", [0.8, 0.1, 0.1, 1.0]), "a color of its own");
        assert!(!stand_in("Body", gray), "a material of the artist's");
    }

    /// A surface nobody knows the material of is drawn in two grays and lines, not in its color; one that's known
    /// isn't.
    #[test]
    fn an_unknown_material_is_drawn_in_a_checker() {
        let Ok(r) = Renderer::new() else { return };
        let mut boxed = figure(0.0);
        boxed[0].color = [1.0; 4];
        boxed[0].checker = 0.25;
        let img = r.render(&boxed, &[], 128, THREE_QUARTER).unwrap();
        if let Ok(dir) = std::env::var("HOARD_RENDER_OUT") {
            img.save(Path::new(&dir).join("checker.png")).unwrap();
        }
        let solid: Vec<u8> = img.pixels().filter(|p| p.0[3] == 255).map(|p| p.0[0]).collect();
        assert_ne!(solid.len(), 0, "nothing drawn");
        let (lo, hi) = (solid.iter().min().unwrap(), solid.iter().max().unwrap());
        assert!(hi - lo > 30, "more than one gray: {lo} to {hi}");
        // On average, as the light on its brightest face can take its lighter gray as far as white.
        let mean = |v: &[u8]| v.iter().map(|&p| f64::from(p)).sum::<f64>() / v.len() as f64;
        boxed[0].checker = 0.0;
        let white = r.render(&boxed, &[], 128, THREE_QUARTER).unwrap();
        let plain: Vec<u8> = white.pixels().filter(|p| p.0[3] == 255).map(|p| p.0[0]).collect();
        let (plain, checked) = (mean(&plain), mean(&solid));
        assert!(plain > checked + 20.0, "drawn in its own color: {plain:.0} against {checked:.0}");
    }

    /// A white surface painted through its vertices is drawn in its paint: red where they're red, and green where
    /// they're green, multiplied by a material color that's yellow.
    #[test]
    fn vertex_colors_multiply_the_material() {
        let Ok(r) = Renderer::new() else { return };
        let mean = |paint: [f32; 4], color: [f32; 4]| {
            let mut boxed = figure(0.0);
            boxed[0].color = color;
            for v in &mut boxed[0].vertices {
                v.color = unorm16(paint);
            }
            let img = r.render(&boxed, &[], 64, THREE_QUARTER).unwrap();
            if let Ok(dir) = std::env::var("HOARD_RENDER_OUT") {
                img.save(Path::new(&dir).join(format!("painted-{paint:?}-{color:?}.png"))).unwrap();
            }
            let solid: Vec<_> = img.pixels().filter(|p| p.0[3] == 255).collect();
            assert_ne!(solid.len(), 0, "nothing drawn");
            [0, 1, 2].map(|c| solid.iter().map(|p| f32::from(p.0[c])).sum::<f32>() / solid.len() as f32)
        };
        // Against each other and the unpainted surface, not fixed levels: the room's reflection adds a white sheen, and
        // how much of one differs between renderers (GitHub's software one leaves 64 of green and blue on red paint).
        let (white, yellow) = ([1.0; 4], [1.0, 1.0, 0.0, 1.0]);
        let [r_, g, b] = mean([1.0, 0.0, 0.0, 1.0], white);
        assert!(r_ > 150.0 && r_ > 2.0 * g && r_ > 2.0 * b, "red paint on white: {r_} {g} {b}");
        let [r_, g, b] = mean([0.0, 1.0, 0.0, 1.0], yellow);
        assert!(g > 150.0 && g > 2.0 * r_ && g > 2.0 * b, "green paint on yellow: {r_} {g} {b}");
        let [plain_r, plain_g, plain_b] = mean(white, yellow);
        let [r_, g, b] = mean([0.0, 0.0, 1.0, 1.0], yellow);
        assert!(
            plain_r > 2.0 * r_ && plain_g > 2.0 * g && b < plain_b + 10.0,
            "blue paint on yellow is black: {r_} {g} {b}, unpainted {plain_r} {plain_g} {plain_b}"
        );
    }

    /// A surface marked see-through whose vertices are see-through somewhere stays see-through.
    #[test]
    fn see_through_paint_keeps_a_blended_surface_blended() {
        let mut boxed = figure(0.0).remove(0);
        boxed.alpha = Alpha::Blend;
        assert_eq!(drawn_alpha(&boxed, &[]), Alpha::Opaque, "solid all over");
        boxed.vertices[0].color[3] = u16::MAX / 2;
        assert_eq!(drawn_alpha(&boxed, &[]), Alpha::Blend);
    }

    /// A material with no finish of its own draws as it always did; one with it glows, lets light through and is
    /// darkened by its occlusion.
    #[test]
    fn a_finish_adds_to_the_light() {
        let Ok(r) = Renderer::new() else { return };
        let level = |finish: Finish| {
            let mut quad = figure(0.0);
            quad[0].color = [0.1, 0.1, 0.1, 1.0];
            quad[0].finish = finish;
            // Occlusion in red: none of the room's light gets here.
            quad[0].metallic_roughness = Some(0);
            let dark = image::RgbaImage::from_pixel(1, 1, image::Rgba([0, 255, 0, 255]));
            let img = r.render(&quad, &[Some(dark)], 64, THREE_QUARTER).unwrap();
            let solid: Vec<_> = img.pixels().filter(|p| p.0[3] == 255).collect();
            assert_ne!(solid.len(), 0, "nothing drawn");
            [0, 1].map(|c| solid.iter().map(|p| f32::from(p.0[c])).sum::<f32>() / solid.len() as f32)
        };
        let plain = level(Finish::default());
        let glowing = level(Finish { glow: [0.0, 0.5, 0.0], ..Finish::default() });
        assert!(glowing[1] > plain[1] + 50.0 && glowing[0] < plain[0] + 5.0, "{glowing:?} {plain:?}");
        let leaf = level(Finish { through: [0.0, 0.3, 0.0], solid: 0.0, ..Finish::default() });
        assert!(leaf[1] > plain[1] + 30.0, "{leaf:?} {plain:?}");
        assert!(level(Finish { occlusion: 1.0, ..Finish::default() })[0] < plain[0] - 10.0);
    }

    /// Red metal reflects the room in red, with no white sheen; red plastic reflects a little of it in white, so
    /// its green shows. Skipped where no GPU or software renderer can be made.
    #[test]
    fn metal_reflects_in_its_own_color() {
        let Ok(r) = Renderer::new() else { return };
        let quad = |metallic: f32| Draw {
            vertices: [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                .map(|[x, y]| Vertex::new([x, y, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0]))
                .to_vec(),
            indices: vec![0, 1, 2, 0, 2, 3],
            color: [0.5, 0.0, 0.0, 1.0],
            texture: None,
            alpha: Alpha::Opaque,
            transmission: 0.0,
            metallic,
            roughness: 1.0,
            metallic_roughness: None,
            normal_map: None,
            normal_scale: 1.0,
            sampling: Default::default(),
            finish: Finish::default(),
            glow_map: None,
            checker: 0.0,
        };
        let green = |metallic: f32| {
            let img = r.render(&[quad(metallic)], &[], 64, THREE_QUARTER).unwrap();
            let solid: Vec<_> = img.pixels().filter(|p| p.0[3] == 255).collect();
            assert_ne!(solid.len(), 0, "nothing drawn");
            solid.iter().map(|p| f32::from(p.0[1])).sum::<f32>() / solid.len() as f32
        };
        let (metal, plastic) = (green(1.0), green(0.0));
        assert!(metal < 8.0, "metal's reflection isn't tinted: green {metal}");
        assert!(plastic > metal + 15.0, "plastic {plastic}, metal {metal}");
    }
}
