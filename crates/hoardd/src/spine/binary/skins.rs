//! A skin supplies named attachments for some of the slots. The default skin has no header
//! and takes up an index only when it has attachments.

use serde_json::{Value, json};

use super::{Input, Rig};

impl<'a> Input<'a> {
    pub(super) fn skins(&mut self, rig: &mut Rig<'a>) -> Option<Value> {
        let mut skins = Vec::new();
        let slots = self.count()?;
        if slots > 0 {
            rig.skins.push("default");
            skins.push(self.skin(rig, "default", slots)?);
        }
        for _ in 0..self.count()? {
            let name = self.name()?;
            if self.extra {
                self.take(4)?; // editor color
            }
            // Bones and constraints activated by this skin. No global physics index here.
            for len in [rig.bones.len(), rig.ik.len(), rig.transforms.len(), rig.paths.len(), rig.physics.len() - 1] {
                for _ in 0..self.count()? {
                    self.index(len)?;
                }
            }
            let slots = self.count()?;
            rig.skins.push(name);
            skins.push(self.skin(rig, name, slots)?);
        }
        // A linked mesh can name a later skin. Resolve those indices only once all names are known.
        for skin in &mut skins {
            for slot in skin["attachments"].as_object_mut()?.values_mut() {
                for att in slot.as_object_mut()?.values_mut() {
                    if let Some(i) = att["skin"].as_u64() {
                        let name = *rig.skins.get(i as usize)?;
                        att["skin"] = self.expand(name)?.into();
                    }
                }
            }
        }
        Some(Value::Array(skins))
    }

    fn skin(&mut self, rig: &Rig, name: &str, slots: usize) -> Option<Value> {
        let mut skin = json!({"name": name, "attachments": {}});
        let attachments = &mut skin["attachments"];
        for _ in 0..slots {
            let slot = self.pick(&rig.slots)?;
            for _ in 0..self.count()? {
                let key = self.shared()?;
                if key.is_empty() {
                    return None;
                }
                attachments[slot][key] = self.attachment(rig)?;
            }
        }
        Some(skin)
    }

    fn vertices(&mut self, n: usize, weighted: bool, bones: usize) -> Option<Value> {
        if !weighted {
            return self.floats(2 * n);
        }
        // Each vertex is a count followed by that many (bone, x, y, weight) groups.
        let mut vertices = Vec::new();
        for _ in 0..n {
            let influences = self.count()?;
            vertices.push(influences.into());
            for _ in 0..influences {
                vertices.push(self.index(bones)?.into());
                for _ in 0..3 {
                    vertices.push(self.float()?.into());
                }
            }
        }
        Some(Value::Array(vertices))
    }

    fn attachment(&mut self, rig: &Rig) -> Option<Value> {
        let flags = self.byte()?;
        let kind =
            ["region", "boundingbox", "mesh", "linkedmesh", "path", "point", "clipping"].get(usize::from(flags & 7))?;
        let mut att = json!({"type": kind});
        if flags & 8 != 0 {
            att["name"] = self.shared()?.into();
        }
        if matches!(*kind, "region" | "mesh" | "linkedmesh") {
            if flags & 16 != 0 {
                att["path"] = self.shared()?.into();
            }
            if flags & 32 != 0 {
                self.take(4)?; // tint
            }
            if flags & 64 != 0 {
                let count = self.uint()?;
                let start = self.uint()?;
                let digits = self.uint()?;
                let setup = self.uint()?;
                if digits > 32 {
                    return None;
                }
                att["sequence"] = json!({"count": count, "start": start, "digits": digits, "setup": setup});
            }
        }
        match *kind {
            "region" => {
                if flags & 128 != 0 {
                    att["rotation"] = self.float()?.into();
                }
                self.fields(&mut att, &["x", "y", "scaleX", "scaleY", "width", "height"])?;
            }
            "mesh" => {
                let hull = self.uint()? as usize;
                let n = self.count()?;
                if n < 3 || hull > n {
                    return None;
                }
                att["vertices"] = self.vertices(n, flags & 128 != 0, rig.bones.len())?;
                att["uvs"] = self.floats(n * 2)?;
                // Triangulation has two triangles per vertex, less the hull and two.
                let mut triangles = Vec::new();
                for _ in 0..3 * (2 * n - hull - 2) {
                    triangles.push(self.index(n)?.into());
                }
                att["triangles"] = Value::Array(triangles);
                if self.extra {
                    for _ in 0..self.count()? {
                        self.uint()?; // editor edges
                    }
                    self.take(8)?; // width and height
                }
            }
            "linkedmesh" => {
                att["skin"] = self.uint()?.into();
                att["parent"] = self.shared()?.into();
                att["timelines"] = (flags & 128 != 0).into();
                if self.extra {
                    self.take(8)?;
                }
            }
            _ => {
                if *kind == "point" {
                    self.take(12)?; // rotation, x, y
                } else {
                    if *kind == "clipping" {
                        att["end"] = self.pick(&rig.slots)?.into();
                    }
                    let n = self.count()?;
                    let weighted = flags & if *kind == "path" { 64 } else { 16 } != 0;
                    att["vertexCount"] = n.into();
                    att["vertices"] = self.vertices(n, weighted, rig.bones.len())?;
                    if *kind == "path" {
                        self.take(4 * (n / 3))?; // curve lengths
                    }
                }
                if self.extra {
                    self.take(4)?;
                }
            }
        }
        Some(att)
    }
}
