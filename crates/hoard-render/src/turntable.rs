//! A model turning in place: the frames of one turn about its up axis, seen from a little above, as one sheet. A
//! library can spin a model's tile by showing them in turn, with no 3D viewer on the page.

use anyhow::{Context as _, Result};
use glam::Vec3;
use image::RgbaImage;

use super::{Renderer, bake::bake, framing, load, measured::turned};

/// How many frames make one turn: a frame every 15 degrees.
pub const FRAMES: u32 = 24;
/// The frames are laid out this many across, the turn going left to right, then down.
pub const ACROSS: u32 = 6;

impl Renderer {
    /// Draw a .gltf/.glb file turning once about its up axis: [`FRAMES`] frames of `cell` pixels, [`ACROSS`] to a row.
    /// The first is the thumbnail's view, from the front-right and a little above; each next one is the model turned a
    /// further 15 degrees to the left (its right side coming round to the front), so stepping through them spins it
    /// like a turntable. `turn` is degrees about the up axis that bring its real front to glTF's +Z first, as for the
    /// measured views. The camera stands at one distance throughout, so the model keeps its size as it turns.
    pub fn render_turntable_file(&self, path: &std::path::Path, cell: u32, turn: f32) -> Result<RgbaImage> {
        let (doc, buffers, images) = load::file(path)?;
        let mut draws = bake(&doc, &buffers);
        turned(&mut draws, turn);
        let three_quarter = super::THREE_QUARTER;
        let dirs: Vec<Vec3> = (0..FRAMES)
            .map(|i| glam::Quat::from_rotation_y((i as f32 * 360.0 / FRAMES as f32).to_radians()) * three_quarter)
            .collect();
        let all: Vec<&super::Draw> = draws.iter().collect();
        let cameras = framing::turntable(&all, &dirs).context("model has no vertices")?;
        let rows = FRAMES.div_ceil(ACROSS);
        let mut sheet = RgbaImage::new(cell * ACROSS, cell * rows);
        let shrunk = super::Shrunk::new(&images);
        for (i, (globals, eye)) in (0u32..).zip(cameras) {
            let frame = self.render_shrunk(&draws, &shrunk, cell, globals, eye)?;
            image::imageops::overlay(&mut sheet, &frame, i64::from(i % ACROSS * cell), i64::from(i / ACROSS * cell));
        }
        Ok(sheet)
    }
}
