//! A material swatch: a sphere shaded on the CPU from a set of PBR maps, for material thumbnails.
//!
//! No GPU and no meshes: every pixel of the sphere is worked out analytically (position, normal, texture
//! coordinates, tangent frame), its maps sampled and lit with the usual metal/roughness model: a GGX key light
//! plus a soft sky and ground. Gloss maps are inverted to roughness, DirectX normal maps have their green flipped,
//! packed maps (ORM, MRA, RMA) are unpacked, and a height or bump map stands in for a missing normal map. Four
//! samples a pixel smooth the edge, which is left transparent. An engine material's numbers (tint, metal, roughness,
//! glow, cutout, tiling) are applied on top of its maps, or stand in for them.
#![expect(
    clippy::many_single_char_names,
    clippy::similar_names,
    reason = "shading maths reads best with its usual names: u, v, n, l, h, dhdu, dhdv"
)]

use std::f32::consts::PI;

use glam::Vec3;
use image::{Rgba, RgbaImage};

/// How a packed map orders its channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Packed {
    /// Red occlusion, green roughness, blue metalness (also "ARM").
    Orm,
    /// Red metalness, green roughness, blue occlusion.
    Mra,
    /// Red roughness, green metalness, blue occlusion.
    Rma,
}

/// The maps a material swatch is shaded with. Any can be missing.
#[derive(Debug, Default)]
pub struct Maps {
    /// sRGB color.
    pub base_color: Option<RgbaImage>,
    pub normal: Option<RgbaImage>,
    /// The normal map is DirectX-style (green points down).
    pub normal_dx: bool,
    /// Roughness, or gloss when `gloss` is set.
    pub roughness: Option<RgbaImage>,
    pub gloss: bool,
    pub metalness: Option<RgbaImage>,
    pub ao: Option<RgbaImage>,
    pub cavity: Option<RgbaImage>,
    /// Height, displacement or bump: only used when there's no normal map.
    pub height: Option<RgbaImage>,
    pub opacity: Option<RgbaImage>,
    /// sRGB color.
    pub emissive: Option<RgbaImage>,
    pub packed: Option<(RgbaImage, Packed)>,
    /// What an engine's material says to draw them with (a Unity `.mat`).
    pub factors: Factors,
}

/// How a material's surface lets light through.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Alpha {
    /// Solid, save where an opacity map says otherwise.
    #[default]
    Opaque,
    /// Cut out where the color's alpha is under this.
    Mask(f32),
    /// See-through by the color's alpha.
    Blend,
}

/// The numbers a material's maps are drawn with, as glTF and game engines give them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Factors {
    /// Linear RGBA multiplying the color map, or the color itself without one.
    pub base_color: Option<[f32; 4]>,
    /// Used where no map says how metal it is.
    pub metallic: Option<f32>,
    /// Used where no map says how rough it is.
    pub roughness: Option<f32>,
    /// Multiplied into the roughness map.
    pub roughness_scale: f32,
    /// How much a surface that isn't metal reflects, on Unreal's scale: 0.5 is the usual 4%.
    pub specular: f32,
    /// Linear color of the light coming through (a leaf), and how solid it is to it: 0 glows evenly, 1 only where it
    /// faces the light.
    pub subsurface: Option<[f32; 3]>,
    pub subsurface_opacity: f32,
    /// Linear, multiplying the emissive map, or the glow itself without one.
    pub emissive: Option<[f32; 3]>,
    pub alpha: Alpha,
    /// The far side's inside shows where the near side is cut out or see-through.
    pub double_sided: bool,
    /// Tiling and offset of the texture coordinates.
    pub uv_scale: [f32; 2],
    pub uv_offset: [f32; 2],
    /// How far the normal map tilts the surface.
    pub normal_scale: f32,
    /// How much of the occlusion map's darkening shows.
    pub occlusion_strength: f32,
}

impl Default for Factors {
    fn default() -> Self {
        Self {
            base_color: None,
            metallic: None,
            roughness: None,
            roughness_scale: 1.0,
            specular: 0.5,
            subsurface: None,
            subsurface_opacity: 1.0,
            emissive: None,
            alpha: Alpha::Opaque,
            double_sided: false,
            uv_scale: [1.0, 1.0],
            uv_offset: [0.0, 0.0],
            normal_scale: 1.0,
            occlusion_strength: 1.0,
        }
    }
}

/// Times the texture wraps around the sphere: twice around and once top to bottom keeps square texels square.
const TILE_U: f32 = 2.0;
/// How bright the key light is.
const KEY: f32 = 2.6;
/// The sphere fills this much of the picture.
const FILL: f32 = 0.92;
const SUPERSAMPLE: u32 = 2;
/// The key light's size, as the least spread of its highlight (GGX alpha): a point of light on a mirror would be too small
/// to see.
const KEY_SIZE: f32 = 0.02;
/// Surfaces smoother than this reflect the [`room`] rather than only the [`sky`].
const CLEAR: f32 = 0.4;

/// A map's values rewritten from sRGB to linear, or back (`to_srgb`), alpha left alone: for one whose engine reads it
/// the other way from how its kind is read here.
pub fn recode(map: &mut RgbaImage, to_srgb: bool) {
    let lut = srgb_lut();
    let table: [u8; 256] = std::array::from_fn(|i| {
        let v = if to_srgb { linear_to_srgb(i as f32 / 255.0) } else { lut[i] };
        (v * 255.0).round() as u8
    });
    for p in map.pixels_mut() {
        for c in &mut p.0[..3] {
            *c = table[usize::from(*c)];
        }
    }
}

/// Render the swatch as a `size` x `size` image with a transparent background.
pub fn render_sphere(maps: &Maps, size: u32) -> RgbaImage {
    render_turned(maps, size, 0.0)
}

/// The swatch turning once about its up axis, as [`crate::turntable`] draws a model: [`crate::turntable::FRAMES`]
/// frames of `cell` pixels, [`crate::turntable::ACROSS`] to a row, each the sphere turned a further step to the left
/// (its right side coming round to the front) under the same light, so the light stays put as the surface goes by.
pub fn render_sphere_turntable(maps: &Maps, cell: u32) -> RgbaImage {
    use crate::turntable::{ACROSS, FRAMES};
    let mut sheet = RgbaImage::new(cell * ACROSS, cell * FRAMES.div_ceil(ACROSS));
    for i in 0..FRAMES {
        let frame = render_turned(maps, cell, i as f32 / FRAMES as f32);
        image::imageops::overlay(&mut sheet, &frame, i64::from(i % ACROSS * cell), i64::from(i / ACROSS * cell));
    }
    sheet
}

/// [`render_sphere`] with the sphere turned `turn` of the way round (0 to 1) about its up axis, right side forward.
fn render_turned(maps: &Maps, size: u32, turn: f32) -> RgbaImage {
    let lut = srgb_lut();
    let mut shader = Shader::new(maps, &lut);
    shader.turn = turn;
    let big = size * SUPERSAMPLE;
    let mut out = RgbaImage::new(size, size);
    for oy in 0..size {
        for ox in 0..size {
            // Premultiplied sum of the samples, so the edge blends into transparency rather than a dark fringe.
            let mut acc = [0.0f32; 4];
            for sy in 0..SUPERSAMPLE {
                for sx in 0..SUPERSAMPLE {
                    let px = (ox * SUPERSAMPLE + sx) as f32 + 0.5;
                    let py = (oy * SUPERSAMPLE + sy) as f32 + 0.5;
                    let x = (px / big as f32 * 2.0 - 1.0) / FILL;
                    let y = (1.0 - py / big as f32 * 2.0) / FILL;
                    if let Some((rgb, a)) = shader.shade(x, y) {
                        acc[0] += rgb.x * a;
                        acc[1] += rgb.y * a;
                        acc[2] += rgb.z * a;
                        acc[3] += a;
                    }
                }
            }
            let n = (SUPERSAMPLE * SUPERSAMPLE) as f32;
            let a = acc[3] / n;
            if a <= 0.0 {
                continue;
            }
            let c = |v: f32| (linear_to_srgb(v / acc[3]) * 255.0).round().clamp(0.0, 255.0) as u8;
            out.put_pixel(ox, oy, Rgba([c(acc[0]), c(acc[1]), c(acc[2]), (a * 255.0).round() as u8]));
        }
    }
    out
}

/// One texture, sampled with bilinear filtering, wrapping across. Top to bottom it wraps when it's tiled that way, and is
/// otherwise clamped, so the poles don't mix its two ends.
struct Tex<'a>(&'a RgbaImage, bool);

impl Tex<'_> {
    fn texel(&self, x: i64, y: i64) -> [f32; 4] {
        let (w, h) = (i64::from(self.0.width()), i64::from(self.0.height()));
        let y = if self.1 { y.rem_euclid(h) } else { y.clamp(0, h - 1) };
        let p = self.0.get_pixel(x.rem_euclid(w) as u32, y as u32).0;
        [f32::from(p[0]), f32::from(p[1]), f32::from(p[2]), f32::from(p[3])]
    }

    /// Bilinear sample at texture coordinates (0..1 across one tile, `v` down from the top), as 0..255 channels.
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let x = u * self.0.width() as f32 - 0.5;
        let y = v * self.0.height() as f32 - 0.5;
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let (a, b, c, d) =
            (self.texel(x0, y0), self.texel(x0 + 1, y0), self.texel(x0, y0 + 1), self.texel(x0 + 1, y0 + 1));
        std::array::from_fn(|i| {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bottom = c[i] + (d[i] - c[i]) * fx;
            top + (bottom - top) * fy
        })
    }

    /// The first channel, 0..1 (gray maps).
    fn value(&self, u: f32, v: f32) -> f32 {
        self.sample(u, v)[0] / 255.0
    }

    fn texel_size(&self) -> (f32, f32) {
        (1.0 / self.0.width().max(1) as f32, 1.0 / self.0.height().max(1) as f32)
    }
}

struct Shader<'a> {
    maps: &'a Maps,
    lut: &'a [f32; 256],
    light: Vec3,
    /// How far round the sphere is turned (0 to 1), which slides the texture across it.
    turn: f32,
}

impl<'a> Shader<'a> {
    fn new(maps: &'a Maps, lut: &'a [f32; 256]) -> Self {
        Self { maps, lut, light: Vec3::new(-0.55, 0.65, 0.75).normalize(), turn: 0.0 }
    }

    fn tex(&self, img: Option<&'a RgbaImage>) -> Option<Tex<'a>> {
        let f = &self.maps.factors;
        let tiled = (f.uv_scale[1] - 1.0).abs() > 1e-4 || f.uv_offset[1].abs() > 1e-4;
        img.filter(|i| i.width() > 0 && i.height() > 0).map(|i| Tex(i, tiled))
    }

    fn srgb(&self, s: [f32; 4]) -> Vec3 {
        let l = |v: f32| self.lut[v.round().clamp(0.0, 255.0) as usize];
        Vec3::new(l(s[0]), l(s[1]), l(s[2]))
    }

    /// Color (linear) and coverage of the sphere at picture coordinates -1..1, or None off the sphere.
    fn shade(&self, x: f32, y: f32) -> Option<(Vec3, f32)> {
        let r2 = x * x + y * y;
        if r2 > 1.0 {
            return None;
        }
        let z = (1.0 - r2).sqrt();
        let (near, a) = self.shade_side(Vec3::new(x, y, z));
        if a >= 1.0 || !self.maps.factors.double_sided {
            return Some((near, a));
        }
        let (far, b) = self.shade_side(Vec3::new(x, y, -z));
        let b = b * (1.0 - a);
        let both = a + b;
        Some((if both > 0.0 { (near * a + far * b) / both } else { near }, both))
    }

    /// [`Self::shade`] for the point of the sphere at `n`. One facing away is seen, and lit, from inside.
    fn shade_side(&self, n: Vec3) -> (Vec3, f32) {
        let fac = &self.maps.factors;
        // The middle of the texture faces front, as in the 3D viewer and Unreal, and the seams between tiles are at the
        // sides: a cutout's picture (a spray of leaves, a decal) is in the middle with nothing around it.
        let u = (n.x.atan2(n.z) / (2.0 * PI) + 0.5 / TILE_U + self.turn) * TILE_U * fac.uv_scale[0] + fac.uv_offset[0];
        // Offsets are given with v up; the sphere's v runs down from the top.
        let v = n.y.clamp(-1.0, 1.0).acos() / PI * fac.uv_scale[1] - fac.uv_offset[1];
        // Along increasing u, and toward the top of the texture (the north pole).
        let tangent = Vec3::new(n.z, 0.0, -n.x).try_normalize().unwrap_or(Vec3::X);
        let bitangent = n.cross(tangent);
        let m = self.maps;

        let tint = fac.base_color.unwrap_or([1.0; 4]);
        let (base, base_alpha) = match self.tex(m.base_color.as_ref()) {
            Some(t) => {
                let s = t.sample(u, v);
                (self.srgb(s) * Vec3::new(tint[0], tint[1], tint[2]), s[3] / 255.0 * tint[3])
            }
            None if fac.base_color.is_some() => (Vec3::new(tint[0], tint[1], tint[2]), tint[3]),
            None => (Vec3::splat(0.6), 1.0),
        };
        let packed = m.packed.as_ref().and_then(|(img, layout)| self.tex(Some(img)).map(|t| (t.sample(u, v), *layout)));
        let (mut ao, mut rough, mut metal) = (1.0, fac.roughness.unwrap_or(0.6), fac.metallic.unwrap_or(0.0));
        if let Some((s, layout)) = packed {
            let c = |i: usize| s[i] / 255.0;
            (ao, rough, metal) = match layout {
                Packed::Orm => (c(0), c(1), c(2)),
                Packed::Mra => (c(2), c(1), c(0)),
                Packed::Rma => (c(2), c(0), c(1)),
            };
        }
        if let Some(t) = self.tex(m.roughness.as_ref()) {
            let r = t.value(u, v);
            rough = if m.gloss { 1.0 - r } else { r } * fac.roughness_scale;
        }
        if let Some(t) = self.tex(m.metalness.as_ref()) {
            metal = t.value(u, v);
        }
        if let Some(t) = self.tex(m.ao.as_ref()) {
            ao = t.value(u, v);
        }
        if let Some(t) = self.tex(m.cavity.as_ref()) {
            ao *= 0.5 + 0.5 * t.value(u, v);
        }
        let ao = 1.0 + fac.occlusion_strength * (ao - 1.0);
        let rough = rough.clamp(0.045, 1.0);

        let shading_normal = if let Some(t) = self.tex(m.normal.as_ref()) {
            let s = t.sample(u, v);
            let mut tn = Vec3::new(s[0] / 127.5 - 1.0, s[1] / 127.5 - 1.0, s[2] / 127.5 - 1.0);
            if m.normal_dx {
                tn.y = -tn.y;
            }
            tn.x *= fac.normal_scale;
            tn.y *= fac.normal_scale;
            (tangent * tn.x + bitangent * tn.y + n * tn.z.max(0.05)).try_normalize().unwrap_or(n)
        } else if let Some(t) = self.tex(m.height.as_ref()) {
            let (du, dv) = t.texel_size();
            let dhdu = t.value(u + du, v) - t.value(u - du, v);
            let dhdv = t.value(u, v + dv) - t.value(u, v - dv);
            let k = 3.0;
            (tangent * (-dhdu * k) + bitangent * (dhdv * k) + n).try_normalize().unwrap_or(n)
        } else {
            n
        };
        let shading_normal = if n.z < 0.0 { -shading_normal } else { shading_normal };

        let view = Vec3::Z;
        let nv = shading_normal.dot(view).max(1e-3);
        let f0 = Vec3::splat(0.08 * fac.specular).lerp(base, metal);
        // Something that reflects next to nothing face on doesn't at its edges either.
        let f90 = (50.0 * f0.max_element()).min(1.0);
        let through = fac.subsurface.map_or(Vec3::ZERO, Vec3::from_array);
        let diffuse = base * (1.0 - metal);

        // Key light: GGX with Smith-Schlick visibility.
        let l = self.light;
        let nl = shading_normal.dot(l).max(0.0);
        let mut color = Vec3::ZERO;
        if nl > 0.0 {
            let h = (l + view).normalize();
            let nh = shading_normal.dot(h).max(0.0);
            let vh = view.dot(h).max(0.0);
            let a2 = (rough * rough).max(KEY_SIZE).powi(2);
            let d = a2 / (PI * (nh * nh * (a2 - 1.0) + 1.0).powi(2));
            let k = (rough + 1.0) * (rough + 1.0) / 8.0;
            let g = (nl / (nl * (1.0 - k) + k)) * (nv / (nv * (1.0 - k) + k));
            let f = f0 + (Vec3::splat(f90) - f0) * (1.0 - vh).powi(5);
            let spec = f * (d * g / (4.0 * nl * nv + 1e-4));
            let kd = Vec3::ONE - f;
            color += (kd * diffuse / PI + spec) * nl * KEY;
        }
        // Light coming through, as Unreal's Subsurface model has it: half as strong as light off the surface, and on the
        // side facing away as well.
        if fac.subsurface.is_some() {
            let solid = fac.subsurface_opacity.clamp(0.0, 1.0);
            let facing = shading_normal.dot((l + view).normalize());
            color += through * ((facing * solid + 1.0 - solid).clamp(0.0, 1.0) / (2.0 * PI) * ao * KEY);
        }

        // Sky and ground: diffuse from the hemisphere, specular from the reflected direction, blurred with roughness.
        let irradiance = sky_irradiance(shading_normal);
        let reflected = (shading_normal * 2.0 * nv - view).normalize();
        let env = sky(reflected).lerp(sky_irradiance(reflected), rough.sqrt());
        let env = env.lerp(room(reflected, l, rough), (1.0 - rough / CLEAR).max(0.0).sqrt());
        let (scale, bias) = env_brdf(rough, nv);
        let spec_occlusion = ao.powf(0.5 + rough);
        color += (diffuse + through) * irradiance * ao + env * (f0 * scale + Vec3::splat(bias * f90)) * spec_occlusion;

        let glow = fac.emissive.map(Vec3::from_array);
        match self.tex(m.emissive.as_ref()) {
            Some(t) => color += self.srgb(t.sample(u, v)) * glow.unwrap_or(Vec3::ONE) * 1.5,
            None => color += glow.unwrap_or(Vec3::ZERO) * 1.5,
        }
        let opacity = self.tex(m.opacity.as_ref()).map(|t| t.value(u, v));
        let alpha = match fac.alpha {
            Alpha::Opaque => opacity.unwrap_or(1.0),
            Alpha::Blend => opacity.unwrap_or(base_alpha),
            Alpha::Mask(cutoff) => f32::from(u8::from(opacity.unwrap_or(base_alpha) >= cutoff)),
        };
        (aces(color), alpha)
    }
}

/// The sky seen in a direction: bright toward the horizon, bluer overhead, a dark warm ground.
fn sky(d: Vec3) -> Vec3 {
    let horizon = Vec3::new(0.95, 0.95, 0.97);
    let zenith = Vec3::new(0.45, 0.55, 0.75);
    let ground = Vec3::new(0.16, 0.14, 0.12);
    if d.y >= 0.0 { horizon.lerp(zenith, d.y.powf(0.6)) } else { horizon.lerp(ground, (-d.y).powf(0.35)) }
}

/// What a smooth surface reflects: a dark room with a pale band at eye level, a blue sky above and a large soft light where
/// the key light is. Metal only looks like metal with something dark and something bright to mirror; the even [`sky`]
/// makes it look like gray paint. Edges blur with roughness.
fn room(d: Vec3, light: Vec3, rough: f32) -> Vec3 {
    let soft = 0.04 + rough;
    let step = |edge: f32, v: f32| {
        let t = ((v - edge) / soft * 0.5 + 0.5).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let floor = Vec3::new(0.035, 0.033, 0.032);
    let wall = Vec3::new(0.10, 0.12, 0.16);
    let above = Vec3::new(0.30, 0.42, 0.62);
    let band = Vec3::new(0.85, 0.87, 0.90);
    let mut c = floor.lerp(wall, step(-0.1, d.y)).lerp(above, step(0.55, d.y));
    c = c.lerp(band, step(0.0, d.y) * (1.0 - step(0.28, d.y)) * 0.8);
    // A square softbox, seen in the light's own frame.
    let across = Vec3::Y.cross(light).normalize();
    let up = light.cross(across);
    let (x, y, z) = (d.dot(across), d.dot(up), d.dot(light));
    let in_box = step(-0.38, -x.abs()) * step(-0.28, -y.abs()) * step(0.0, z);
    c.lerp(Vec3::splat(2.2), in_box)
}

/// Light arriving at a surface facing `n`, averaged over its hemisphere.
fn sky_irradiance(n: Vec3) -> Vec3 {
    let up = Vec3::new(0.72, 0.76, 0.85);
    let down = Vec3::new(0.24, 0.22, 0.2);
    down.lerp(up, 0.5 + 0.5 * n.y)
}

/// Karis' fit of the split-sum environment BRDF: (scale, bias) for F0.
fn env_brdf(rough: f32, nv: f32) -> (f32, f32) {
    let c0 = [-1.0, -0.0275, -0.572, 0.022];
    let c1 = [1.0, 0.0425, 1.04, -0.04];
    let r: [f32; 4] = std::array::from_fn(|i| rough * c0[i] + c1[i]);
    let a004 = (r[0] * r[0]).min((-9.28 * nv).exp2()) * r[0] + r[1];
    (a004 * -1.04 + r[2], a004 * 1.04 + r[3])
}

/// Narkowicz's fit of the ACES filmic curve.
fn aces(c: Vec3) -> Vec3 {
    let f = |x: f32| ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0);
    Vec3::new(f(c.x), f(c.y), f(c.z))
}

fn srgb_lut() -> [f32; 256] {
    std::array::from_fn(|i| {
        let c = i as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    })
}

fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(rgb: [u8; 3]) -> RgbaImage {
        RgbaImage::from_pixel(8, 8, Rgba([rgb[0], rgb[1], rgb[2], 255]))
    }

    #[test]
    fn sphere_on_transparent_background() {
        let img = render_sphere(&Maps { base_color: Some(flat([200, 30, 30])), ..Maps::default() }, 64);
        assert_eq!(img.dimensions(), (64, 64));
        assert_eq!(img.get_pixel(0, 0)[3], 0, "corner is transparent");
        let mid = img.get_pixel(32, 32);
        assert_eq!(mid[3], 255);
        assert!(mid[0] > mid[1] * 2 && mid[0] > mid[2] * 2, "red material reads red: {mid:?}");
    }

    #[test]
    fn gloss_is_inverted_roughness() {
        let shiny_by_gloss = Maps {
            base_color: Some(flat([40, 40, 40])),
            roughness: Some(flat([255, 255, 255])),
            gloss: true,
            ..Maps::default()
        };
        let shiny_by_rough =
            Maps { base_color: Some(flat([40, 40, 40])), roughness: Some(flat([0, 0, 0])), ..Maps::default() };
        assert_eq!(render_sphere(&shiny_by_gloss, 32), render_sphere(&shiny_by_rough, 32));
    }

    #[test]
    fn packed_orm_matches_separate_maps() {
        let packed = Maps {
            base_color: Some(flat([180, 140, 90])),
            packed: Some((flat([255, 100, 200]), Packed::Orm)),
            ..Maps::default()
        };
        let separate = Maps {
            base_color: Some(flat([180, 140, 90])),
            ao: Some(flat([255, 255, 255])),
            roughness: Some(flat([100, 100, 100])),
            metalness: Some(flat([200, 200, 200])),
            ..Maps::default()
        };
        assert_eq!(render_sphere(&packed, 32), render_sphere(&separate, 32));
    }

    #[test]
    fn factors_tint_and_cut_out() {
        let red = Factors { base_color: Some([0.8, 0.02, 0.02, 1.0]), ..Factors::default() };
        let img = render_sphere(&Maps { factors: red, ..Maps::default() }, 32);
        let mid = img.get_pixel(16, 16);
        assert!(mid[0] > mid[1] * 2, "a color without a map is drawn in that color: {mid:?}");
        let hole = Factors { base_color: Some([1.0, 1.0, 1.0, 0.2]), alpha: Alpha::Mask(0.5), ..Factors::default() };
        let img = render_sphere(&Maps { base_color: Some(flat([90, 90, 90])), factors: hole, ..Maps::default() }, 32);
        assert_eq!(img.get_pixel(16, 16)[3], 0, "under the cutoff it's cut away");
    }

    /// The average of a swatch's pixels, 0 to 255 a channel.
    fn mean(maps: &Maps) -> [f32; 3] {
        let img = render_sphere(maps, 32);
        let on: Vec<_> = img.pixels().filter(|p| p[3] == 255).collect();
        std::array::from_fn(|c| on.iter().map(|p| f32::from(p[c])).sum::<f32>() / on.len() as f32)
    }

    #[test]
    fn a_roughness_map_is_scaled() {
        let scaled = |v: u8, roughness_scale| {
            let factors = Factors { roughness_scale, ..Factors::default() };
            render_sphere(&Maps { roughness: Some(flat([v; 3])), factors, ..Maps::default() }, 32)
        };
        assert_eq!(scaled(60, 2.0), scaled(120, 1.0));
        assert_eq!(scaled(200, 2.0), scaled(255, 1.0), "no rougher than rough");
    }

    #[test]
    fn less_specular_reflects_less() {
        let black = |specular| {
            let factors = Factors { roughness: Some(0.3), specular, ..Factors::default() };
            mean(&Maps { base_color: Some(flat([0; 3])), factors, ..Maps::default() })[1]
        };
        assert!(black(0.5) > black(0.05) && black(0.05) > black(0.0));
        assert!(black(0.0) < 1.0, "none at all");
    }

    #[test]
    fn light_comes_through_in_its_color() {
        let leaf = |subsurface| {
            let factors = Factors { subsurface, subsurface_opacity: 0.2, ..Factors::default() };
            mean(&Maps { base_color: Some(flat([60, 90, 40])), factors, ..Maps::default() })
        };
        let (plain, lit) = (leaf(None), leaf(Some([0.0, 0.5, 0.0])));
        assert!(lit[1] > plain[1] + 30.0, "{plain:?} {lit:?}");
        assert!((lit[2] - plain[2]).abs() < 1.0, "no blue comes through");
    }

    #[test]
    fn smooth_metal_mirrors_light_and_dark() {
        // The darkest and brightest of a ball of gray metal.
        let range = |rough: u8| {
            let maps = Maps {
                base_color: Some(flat([180; 3])),
                metalness: Some(flat([255; 3])),
                roughness: Some(flat([rough; 3])),
                ..Maps::default()
            };
            let img = render_sphere(&maps, 64);
            let on = || img.pixels().filter(|p| p[3] == 255).map(|p| p[1]);
            (on().min().unwrap(), on().max().unwrap())
        };
        let (smooth, rough) = (range(10), range(200));
        assert!(smooth.0 < 60 && smooth.1 > 240, "{smooth:?}");
        assert!(rough.0 > smooth.0 + 30 && rough.1 < smooth.1, "{rough:?}");
    }

    #[test]
    fn tiles_down_as_well_as_across() {
        // Red over green, four times: both show in the lower half.
        let mut img = flat([200, 20, 20]);
        for (x, y) in (4..8).flat_map(|y| (0..8).map(move |x| (x, y))) {
            img.put_pixel(x, y, Rgba([20, 200, 20, 255]));
        }
        let factors = Factors { uv_scale: [1.0, 4.0], ..Factors::default() };
        let out = render_sphere(&Maps { base_color: Some(img), factors, ..Maps::default() }, 64);
        let low = || (34..60).map(|y| out.get_pixel(32, y));
        assert!(low().any(|p| p[0] > p[1]) && low().any(|p| p[1] > p[0]));
    }

    #[test]
    fn a_cutout_faces_front() {
        // Clear but for its middle, as a leaf's or a decal's texture is.
        let mut leaf = RgbaImage::new(64, 64);
        for (x, y) in (24..40).flat_map(|y| (24..40).map(move |x| (x, y))) {
            leaf.put_pixel(x, y, Rgba([60, 180, 60, 255]));
        }
        let factors = Factors { alpha: Alpha::Mask(0.5), ..Factors::default() };
        let img = render_sphere(&Maps { base_color: Some(leaf), factors, ..Maps::default() }, 64);
        assert_eq!(img.get_pixel(32, 32)[3], 255);
        assert_eq!(img.get_pixel(32, 8)[3], 0);
    }

    #[test]
    fn the_inside_shows_through_when_double_sided() {
        // Clear but for a stripe off to one side, so the far side's doesn't hide behind the near one's.
        let mut leaf = RgbaImage::new(64, 8);
        for y in 0..8 {
            for x in 36..48 {
                leaf.put_pixel(x, y, Rgba([60, 180, 60, 255]));
            }
        }
        let covered = |double_sided| {
            let factors = Factors { alpha: Alpha::Mask(0.5), double_sided, ..Factors::default() };
            let img = render_sphere(&Maps { base_color: Some(leaf.clone()), factors, ..Maps::default() }, 64);
            img.pixels().filter(|p| p[3] > 0).count()
        };
        assert!(covered(true) > covered(false) && covered(false) > 0);
    }

    #[test]
    fn recoding_moves_values_and_leaves_alpha() {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba([188, 0, 255, 100]));
        recode(&mut img, false);
        assert_eq!(img.get_pixel(0, 0).0, [128, 0, 255, 100]);
        recode(&mut img, true);
        assert_eq!(img.get_pixel(0, 0).0, [188, 0, 255, 100]);
    }

    #[test]
    fn dx_normals_flip_green() {
        // A normal map tilted "up" in OpenGL terms is tilted "down" read as DirectX: the lit side moves.
        let tilted = flat([128, 200, 200]);
        let gl = render_sphere(&Maps { normal: Some(tilted.clone()), ..Maps::default() }, 32);
        let dx = render_sphere(&Maps { normal: Some(tilted), normal_dx: true, ..Maps::default() }, 32);
        assert_ne!(gl, dx);
    }
}
