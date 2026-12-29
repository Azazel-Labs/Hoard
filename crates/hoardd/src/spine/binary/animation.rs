//! Keys are grouped by their target (slot, bone, constraint or attachment). The curve
//! leading into a key is stored with that key. Spine JSON puts it on the preceding key.

use serde_json::{Value, json};

use super::{INHERIT, Input, MIX, Rig};

const SLOT: &[&str] = &["attachment", "rgba", "rgb", "rgba2", "rgb2", "alpha"];
const PATH: &[&str] = &["position", "spacing", "mix"];
const PHYSICS: &[&str] = &["inertia", "strength", "damping", "", "mass", "wind", "gravity", "mix", "reset"];
const BONE: &[&str] = &[
    "rotate",
    "translate",
    "translatex",
    "translatey",
    "scale",
    "scalex",
    "scaley",
    "shear",
    "shearx",
    "sheary",
    "inherit",
];

impl Input<'_> {
    pub(super) fn animation(&mut self, rig: &Rig) -> Option<Value> {
        self.uint()?; // timeline count
        let mut clip = json!({});
        // IK and transform have one timeline each. Other targets have a list of typed timelines.
        // Path and physics keys count toward the clip's duration even though the player ignores them.
        for (group, names, types) in [
            ("slots", &rig.slots, SLOT),
            ("bones", &rig.bones, BONE),
            ("ik", &rig.ik, &[]),
            ("transform", &rig.transforms, &[]),
            ("path", &rig.paths, PATH),
            ("physics", &rig.physics, PHYSICS),
        ] {
            for _ in 0..self.count()? {
                let name = self.pick(names)?;
                if types.is_empty() {
                    clip[group][name] = self.frames(group)?;
                    continue;
                }
                for _ in 0..self.count()? {
                    let track = *types.get(usize::from(self.byte()?)).filter(|t| !t.is_empty())?;
                    // Path mix has three channels, physics mix only one.
                    let format = if group == "physics" && track == "mix" { "value" } else { track };
                    clip[group][name][track] = self.frames(format)?;
                }
            }
        }
        for _ in 0..self.count()? {
            let skin = self.pick(&rig.skins)?;
            for _ in 0..self.count()? {
                let slot = self.pick(&rig.slots)?;
                for _ in 0..self.count()? {
                    let key = self.shared()?;
                    let track = self.pick(&["deform", "sequence"])?;
                    clip["attachments"][skin][slot][key][track] = self.frames(track)?;
                }
            }
        }

        let mut order = Vec::new();
        for _ in 0..self.count()? {
            let time = self.float()?;
            let mut offsets = Vec::new();
            for _ in 0..self.count()? {
                let slot = self.pick(&rig.slots)?;
                // Written as a positive varint even for a negative offset.
                let offset = self.uint()? as i32;
                offsets.push(json!({"slot": slot, "offset": offset}));
            }
            order.push(json!({"time": time, "offsets": offsets}));
        }
        if !order.is_empty() {
            clip["drawOrder"] = Value::Array(order);
        }
        let mut events = Vec::new();
        for _ in 0..self.count()? {
            let time = self.float()?;
            let audio = rig.audio_events[self.index(rig.audio_events.len())?];
            self.uint()?;
            self.float()?;
            self.text()?;
            if audio {
                self.take(8)?;
            }
            events.push(json!({"time": time}));
        }
        if !events.is_empty() {
            clip["events"] = Value::Array(events);
        }
        Some(clip)
    }

    fn frames(&mut self, track: &str) -> Option<Value> {
        let count = self.count()?;
        if count == 0 {
            return None;
        }
        // A Bezier has four floats per animated value. Discrete tracks have no curves.
        let axes = match track {
            "attachment" | "inherit" | "reset" | "sequence" => 0,
            "translate" | "scale" | "shear" | "ik" => 2,
            "mix" | "rgb" => 3,
            "rgba" => 4,
            "transform" | "rgb2" => 6,
            "rgba2" => 7,
            _ => 1,
        };
        if axes > 0 {
            self.uint()?; // Bezier count
        }
        let mut frames: Vec<Value> = Vec::new();
        let mut width = 0;
        for _ in 0..count {
            let flags = if track == "ik" { self.byte()? } else { 0 };
            let mut frame = json!({"time": self.float()?});
            match track {
                "attachment" => {
                    let name = self.shared()?;
                    if !name.is_empty() {
                        frame["name"] = name.into();
                    }
                }
                "alpha" => frame["value"] = (f32::from(self.byte()?) / 255.0).into(),
                "rgba" => frame["color"] = self.color()?.into(),
                "rgba2" => {
                    frame["light"] = self.color()?.into();
                    self.take(3)?;
                }
                "rgb" | "rgb2" => {
                    self.take(axes)?;
                }
                "translate" | "scale" | "shear" => self.fields(&mut frame, &["x", "y"])?,
                "inherit" => frame["inherit"] = self.pick(INHERIT)?.into(),
                "ik" => {
                    frame["mix"] = self.ik_mix(flags)?.into();
                    frame["bendPositive"] = (flags & 8 != 0).into();
                }
                "transform" | "mix" => self.fields(&mut frame, &MIX[..axes])?,
                "sequence" => {
                    self.take(8)?; // mode and index, delay
                }
                "reset" | "deform" => {}
                _ => frame["value"] = self.float()?.into(),
            }
            if axes != 0
                && let Some(previous) = frames.last_mut()
            {
                let curve = if track == "ik" { flags >> 6 } else { self.byte()? };
                match curve {
                    0 => {}
                    1 => previous["curve"] = "stepped".into(),
                    2 => previous["curve"] = self.floats(4 * axes)?,
                    _ => return None,
                }
            }
            // For deforms the sparse vertex run follows the curve, rather than preceding it.
            if track == "deform" {
                let n = self.count()?;
                if n != 0 {
                    let offset = self.uint()? as usize;
                    width = width.max(offset.checked_add(n)?);
                    frame["offset"] = offset.into();
                    frame["vertices"] = self.floats(n)?;
                }
            }
            frames.push(frame);
        }
        // The browser expands every sparse frame to the width of the widest one.
        self.budget = self.budget.checked_sub(width.checked_mul(count)?)?;
        Some(Value::Array(frames))
    }
}
