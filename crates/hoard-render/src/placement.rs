//! Where a model stands and what can stand on it, worked out from its triangles on the CPU (no GPU, no renderer):
//! its footprint and where it touches the floor, and its support surfaces, the flat places facing up that something
//! smaller could be put on, each with its height, the biggest rectangle that fits on it and the room above it.
//!
//! Two frames. The **file's** own (Y up, as an engine importing the file sees it) and **Hoard's**, the one the
//! measured strip draws: the pack's facing applied, then turned so the model's front is +Z (see
//! [`crate::measured`]). Sizes and heights are in Hoard's frame; each surface's middle is given in both, and its
//! [`Surface::id`] comes from where it is in the file, so it stays the same when the front or the facing is set.
//!
//! Nothing here is judged: a surface is a flat place with room above it, not "a tabletop". The thresholds assume the
//! file is in meters, as glTF says it is.

use anyhow::Result;
use glam::{Mat3, Mat4, Quat, Vec3};

/// Raised when what's worked out, or how, changes, so placements kept from before are worked out again.
pub const VERSION: &str = "placement.1";

/// Past this many triangles only the footprint's box is given.
pub const MOST_TRIANGLES: usize = 2_000_000;

/// The most cells across either side of the grid the model is laid on, seen from above.
const MOST_CELLS: f32 = 512.0;
/// A face whose normal is at most this far from straight up faces up.
const UP_WITHIN_DEGREES: f32 = 15.0;
/// The least room above a place for it to hold anything, in meters.
const LEAST_HEADROOM: f32 = 0.02;
/// Places this close to the floor are the floor, not a surface.
const ABOVE_FLOOR: f32 = 0.02;
/// The smallest side of a surface's rectangle worth giving.
const LEAST_SIDE: f32 = 0.05;
/// A face turned up this close under another turned up is inside a solid, not under open air.
const INSIDE_WITHIN: f32 = 0.10;
/// How far a surface's cells may sit from its middle height and still count as it.
const FLAT_WITHIN: f32 = 0.03;
/// Gaps in a surface up to this wide (a tufted cushion's buttons, a seam) are taken as part of it.
const GAPS_UP_TO: f32 = 0.02;
/// The most surfaces given, biggest first, and the most separate places the model touches the floor.
const MOST_SURFACES: usize = 16;
const MOST_CONTACTS: usize = 8;

/// A model's placement (see the module's docs).
#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    /// Width (x), height (y) and depth (z) in Hoard's frame.
    pub size: [f32; 3],
    /// How far the file's origin (the point an engine places it by) is above its lowest point; below it when
    /// negative.
    pub pivot_above_floor: f32,
    /// The box under it, x and z in Hoard's frame.
    pub footprint_min: [f32; 2],
    pub footprint_max: [f32; 2],
    /// Where it touches the floor: up to [`MOST_CONTACTS`] rectangles, biggest first.
    pub contact: Vec<Rect>,
    /// Biggest first.
    pub surfaces: Vec<Surface>,
    /// It had more than [`MOST_TRIANGLES`] triangles, so only the box was worked out.
    pub too_dense: bool,
    pub triangles: usize,
}

/// An axis-aligned rectangle on the floor plane (Hoard's x and z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub center: [f32; 2],
    /// Along x and along z.
    pub size: [f32; 2],
}

impl Rect {
    pub fn area(&self) -> f32 {
        self.size[0] * self.size[1]
    }
}

/// A flat place facing up with room above it.
#[derive(Debug, Clone, PartialEq)]
pub struct Surface {
    /// Where it is in the file, in centimeters: `x12y75zm3` is x 12, y 75, z -3 (`m` for minus, since observation
    /// keys keep only letters and digits). Stays put when the model's front or facing is set.
    pub id: String,
    /// Above the model's lowest point.
    pub height: f32,
    /// The biggest axis-aligned rectangle that fits on it: its middle in Hoard's frame (x, y, z, y being the height
    /// in the model's own coordinates) and in the file's, and its sides along x and z.
    pub center: [f32; 3],
    pub center_file: [f32; 3],
    pub size: [f32; 2],
    /// All of it, not just the rectangle.
    pub area: f32,
    /// The least room above the rectangle; `None` when nothing is above it.
    pub clear: Option<f32>,
}

impl Surface {
    /// The longer and the shorter side of its rectangle, and which way the longer runs (`x` or `z`).
    pub fn width_depth(&self) -> (f32, f32, &'static str) {
        if self.size[0] >= self.size[1] { (self.size[0], self.size[1], "x") } else { (self.size[1], self.size[0], "z") }
    }
}

/// The id of a surface whose middle is at `p` in the file (see [`Surface::id`]).
pub fn surface_id(p: [f32; 3]) -> String {
    let cm = |v: f32| {
        let n = (v * 100.0).round() as i64;
        if n < 0 { format!("m{}", -n) } else { n.to_string() }
    };
    format!("x{}y{}z{}", cm(p[0]), cm(p[1]), cm(p[2]))
}

/// Where in the file the surface `id` names is, in meters; `None` when it isn't such an id.
pub fn surface_at(id: &str) -> Option<[f32; 3]> {
    let rest = id.strip_prefix('x')?;
    let (x, rest) = rest.split_once('y')?;
    let (y, z) = rest.split_once('z')?;
    let read = |s: &str| -> Option<f32> {
        let (neg, digits) = s.strip_prefix('m').map_or((false, s), |d| (true, d));
        let n: i64 = digits.parse().ok()?;
        Some(if neg { -n } else { n } as f32 / 100.0)
    };
    Some([read(x)?, read(y)?, read(z)?])
}

/// The placement of a self-contained GLB (its whole default scene), `facing` being the pack's turn and tilt as a
/// glTF rotation (`[x, y, z, w]`, see `hoard_core::Facing::quaternion`) and `turn` the degrees about the up axis
/// that bring its front to +Z (as for [`crate::Renderer::render_measured_file`]).
pub fn placement_glb(bytes: &[u8], facing: [f32; 4], turn: f32) -> Result<Option<Placement>> {
    let (doc, buffers) = super::load::geometry(bytes)?;
    let triangles = triangles(&doc, &buffers);
    drop(buffers);
    let to_hoard = Mat3::from_quat(Quat::from_rotation_y(turn.to_radians()) * Quat::from_array(facing).normalize());
    Ok(place(triangles, to_hoard))
}

/// Every triangle of the default scene where the file puts it, each wound so its face normal points out: a node
/// whose transform mirrors (a negative scale) has its triangles' winding turned back, as glTF says.
fn triangles(doc: &gltf::Document, buffers: &[gltf::buffer::Data]) -> Vec<[Vec3; 3]> {
    let mut out = Vec::new();
    let mut add = |mesh: &gltf::Mesh<'_>, world: Mat4| {
        let mirrored = world.determinant() < 0.0;
        for prim in mesh.primitives() {
            if prim.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            let reader = prim.reader(|b| buffers.get(b.index()).map(|d| &d.0[..]));
            let Some(positions) = reader.read_positions() else { continue };
            let positions: Vec<Vec3> = positions.map(|p| world.transform_point3(Vec3::from(p))).collect();
            let wound = |[a, b, c]: [Vec3; 3]| if mirrored { [a, c, b] } else { [a, b, c] };
            // Room for this primitive's triangles at once, rather than doubling (and briefly holding both) as they come.
            match reader.read_indices() {
                Some(indices) => {
                    let mut indices = indices.into_u32();
                    out.reserve(indices.len() / 3);
                    while let (Some(i), Some(j), Some(k)) = (indices.next(), indices.next(), indices.next()) {
                        let [Some(&a), Some(&b), Some(&c)] = [i, j, k].map(|i| positions.get(i as usize)) else {
                            continue;
                        };
                        out.push(wound([a, b, c]));
                    }
                }
                // Without indices, each three vertices in turn are a triangle.
                None => out.extend(positions.as_chunks::<3>().0.iter().map(|&t| wound(t))),
            }
        }
    };
    let Some(scene) = doc.default_scene().or_else(|| doc.scenes().next()) else {
        for mesh in doc.meshes() {
            add(&mesh, Mat4::IDENTITY);
        }
        return out;
    };
    let mut stack: Vec<(gltf::Node<'_>, Mat4)> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    while let Some((node, parent)) = stack.pop() {
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        if let Some(mesh) = node.mesh() {
            add(&mesh, world);
        }
        stack.extend(node.children().map(|c| (c, world)));
    }
    out
}

/// One place a vertical line through a cell's middle crosses the model: how high, and whether the face crossed
/// faces up.
#[derive(Clone, Copy)]
struct Crossing {
    cell: u32,
    y: f32,
    up: bool,
}

/// A place something could stand, in one cell.
#[derive(Clone, Copy)]
struct Spot {
    x: usize,
    z: usize,
    y: f32,
    clear: Option<f32>,
}

/// The placement of `tris` (triangles where the file puts them), `to_hoard` turning the file's frame into Hoard's.
/// `None` when there's nothing to place. The triangles are turned where they are: a model of millions of them isn't
/// held twice.
pub(crate) fn place(mut tris: Vec<[Vec3; 3]>, to_hoard: Mat3) -> Option<Placement> {
    for t in &mut tris {
        *t = t.map(|p| to_hoard * p);
    }
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for p in tris.iter().flatten() {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    if !(lo.is_finite() && hi.is_finite()) {
        return None;
    }
    let size = hi - lo;
    let mut out = Placement {
        size: size.to_array(),
        pivot_above_floor: -lo.y,
        footprint_min: [lo.x, lo.z],
        footprint_max: [hi.x, hi.z],
        contact: Vec::new(),
        surfaces: Vec::new(),
        too_dense: tris.len() > MOST_TRIANGLES,
        triangles: tris.len(),
    };
    if out.too_dense {
        return Some(out);
    }
    let grid = Grid::new(lo, hi);
    out.contact = contact(&tris, &grid, lo.y, size.y);
    let spots = spots(&tris, &grid, lo.y);
    let from_hoard = to_hoard.transpose();
    out.surfaces = surfaces(&spots, &grid, lo.y, from_hoard);
    Some(out)
}

/// The model laid on square cells seen from above: cell (x, z) has its middle at `origin + (x + ½, z + ½) × cell`.
struct Grid {
    origin: [f32; 2],
    cell: f32,
    nx: usize,
    nz: usize,
}

impl Grid {
    fn new(lo: Vec3, hi: Vec3) -> Self {
        let longest = (hi.x - lo.x).max(hi.z - lo.z).max(1e-4);
        let cell = (longest / 256.0).clamp(0.002, 0.10).max(longest / MOST_CELLS);
        let n = |span: f32| ((span / cell).ceil() as usize).clamp(1, MOST_CELLS as usize);
        Self { origin: [lo.x, lo.z], cell, nx: n(hi.x - lo.x), nz: n(hi.z - lo.z) }
    }

    fn middle(&self, x: usize, z: usize) -> [f32; 2] {
        [self.origin[0] + (x as f32 + 0.5) * self.cell, self.origin[1] + (z as f32 + 0.5) * self.cell]
    }

    /// The cells whose middles may be within `lo..=hi` (x and z).
    fn span(
        &self,
        lo: [f32; 2],
        hi: [f32; 2],
    ) -> Option<(std::ops::RangeInclusive<usize>, std::ops::RangeInclusive<usize>)> {
        let first = |v: f32, o: f32, n: usize| (((v - o) / self.cell - 0.5).ceil().max(0.0) as usize).min(n);
        let last = |v: f32, o: f32| ((v - o) / self.cell - 0.5).floor();
        let (x0, z0) = (first(lo[0], self.origin[0], self.nx), first(lo[1], self.origin[1], self.nz));
        let (x1, z1) = (last(hi[0], self.origin[0]), last(hi[1], self.origin[1]));
        if x1 < 0.0 || z1 < 0.0 {
            return None;
        }
        let (x1, z1) = ((x1 as usize).min(self.nx - 1), (z1 as usize).min(self.nz - 1));
        (x0 <= x1 && z0 <= z1).then_some((x0..=x1, z0..=z1))
    }
}

/// How far outside a triangle a point may be and still be on it (a cell's middle on an edge two triangles share).
const EDGE: f32 = -1e-5;

/// Every place a vertical line through a cell's middle crosses a triangle, by cell then height.
fn crossings(tris: &[[Vec3; 3]], grid: &Grid) -> Vec<Crossing> {
    let up_cos = UP_WITHIN_DEGREES.to_radians().cos();
    let mut out = Vec::new();
    for [a, b, c] in tris {
        let n = (*b - *a).cross(*c - *a);
        let len = n.length();
        // Seen from above a wall has no area: no line through a cell's middle crosses it.
        if len < 1e-12 || n.y.abs() < 1e-6 * len {
            continue;
        }
        let up = n.y / len >= up_cos;
        let lo = [a.x.min(b.x).min(c.x), a.z.min(b.z).min(c.z)];
        let hi = [a.x.max(b.x).max(c.x), a.z.max(b.z).max(c.z)];
        let Some((xs, zs)) = grid.span(lo, hi) else { continue };
        // Barycentric weights over x and z; the height from the triangle's plane.
        let det = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
        if det.abs() < 1e-12 {
            continue;
        }
        for z in zs {
            for x in xs.clone() {
                let [px, pz] = grid.middle(x, z);
                let w1 = ((b.z - c.z) * (px - c.x) + (c.x - b.x) * (pz - c.z)) / det;
                let w2 = ((c.z - a.z) * (px - c.x) + (a.x - c.x) * (pz - c.z)) / det;
                let w3 = 1.0 - w1 - w2;
                if w1 < EDGE || w2 < EDGE || w3 < EDGE {
                    continue;
                }
                let y = w1 * a.y + w2 * b.y + w3 * c.y;
                out.push(Crossing { cell: (z * grid.nx + x) as u32, y, up });
            }
        }
    }
    out.sort_unstable_by(|p, q| p.cell.cmp(&q.cell).then(p.y.total_cmp(&q.y)));
    out
}

/// The places in each cell where a face turned up has room above it and isn't the floor.
fn spots(tris: &[[Vec3; 3]], grid: &Grid, floor: f32) -> Vec<Spot> {
    let all = crossings(tris, grid);
    // Two faces this close together are one (a seam crossed on both its triangles).
    let same = (grid.cell * 0.01).max(1e-4);
    let mut out = Vec::new();
    for column in all.chunk_by(|p, q| p.cell == q.cell) {
        for (i, c) in column.iter().enumerate() {
            if !c.up || c.y - floor < ABOVE_FLOOR {
                continue;
            }
            // Capped where it is: a face turned down at the same height (a leg's top against a tabletop's underside).
            if column.iter().any(|o| !o.up && (o.y - c.y).abs() <= same) {
                continue;
            }
            let above = column[i + 1..].iter().find(|o| o.y > c.y + same);
            let clear = above.map(|o| o.y - c.y);
            if clear.is_some_and(|h| h < LEAST_HEADROOM) {
                continue;
            }
            // Inside something: going up, the next face crossed is one turned up, the top of what it's inside (a leg
            // pushed into a tabletop). Shelves drawn as single sheets can look the same, but not this close.
            if above.is_some_and(|o| o.up && o.y - c.y < INSIDE_WITHIN) {
                continue;
            }
            // The same surface crossed twice (its triangles meet at this cell's middle).
            if column[..i].iter().rev().take_while(|o| c.y - o.y <= same).any(|o| o.up) {
                continue;
            }
            let cell = c.cell as usize;
            out.push(Spot { x: cell % grid.nx, z: cell / grid.nx, y: c.y, clear });
        }
    }
    out
}

/// The group spot `i` is in: the root of its tree in `parent`, halving the way there as it goes.
fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// Spots grouped into surfaces (neighboring cells at nearly the same height), each measured.
fn surfaces(spots: &[Spot], grid: &Grid, floor: f32, from_hoard: Mat3) -> Vec<Surface> {
    use std::collections::HashMap;
    let mut at: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (i, s) in spots.iter().enumerate() {
        at.entry((s.x, s.z)).or_default().push(i);
    }
    let step = (grid.cell).max(0.005);
    let mut parent: Vec<usize> = (0..spots.len()).collect();
    // Spots a seam or a tufted cushion's crease apart (up to GAPS_UP_TO) are one surface, when their heights are as
    // near as a face turned up could take them that far apart.
    let reach = ((GAPS_UP_TO / grid.cell).ceil() as i64).max(1);
    let slope = UP_WITHIN_DEGREES.to_radians().tan();
    let mut near: Vec<(i64, i64)> = Vec::new();
    for dz in -reach..=reach {
        for dx in 0..=reach {
            // Half the square around a spot: the other half is seen from the spots there.
            if (dx == 0 && dz <= 0) || dx * dx + dz * dz > reach * reach {
                continue;
            }
            near.push((dx, dz));
        }
    }
    for (i, s) in spots.iter().enumerate() {
        for &(dx, dz) in &near {
            let (nx, nz) = (s.x as i64 + dx, s.z as i64 + dz);
            if nz < 0 {
                continue;
            }
            let Some(next) = at.get(&(nx as usize, nz as usize)) else { continue };
            let apart = ((dx * dx + dz * dz) as f32).sqrt() * grid.cell;
            for &j in next {
                if (spots[j].y - s.y).abs() <= step + apart * slope {
                    let (ri, rj) = (root(&mut parent, i), root(&mut parent, j));
                    if ri != rj {
                        parent[ri] = rj;
                    }
                }
            }
        }
    }
    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..spots.len() {
        groups.entry(root(&mut parent, i)).or_default().push(i);
    }
    let cell_area = grid.cell * grid.cell;
    let mut out: Vec<Surface> = groups
        .into_values()
        .filter_map(|members| {
            let mut heights: Vec<f32> = members.iter().map(|&i| spots[i].y).collect();
            heights.sort_unstable_by(f32::total_cmp);
            let middle = heights[heights.len() / 2];
            // A surface that drifts (a cushion, a gentle slope) holds things only near its middle height.
            let flat: Vec<&Spot> =
                members.iter().map(|&i| &spots[i]).filter(|s| (s.y - middle).abs() <= FLAT_WITHIN).collect();
            let (x0, x1) = (flat.iter().map(|s| s.x).min()?, flat.iter().map(|s| s.x).max()?);
            let (z0, z1) = (flat.iter().map(|s| s.z).min()?, flat.iter().map(|s| s.z).max()?);
            let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
            let mut filled = vec![false; w * d];
            for s in &flat {
                filled[(s.z - z0) * w + (s.x - x0)] = true;
            }
            close_gaps(&mut filled, w, d, (GAPS_UP_TO / grid.cell).ceil() as usize);
            let (rx, rz, rw, rd) = largest_rectangle(&filled, w, d)?;
            let size = [rw as f32 * grid.cell, rd as f32 * grid.cell];
            if size[0] < LEAST_SIDE || size[1] < LEAST_SIDE {
                return None;
            }
            let inside = |s: &&&Spot| (x0 + rx..x0 + rx + rw).contains(&s.x) && (z0 + rz..z0 + rz + rd).contains(&s.z);
            let clear = flat.iter().filter(inside).filter_map(|s| s.clear).min_by(f32::total_cmp);
            let corner = grid.middle(x0 + rx, z0 + rz);
            let center =
                [corner[0] - grid.cell / 2.0 + size[0] / 2.0, middle, corner[1] - grid.cell / 2.0 + size[1] / 2.0];
            let center_file = (from_hoard * Vec3::from(center)).to_array();
            Some(Surface {
                id: surface_id(center_file),
                height: middle - floor,
                center,
                center_file,
                size,
                area: flat.len() as f32 * cell_area,
                clear,
            })
        })
        .collect();
    out.sort_by(|a, b| (b.size[0] * b.size[1]).total_cmp(&(a.size[0] * a.size[1])).then(b.height.total_cmp(&a.height)));
    out.truncate(MOST_SURFACES);
    // Two surfaces a centimeter apart in the file would share an id: the second gets a letter.
    let mut seen: Vec<String> = Vec::new();
    for s in &mut out {
        let base = s.id.clone();
        let mut k = 1;
        while seen.contains(&s.id) {
            k += 1;
            s.id = format!("{base}n{k}");
        }
        seen.push(s.id.clone());
    }
    out
}

/// Fill the gaps in `filled` (`w` × `d`, row by row in z) no more than `2 × r` cells across, by growing it `r`
/// cells and shrinking it back (a morphological closing, with a square).
fn close_gaps(filled: &mut [bool], w: usize, d: usize, r: usize) {
    if r == 0 {
        return;
    }
    // Grown along x then z, then shrunk along x then z: a square, kept separable so it costs w × d × 4.
    let pass = |src: &[bool], along_x: bool, grow: bool| -> Vec<bool> {
        let mut out = vec![!grow; src.len()];
        for z in 0..d {
            for x in 0..w {
                let (pos, len) = if along_x { (x, w) } else { (z, d) };
                let (lo, hi) = (pos.saturating_sub(r), (pos + r).min(len - 1));
                let at = |p: usize| if along_x { src[z * w + p] } else { src[p * w + x] };
                // Beyond the grid is empty: shrinking takes back whatever it reaches.
                let whole = pos >= r && pos + r < len;
                out[z * w + x] = if grow { (lo..=hi).any(at) } else { whole && (lo..=hi).all(at) };
            }
        }
        out
    };
    let grown = pass(&pass(filled, true, true), false, true);
    let mut shrunk = pass(&pass(&grown, true, false), false, false);
    // Shrinking near the grid's edge takes back cells that were there to begin with: those always stay.
    for (s, f) in shrunk.iter_mut().zip(filled.iter()) {
        *s |= *f;
    }
    filled.copy_from_slice(&shrunk);
}

/// The biggest rectangle of `true` cells in a `w` × `d` grid (row by row in z), as its first column and row and
/// its width and depth in cells, by the largest rectangle under each row's histogram.
fn largest_rectangle(filled: &[bool], w: usize, d: usize) -> Option<(usize, usize, usize, usize)> {
    let mut heights = vec![0usize; w];
    let mut best: Option<(usize, (usize, usize, usize, usize))> = None;
    for z in 0..d {
        for x in 0..w {
            heights[x] = if filled[z * w + x] { heights[x] + 1 } else { 0 };
        }
        // Columns waiting for a lower one, with where each one's run starts.
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for (x, &h) in heights.iter().chain(std::iter::once(&0)).enumerate() {
            let mut start = x;
            while let Some(&(s, top)) = stack.last() {
                if top < h {
                    break;
                }
                stack.pop();
                let area = top * (x - s);
                if area > 0 && best.is_none_or(|(b, _)| area > b) {
                    best = Some((area, (s, z + 1 - top, x - s, top)));
                }
                start = s;
            }
            if h > 0 {
                stack.push((start, h));
            }
        }
    }
    best.map(|(_, r)| r)
}

/// Where the model touches the floor: vertices within a centimeter (or a hundredth of its height) of its lowest
/// point, and faces lying there, marked on the grid and grouped by touching cells, each group's box.
fn contact(tris: &[[Vec3; 3]], grid: &Grid, floor: f32, height: f32) -> Vec<Rect> {
    let near = (0.01f32).max(0.01 * height);
    let mut marked = vec![false; grid.nx * grid.nz];
    let cell_of = |p: Vec3| {
        let x = (((p.x - grid.origin[0]) / grid.cell) as usize).min(grid.nx - 1);
        let z = (((p.z - grid.origin[1]) / grid.cell) as usize).min(grid.nz - 1);
        (x, z)
    };
    for t in tris {
        let low: Vec<&Vec3> = t.iter().filter(|p| p.y - floor <= near).collect();
        for p in &low {
            let (x, z) = cell_of(**p);
            marked[z * grid.nx + x] = true;
        }
        // A face lying on the floor covers the cells under it.
        if low.len() == 3 {
            let lo = [t[0].x.min(t[1].x).min(t[2].x), t[0].z.min(t[1].z).min(t[2].z)];
            let hi = [t[0].x.max(t[1].x).max(t[2].x), t[0].z.max(t[1].z).max(t[2].z)];
            let (first, last) = (cell_of(Vec3::new(lo[0], 0.0, lo[1])), cell_of(Vec3::new(hi[0], 0.0, hi[1])));
            let [p0, p1, p2] = *t;
            let det = (p1.z - p2.z) * (p0.x - p2.x) + (p2.x - p1.x) * (p0.z - p2.z);
            for z in first.1..=last.1 {
                for x in first.0..=last.0 {
                    let [mx, mz] = grid.middle(x, z);
                    let inside = det.abs() > 1e-12 && {
                        let w1 = ((p1.z - p2.z) * (mx - p2.x) + (p2.x - p1.x) * (mz - p2.z)) / det;
                        let w2 = ((p2.z - p0.z) * (mx - p2.x) + (p0.x - p2.x) * (mz - p2.z)) / det;
                        w1 >= EDGE && w2 >= EDGE && 1.0 - w1 - w2 >= EDGE
                    };
                    if inside {
                        marked[z * grid.nx + x] = true;
                    }
                }
            }
        }
    }
    // Groups of marked cells, a cell's eight neighbors and the ones beyond them counting as touching (a leg's
    // ring of vertices marks cells with gaps between them).
    let mut group = vec![usize::MAX; marked.len()];
    let mut rects: Vec<Rect> = Vec::new();
    for start in 0..marked.len() {
        if !marked[start] || group[start] != usize::MAX {
            continue;
        }
        let id = rects.len();
        let (mut x0, mut x1, mut z0, mut z1) = (usize::MAX, 0, usize::MAX, 0);
        let mut todo = vec![start];
        group[start] = id;
        while let Some(i) = todo.pop() {
            let (x, z) = (i % grid.nx, i / grid.nx);
            (x0, x1, z0, z1) = (x0.min(x), x1.max(x), z0.min(z), z1.max(z));
            for dz in -2i64..=2 {
                for dx in -2i64..=2 {
                    let (nx, nz) = (x as i64 + dx, z as i64 + dz);
                    if nx < 0 || nz < 0 || nx >= grid.nx as i64 || nz >= grid.nz as i64 {
                        continue;
                    }
                    let j = nz as usize * grid.nx + nx as usize;
                    if marked[j] && group[j] == usize::MAX {
                        group[j] = id;
                        todo.push(j);
                    }
                }
            }
        }
        let (a, b) = (grid.middle(x0, z0), grid.middle(x1, z1));
        let size = [(b[0] - a[0]) + grid.cell, (b[1] - a[1]) + grid.cell];
        rects.push(Rect { center: [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])], size });
    }
    rects.sort_by(|a, b| b.area().total_cmp(&a.area()));
    rects.truncate(MOST_CONTACTS);
    rects
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A closed box's twelve triangles, wound so their normals point out.
    fn cuboid(lo: [f32; 3], hi: [f32; 3]) -> Vec<[Vec3; 3]> {
        let [x0, y0, z0] = lo;
        let [x1, y1, z1] = hi;
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| vec![[a, b, c], [a, c, d]];
        [
            quad(p(x0, y1, z0), p(x0, y1, z1), p(x1, y1, z1), p(x1, y1, z0)), // top, +y
            quad(p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1)), // bottom, -y
            quad(p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1)), // front, +z
            quad(p(x0, y0, z0), p(x0, y1, z0), p(x1, y1, z0), p(x1, y0, z0)), // back, -z
            quad(p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1), p(x1, y0, z1)), // right, +x
            quad(p(x0, y0, z0), p(x0, y0, z1), p(x0, y1, z1), p(x0, y1, z0)), // left, -x
        ]
        .concat()
    }

    /// A 1.2 × 0.6 m table 0.75 m high: a 3 cm top on four 5 cm legs.
    fn table() -> Vec<[Vec3; 3]> {
        let mut t = cuboid([-0.6, 0.72, -0.3], [0.6, 0.75, 0.3]);
        for (x, z) in [(-0.6, -0.3), (0.55, -0.3), (-0.6, 0.25), (0.55, 0.25)] {
            t.extend(cuboid([x, 0.0, z], [x + 0.05, 0.72, z + 0.05]));
        }
        t
    }

    fn near(a: f32, b: f32, within: f32) -> bool {
        (a - b).abs() <= within
    }

    #[test]
    fn a_table_has_its_top_and_stands_on_four_legs() {
        let p = place(table(), Mat3::IDENTITY).unwrap();
        assert_eq!(p.surfaces.len(), 1, "{:?}", p.surfaces);
        let top = &p.surfaces[0];
        assert!(near(top.height, 0.75, 0.005), "{top:?}");
        let (w, d, along) = top.width_depth();
        assert!(near(w, 1.2, 0.02) && near(d, 0.6, 0.02) && along == "x", "{top:?}");
        assert_eq!(top.clear, None);
        assert_eq!(top.id, "x0y75z0");
        assert_eq!(p.contact.len(), 4, "{:?}", p.contact);
        assert!(near(p.pivot_above_floor, 0.0, 1e-6));
    }

    #[test]
    fn a_bookcase_has_a_surface_per_shelf_with_the_room_between_them() {
        // 0.8 wide, 0.3 deep, 1.2 high: sides, a back, and 2 cm boards topping out at 7 cm (on a plinth), 42, 82 and
        // 120 cm.
        let mut t = Vec::new();
        t.extend(cuboid([-0.4, 0.0, -0.15], [-0.38, 1.2, 0.15]));
        t.extend(cuboid([0.38, 0.0, -0.15], [0.4, 1.2, 0.15]));
        t.extend(cuboid([-0.38, 0.0, -0.15], [0.38, 1.2, -0.14]));
        for y in [0.05, 0.4, 0.8, 1.18] {
            t.extend(cuboid([-0.38, y, -0.14], [0.38, y + 0.02, 0.15]));
        }
        let p = place(t, Mat3::IDENTITY).unwrap();
        let mut heights: Vec<f32> = p.surfaces.iter().map(|s| s.height).collect();
        heights.sort_by(f32::total_cmp);
        // The tops of the side panels are too narrow to count.
        assert_eq!(heights.len(), 4, "{:?}", p.surfaces);
        for (h, want) in heights.iter().zip([0.07, 0.42, 0.82, 1.2]) {
            assert!(near(*h, want, 0.005), "{heights:?}");
        }
        let lowest = p.surfaces.iter().min_by(|a, b| a.height.total_cmp(&b.height)).unwrap();
        assert!(near(lowest.clear.unwrap(), 0.33, 0.005), "{lowest:?}");
        let top = p.surfaces.iter().max_by(|a, b| a.height.total_cmp(&b.height)).unwrap();
        assert_eq!(top.clear, None);
    }

    #[test]
    fn a_sphere_and_a_roof_hold_nothing() {
        let mut sphere = Vec::new();
        let (rings, segs) = (24, 48);
        let at = |i: usize, j: usize| {
            let (th, ph) =
                (std::f32::consts::PI * i as f32 / rings as f32, std::f32::consts::TAU * j as f32 / segs as f32);
            Vec3::new(th.sin() * ph.cos(), 1.0 + th.cos(), th.sin() * ph.sin()) * 0.5
        };
        for i in 0..rings {
            for j in 0..segs {
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                sphere.push([a, c, b]);
                sphere.push([a, d, c]);
            }
        }
        let p = place(sphere, Mat3::IDENTITY).unwrap();
        // A sphere's cap is nearly flat only over a few centimeters.
        assert!(p.surfaces.iter().all(|s| s.size[0] < 0.25 && s.size[1] < 0.25), "{:?}", p.surfaces);

        // A roof pitched at 30 degrees.
        let (h, w) = (0.3f32.tan(), 1.0);
        let roof = vec![
            [Vec3::new(-w, 0.5, -1.0), Vec3::new(0.0, 0.5 + h, -1.0), Vec3::new(0.0, 0.5 + h, 1.0)],
            [Vec3::new(-w, 0.5, -1.0), Vec3::new(0.0, 0.5 + h, 1.0), Vec3::new(-w, 0.5, 1.0)],
        ];
        let p = place(roof, Mat3::IDENTITY).unwrap();
        assert!(p.surfaces.is_empty(), "{:?}", p.surfaces);
    }

    #[test]
    fn a_shelf_with_no_thickness_still_holds_things() {
        let mut tris = cuboid([-0.3, 0.0, -0.3], [0.3, 0.05, 0.3]);
        // One quad facing up at 0.5 m.
        let corners = [
            Vec3::new(-0.3, 0.5, -0.2),
            Vec3::new(-0.3, 0.5, 0.2),
            Vec3::new(0.3, 0.5, 0.2),
            Vec3::new(0.3, 0.5, -0.2),
        ];
        tris.push([corners[0], corners[1], corners[2]]);
        tris.push([corners[0], corners[2], corners[3]]);
        let p = place(tris, Mat3::IDENTITY).unwrap();
        assert!(p.surfaces.iter().any(|s| near(s.height, 0.5, 0.005)), "{:?}", p.surfaces);
    }

    #[test]
    fn the_underside_of_a_top_is_not_a_surface_even_when_mirrored() {
        // The table mirrored in x, as a negative scale would: wound backwards, as the file stores it.
        let mirrored: Vec<[Vec3; 3]> =
            table().into_iter().map(|t| t.map(|p| Vec3::new(-p.x, p.y, p.z))).map(|[a, b, c]| [a, c, b]).collect();
        let p = place(mirrored, Mat3::IDENTITY).unwrap();
        assert_eq!(p.surfaces.len(), 1, "{:?}", p.surfaces);
        assert!(near(p.surfaces[0].height, 0.75, 0.005));
    }

    #[test]
    fn turning_the_front_turns_the_sizes_but_not_the_id() {
        let turned = Mat3::from_rotation_y(90f32.to_radians());
        let p = place(table(), turned).unwrap();
        let top = &p.surfaces[0];
        let (_, _, along) = top.width_depth();
        assert_eq!(along, "z");
        assert_eq!(top.id, "x0y75z0");
        assert!(near(p.size[2], 1.2, 1e-4));
    }

    #[test]
    fn a_pivot_above_the_floor_is_said() {
        let lifted: Vec<[Vec3; 3]> = table().into_iter().map(|t| t.map(|p| p - Vec3::Y * 0.5)).collect();
        let p = place(lifted, Mat3::IDENTITY).unwrap();
        assert!(near(p.pivot_above_floor, 0.5, 1e-5));
        assert!(near(p.surfaces[0].height, 0.75, 0.005));
    }

    #[test]
    fn surface_ids_read_back() {
        assert_eq!(surface_id([0.12, 0.75, -0.034]), "x12y75zm3");
        assert_eq!(surface_at("x12y75zm3"), Some([0.12, 0.75, -0.03]));
        assert_eq!(surface_at("added"), None);
    }

    #[test]
    fn a_leg_pushed_into_the_top_is_not_a_surface() {
        let mut t = cuboid([-0.6, 0.72, -0.3], [0.6, 0.75, 0.3]);
        for (x, z) in [(-0.6, -0.3), (0.55, -0.3), (-0.6, 0.25), (0.55, 0.25)] {
            t.extend(cuboid([x, 0.0, z], [x + 0.05, 0.74, z + 0.05]));
        }
        let p = place(t, Mat3::IDENTITY).unwrap();
        assert_eq!(p.surfaces.len(), 1, "{:?}", p.surfaces);
    }

    #[test]
    fn a_chair_has_its_seat_and_not_its_back() {
        let mut t = cuboid([-0.22, 0.42, -0.22], [0.22, 0.45, 0.22]);
        t.extend(cuboid([-0.22, 0.45, -0.22], [0.22, 0.9, -0.19]));
        for (x, z) in [(-0.22, -0.22), (0.18, -0.22), (-0.22, 0.18), (0.18, 0.18)] {
            t.extend(cuboid([x, 0.0, z], [x + 0.04, 0.42, z + 0.04]));
        }
        let p = place(t, Mat3::IDENTITY).unwrap();
        assert_eq!(p.surfaces.len(), 1, "{:?}", p.surfaces);
        let seat = &p.surfaces[0];
        assert!(near(seat.height, 0.45, 0.005), "{seat:?}");
        assert!(near(seat.size[0], 0.44, 0.02) && near(seat.size[1], 0.41, 0.02), "{seat:?}");
    }

    /// A GLB of `tris` under one node with `scale`.
    fn glb(tris: &[[Vec3; 3]], scale: [f32; 3]) -> Vec<u8> {
        let mut bin: Vec<u8> = tris.iter().flatten().flat_map(Vec3::to_array).flat_map(f32::to_le_bytes).collect();
        let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for p in tris.iter().flatten() {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let json = serde_json::json!({
            "asset": { "version": "2.0" },
            "scene": 0,
            "scenes": [{ "nodes": [0] }],
            "nodes": [{ "mesh": 0, "scale": scale }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "accessors": [{ "bufferView": 0, "componentType": 5126, "count": tris.len() * 3, "type": "VEC3",
                            "min": lo, "max": hi }],
            "bufferViews": [{ "buffer": 0, "byteLength": bin.len() }],
            "buffers": [{ "byteLength": bin.len() }],
        });
        let mut json = serde_json::to_vec(&json).unwrap();
        while !json.len().is_multiple_of(4) {
            json.push(b' ');
        }
        while !bin.len().is_multiple_of(4) {
            bin.push(0);
        }
        let mut out = Vec::new();
        out.extend(b"glTF");
        out.extend(2u32.to_le_bytes());
        out.extend(((12 + 8 + json.len() + 8 + bin.len()) as u32).to_le_bytes());
        out.extend((json.len() as u32).to_le_bytes());
        out.extend(b"JSON");
        out.extend(json);
        out.extend((bin.len() as u32).to_le_bytes());
        out.extend(b"BIN\0");
        out.extend(bin);
        out
    }

    #[test]
    fn a_file_mirrored_by_its_node_is_read_the_right_way_up() {
        let plain = placement_glb(&glb(&table(), [1.0, 1.0, 1.0]), [0.0, 0.0, 0.0, 1.0], 0.0).unwrap().unwrap();
        let mirrored = placement_glb(&glb(&table(), [-1.0, 1.0, 1.0]), [0.0, 0.0, 0.0, 1.0], 0.0).unwrap().unwrap();
        assert_eq!(plain.surfaces.len(), 1);
        assert_eq!(mirrored.surfaces.len(), 1, "{:?}", mirrored.surfaces);
        assert!(near(mirrored.surfaces[0].height, 0.75, 0.005));
    }

    #[test]
    fn a_pack_lying_on_its_back_is_stood_up() {
        // The table tipped onto its back in the file (its top facing +z); the pack's facing tilts it back up.
        let lying: Vec<[Vec3; 3]> = table().into_iter().map(|t| t.map(|p| Vec3::new(p.x, -p.z, p.y))).collect();
        let tilt = Quat::from_rotation_x(-90f32.to_radians()).to_array();
        let p = placement_glb(&glb(&lying, [1.0, 1.0, 1.0]), tilt, 0.0).unwrap().unwrap();
        assert_eq!(p.surfaces.len(), 1, "{:?}", p.surfaces);
        assert!(near(p.surfaces[0].height, 0.75, 0.005));
        // In the file the top's middle is 75 cm along z.
        assert_eq!(p.surfaces[0].id, "x0y0z75");
    }

    #[test]
    fn nothing_to_place() {
        assert_eq!(place(Vec::new(), Mat3::IDENTITY), None);
    }
}
