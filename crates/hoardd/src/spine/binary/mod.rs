//! Read a Spine 4.2 binary export into just the parts of Spine JSON Hoard's player uses.
//! The layout is version specific. Walk the whole file, including the tracks we don't draw,
//! before calling it playable. An unknown record has no length we could skip.
//! <https://esotericsoftware.com/spine-binary-format>

mod animation;
mod skins;

use serde_json::{Value, json};

const INHERIT: &[&str] = &["normal", "onlyTranslation", "noRotationOrReflection", "noScale", "noScaleOrReflection"];
const MIX: &[&str] = &["mixRotate", "mixX", "mixY", "mixScaleX", "mixScaleY", "mixShearY"];

/// Names in file order. The binary refers to them by number, the player by name.
#[derive(Default)]
struct Rig<'a> {
    bones: Vec<&'a str>,
    slots: Vec<&'a str>,
    ik: Vec<&'a str>,
    transforms: Vec<&'a str>,
    paths: Vec<&'a str>,
    physics: Vec<&'a str>,
    skins: Vec<&'a str>,
    audio_events: Vec<bool>,
}

struct Input<'a> {
    data: &'a [u8],
    extra: bool,
    strings: Vec<&'a str>,
    budget: usize,
}

impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        self.data.split_off(..n)
    }

    fn byte(&mut self) -> Option<u8> {
        self.data.split_off_first().copied()
    }

    fn boolean(&mut self) -> Option<bool> {
        match self.byte()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    fn float(&mut self) -> Option<f32> {
        let f = f32::from_be_bytes(self.take(4)?.try_into().ok()?);
        f.is_finite().then_some(f)
    }

    fn uint(&mut self) -> Option<u32> {
        let mut n = 0;
        for shift in (0..=28).step_by(7) {
            let b = self.byte()?;
            if shift == 28 && b > 15 {
                return None;
            }
            n |= u32::from(b & 127) << shift;
            if b < 128 {
                return Some(n);
            }
        }
        None
    }

    /// Every list item takes at least a byte. Bound the total expansion too, including
    /// references to long names that would otherwise be copied into many JSON objects.
    fn count(&mut self) -> Option<usize> {
        let n = self.uint()? as usize;
        self.budget = self.budget.checked_sub(n.checked_mul(64)?)?;
        (n <= self.data.len()).then_some(n)
    }

    fn text(&mut self) -> Option<&'a str> {
        let size = self.uint()?.saturating_sub(1) as usize;
        std::str::from_utf8(self.take(size)?).ok()
    }

    fn name(&mut self) -> Option<&'a str> {
        let name = self.text()?;
        (!name.is_empty()).then_some(name)
    }

    fn index(&mut self, len: usize) -> Option<usize> {
        let n = self.uint()? as usize;
        (n < len).then_some(n)
    }

    fn expand<'b>(&mut self, name: &'b str) -> Option<&'b str> {
        self.budget = self.budget.checked_sub(name.len())?;
        Some(name)
    }

    fn pick<'b>(&mut self, names: &[&'b str]) -> Option<&'b str> {
        let index = self.index(names.len())?;
        self.expand(names[index])
    }

    fn shared(&mut self) -> Option<&'a str> {
        let n = self.uint()? as usize;
        self.expand(self.strings.get(n)?)
    }

    fn floats(&mut self, n: usize) -> Option<Value> {
        (0..n).map(|_| self.float().map(Value::from)).collect::<Option<Vec<_>>>().map(Value::Array)
    }

    fn fields(&mut self, object: &mut Value, fields: &[&str]) -> Option<()> {
        for &key in fields {
            object[key] = self.float()?.into();
        }
        Some(())
    }

    fn color(&mut self) -> Option<String> {
        let rgba = u32::from_be_bytes(self.take(4)?.try_into().ok()?);
        Some(format!("{rgba:08x}"))
    }
}

pub(crate) fn decode(bytes: &[u8]) -> Option<Value> {
    // Shared strings use one-based indices. Index zero stands for no attachment.
    let mut input = Input { data: bytes, extra: false, strings: vec![""], budget: 16 << 20 };
    input.take(8)?; // export hash
    let version = input.text()?;
    version.strip_prefix("4.2.")?.parse::<u16>().ok()?;
    let mut header = json!({"spine": version});
    input.fields(&mut header, &["x", "y", "width", "height"])?;
    input.float()?; // reference scale
    input.extra = input.boolean()?;
    if input.extra {
        header["fps"] = input.float()?.into();
        input.text()?; // images directory
        input.text()?; // audio directory
    }
    for _ in 0..input.count()? {
        let s = input.name()?;
        input.strings.push(s);
    }

    let mut rig = Rig::default();
    let mut doc = json!({"animations": {}});
    doc["skeleton"] = header;
    doc["bones"] = input.bones(&mut rig)?;
    doc["slots"] = input.slots(&mut rig)?;
    input.constraints(&mut rig, &mut doc)?;
    doc["skins"] = input.skins(&mut rig)?;
    for _ in 0..input.count()? {
        input.name()?;
        input.uint()?; // event's default integer, float and string
        input.float()?;
        input.text()?;
        let audio = !input.text()?.is_empty();
        if audio {
            input.take(8)?; // volume and balance
        }
        rig.audio_events.push(audio);
    }
    for _ in 0..input.count()? {
        let name = input.name()?;
        doc["animations"][name] = input.animation(&rig)?;
    }
    input.data.is_empty().then_some(doc)
}

impl<'a> Input<'a> {
    fn bones(&mut self, rig: &mut Rig<'a>) -> Option<Value> {
        let mut bones = Vec::new();
        for i in 0..self.count()? {
            let name = self.name()?;
            let mut bone = json!({"name": name});
            if i != 0 {
                bone["parent"] = self.pick(&rig.bones)?.into();
            }
            self.fields(&mut bone, &["rotation", "x", "y", "scaleX", "scaleY", "shearX", "shearY", "length"])?;
            bone["inherit"] = self.pick(INHERIT)?.into();
            self.boolean()?; // skin required
            if self.extra {
                self.take(4)?; // editor color, icon and visibility
                self.text()?;
                self.boolean()?;
            }
            rig.bones.push(name);
            bones.push(bone);
        }
        (!bones.is_empty()).then_some(Value::Array(bones))
    }

    fn slots(&mut self, rig: &mut Rig<'a>) -> Option<Value> {
        let mut slots = Vec::new();
        for _ in 0..self.count()? {
            let name = self.name()?;
            let bone = self.pick(&rig.bones)?;
            let color = self.color()?;
            self.take(4)?; // dark tint
            let attachment = self.shared()?;
            let blend = self.pick(&["normal", "additive", "multiply", "screen"])?;
            let mut slot = json!({"name": name, "bone": bone, "color": color, "blend": blend});
            if !attachment.is_empty() {
                slot["attachment"] = attachment.into();
            }
            if self.extra {
                self.boolean()?;
            }
            rig.slots.push(name);
            slots.push(slot);
        }
        Some(Value::Array(slots))
    }

    /// The IK mix is usually exactly zero or one. Only other values take a float.
    fn ik_mix(&mut self, bits: u8) -> Option<f32> {
        let mix = match bits & 3 {
            1 => 1.0,
            3 => self.float()?,
            _ => 0.0,
        };
        if bits & 4 != 0 {
            self.float()?; // softness
        }
        Some(mix)
    }

    fn constraints(&mut self, rig: &mut Rig<'a>, doc: &mut Value) -> Option<()> {
        for kind in ["ik", "transform"] {
            let mut list = Vec::new();
            for _ in 0..self.count()? {
                let name = self.name()?;
                let order = self.uint()?;
                let bones = (0..self.count()?).map(|_| self.pick(&rig.bones)).collect::<Option<Vec<_>>>()?;
                let target = self.pick(&rig.bones)?;
                let mut item = json!({"name": name, "order": order, "bones": bones, "target": target});
                let flags = self.byte()?;
                if kind == "ik" {
                    rig.ik.push(name);
                    item["bendPositive"] = (flags & 2 != 0).into();
                    item["mix"] = self.ik_mix(flags >> 5)?.into();
                } else {
                    rig.transforms.push(name);
                    // Each set bit supplies one nonzero offset or mix. JSON defaults missing mixes to one.
                    for (i, key) in ["rotation", "x", "y", "scaleX", "scaleY"].into_iter().enumerate() {
                        if flags & (8 << i) != 0 {
                            item[key] = self.float()?.into();
                        }
                    }
                    let mixes = self.byte()?;
                    if mixes & 1 != 0 {
                        item["shearY"] = self.float()?.into();
                    }
                    for (i, &key) in MIX.iter().enumerate() {
                        item[key] = if mixes & (2 << i) == 0 { 0.0 } else { self.float()? }.into();
                    }
                }
                list.push(item);
            }
            doc[kind] = Value::Array(list);
        }

        // The player doesn't simulate paths or physics. Their indices still appear in skins and keys.
        for _ in 0..self.count()? {
            rig.paths.push(self.name()?);
            self.uint()?;
            self.boolean()?;
            for _ in 0..self.count()? {
                self.index(rig.bones.len())?;
            }
            self.index(rig.slots.len())?;
            let rotation = self.byte()? >> 7;
            self.take(4 * usize::from(5 + rotation))?;
        }
        rig.physics.push(""); // timeline index zero applies to all physics constraints
        for _ in 0..self.count()? {
            rig.physics.push(self.name()?);
            self.uint()?;
            self.index(rig.bones.len())?;
            let optional = (self.byte()? >> 1).count_ones() as usize;
            self.take(1 + 4 * (5 + optional))?; // step rate, forces and optional settings
            if self.byte()? & 128 != 0 {
                self.float()?; // mix
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One 32 px region on the root, turning a quarter turn in a second. No editor data.
    fn square() -> Vec<u8> {
        let floats = |values: &[f32]| values.iter().flat_map(|n| n.to_be_bytes()).collect::<Vec<_>>();
        let mut file = vec![0; 8];
        file.extend(b"\x074.2.22");
        file.extend(floats(&[-16., -16., 32., 32., 100.]));
        file.extend(b"\0\x01\x07square\x01\x05root");
        file.extend(floats(&[0., 0., 0., 1., 1., 0., 0., 0.]));
        file.extend(b"\0\0\x01\x05body\0");
        file.extend([255; 8]); // slot colors
        file.extend([1, 0, 0, 0, 0, 0]); // attachment, blend, no constraints
        file.extend([1, 0, 1, 1, 0]); // default skin, slot 0, one region
        file.extend(floats(&[0., 0., 1., 1., 32., 32.]));
        file.extend(b"\0\0\x01\x05turn"); // no more skins or events, one animation
        file.extend([2, 0, 1, 0, 1, 0, 2, 0]); // two timelines, first a rotation with two keys
        file.extend(floats(&[0., 0., 1., 90.]));
        file.push(1); // stepped
        file.extend([0, 0, 0, 1, 0, 1, 8, 1]); // no IK, transform or path tracks, one global physics reset
        file.extend(1.5_f32.to_be_bytes());
        file.extend([0; 3]); // no deform, draw order or event tracks
        file
    }

    #[test]
    fn reads_the_pose_and_puts_the_curve_on_the_starting_key() {
        let doc = decode(&square()).unwrap();
        // The last reset still counts toward the duration even though the player doesn't simulate it.
        assert_eq!(crate::spine::facts(&doc).unwrap()["duration_secs"], 1.5);
        assert_eq!(doc["skeleton"]["spine"], "4.2.22");
        assert_eq!(doc["slots"][0]["attachment"], "square");
        assert_eq!(doc["skins"][0]["attachments"]["body"]["square"]["width"], 32.0);
        assert_eq!(
            doc["animations"]["turn"]["bones"]["root"]["rotate"],
            json!([{"time": 0.0, "value": 0.0, "curve": "stepped"}, {"time": 1.0, "value": 90.0}])
        );
    }

    #[test]
    fn needs_the_right_version_and_the_whole_file() {
        let mut bytes = square();
        for end in 0..bytes.len() {
            assert!(decode(&bytes[..end]).is_none(), "accepted {end} bytes");
        }
        bytes[11] = b'3'; // 4.3
        assert!(decode(&bytes).is_none());
    }
}
