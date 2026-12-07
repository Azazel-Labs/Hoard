//! What feeds a material's inputs: the nodes of its graph followed back from Roughness, Specular and so on, as far as
//! they're textures (tiled or not), numbers, parameters, products of those and blends between them. That's how most
//! materials for models are wired, and enough to say "the roughness map, times the Roughness parameter". Anything else is
//! [`Expr::Other`].

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::convert::export_class;
use crate::package::Package;
use crate::props;

/// A material's inputs that say how its surface looks, by Unreal's name for them.
const INPUTS: [&str; 8] =
    ["BaseColor", "Metallic", "Roughness", "Specular", "EmissiveColor", "SubsurfaceColor", "Opacity", "Normal"];
/// Nodes followed for one input: a node used twice is followed twice, so a graph could otherwise go on without end.
const MAX_NODES: usize = 64;

/// What each linked input is fed. One that isn't there is at Unreal's default.
pub type Inputs = BTreeMap<String, Expr>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Expr {
    /// Linear RGBA; a single number is in all four.
    Value([f32; 4]),
    /// A number an instance can set, and what it is otherwise.
    Scalar {
        name: String,
        value: f32,
    },
    Vector {
        name: String,
        value: [f32; 4],
    },
    /// A texture's object path, and the parameter an instance can set it by.
    Texture {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        path: String,
        /// How many times it repeats (across, down), when it's given coordinates: [`Expr::Other`] when they're more than
        /// the mesh's own, repeated.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tiling: Option<Box<Expr>>,
    },
    /// One channel (0 to 3) of a value.
    Channel(usize, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    /// Two numbers side by side.
    Append(Box<Expr>, Box<Expr>),
    /// From the first to the second by the third.
    Lerp(Box<Expr>, Box<Expr>, Box<Expr>),
    /// Something this doesn't work out.
    Other,
}

/// A `Material` package's [`Inputs`]. None for another class, when its properties can't be read, or when it's wired by a
/// single material attributes input.
pub fn material_inputs(data: &[u8], pkg: &Package) -> Option<Inputs> {
    if pkg.cooked || pkg.class.as_deref() != Some("Material") {
        return None;
    }
    let main = props::read_export(data, pkg, pkg.main_export()?).ok()?.values;
    if main.get("bUseMaterialAttributes").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let mut nodes = HashMap::new();
    // From UE 5.1 the inputs are on an object of their own.
    let mut own = None;
    for e in &pkg.exports {
        let class = export_class(pkg, e);
        if class == "MaterialEditorOnlyData" {
            own = Some(props::read_export(data, pkg, e).ok()?.values);
        } else if let Some(kind) = class.strip_prefix("MaterialExpression")
            && let Ok(p) = props::read_export(data, pkg, e)
        {
            nodes.insert(e.name.clone(), (kind.to_owned(), p.values));
        }
    }
    let from = own.as_ref().unwrap_or(&main);
    let graph = Graph { nodes };
    Some(
        INPUTS
            .iter()
            .filter_map(|k| Some(((*k).to_owned(), graph.link(from.get(*k)?, &mut MAX_NODES.clone())?)))
            .collect(),
    )
}

struct Graph {
    /// Each node's kind (`Multiply`) and properties, by its name.
    nodes: HashMap<String, (String, Map<String, Value>)>,
}

impl Graph {
    /// What comes over a link. None when nothing is linked.
    fn link(&self, link: &Value, left: &mut usize) -> Option<Expr> {
        if let Some(c) = link.get("constant") {
            // A color is given in sRGB bytes, as a person picks it.
            let srgb = |k: &str| c.get(k).and_then(Value::as_f64).map(|v| to_linear(v as f32 / 255.0));
            return Some(match (c.as_f64(), srgb("r"), srgb("g"), srgb("b")) {
                (Some(v), ..) => Expr::Value([v as f32; 4]),
                (_, Some(r), Some(g), Some(b)) => Expr::Value([r, g, b, 1.0]),
                _ => Expr::Other,
            });
        }
        if link.get("unread").is_some() {
            return Some(Expr::Other);
        }
        let name = link.get("node")?.as_str()?.rsplit(['.', ':']).next()?;
        let expr = match self.nodes.get(name) {
            Some((kind, p)) if *left > 0 => {
                *left -= 1;
                self.node(kind, p, left)
            }
            _ => Expr::Other,
        };
        Some(match link.get("mask").and_then(Value::as_str) {
            _ if expr == Expr::Other => Expr::Other,
            None | Some("rgb" | "rgba") => expr,
            Some(m) if m.len() == 1 => "rgba".find(m).map_or(Expr::Other, |c| Expr::Channel(c, Box::new(expr))),
            Some(_) => Expr::Other,
        })
    }

    fn node(&self, kind: &str, p: &Map<String, Value>, left: &mut usize) -> Expr {
        let number = |k: &str| p.get(k).and_then(Value::as_f64).map(|v| v as f32);
        let color = |k: &str| p.get(k).map_or([0.0, 0.0, 0.0, 1.0], rgba);
        let name = || p.get("ParameterName").and_then(Value::as_str).unwrap_or_default().to_owned();
        match kind {
            "Constant" => Expr::Value([number("R").unwrap_or(0.0); 4]),
            "Constant3Vector" | "Constant4Vector" => Expr::Value(color("Constant")),
            "ScalarParameter" => Expr::Scalar { name: name(), value: number("DefaultValue").unwrap_or(0.0) },
            "VectorParameter" => Expr::Vector { name: name(), value: color("DefaultValue") },
            "TextureSample" | "TextureSampleParameter2D" => match p.get("Texture").and_then(Value::as_str) {
                Some(path) => Expr::Texture {
                    name: Some(name()).filter(|n| !n.is_empty() && kind != "TextureSample"),
                    path: path.to_owned(),
                    tiling: p.get("Coordinates").and_then(|l| self.tiling(l, left)).map(Box::new),
                },
                None => Expr::Other,
            },
            "AppendVector" => {
                let mut side = |k: &str| p.get(k).and_then(|l| self.link(l, left)).filter(is_number);
                match (side("A"), side("B")) {
                    (Some(a), Some(b)) => Expr::Append(Box::new(a), Box::new(b)),
                    _ => Expr::Other,
                }
            }
            "LinearInterpolate" => {
                let mut side = |link: &str, own: &str, or: f32| {
                    let linked = p.get(link).and_then(|l| self.link(l, left));
                    Box::new(linked.unwrap_or_else(|| Expr::Value([number(own).unwrap_or(or); 4])))
                };
                // Either end may be something unknown: the third can say it isn't used.
                let (a, b) = (side("A", "ConstA", 0.0), side("B", "ConstB", 1.0));
                match side("Alpha", "ConstAlpha", 0.5) {
                    by if *by == Expr::Other => Expr::Other,
                    by => Expr::Lerp(a, b, by),
                }
            }
            // Fades out near whatever is behind it, and there's nothing behind a swatch.
            "DepthFade" => p
                .get("InOpacity")
                .and_then(|l| self.link(l, left))
                .unwrap_or_else(|| Expr::Value([number("OpacityDefault").unwrap_or(1.0); 4])),
            "Multiply" => {
                // A side with nothing linked is a number of the node's own.
                let mut side = |link: &str, own: &str, or: f32| {
                    p.get(link)
                        .and_then(|l| self.link(l, left))
                        .unwrap_or_else(|| Expr::Value([number(own).unwrap_or(or); 4]))
                };
                match (side("A", "ConstA", 0.0), side("B", "ConstB", 1.0)) {
                    (Expr::Other, _) | (_, Expr::Other) => Expr::Other,
                    (a, b) => Expr::Multiply(Box::new(a), Box::new(b)),
                }
            }
            _ => Expr::Other,
        }
    }

    /// How many times the texture coordinates over a link repeat. None when nothing is linked: once.
    fn tiling(&self, link: &Value, left: &mut usize) -> Option<Expr> {
        let name = link.get("node")?.as_str()?.rsplit(['.', ':']).next()?;
        let Some((kind, p)) = self.nodes.get(name).filter(|_| *left > 0) else { return Some(Expr::Other) };
        *left -= 1;
        let number = |k: &str, or: f32| p.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
        Some(match kind.as_str() {
            "TextureCoordinate" if number("CoordinateIndex", 0.0) == 0.0 => {
                Expr::Value([number("UTiling", 1.0), number("VTiling", 1.0), 1.0, 1.0])
            }
            // Slides over time, from where it would be without it.
            "Panner" => return p.get("Coordinate").and_then(|l| self.tiling(l, left)),
            "Multiply" => {
                let is_coords = |l: &Value| {
                    let of = l.get("node").and_then(Value::as_str).and_then(|n| n.rsplit(['.', ':']).next());
                    let kind = of.and_then(|n| self.nodes.get(n)).map(|(k, _)| k.as_str());
                    matches!(kind, Some("TextureCoordinate" | "Panner" | "Multiply"))
                };
                let (a, b) = (p.get("A"), p.get("B"));
                let (coords, by, own) = if a.is_some_and(is_coords) { (a, b, "ConstB") } else { (b, a, "ConstA") };
                let by = by.and_then(|l| self.link(l, left)).unwrap_or_else(|| Expr::Value([number(own, 1.0); 4]));
                match coords.and_then(|l| self.tiling(l, left)) {
                    Some(c) if c != Expr::Other && by != Expr::Other => Expr::Multiply(Box::new(c), Box::new(by)),
                    _ => Expr::Other,
                }
            }
            _ => Expr::Other,
        })
    }
}

/// Whether it's a single number rather than a color.
#[expect(clippy::float_cmp, reason = "a single number is copied to all four")]
fn is_number(e: &Expr) -> bool {
    match e {
        Expr::Scalar { .. } | Expr::Channel(..) => true,
        Expr::Value(v) => v.iter().all(|c| *c == v[0]),
        _ => false,
    }
}

/// A `LinearColor` as read by [`props`].
pub fn rgba(v: &Value) -> [f32; 4] {
    ["r", "g", "b", "a"].map(|k| v.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32)
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn graph(nodes: &[(&str, &str, Value)]) -> Graph {
        let nodes = nodes
            .iter()
            .map(|(name, kind, p)| ((*name).to_owned(), ((*kind).to_owned(), p.as_object().unwrap().clone())))
            .collect();
        Graph { nodes }
    }

    fn follow(g: &Graph, link: &Value) -> Option<Expr> {
        g.link(link, &mut MAX_NODES.clone())
    }

    #[test]
    fn a_map_times_a_parameter() {
        let g = graph(&[
            ("Mul", "Multiply", json!({ "A": { "node": ".Tex", "mask": "rgb" }, "B": { "node": ".Rough" } })),
            ("Half", "Multiply", json!({ "A": { "node": ".Tex", "mask": "a" }, "ConstB": 0.5 })),
            ("Tex", "TextureSample", json!({ "Texture": "/Game/T_R.T_R" })),
            ("Rough", "ScalarParameter", json!({ "ParameterName": "Roughness", "DefaultValue": 2.0 })),
            ("Odd", "Multiply", json!({ "A": { "node": ".Tex" }, "B": { "node": ".Noise" } })),
            ("Noise", "Noise", json!({})),
        ]);
        let tex = || Box::new(Expr::Texture { name: None, path: "/Game/T_R.T_R".into(), tiling: None });
        let rough = Expr::Scalar { name: "Roughness".into(), value: 2.0 };
        assert_eq!(follow(&g, &json!({ "node": ".Mul" })), Some(Expr::Multiply(tex(), Box::new(rough))));
        assert_eq!(
            follow(&g, &json!({ "node": ".Half" })),
            Some(Expr::Multiply(Box::new(Expr::Channel(3, tex())), Box::new(Expr::Value([0.5; 4]))))
        );
        assert_eq!(follow(&g, &json!({ "node": ".Odd" })), Some(Expr::Other));
        assert_eq!(follow(&g, &json!({ "node": null })), None, "nothing linked");
        assert_eq!(follow(&g, &json!({ "node": null, "constant": 0.25 })), Some(Expr::Value([0.25; 4])));
    }

    /// Water: a texture sliding over the surface, repeated by two parameters, under foam near what it touches.
    #[test]
    fn a_tiled_texture_under_a_blend() {
        let g = graph(&[
            (
                "Mix",
                "LinearInterpolate",
                json!({ "A": { "node": ".Odd" }, "B": { "node": ".Tex" }, "Alpha": { "node": ".Fade" } }),
            ),
            ("Odd", "Noise", json!({})),
            ("Fade", "DepthFade", json!({ "InOpacity": { "node": null } })),
            ("Tex", "TextureSample", json!({ "Texture": "/Game/W.W", "Coordinates": { "node": ".Pan" } })),
            ("Pan", "Panner", json!({ "Coordinate": { "node": ".Scale" }, "Speed": { "node": ".Odd" } })),
            ("Scale", "Multiply", json!({ "A": { "node": ".Uv" }, "B": { "node": ".Xy" } })),
            ("Uv", "TextureCoordinate", json!({ "VTiling": 2.0 })),
            ("Xy", "AppendVector", json!({ "A": { "node": ".X" }, "B": { "node": ".Y" } })),
            ("X", "ScalarParameter", json!({ "ParameterName": "X", "DefaultValue": 3.0 })),
            ("Y", "Constant", json!({ "R": 5.0 })),
            ("Warped", "TextureSample", json!({ "Texture": "/Game/W.W", "Coordinates": { "node": ".Odd" } })),
        ]);
        let xy = Expr::Append(Box::new(Expr::Scalar { name: "X".into(), value: 3.0 }), Box::new(Expr::Value([5.0; 4])));
        let tiling = Expr::Multiply(Box::new(Expr::Value([1.0, 2.0, 1.0, 1.0])), Box::new(xy));
        let tex = |t| Expr::Texture { name: None, path: "/Game/W.W".into(), tiling: Some(Box::new(t)) };
        let mix = Expr::Lerp(Box::new(Expr::Other), Box::new(tex(tiling)), Box::new(Expr::Value([1.0; 4])));
        assert_eq!(follow(&g, &json!({ "node": ".Mix" })), Some(mix));
        assert_eq!(follow(&g, &json!({ "node": ".Warped" })), Some(tex(Expr::Other)));
        assert_eq!(follow(&g, &json!({ "node": ".Uv" })), Some(Expr::Other), "coordinates aren't a color");
    }

    #[test]
    fn a_graph_without_end_ends() {
        let g = graph(&[
            ("Mul", "Multiply", json!({ "A": { "node": ".Mul" }, "B": { "node": ".Mul" } })),
            ("Tex", "TextureSample", json!({ "Texture": "/Game/W.W", "Coordinates": { "node": ".Mul" } })),
        ]);
        assert_eq!(follow(&g, &json!({ "node": ".Mul" })), Some(Expr::Other));
        let tiling = Some(Box::new(Expr::Other));
        assert_eq!(
            follow(&g, &json!({ "node": ".Tex" })),
            Some(Expr::Texture { name: None, path: "/Game/W.W".into(), tiling })
        );
    }
}
