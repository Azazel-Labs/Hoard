//! What Unity's prefabs put on models: the material in each slot of each renderer that draws one of a model's
//! meshes. A model's file often names a material nobody made (`IconSHD`, left from the artist's scene) and its
//! importer settings put nothing in its place; the prefab built on it says what Unity draws it with.

use std::collections::HashMap;

use anyhow::Result;
use rusqlite::Connection;
use tokio::runtime::Handle;

use crate::AppState;

/// Prefabs larger than this are scenes or huge kits, not worth reading for this.
const MOST: u64 = 16 << 20;

/// For each model file (by path), the materials (by `.mat` path) of each renderer the pack's prefabs draw it with,
/// slot by slot; a slot a renderer leaves as the model has it is `None`.
#[derive(Debug, Default)]
pub(crate) struct PrefabWear(HashMap<String, Vec<Vec<Option<String>>>>);

impl PrefabWear {
    /// The material a model with one slot wears in the pack's prefabs: the one most of them give it, the first by
    /// path where as many give each.
    pub(crate) fn only_material(&self, model: &str) -> Option<&str> {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for slots in self.0.get(model)? {
            if let Some(Some(m)) = slots.first() {
                *counts.entry(m).or_default() += 1;
            }
        }
        counts.into_iter().max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(a.0))).map(|(m, _)| m)
    }

    #[cfg(test)]
    pub(crate) fn merge(&mut self, other: Self) {
        self.0.extend(other.0);
    }

    #[cfg(test)]
    pub(crate) fn of(model: &str, renderers: &[&[Option<&str>]]) -> Self {
        let renderers = renderers.iter().map(|r| r.iter().map(|m| m.map(str::to_owned)).collect()).collect();
        Self(HashMap::from([(model.to_owned(), renderers)]))
    }
}

/// What the pack's prefabs put on its models, read from their files.
pub(super) fn wear(state: &AppState, rt: &Handle, conn: &Connection, pack_id: &str) -> Result<PrefabWear> {
    let files: Vec<String> = conn
        .prepare(
            "SELECT a.blob_hash FROM assets a JOIN blobs b ON b.hash = a.blob_hash
              WHERE a.pack_id = ?1 AND a.ext = 'prefab' AND b.size <= ?2 ORDER BY a.path",
        )?
        .query_map(rusqlite::params![pack_id, MOST as i64], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    if files.is_empty() {
        return Ok(PrefabWear::default());
    }
    let guids: HashMap<String, String> = conn
        .prepare("SELECT guid, path FROM unity_guids WHERE pack_id = ?1")?
        .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut out = PrefabWear::default();
    for hash in files {
        let bytes = rt.block_on(state.blobs.read_all(&hash))?;
        let Ok(text) = std::str::from_utf8(&bytes) else { continue };
        for (model, materials) in renderers(text) {
            let Some(model) = guids.get(&model) else { continue };
            let materials = materials
                .into_iter()
                .map(|m| m.and_then(|g| guids.get(&g)).filter(|p| p.to_ascii_lowercase().ends_with(".mat")).cloned());
            out.0.entry(model.clone()).or_default().push(materials.collect());
        }
    }
    Ok(out)
}

/// One document of a Unity YAML file: its class and the object it is (`--- !u!23 &4321`), and its lines.
struct Doc<'a> {
    class: &'a str,
    lines: Vec<&'a str>,
}

/// The renderers in a prefab's text that draw a model's mesh: the GUID of the model's file and the GUID of the material
/// in each slot (`None` where the slot is left as the model has it). A renderer written out in the prefab (a
/// `MeshFilter` and `MeshRenderer` on one object, or a `SkinnedMeshRenderer`), and an instance of the model whose
/// slots the prefab changes.
pub(crate) fn renderers(text: &str) -> Vec<(String, Vec<Option<String>>)> {
    let mut docs = Vec::new();
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("--- !u!") {
            let class = head.split_whitespace().next().unwrap_or("");
            docs.push(Doc { class, lines: Vec::new() });
        } else if let Some(doc) = docs.last_mut() {
            doc.lines.push(line);
        }
    }
    let mut meshes: HashMap<String, String> = HashMap::new();
    let mut drawn: Vec<(String, Vec<Option<String>>)> = Vec::new();
    let mut out = Vec::new();
    for doc in &docs {
        let object = || value(&doc.lines, "m_GameObject").and_then(|v| reference(v).0);
        match doc.class {
            // A MeshFilter: which mesh its object draws.
            "33" => {
                if let (Some(object), Some(model)) =
                    (object(), value(&doc.lines, "m_Mesh").and_then(|v| reference(v).1))
                {
                    meshes.insert(object, model);
                }
            }
            "23" => {
                if let Some(object) = object() {
                    drawn.push((object, materials(&doc.lines)));
                }
            }
            "137" => {
                if let Some(model) = value(&doc.lines, "m_Mesh").and_then(|v| reference(v).1) {
                    out.push((model, materials(&doc.lines)));
                }
            }
            "1001" => out.extend(changed_slots(&doc.lines)),
            _ => {}
        }
    }
    for (object, materials) in drawn {
        if let Some(model) = meshes.get(&object) {
            out.push((model.clone(), materials));
        }
    }
    out.retain(|(_, m)| m.iter().any(Option::is_some));
    out
}

/// The value of a document's top-level key (`  m_Mesh: {fileID: …}`).
fn value<'a>(lines: &[&'a str], key: &str) -> Option<&'a str> {
    lines.iter().find_map(|l| l.strip_prefix("  ")?.strip_prefix(key)?.strip_prefix(':')).map(str::trim)
}

/// The file ID and GUID of a reference (`{fileID: 2100000, guid: e16a…, type: 2}`); no GUID for one within the file.
fn reference(v: &str) -> (Option<String>, Option<String>) {
    let field = |name: &str| {
        let at = v.find(&format!("{name}:"))? + name.len() + 1;
        let rest = v[at..].trim_start();
        let end = rest.find([',', '}', ' ']).unwrap_or(rest.len());
        Some(rest[..end].to_owned()).filter(|s| !s.is_empty())
    };
    let guid = field("guid")
        .filter(|g| g.len() == 32 && g.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(|g| g.to_ascii_lowercase());
    (field("fileID"), guid)
}

/// A renderer's `m_Materials`: the GUID of the material in each slot.
fn materials(lines: &[&str]) -> Vec<Option<String>> {
    let Some(start) = lines.iter().position(|l| l.starts_with("  m_Materials:")) else { return Vec::new() };
    lines[start + 1..].iter().map_while(|l| l.strip_prefix("  - ")).map(|item| reference(item).1).collect()
}

/// The slots an instance of a model has changed (`propertyPath: m_Materials.Array.data[1]`), renderer by renderer:
/// the model's GUID and the material in each slot changed.
fn changed_slots(lines: &[&str]) -> Vec<(String, Vec<Option<String>>)> {
    // Each renderer changed (the model's GUID and its file ID in the model) and its slots.
    type Slots = Vec<Option<String>>;
    let mut by_target: Vec<((String, String), Slots)> = Vec::new();
    let (mut target, mut slot) = (None::<(String, String)>, None::<usize>);
    for line in lines {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(v) = t.strip_prefix("target:") {
            target = match reference(v) {
                (Some(file), Some(guid)) => Some((guid, file)),
                _ => None,
            };
            slot = None;
        } else if let Some(path) = t.strip_prefix("propertyPath:") {
            slot = path
                .trim()
                .strip_prefix("m_Materials.Array.data[")
                .and_then(|r| r.strip_suffix(']'))
                .and_then(|n| n.parse().ok());
        } else if let Some(v) = t.strip_prefix("objectReference:")
            && let (Some(target), Some(slot)) = (&target, slot.take())
            && let Some(material) = reference(v).1
            && slot < 64
        {
            let at = by_target.iter().position(|(t, _)| t == target).unwrap_or_else(|| {
                by_target.push((target.clone(), Vec::new()));
                by_target.len() - 1
            });
            let slots = &mut by_target[at].1;
            if slots.len() <= slot {
                slots.resize(slot + 1, None);
            }
            slots[slot] = Some(material);
        }
    }
    by_target.into_iter().map(|((guid, _), slots)| (guid, slots)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FBX: &str = "c19f4c0e8d4d0b64599aa04845b416dc";
    const MAT: &str = "e16ac172378295b4093bde7816670f73";
    const MAT2: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn a_renderer_written_out_in_the_prefab() {
        let text = format!(
            "%YAML 1.1\n--- !u!1 &100\nGameObject:\n  m_Name: SM_Icon_Food_Peach_01\n\
             --- !u!33 &200\nMeshFilter:\n  m_GameObject: {{fileID: 100}}\n  m_Mesh: {{fileID: 4300000, guid: {FBX}, type: 3}}\n\
             --- !u!23 &300\nMeshRenderer:\n  m_GameObject: {{fileID: 100}}\n  m_Enabled: 1\n  m_Materials:\n  \
             - {{fileID: 2100000, guid: {MAT}, type: 2}}\n  m_StaticBatchInfo:\n    firstSubMesh: 0\n"
        );
        assert_eq!(renderers(&text), [(FBX.to_owned(), vec![Some(MAT.to_owned())])]);
    }

    #[test]
    fn a_skinned_renderer_and_an_empty_slot() {
        let text = format!(
            "--- !u!137 &300\nSkinnedMeshRenderer:\n  m_GameObject: {{fileID: 100}}\n  m_Materials:\n  - {{fileID: 0}}\n  \
             - {{fileID: 2100000, guid: {MAT}, type: 2}}\n  m_Mesh: {{fileID: 4300002, guid: {FBX}, type: 3}}\n"
        );
        assert_eq!(renderers(&text), [(FBX.to_owned(), vec![None, Some(MAT.to_owned())])]);
    }

    #[test]
    fn an_instance_of_the_model_with_its_slots_changed() {
        let text = format!(
            "--- !u!1001 &1\nPrefabInstance:\n  m_Modification:\n    m_Modifications:\n    \
             - target: {{fileID: -751, guid: {FBX}, type: 3}}\n      propertyPath: m_Name\n      value: Rock\n      objectReference: {{fileID: 0}}\n    \
             - target: {{fileID: -42, guid: {FBX}, type: 3}}\n      propertyPath: m_Materials.Array.data[1]\n      value: \n      \
             objectReference: {{fileID: 2100000, guid: {MAT2}, type: 2}}\n    \
             - target: {{fileID: -42, guid: {FBX}, type: 3}}\n      propertyPath: m_Materials.Array.data[0]\n      value: \n      \
             objectReference: {{fileID: 2100000, guid: {MAT}, type: 2}}\n  m_SourcePrefab: {{fileID: 100100000, guid: {FBX}, type: 3}}\n"
        );
        assert_eq!(renderers(&text), [(FBX.to_owned(), vec![Some(MAT.to_owned()), Some(MAT2.to_owned())])]);
    }

    #[test]
    fn an_instance_that_changes_no_slot_says_nothing() {
        let text = format!(
            "--- !u!1001 &1\nPrefabInstance:\n  m_Modification:\n    m_Modifications:\n    \
             - target: {{fileID: -751, guid: {FBX}, type: 3}}\n      propertyPath: m_LocalPosition.x\n      value: 0\n      objectReference: {{fileID: 0}}\n"
        );
        assert_eq!(renderers(&text), []);
    }

    #[test]
    fn the_material_most_prefabs_give_a_model() {
        let w = PrefabWear::of("a.fbx", &[&[Some("b.mat")], &[Some("a.mat")], &[None], &[Some("b.mat")]]);
        assert_eq!(w.only_material("a.fbx"), Some("b.mat"));
        let tie = PrefabWear::of("a.fbx", &[&[Some("b.mat")], &[Some("a.mat")]]);
        assert_eq!(tie.only_material("a.fbx"), Some("a.mat"), "the first by path");
        assert_eq!(tie.only_material("other.fbx"), None);
    }
}
