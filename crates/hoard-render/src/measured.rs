//! The measured view strip: one picture an agent can read a model's size and shape from without opening it. Six
//! panels side by side: a 3/4 view, then flat (orthographic) front, right, back, left and top views, all five at one scale
//! over one grid, so a length in one is the same length in the others. The grid starts at the model's floor under the
//! middle of its footprint (10 cm squares, a bolder line every 50 cm, for anything up to a few meters; centimeters
//! or meters for the very small or large), and the floor line is drawn dark in the side views. Labels name each
//! view, the model's size and the grid.
//!
//! Front is +Z (glTF's forward), so the right side is seen from +X and the top has the front at the bottom.

use anyhow::{Context as _, Result};
use glam::Vec3;
use image::{Rgba, RgbaImage};

use super::{Draw, Globals, Renderer, THREE_QUARTER};

/// A panel's side, in pixels.
pub const CELL: u32 = 512;
/// How much of an orthographic panel the model's longest side takes.
const FILL: f32 = 0.86;
/// The fewest grid squares across a panel: the grid is the coarsest step that still gives this many (so between 4 and
/// 40 lines, 10 cm squares for anything from about 40 cm to 4 m across).
const MIN_SQUARES: f32 = 4.0;
/// Grid steps to choose from, in meters.
const STEPS: [f32; 5] = [0.01, 0.1, 1.0, 10.0, 100.0];
/// Every this many grid lines one is bolder.
const MAJOR_EVERY: i64 = 5;

const BACKGROUND: Rgba<u8> = Rgba([206, 206, 211, 255]);
const MINOR: Rgba<u8> = Rgba([188, 188, 194, 255]);
const MAJOR: Rgba<u8> = Rgba([160, 160, 167, 255]);
const FLOOR: Rgba<u8> = Rgba([64, 64, 70, 255]);
const DIVIDER: Rgba<u8> = Rgba([150, 150, 156, 255]);
const INK: Rgba<u8> = Rgba([40, 40, 46, 255]);

/// What the strip measured, in the model's own meters (Y up, front +Z).
#[derive(Debug, Clone, PartialEq)]
pub struct Measured {
    /// Width (x), height (y) and depth (z).
    pub size: [f32; 3],
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// The grid's square, in meters (a bolder line every five).
    pub grid_m: f32,
    /// The separate things the file holds (see [`Renderer::render_measured_file`]), when there's more than one.
    pub objects: Vec<Object>,
    /// How much room the model's material takes, in cubic meters, when its surface is closed (so it has an inside
    /// to measure); `None` for a surface with holes or no thickness, whose volume means nothing.
    pub volume_m3: Option<f32>,
    /// The area of its surface, in square meters, each face counted once.
    pub area_m2: f32,
}

/// One of the separate things a file holds, and its size.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub name: String,
    pub size: [f32; 3],
}

/// Asked for an object the file doesn't hold, by name: the names it does hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoSuchObject {
    pub wanted: String,
    pub names: Vec<String>,
}

impl std::fmt::Display for NoSuchObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the file has no object named {:?} (it has {})", self.wanted, self.names.join(", "))
    }
}

impl std::error::Error for NoSuchObject {}

/// `name`, or `name 2`, `name 3`… when one of `objects` already has it.
fn unique_name(name: String, objects: &[Object]) -> String {
    let taken = |n: &str| objects.iter().any(|o| o.name.eq_ignore_ascii_case(n));
    if !taken(&name) {
        return name;
    }
    (2..=objects.len() + 1).map(|k| format!("{name} {k}")).find(|n| !taken(n)).unwrap_or(name)
}

/// One flat view: the direction the camera looks from and which way is up on screen.
struct Side {
    name: &'static str,
    from: Vec3,
    up: Vec3,
    /// Whether the floor shows as a line (it does from the side, not from above).
    floor: bool,
}

impl Side {
    /// The flat camera for this side: seen from far off along `from`, aimed at `middle`, `half` meters each way from
    /// it in view, for a model `radius` meters round. The light comes from up and to the right of the camera.
    fn camera(&self, middle: Vec3, radius: f32, half: f32) -> (Globals, Vec3) {
        let right = self.up.cross(self.from).normalize();
        let eye = middle + self.from * radius * 3.0;
        let view = glam::camera::rh::view::look_at_mat4(eye, middle, self.up);
        let proj = glam::camera::rh::proj::directx::orthographic(-half, half, -half, half, radius * 1.5, radius * 4.5);
        let light = (right * 1.2 + self.up * 1.6 + self.from * 2.6).normalize();
        let g = Globals {
            view_proj: (proj * view).to_cols_array_2d(),
            light_dir: [light.x, light.y, light.z, 0.0],
            eye: [eye.x, eye.y, eye.z, 1.0],
        };
        (g, eye)
    }
}

const SIDES: [Side; 5] = [
    Side { name: "front", from: Vec3::Z, up: Vec3::Y, floor: true },
    Side { name: "right", from: Vec3::X, up: Vec3::Y, floor: true },
    Side { name: "back", from: Vec3::NEG_Z, up: Vec3::Y, floor: true },
    Side { name: "left", from: Vec3::NEG_X, up: Vec3::Y, floor: true },
    Side { name: "top - front at bottom", from: Vec3::Y, up: Vec3::NEG_Z, floor: false },
];

impl Renderer {
    /// The measured view strip of a .gltf/.glb file (see the module's docs), [`CELL`] pixels tall and six times
    /// as wide, and what it measured.
    ///
    /// A file can hold several separate things (a kit, or a dumpster with its two lids as pieces of their own), each
    /// a top-level node of its scene. With `object`, only the one of that name is drawn, where it stands in the file;
    /// without, all of them are. Either way, when there's more than one, they're listed with their sizes.
    ///
    /// `turn` is degrees about the up axis, counterclockwise seen from above, to bring the model's real front to
    /// the front view: -90 when its front faces +X (the right view), 90 for -X, 180 for -Z.
    pub fn render_measured_file(
        &self,
        path: &std::path::Path,
        object: Option<&str>,
        turn: f32,
    ) -> Result<(RgbaImage, Measured)> {
        let (doc, buffers, images) = super::load::file(path)?;
        let found = super::bake::objects(&doc);
        let mut objects = Vec::new();
        let mut chosen = None;
        for (at, (node, above)) in found.iter().enumerate() {
            let mut draws = super::bake::bake_object(node, *above, &buffers);
            turned(&mut draws, turn);
            if let Some((lo, hi)) = extent(&draws) {
                // Two things of one name are told apart by a number, so each can be asked for.
                let name = unique_name(super::bake::object_name(node, at), &objects);
                if chosen.is_none() && object.is_some_and(|o| o.eq_ignore_ascii_case(&name)) {
                    chosen = Some(draws);
                }
                objects.push(Object { name, size: (hi - lo).to_array() });
            }
        }
        let draws = if let Some(want) = object {
            chosen.ok_or_else(|| NoSuchObject {
                wanted: want.to_owned(),
                names: objects.iter().map(|o| o.name.clone()).collect(),
            })?
        } else {
            let mut all = super::bake::bake(&doc, &buffers);
            turned(&mut all, turn);
            all
        };
        let (img, mut measured) = self.render_measured(&draws, &images)?;
        if objects.len() > 1 {
            measured.objects = objects;
        }
        Ok((img, measured))
    }

    /// Draw a .gltf/.glb file's flat front view alone, as the measured strip's front panel shows it ([`CELL`]
    /// pixels, the model at the strip's scale) but with nothing behind it: no grid, no labels, a clear background. For
    /// a grid of models seen from the front. `turn` is as for [`Renderer::render_measured_file`].
    pub fn render_front_file(&self, path: &std::path::Path, turn: f32) -> Result<RgbaImage> {
        let (doc, buffers, images) = super::load::file(path)?;
        let mut draws = super::bake::bake(&doc, &buffers);
        turned(&mut draws, turn);
        let (lo, hi) = extent(&draws).context("model has no vertices")?;
        let size = hi - lo;
        let span = (size.max_element() / FILL).max(1e-4);
        let radius = (size.length() / 2.0).max(1e-4);
        let (g, eye) = SIDES[0].camera((lo + hi) / 2.0, radius, span / 2.0);
        self.render_from(&draws, &images, CELL, g, eye)
    }

    pub(crate) fn render_measured(
        &self,
        draws: &[Draw],
        images: &[Option<RgbaImage>],
    ) -> Result<(RgbaImage, Measured)> {
        let (lo, hi) = extent(draws).context("model has no vertices")?;
        let size = hi - lo;
        let span = (size.max_element() / FILL).max(1e-4);
        let px = CELL as f32 / span;
        let grid = grid_step(span);
        let middle = (lo + hi) / 2.0;
        // Where the grid starts: the floor under the middle of the footprint.
        let origin = Vec3::new(middle.x, lo.y, middle.z);

        let mut strip = RgbaImage::from_pixel(CELL * (SIDES.len() as u32 + 1), CELL, BACKGROUND);

        let all: Vec<&Draw> = draws.iter().collect();
        let (globals, eye) = super::framing::camera(&all, THREE_QUARTER).context("model has no vertices")?;
        let shrunk = super::Shrunk::new(images);
        let three_quarter = self.render_shrunk(draws, &shrunk, CELL, globals, eye)?;
        image::imageops::overlay(&mut strip, &three_quarter, 0, 0);
        text(&mut strip, 10, 10, "3/4");
        let dims = format!("W {} x H {} x D {}", length(size.x), length(size.y), length(size.z));
        text(&mut strip, 10, i64::from(CELL) - 24, &dims);

        let radius = (size.length() / 2.0).max(1e-4);
        for (i, side) in SIDES.iter().enumerate() {
            let x0 = CELL * (i as u32 + 1);
            let right = side.up.cross(side.from).normalize();
            let half = span / 2.0;
            let (g, eye) = side.camera(middle, radius, half);
            let picture = self.render_shrunk(draws, &shrunk, CELL, g, eye)?;
            // Where the middle of the panel is on the grid, across and up.
            let at = middle - origin;
            let plane = Plane { x0, across: at.dot(right), up: at.dot(side.up), half, px };
            plane.grid(&mut strip, grid, side.floor);
            image::imageops::overlay(&mut strip, &picture, i64::from(x0), 0);
            for y in 0..CELL {
                strip.put_pixel(x0, y, DIVIDER);
            }
            text(&mut strip, i64::from(x0) + 10, 10, side.name);
        }
        let grid_note = format!("grid {}, bold every {}", length(grid), length(grid * MAJOR_EVERY as f32));
        text(&mut strip, i64::from(CELL) + 10, i64::from(CELL) - 24, &grid_note);

        let (volume, area) = solid_volume(draws);
        Ok((
            strip,
            Measured {
                size: size.to_array(),
                min: lo.to_array(),
                max: hi.to_array(),
                grid_m: grid,
                objects: Vec::new(),
                volume_m3: volume,
                area_m2: area,
            },
        ))
    }
}

/// The grid's square for a panel `span` meters across: the coarsest of [`STEPS`] that fits [`MIN_SQUARES`].
fn grid_step(span: f32) -> f32 {
    STEPS.iter().rev().copied().find(|s| span / s >= MIN_SQUARES).unwrap_or(STEPS[0])
}

/// The draws turned `degrees` about the up axis (counterclockwise seen from above), normals with them.
pub(super) fn turned(draws: &mut [Draw], degrees: f32) {
    if degrees.rem_euclid(360.0).abs() < 1e-3 {
        return;
    }
    let q = glam::Quat::from_rotation_y(degrees.to_radians());
    for v in draws.iter_mut().flat_map(|d| &mut d.vertices) {
        v.pos = (q * Vec3::from(v.pos)).to_array();
        v.normal = (q * Vec3::from(v.normal)).to_array();
    }
}

/// The share of a surface's edges that may be open (a seam that doesn't quite meet, a missing cap on a hidden
/// side) and still have its volume measured.
const OPEN_EDGES: f32 = 0.005;

/// The volume a closed surface holds (vertices at the same place, to a hundred-thousandth of the model's size,
/// count as one, since files split them along texture seams), by the divergence theorem: the signed volumes of the
/// tetrahedra each triangle makes with the middle of the model add up to what's inside. Measured from the middle,
/// not the file's origin, so the few open edges allowed (see [`OPEN_EDGES`]) cost little however far from the origin
/// the model stands; and each connected part is counted on its own, so parts wound opposite ways add up rather than
/// cancel out. `None` when more than [`OPEN_EDGES`] of its edges belong to one triangle only (it has holes, or is a
/// sheet with no thickness), or it holds nothing. Also the surface's area, each triangle counted once.
fn solid_volume(draws: &[Draw]) -> (Option<f32>, f32) {
    use std::collections::HashMap;
    let Some((lo, hi)) = extent(draws) else { return (None, 0.0) };
    let step = ((hi - lo).max_element() * 1e-5).max(1e-9);
    let middle = glam::DVec3::from((lo + hi) / 2.0);
    let mut ids: HashMap<(i64, i64, i64), u32> = HashMap::new();
    let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
    // Each triangle's signed volume and one of its corners, to sum by part once the parts are known.
    let mut tets: Vec<(u32, f64)> = Vec::new();
    let mut area = 0f64;
    for d in draws {
        let id: Vec<u32> = d
            .vertices
            .iter()
            .map(|v| {
                let key = (v.pos.map(|c| (c / step).round() as i64)).into();
                let next = ids.len() as u32;
                *ids.entry(key).or_insert(next)
            })
            .collect();
        for t in d.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| i as usize);
            let (ia, ib, ic) = (id[a], id[b], id[c]);
            if ia == ib || ib == ic || ia == ic {
                continue;
            }
            for (p, q) in [(ia, ib), (ib, ic), (ic, ia)] {
                *edges.entry((p.min(q), p.max(q))).or_insert(0) += 1;
            }
            let [pa, pb, pc] = [a, b, c].map(|i| glam::DVec3::from(Vec3::from(d.vertices[i].pos)) - middle);
            tets.push((ia, pa.dot(pb.cross(pc)) / 6.0));
            area += (pb - pa).cross(pc - pa).length() / 2.0;
        }
    }
    let open = edges.values().filter(|&&n| n == 1).count();
    let closed = !edges.is_empty() && (open as f32) <= edges.len() as f32 * OPEN_EDGES;
    // The connected parts: vertices joined by an edge are in one.
    let mut parent: Vec<u32> = (0..ids.len() as u32).collect();
    for &(p, q) in edges.keys() {
        let (rp, rq) = (root(&mut parent, p), root(&mut parent, q));
        if rp != rq {
            parent[rp as usize] = rq;
        }
    }
    let mut parts: HashMap<u32, f64> = HashMap::new();
    for (corner, v) in tets {
        *parts.entry(root(&mut parent, corner)).or_insert(0.0) += v;
    }
    let volume = parts.values().map(|v| v.abs()).sum::<f64>() as f32;
    ((closed && volume > 0.0).then_some(volume), area as f32)
}

/// The part vertex `i` is in: the root of its tree in `parent`, halving the way there as it goes.
fn root(parent: &mut [u32], mut i: u32) -> u32 {
    while parent[i as usize] != i {
        parent[i as usize] = parent[parent[i as usize] as usize];
        i = parent[i as usize];
    }
    i
}

/// The box around every vertex.
fn extent(draws: &[Draw]) -> Option<(Vec3, Vec3)> {
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for p in draws.iter().flat_map(|d| &d.vertices).map(|v| Vec3::from(v.pos)) {
        lo = lo.min(p);
        hi = hi.max(p);
    }
    (lo.is_finite() && hi.is_finite()).then_some((lo, hi))
}

/// A length as a person writes it: whole centimeters under 10 m (tenths under 2 cm), meters above.
fn length(m: f32) -> String {
    if m >= 10.0 {
        let s = format!("{m:.2}");
        format!("{} m", s.trim_end_matches('0').trim_end_matches('.'))
    } else if m >= 0.02 {
        format!("{} cm", (m * 100.0).round())
    } else {
        let s = format!("{:.1}", m * 100.0);
        format!("{} cm", s.trim_end_matches('0').trim_end_matches('.'))
    }
}

/// An orthographic panel's place on the grid.
struct Plane {
    /// The panel's left edge in the strip.
    x0: u32,
    /// The panel's middle, in meters from the grid's start, across and up.
    across: f32,
    up: f32,
    /// Half the panel's side, in meters.
    half: f32,
    /// Pixels per meter.
    px: f32,
}

impl Plane {
    fn grid(&self, img: &mut RgbaImage, step: f32, floor: bool) {
        let cell = CELL as f32;
        // Meters from the grid's start to a pixel column or row, and back.
        let col = |m: f32| ((m - (self.across - self.half)) * self.px).round() as i64;
        let row = |m: f32| ((self.up + self.half - m) * self.px).round() as i64;
        let (left, right) = (self.across - self.half, self.across + self.half);
        let (bottom, top) = (self.up - self.half, self.up + self.half);
        let lines = |lo: f32, hi: f32| ((lo / step).ceil() as i64)..=((hi / step).floor() as i64);
        let shade = |k: i64| if k % MAJOR_EVERY == 0 { MAJOR } else { MINOR };
        for k in lines(left, right) {
            let x = col(k as f32 * step);
            if (0..cell as i64).contains(&x) {
                for y in 0..CELL {
                    img.put_pixel(self.x0 + x as u32, y, shade(k));
                }
            }
        }
        for k in lines(bottom, top) {
            let y = row(k as f32 * step);
            if (0..cell as i64).contains(&y) {
                for x in 0..CELL {
                    img.put_pixel(self.x0 + x, y as u32, shade(k));
                }
            }
        }
        if floor {
            let y = row(0.0);
            for y in [y, y + 1] {
                if (0..cell as i64).contains(&y) {
                    for x in 0..CELL {
                        img.put_pixel(self.x0 + x, y as u32, FLOOR);
                    }
                }
            }
        }
    }
}

/// Pixels per font pixel.
const SCALE: i64 = 2;

/// Write `s` with its top left at (`x`, `y`), on a backing of the background so it reads over the grid or the model.
fn text(img: &mut RgbaImage, x: i64, y: i64, s: &str) {
    let advance = 6 * SCALE;
    let width = advance * s.chars().count() as i64;
    for by in (y - 3)..(y + 9 * SCALE + 2) {
        for bx in (x - 4)..(x + width + 2) {
            set(img, bx, by, BACKGROUND);
        }
    }
    for (i, c) in s.chars().enumerate() {
        let rows = glyph(c);
        // Letters with a tail sit two rows lower, below the line.
        let drop = if matches!(c, 'g' | 'p' | 'y') { 2 } else { 0 };
        for (r, bits) in rows.iter().enumerate() {
            for col in 0..5 {
                if bits & (0b10000 >> col) != 0 {
                    for dy in 0..SCALE {
                        for dx in 0..SCALE {
                            set(
                                img,
                                x + i as i64 * advance + col * SCALE + dx,
                                y + (r as i64 + drop) * SCALE + dy,
                                INK,
                            );
                        }
                    }
                }
            }
        }
    }
}

fn set(img: &mut RgbaImage, x: i64, y: i64, c: Rgba<u8>) {
    if x >= 0 && y >= 0 && (x as u32) < img.width() && (y as u32) < img.height() {
        img.put_pixel(x as u32, y as u32, c);
    }
}

/// A 5×7 bitmap of the characters the labels use (rows top to bottom, the leftmost pixel the highest bit). Others
/// draw blank. `g`, `p` and `y` are drawn two rows lower (see [`text`]).
fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        '.' => [0, 0, 0, 0, 0, 0b01100, 0b01100],
        ',' => [0, 0, 0, 0, 0b01100, 0b00100, 0b01000],
        '/' => [0b00001, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b10000],
        '-' => [0, 0, 0, 0b11111, 0, 0, 0],
        'x' => [0, 0, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'a' => [0, 0, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111],
        'b' => [0b10000, 0b10000, 0b10110, 0b11001, 0b10001, 0b10001, 0b11110],
        'c' => [0, 0, 0b01110, 0b10000, 0b10000, 0b10001, 0b01110],
        'd' => [0b00001, 0b00001, 0b01101, 0b10011, 0b10001, 0b10001, 0b01111],
        'e' => [0, 0, 0b01110, 0b10001, 0b11111, 0b10000, 0b01110],
        'f' => [0b00110, 0b01001, 0b01000, 0b11100, 0b01000, 0b01000, 0b01000],
        'g' => [0, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b01110],
        'h' => [0b10000, 0b10000, 0b10110, 0b11001, 0b10001, 0b10001, 0b10001],
        'i' => [0b00100, 0, 0b01100, 0b00100, 0b00100, 0b00100, 0b01110],
        'k' => [0b10000, 0b10000, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010],
        'l' => [0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'm' => [0, 0, 0b11010, 0b10101, 0b10101, 0b10001, 0b10001],
        'n' => [0, 0, 0b10110, 0b11001, 0b10001, 0b10001, 0b10001],
        'o' => [0, 0, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110],
        'p' => [0, 0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000],
        'r' => [0, 0, 0b10110, 0b11001, 0b10000, 0b10000, 0b10000],
        's' => [0, 0, 0b01110, 0b10000, 0b01110, 0b00001, 0b11110],
        't' => [0b01000, 0b01000, 0b11100, 0b01000, 0b01000, 0b01001, 0b00110],
        'v' => [0, 0, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'y' => [0, 0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b01110],
        _ => [0; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Alpha, Vertex};

    /// A square facing the front whose normal map is a dome, the map's green toward the top of the image as glTF
    /// has it: lit from up and to the right, its top and right come out brighter than its bottom and left. Seen
    /// from behind (the texture mirrored), its top is still the bright side. Skipped where no GPU or software
    /// renderer can be made.
    #[test]
    fn a_normal_map_bends_the_light_the_way_gltf_means() {
        let Ok(r) = Renderer::new() else { return };
        let w = 64u32;
        let dome = RgbaImage::from_fn(w, w, |x, y| {
            let dx = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
            let dy = -((y as f32 + 0.5) / w as f32 * 2.0 - 1.0);
            let (nx, ny) = if dx.hypot(dy) < 0.8 { (dx * 0.8, dy * 0.8) } else { (0.0, 0.0) };
            let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
            let byte = |v: f32| ((v * 0.5 + 0.5) * 255.0).round() as u8;
            Rgba([byte(nx), byte(ny), byte(nz), 255])
        });
        let corner = |x: f32, y: f32, u: f32, v: f32| Vertex::new([x, y, 0.0], [0.0, 0.0, 1.0], [u, v]);
        let quad = Draw {
            vertices: vec![
                corner(-1.0, -1.0, 0.0, 1.0),
                corner(1.0, -1.0, 1.0, 1.0),
                corner(1.0, 1.0, 1.0, 0.0),
                corner(-1.0, 1.0, 0.0, 0.0),
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
            color: [0.2, 0.2, 0.2, 1.0],
            texture: None,
            alpha: Alpha::Opaque,
            transmission: 0.0,
            metallic: 0.0,
            roughness: 1.0,
            metallic_roughness: None,
            normal_map: Some(0),
            normal_scale: 1.0,
            sampling: Default::default(),
            finish: crate::Finish::default(),
            glow_map: None,
        };
        let draws = [quad];
        let (lo, hi) = extent(&draws).unwrap();
        let span = (hi - lo).max_element() / FILL;
        let radius = (hi - lo).length() / 2.0;
        let light = |img: &RgbaImage, (x0, x1): (f32, f32), (y0, y1): (f32, f32)| {
            let (w, h) = (img.width() as f32, img.height() as f32);
            let mut sum = 0.0;
            let mut n = 0.0;
            for y in (y0 * h) as u32..(y1 * h) as u32 {
                for x in (x0 * w) as u32..(x1 * w) as u32 {
                    sum += f32::from(img.get_pixel(x, y).0[1]);
                    n += 1.0;
                }
            }
            sum / n
        };
        // The dome fills the middle of the panel; its quarters, in the picture's own up and right.
        let (left, right, top, bottom) = ((0.3, 0.45), (0.55, 0.7), (0.3, 0.45), (0.55, 0.7));
        let (g, eye) = SIDES[0].camera((lo + hi) / 2.0, radius, span / 2.0);
        let front = r.render_from(&draws, &[Some(dome.clone())], CELL, g, eye).unwrap();
        let mid = (0.4, 0.6);
        assert!(light(&front, mid, top) > light(&front, mid, bottom) + 10.0, "front: top not brighter than bottom");
        assert!(light(&front, right, mid) > light(&front, left, mid) + 3.0, "front: right not brighter than left");
        let (g, eye) = SIDES[2].camera((lo + hi) / 2.0, radius, span / 2.0);
        let back = r.render_from(&draws, &[Some(dome)], CELL, g, eye).unwrap();
        assert!(light(&back, mid, top) > light(&back, mid, bottom) + 10.0, "back: top not brighter than bottom");
    }

    /// A closed box `size` meters each way with its low corner at `at`, its faces wound outward, or inward when
    /// `inside_out`.
    fn closed_box(at: Vec3, size: f32, inside_out: bool) -> Draw {
        let corner = |i: u32| {
            let p = at + Vec3::new((i & 1) as f32, ((i >> 1) & 1) as f32, ((i >> 2) & 1) as f32) * size;
            Vertex::new(p.to_array(), [0.0, 1.0, 0.0], [0.0, 0.0])
        };
        let quads = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
        let mut indices = Vec::new();
        for [a, b, c, d] in quads {
            let tris = [[a, b, c], [a, c, d]];
            for mut t in tris {
                if inside_out {
                    t.swap(1, 2);
                }
                indices.extend(t);
            }
        }
        Draw {
            vertices: (0..8).map(corner).collect(),
            indices,
            color: [1.0; 4],
            texture: None,
            alpha: Alpha::Opaque,
            transmission: 0.0,
            metallic: 0.0,
            roughness: 1.0,
            metallic_roughness: None,
            normal_map: None,
            normal_scale: 1.0,
            sampling: Default::default(),
            finish: crate::Finish::default(),
            glow_map: None,
        }
    }

    #[test]
    fn a_closed_surface_holds_its_volume_wherever_it_stands_and_however_its_parts_are_wound() {
        let (v, area) = solid_volume(&[closed_box(Vec3::ZERO, 1.0, false)]);
        assert!((v.unwrap() - 1.0).abs() < 1e-4, "{v:?}");
        assert!((area - 6.0).abs() < 1e-4);
        let (far, _) = solid_volume(&[closed_box(Vec3::splat(500.0), 1.0, false)]);
        assert!((far.unwrap() - 1.0).abs() < 1e-3, "{far:?}");
        // Two boxes, one wound inside out: two cubic meters, not none.
        let (two, _) =
            solid_volume(&[closed_box(Vec3::ZERO, 1.0, false), closed_box(Vec3::new(3.0, 0.0, 0.0), 1.0, true)]);
        assert!((two.unwrap() - 2.0).abs() < 1e-3, "{two:?}");
    }

    #[test]
    fn lengths_read_the_way_people_write_them() {
        assert_eq!(length(0.92), "92 cm");
        assert_eq!(length(0.1), "10 cm");
        assert_eq!(length(0.005), "0.5 cm");
        assert_eq!(length(0.01), "1 cm");
        assert_eq!(length(12.5), "12.5 m");
        assert_eq!(length(10.0), "10 m");
    }

    /// Draws the strip of every .glb in `HOARD_MEASURED_IN` into `HOARD_MEASURED_OUT`, to look at:
    /// `cargo test -p hoard-render measured_shots -- --ignored --nocapture`.
    #[test]
    #[ignore = "writes pictures to look at"]
    #[expect(clippy::print_stdout, reason = "says what it drew, to read with --nocapture")]
    fn measured_shots() {
        // A folder, or files separated by `;`.
        let input = std::env::var("HOARD_MEASURED_IN").unwrap();
        let out = std::path::PathBuf::from(std::env::var("HOARD_MEASURED_OUT").unwrap());
        std::fs::create_dir_all(&out).unwrap();
        let r = Renderer::new().unwrap();
        let paths: Vec<std::path::PathBuf> = if std::path::Path::new(&input).is_dir() {
            std::fs::read_dir(&input).unwrap().map(|e| e.unwrap().path()).collect()
        } else {
            input.split(';').map(std::path::PathBuf::from).collect()
        };
        for path in paths {
            if path.extension().is_none_or(|e| e != "glb" && e != "gltf") {
                continue;
            }
            let started = std::time::Instant::now();
            let turn = std::env::var("HOARD_MEASURED_TURN").ok().and_then(|t| t.parse().ok()).unwrap_or(0.0);
            let (img, m) =
                match r.render_measured_file(&path, std::env::var("HOARD_MEASURED_OBJECT").ok().as_deref(), turn) {
                    Ok(done) => done,
                    Err(e) => {
                        println!("{}: {e:#}", path.display());
                        continue;
                    }
                };
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            img.save(out.join(format!("{name}.png"))).unwrap();
            // The 2×2 sheet the vision tagger reads, to compare.
            r.render_views_file(&path, 256).unwrap().save(out.join(format!("{name}-2x2.png"))).unwrap();
            println!(
                "{name}: {:?} grid {} m, volume {:?} m3, area {} m2, {:?}",
                m.size,
                m.grid_m,
                m.volume_m3,
                m.area_m2,
                started.elapsed()
            );
        }
    }

    #[test]
    fn the_grid_is_ten_centimeters_for_furniture_and_steps_for_the_small_and_large() {
        assert_eq!(grid_step(0.1), 0.01, "an apple");
        assert_eq!(grid_step(0.48), 0.1, "a cup");
        assert_eq!(grid_step(2.6), 0.1, "a dumpster");
        assert_eq!(grid_step(6.0), 1.0, "a room");
        assert_eq!(grid_step(300.0), 10.0, "a town");
        assert_eq!(grid_step(0.001), 0.01, "a speck still has a grid");
    }

    #[test]
    fn every_label_character_has_a_glyph() {
        let labels = [
            "3/4",
            "W 92 x H 1.5 x D 10 m",
            "front",
            "right",
            "back",
            "left",
            "top - front at bottom",
            "grid 10 cm, bold every 50 cm",
        ];
        for c in labels.iter().flat_map(|l| l.chars()).filter(|c| *c != ' ') {
            assert_ne!(glyph(c), [0; 7], "no glyph for {c:?}");
        }
    }
}
