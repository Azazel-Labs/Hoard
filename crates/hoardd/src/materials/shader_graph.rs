//! Unity Shader Graphs (`.shadergraph`): what each of a surface's inputs (color, smoothness, glow) is wired to, for a
//! Unity material whose textures don't say what they are by their properties' names. A texture set on a graph's node
//! rather than made a property is named after the node (`_SampleTexture2D_115d87…_Texture_1`), so only the wiring says
//! what it's for. Only the arithmetic common in surfaces is followed; an input that takes anything else is left out.

use std::collections::HashMap;

use hoard_core::MaterialLook;
use serde_json::Value;

use super::paint::{Coat, Paint};
use crate::unitymat::{UnityMat, linear};

/// How deep an input's wiring is followed: more is a loop, or nothing Hoard should be painting.
const DEEPEST: usize = 48;
/// The most steps an input is worked out in: one node can be used many times over.
const MOST_STEPS: usize = 2000;

/// A graph's objects by ID, and what each node's input is wired from.
#[derive(Debug)]
pub(super) struct Graph {
    objects: HashMap<String, Value>,
    /// (node, input slot) to (node, output slot).
    wires: HashMap<(String, i64), (String, i64)>,
}

/// What a material gets from its graph.
#[derive(Debug, Default)]
pub(super) struct Surface {
    pub(super) coat: Option<Coat>,
    /// Its normal map.
    pub(super) normal: Option<usize>,
    /// How it's cut out: the alpha below which it isn't there.
    pub(super) cutoff: Option<f32>,
}

impl Surface {
    /// `look` as a material of this surface has it: what's painted isn't also tinted.
    pub(super) fn look(&self, mut look: MaterialLook) -> MaterialLook {
        if let Some(coat) = &self.coat {
            look = MaterialLook {
                emissive: coat.glow.is_some().then_some([1.0; 3]),
                alpha_mode: coat.opacity.is_some().then(|| "mask".to_owned()),
                alpha_cutoff: self.cutoff.filter(|_| coat.opacity.is_some()),
                ..MaterialLook::default()
            };
        }
        look
    }
}

fn id_of(v: &Value) -> Option<&str> {
    v["m_Id"].as_str().or_else(|| v["m_Node"]["m_Id"].as_str())
}

impl Graph {
    /// Read a graph: JSON objects one after another, the graph itself first. None for one saved before Unity 2020.2,
    /// in another layout.
    pub(super) fn parse(bytes: &[u8]) -> Option<Self> {
        let text = String::from_utf8_lossy(bytes);
        let text = text.trim_start_matches('\u{feff}');
        let mut objects = HashMap::new();
        let mut wires = HashMap::new();
        for v in serde_json::Deserializer::from_str(text).into_iter::<Value>() {
            let v = v.ok()?;
            for e in v["m_Edges"].as_array().into_iter().flatten() {
                let (from, to) = (&e["m_OutputSlot"], &e["m_InputSlot"]);
                if let (Some(a), Some(i), Some(b), Some(o)) =
                    (id_of(to), to["m_SlotId"].as_i64(), id_of(from), from["m_SlotId"].as_i64())
                {
                    wires.insert((a.to_owned(), i), (b.to_owned(), o));
                }
            }
            if let Some(id) = v["m_ObjectId"].as_str() {
                objects.insert(id.to_owned(), v);
            }
        }
        (!wires.is_empty()).then_some(Self { objects, wires })
    }

    /// What `mat` looks like drawn by this graph. `texture` finds the texture of a GUID.
    pub(super) fn surface(&self, mat: &UnityMat, texture: &dyn Fn(&str) -> Option<usize>) -> Surface {
        let reader = Reader { graph: self, mat, texture, steps: std::cell::Cell::new(0) };
        let cut = self.objects.values().any(|o| o["m_AlphaClip"].as_bool() == Some(true));
        let see_through = self.objects.values().any(|o| o["m_SurfaceType"].as_i64() == Some(1));
        let mut out = Surface { normal: reader.normal(), ..Surface::default() };
        let Some(color) = reader.block("BaseColor") else { return out };
        if see_through || matches!(color, Paint::Value(_)) {
            return out;
        }
        let one = |name: &str, or: f32| reader.block(name).unwrap_or(Paint::Value([or; 4]));
        let opacity = reader.block("Alpha").filter(|o| cut && !matches!(o, Paint::Value(_)));
        out.cutoff = match reader.block("AlphaClipThreshold") {
            Some(Paint::Value([c, ..])) => Some(c.clamp(0.0, 1.0)),
            _ => Some(0.5),
        };
        let coat = Coat {
            color,
            opacity,
            occlusion: one("Occlusion", 1.0),
            roughness: Paint::one_minus(one("Smoothness", 0.5)),
            metallic: one("Metallic", 0.0),
            glow: reader.block("Emission").filter(|g| !g.is_black()),
        };
        out.coat = coat.needed().then_some(coat);
        out
    }
}

/// Works a graph's inputs out for one material.
struct Reader<'a> {
    graph: &'a Graph,
    mat: &'a UnityMat,
    texture: &'a dyn Fn(&str) -> Option<usize>,
    steps: std::cell::Cell<usize>,
}

impl Reader<'_> {
    /// A surface's input by name.
    fn block(&self, name: &str) -> Option<Paint> {
        self.steps.set(0);
        self.input(self.block_id(name)?, 0, 0)
    }

    fn block_id(&self, name: &str) -> Option<&str> {
        let wanted = format!("SurfaceDescription.{name}");
        let node = |o: &Value| o["m_SerializedDescriptor"].as_str() == Some(&wanted);
        self.graph.objects.iter().find(|(_, o)| node(o)).map(|(id, _)| id.as_str())
    }

    /// The texture its normals are read from, as it is or made stronger.
    fn normal(&self) -> Option<usize> {
        let mut at = (self.block_id("NormalTS")?, 0);
        for _ in 0..DEEPEST {
            let (node, out) = self.graph.wires.get(&(at.0.to_owned(), at.1))?;
            match self.kind(node)? {
                "SampleTexture2DNode" if *out == 0 => return self.sampled(node),
                "NormalStrengthNode" | "RedirectNodeData" => at = (node, 0),
                _ => return None,
            }
        }
        None
    }

    fn kind(&self, node: &str) -> Option<&str> {
        self.graph.objects.get(node)?["m_Type"].as_str()?.rsplit('.').next()
    }

    /// The object of one of a node's slots.
    fn slot(&self, node: &str, slot: i64) -> Option<&Value> {
        let slots = self.graph.objects.get(node)?["m_Slots"].as_array()?;
        slots
            .iter()
            .filter_map(|s| self.graph.objects.get(s["m_Id"].as_str()?))
            .find(|s| s["m_Id"].as_i64() == Some(slot))
    }

    /// What goes in a node's input: what it's wired to, or else the value set on it.
    fn input(&self, node: &str, slot: i64, deep: usize) -> Option<Paint> {
        self.steps.set(self.steps.get() + 1);
        if deep > DEEPEST || self.steps.get() > MOST_STEPS {
            return None;
        }
        match self.graph.wires.get(&(node.to_owned(), slot)) {
            Some((from, out)) => self.output(from, *out, deep + 1),
            None => Some(Paint::Value(plain(&self.slot(node, slot)?["m_Value"])?)),
        }
    }

    /// What comes out of a node.
    fn output(&self, node: &str, out: i64, deep: usize) -> Option<Paint> {
        let of = |slot: i64| self.input(node, slot, deep);
        Some(match self.kind(node)? {
            "MultiplyNode" => Paint::multiply(of(0)?, of(1)?),
            "AddNode" => Paint::add(of(0)?, of(1)?),
            "SubtractNode" => Paint::add(of(0)?, Paint::multiply(of(1)?, Paint::Value([-1.0; 4]))),
            "OneMinusNode" => Paint::one_minus(of(0)?),
            "LerpNode" => Paint::lerp(of(0)?, of(1)?, of(2)?),
            "RedirectNodeData" => of(0)?,
            "SplitNode" => Paint::channel(usize::try_from(out - 1).ok().filter(|c| *c < 4)?, of(0)?),
            "SampleTexture2DNode" => {
                let map = Paint::Texture { map: self.sampled(node)?, tiling: self.tiling(node) };
                match out {
                    0 => map,
                    4..=7 => Paint::channel(usize::try_from(out - 4).ok()?, map),
                    _ => return None,
                }
            }
            "PropertyNode" => Paint::Value(self.property(node)?),
            "ColorNode" => {
                let c = &self.graph.objects.get(node)?["m_Color"];
                color(plain(&c["color"])?, c["mode"].as_i64() == Some(1))
            }
            _ => return None,
        })
    }

    /// A property's value: the material's own, or else the graph's.
    fn property(&self, node: &str) -> Option<[f32; 4]> {
        let (name, p) = self.named(node)?;
        if let Some(v) = self.mat.floats.get(name) {
            return Some([*v; 4]);
        }
        match p["m_Type"].as_str()?.rsplit('.').next()? {
            "ColorShaderProperty" => {
                let v = self.mat.colors.get(name).copied().or_else(|| plain(&p["m_Value"]))?;
                let Paint::Value(v) = color(v, p["m_ColorMode"].as_i64() == Some(1)) else { return None };
                Some(v)
            }
            "Vector1ShaderProperty" | "Vector2ShaderProperty" | "Vector3ShaderProperty" | "Vector4ShaderProperty" => {
                self.mat.colors.get(name).copied().or_else(|| plain(&p["m_Value"]))
            }
            _ => None,
        }
    }

    /// The property a node reads, and the name it has in a material.
    fn named(&self, node: &str) -> Option<(&str, &Value)> {
        let p = self.graph.objects.get(self.graph.objects.get(node)?["m_Property"]["m_Id"].as_str()?)?;
        let set = |key: &str| p[key].as_str().filter(|n| !n.is_empty());
        Some((set("m_OverrideReferenceName").or_else(|| set("m_DefaultReferenceName"))?, p))
    }

    /// The texture a node samples: a property's, or one set on the node, which the material may set another for.
    fn sampled(&self, node: &str) -> Option<usize> {
        let own = |name: &str| self.mat.textures.get(name).map(|(guid, ..)| guid.clone());
        let guid = if let Some((from, _)) = self.graph.wires.get(&(node.to_owned(), 1)) {
            let (name, p) = self.named(from)?;
            own(name).or_else(|| serialized(&p["m_Value"]["m_SerializedTexture"]))
        } else {
            let kept = || serialized(&self.slot(node, 1)?["m_Texture"]["m_SerializedTexture"]);
            own(&format!("_SampleTexture2D_{node}_Texture_1"))
                .or_else(|| own(&format!("_SampleTexture2D_{node}_Texture_1_Texture2D")))
                .or_else(kept)
        };
        (self.texture)(&guid?)
    }

    /// How a node's texture repeats, where its coordinates are the model's own, or those tiled by a set amount.
    fn tiling(&self, node: &str) -> Option<[f32; 2]> {
        let Some((from, _)) = self.graph.wires.get(&(node.to_owned(), 2)) else { return Some([1.0; 2]) };
        match self.kind(from)? {
            "UVNode" => Some([1.0; 2]),
            "TilingAndOffsetNode" if !self.graph.wires.contains_key(&(from.clone(), 0)) => {
                match self.input(from, 1, 0)? {
                    Paint::Value([x, y, ..]) => Some([x, y]),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

/// The GUID in a texture saved as JSON in a string.
fn serialized(v: &Value) -> Option<String> {
    let v: Value = serde_json::from_str(v.as_str()?).ok()?;
    Some(v["texture"]["guid"].as_str()?.to_ascii_lowercase())
}

/// A color as picked, or as light (an HDR one), as light.
fn color([r, g, b, a]: [f32; 4], hdr: bool) -> Paint {
    Paint::Value(if hdr { [r, g, b, a] } else { [linear(r), linear(g), linear(b), a] })
}

/// A value saved in a graph: a number, or one in as many parts as it has. One number is all four.
#[expect(clippy::cast_possible_truncation, reason = "saved as a float")]
fn plain(v: &Value) -> Option<[f32; 4]> {
    let num = |v: &Value| v.as_f64().map(|n| n as f32).filter(|n| n.is_finite());
    if let Some(n) = num(v) {
        return Some([n; 4]);
    }
    for keys in [["x", "y", "z", "w"], ["r", "g", "b", "a"], ["e00", "e01", "e02", "e03"]] {
        if let Some(first) = num(&v[keys[0]]) {
            return Some([first, num(&v[keys[1]])?, num(&v[keys[2]]).unwrap_or(0.0), num(&v[keys[3]]).unwrap_or(0.0)]);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRAPH: &str = r#"{"m_ObjectId":"g","m_Edges":[
      {"m_OutputSlot":{"m_Node":{"m_Id":"mul"},"m_SlotId":2},"m_InputSlot":{"m_Node":{"m_Id":"col"},"m_SlotId":0}},
      {"m_OutputSlot":{"m_Node":{"m_Id":"tint"},"m_SlotId":0},"m_InputSlot":{"m_Node":{"m_Id":"mul"},"m_SlotId":0}},
      {"m_OutputSlot":{"m_Node":{"m_Id":"tex"},"m_SlotId":0},"m_InputSlot":{"m_Node":{"m_Id":"mul"},"m_SlotId":1}},
      {"m_OutputSlot":{"m_Node":{"m_Id":"nrm"},"m_SlotId":0},"m_InputSlot":{"m_Node":{"m_Id":"nts"},"m_SlotId":0}},
      {"m_OutputSlot":{"m_Node":{"m_Id":"glow"},"m_SlotId":2},"m_InputSlot":{"m_Node":{"m_Id":"emi"},"m_SlotId":0}},
      {"m_OutputSlot":{"m_Node":{"m_Id":"noise"},"m_SlotId":2},"m_InputSlot":{"m_Node":{"m_Id":"smo"},"m_SlotId":0}},
      {"m_OutputSlot":{"m_Node":{"m_Id":"tex"},"m_SlotId":5},"m_InputSlot":{"m_Node":{"m_Id":"glow"},"m_SlotId":0}}]}

{"m_ObjectId":"col","m_Type":"UnityEditor.ShaderGraph.BlockNode","m_SerializedDescriptor":"SurfaceDescription.BaseColor"}
{"m_ObjectId":"nts","m_Type":"UnityEditor.ShaderGraph.BlockNode","m_SerializedDescriptor":"SurfaceDescription.NormalTS"}
{"m_ObjectId":"emi","m_Type":"UnityEditor.ShaderGraph.BlockNode","m_SerializedDescriptor":"SurfaceDescription.Emission"}
{"m_ObjectId":"smo","m_Type":"UnityEditor.ShaderGraph.BlockNode","m_SerializedDescriptor":"SurfaceDescription.Smoothness"}
{"m_ObjectId":"mul","m_Type":"UnityEditor.ShaderGraph.MultiplyNode","m_Slots":[]}
{"m_ObjectId":"glow","m_Type":"UnityEditor.ShaderGraph.MultiplyNode","m_Slots":[{"m_Id":"gb"}]}
{"m_ObjectId":"gb","m_Id":1,"m_Value":{"e00":2.0,"e01":2.0,"e02":2.0,"e03":2.0}}
{"m_ObjectId":"noise","m_Type":"UnityEditor.ShaderGraph.NoiseNode","m_Slots":[]}
{"m_ObjectId":"tint","m_Type":"UnityEditor.ShaderGraph.PropertyNode","m_Property":{"m_Id":"prop"}}
{"m_ObjectId":"prop","m_Type":"UnityEditor.ShaderGraph.Internal.ColorShaderProperty","m_DefaultReferenceName":"_Base","m_ColorMode":0,"m_Value":{"r":1.0,"g":1.0,"b":1.0,"a":1.0}}
{"m_ObjectId":"tex","m_Type":"UnityEditor.ShaderGraph.SampleTexture2DNode","m_Slots":[]}
{"m_ObjectId":"nrm","m_Type":"UnityEditor.ShaderGraph.SampleTexture2DNode","m_Slots":[{"m_Id":"ns"}]}
{"m_ObjectId":"ns","m_Id":1,"m_Texture":{"m_SerializedTexture":"{\"texture\":{\"guid\":\"NN\"}}"}}
"#;

    /// A texture named after its node, and tinted; a normal map the graph keeps; a glow; and what isn't known left.
    #[test]
    fn a_graph_says_what_a_materials_textures_are() {
        let mut mat = UnityMat::default();
        mat.textures.insert("_SampleTexture2D_tex_Texture_1".to_owned(), ("cc".to_owned(), [1.0; 2], [0.0; 2]));
        mat.colors.insert("_Base".to_owned(), [0.5, 0.0, 1.0, 0.0]);
        let find = |guid: &str| ["cc", "nn"].iter().position(|g| *g == guid);
        let graph = Graph::parse(GRAPH.as_bytes()).unwrap();
        let s = graph.surface(&mat, &find);
        assert_eq!(s.normal, Some(1));
        let coat = s.coat.as_ref().unwrap();
        let tex = Paint::Texture { map: 0, tiling: Some([1.0; 2]) };
        let tint = Paint::Value([linear(0.5), 0.0, 1.0, 0.0]);
        assert_eq!(coat.color, Paint::multiply(tint, tex.clone()));
        assert_eq!(coat.glow, Some(Paint::multiply(Paint::channel(1, tex), Paint::Value([2.0; 4]))));
        assert_eq!(coat.roughness, Paint::Value([0.5; 4]), "Unity's usual, where it's wired to noise");
        let white = MaterialLook { base_color: Some([1.0; 4]), metallic: Some(1.0), ..MaterialLook::default() };
        let look = s.look(white);
        assert_eq!((look.base_color, look.metallic, look.emissive), (None, None, Some([1.0; 3])));
        // A texture the pack doesn't have: nothing's made up.
        assert!(graph.surface(&UnityMat::default(), &find).coat.is_none());
        assert!(Graph::parse(b"{\"not\": \"a graph\"}").is_none());
    }
}
