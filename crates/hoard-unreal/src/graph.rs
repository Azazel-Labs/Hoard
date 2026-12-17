//! What feeds a material's inputs: the nodes of its graph followed back from Roughness, Specular and so on, as far as
//! they're textures (tiled or not), numbers, parameters, products of those and blends between them. That's how most
//! materials for models are wired, and enough to say "the roughness map, times the Roughness parameter". Anything else is
//! [`Expr::Other`].
//!
//! A material made of layers (Unreal's UE4 mannequin: plastic, metal and rubber, each where a mask says) passes all its
//! inputs along one wire, "material attributes", and gets each layer from a material function in a package of its own. Such
//! a wire is followed for one input at a time. A call to a function stays an [`Expr::Call`] until [`expand`] puts what the
//! function does in its place.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::convert::export_class;
use crate::package::Package;
use crate::props;

/// A material's inputs that say how its surface looks, by Unreal's name for them.
const INPUTS: [&str; 10] = [
    "BaseColor",
    "Metallic",
    "Roughness",
    "Specular",
    "EmissiveColor",
    "SubsurfaceColor",
    "Opacity",
    "OpacityMask",
    "AmbientOcclusion",
    "Normal",
];
/// Nodes followed for one input: a node used twice is followed twice, so a graph could otherwise go on without end. One
/// material for everything (Synty's `M_GenericBase`) has hundreds, most of them behind switches its instances leave off,
/// and the Retro Eighties props' takes 2,632, most for a dust effect. Medieval Docks' never ends: over 100,000.
const MAX_NODES: usize = 4096;
/// Nodes behind one another. What's read is kept as JSON, which isn't read back when it's nested over 128 deep, and a node
/// takes up to three levels of it.
const MAX_DEPTH: usize = 40;
/// Functions calling functions followed this deep, and how much may come of it all.
const MAX_CALLS: usize = 8;
const MAX_EXPANDED: usize = 8192;
/// Asks a function for how its texture coordinates repeat (see [`Graph::tiling`]), where it's otherwise asked for one of a
/// material's inputs.
const COORDINATES: &str = "TextureCoordinates";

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
    /// The first when a switch is on and the second when it's off. An instance can set it; `on` is what it is otherwise.
    Switch {
        name: String,
        on: bool,
        a: Box<Expr>,
        b: Box<Expr>,
    },
    /// What a material function gives from one of its outputs (by ID), for one of a material's inputs when it gives them all.
    Call {
        function: String,
        output: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attribute: Option<String>,
        /// What it's given, by its inputs' IDs.
        inputs: BTreeMap<String, Expr>,
    },
    /// In a function: what it's given for an input (by ID), and what that is when it's given nothing.
    Input {
        id: String,
        default: Box<Expr>,
    },
    /// Something this doesn't work out.
    Other,
}

impl Expr {
    fn channel(c: usize, of: Expr) -> Expr {
        if of == Expr::Other { Expr::Other } else { Expr::Channel(c, Box::new(of)) }
    }

    fn multiply(a: Expr, b: Expr) -> Expr {
        match (a, b) {
            (Expr::Other, _) | (_, Expr::Other) => Expr::Other,
            (a, b) => Expr::Multiply(Box::new(a), Box::new(b)),
        }
    }

    fn append(a: Expr, b: Expr) -> Expr {
        if is_number(&a) && is_number(&b) { Expr::Append(Box::new(a), Box::new(b)) } else { Expr::Other }
    }

    /// Either end may be something unknown: the third can say it isn't used.
    fn lerp(a: Expr, b: Expr, by: Expr) -> Expr {
        if by == Expr::Other { Expr::Other } else { Expr::Lerp(Box::new(a), Box::new(b), Box::new(by)) }
    }
}

/// A `Material` package's [`Inputs`]. None for another class, or when its properties can't be read.
pub fn material_inputs(data: &[u8], pkg: &Package) -> Option<Inputs> {
    if pkg.cooked || pkg.class.as_deref() != Some("Material") {
        return None;
    }
    let main = props::read_export(data, pkg, pkg.main_export()?).ok()?.values;
    // From UE 5.1 the inputs are on an object of their own.
    let own = match pkg.exports.iter().find(|e| export_class(pkg, e) == "MaterialEditorOnlyData") {
        Some(e) => Some(props::read_export(data, pkg, e).ok()?.values),
        None => None,
    };
    let from = own.as_ref().unwrap_or(&main);
    let graph = Graph::read(data, pkg);
    let whole = main.get("bUseMaterialAttributes").and_then(Value::as_bool) == Some(true);
    let input = |k: &str| {
        let (link, attribute) = if whole { ("MaterialAttributes", Some(k)) } else { (k, None) };
        graph.link(from.get(link)?, attribute, &mut Left::default())
    };
    Some(INPUTS.iter().filter_map(|k| Some(((*k).to_owned(), input(k)?))).collect())
}

/// The switches a `MaterialInstanceConstant` sets, by name. None for another class, or when its properties can't be read.
pub fn instance_switches(data: &[u8], pkg: &Package) -> Option<BTreeMap<String, bool>> {
    if pkg.cooked || pkg.class.as_deref() != Some("MaterialInstanceConstant") {
        return None;
    }
    let main = pkg.main_export()?;
    let read = props::read_export(data, pkg, main).ok()?;
    let mut out = BTreeMap::new();
    let mut named = false;
    for set in ["StaticParametersRuntime", "StaticParameters"] {
        let Some(set) = read.values.get(set) else { continue };
        named = true;
        for s in set.get("StaticSwitchParameters").and_then(Value::as_array).into_iter().flatten() {
            let name = s.pointer("/ParameterInfo/Name").or_else(|| s.get("ParameterName")).and_then(Value::as_str);
            let is = |k: &str| s.get(k).and_then(Value::as_bool).unwrap_or(false);
            if let Some(name) = name.filter(|_| is("bOverride")) {
                out.insert(name.to_owned(), is("Value"));
            }
        }
    }
    if !named && read.values.get("bHasStaticPermutationResource").and_then(Value::as_bool) == Some(true) {
        // Before they were properties, they came right after them.
        out = props::legacy_switches(data, pkg, main, read.end).unwrap_or_default();
    }
    Some(out)
}

/// A material function's graph, to put in place of calls to it.
#[derive(Debug)]
pub struct Function(Graph);

impl Function {
    /// None for another class of package, or a cooked one.
    pub fn read(data: &[u8], pkg: &Package) -> Option<Self> {
        (!pkg.cooked && pkg.class.as_deref() == Some("MaterialFunction")).then(|| Self(Graph::read(data, pkg)))
    }

    /// What comes from output `id`.
    fn output(&self, id: &str, attribute: Option<&str>) -> Expr {
        let is = |(kind, p): &&(String, Map<String, Value>)| {
            kind == "FunctionOutput" && p.get("Id").and_then(Value::as_str) == Some(id)
        };
        let link = self.0.nodes.values().find(is).and_then(|(_, p)| p.get("A"));
        let left = &mut Left::default();
        link.and_then(|l| {
            if attribute == Some(COORDINATES) { self.0.tiling(l, left) } else { self.0.link(l, attribute, left) }
        })
        .unwrap_or(Expr::Other)
    }
}

/// Engine functions no pack has that give what one of their inputs (by ID, which engine content keeps) is given, near
/// enough: `SpeedTreeColorVariation` only shifts a leaf's color a little at random.
const PASSED_THROUGH: [(&str, &str); 1] = [(
    "/Engine/Functions/Engine_MaterialFunctions01/SpeedTree/SpeedTreeColorVariation",
    "bdad363e6e788a48aa48fff7d3f688d6",
)];

/// `e` with what each function does in place of the call to it. `find` gets a function by its object path; what one it
/// doesn't have gives is [`Expr::Other`].
pub fn expand(e: &Expr, find: &dyn Fn(&str) -> Option<Rc<Function>>) -> Expr {
    Expansion { find, left: MAX_EXPANDED.into() }.expand(e, &BTreeMap::new(), 0)
}

struct Expansion<'a> {
    find: &'a dyn Fn(&str) -> Option<Rc<Function>>,
    left: std::cell::Cell<usize>,
}

impl Expansion<'_> {
    /// `given` is what the function `e` is in was called with, worked out already.
    fn expand(&self, e: &Expr, given: &BTreeMap<String, Expr>, depth: usize) -> Expr {
        let Some(left) = self.left.get().checked_sub(1) else { return Expr::Other };
        self.left.set(left);
        let on = |e: &Expr| self.expand(e, given, depth);
        match e {
            Expr::Value(_) | Expr::Scalar { .. } | Expr::Vector { .. } | Expr::Other => e.clone(),
            Expr::Texture { name, path, tiling } => Expr::Texture {
                name: name.clone(),
                path: path.clone(),
                tiling: tiling.as_ref().map(|t| Box::new(on(t))),
            },
            Expr::Channel(c, of) => Expr::channel(*c, on(of)),
            Expr::Multiply(a, b) => Expr::multiply(on(a), on(b)),
            Expr::Append(a, b) => Expr::append(on(a), on(b)),
            Expr::Lerp(a, b, by) => Expr::lerp(on(a), on(b), on(by)),
            Expr::Switch { name, on: is, a, b } => {
                Expr::Switch { name: name.clone(), on: *is, a: Box::new(on(a)), b: Box::new(on(b)) }
            }
            Expr::Input { id, default } => given.get(id).cloned().unwrap_or_else(|| on(default)),
            Expr::Call { function, output, attribute, inputs } => {
                let passed = PASSED_THROUGH.iter().find(|(f, _)| function.split('.').next() == Some(*f));
                if let Some(given) = passed.and_then(|(_, input)| inputs.get(*input)) {
                    return on(given);
                }
                let Some(f) = (self.find)(function).filter(|_| depth < MAX_CALLS) else { return Expr::Other };
                let given = inputs.iter().map(|(id, e)| (id.clone(), on(e))).collect();
                self.expand(&f.output(output, attribute.as_deref()), &given, depth + 1)
            }
        }
    }
}

/// How much further an input is followed.
struct Left {
    nodes: usize,
    depth: usize,
}

impl Default for Left {
    fn default() -> Self {
        Self { nodes: MAX_NODES, depth: MAX_DEPTH }
    }
}

impl Left {
    /// What `read` makes of one more node. None when that's too many.
    fn node<T>(&mut self, read: impl FnOnce(&mut Self) -> T) -> Option<T> {
        self.nodes = self.nodes.checked_sub(1)?;
        self.depth = self.depth.checked_sub(1)?;
        let out = read(self);
        self.depth += 1;
        Some(out)
    }
}

#[derive(Debug)]
struct Graph {
    /// Each node's kind (`Multiply`) and properties, by its name.
    nodes: HashMap<String, (String, Map<String, Value>)>,
}

/// The name of the node at the other end of a link. Links from before they had a layout of their own are plain properties.
fn linked(link: &Value) -> Option<&str> {
    link.get("node").or_else(|| link.get("Expression"))?.as_str()?.rsplit(['.', ':']).next()
}

/// Which of that node's outputs a link comes from.
fn output(link: &Value) -> usize {
    let output = link.get("output").or_else(|| link.get("OutputIndex")).and_then(Value::as_u64);
    output.and_then(|o| usize::try_from(o).ok()).unwrap_or(0)
}

/// A link to what a named reroute stands for.
fn declared(usage: &Map<String, Value>) -> Value {
    serde_json::json!({ "node": usage.get("Declaration") })
}

/// Unreal's value for an input nothing is linked to.
fn unlinked(attribute: &str) -> Expr {
    Expr::Value(match attribute {
        "Roughness" | "Specular" => [0.5; 4],
        "Opacity" | "OpacityMask" | "AmbientOcclusion" | "SubsurfaceColor" => [1.0; 4],
        "Normal" => [0.0, 0.0, 1.0, 1.0],
        _ => [0.0; 4],
    })
}

impl Graph {
    fn read(data: &[u8], pkg: &Package) -> Self {
        let node = |e| {
            let kind = export_class(pkg, e).strip_prefix("MaterialExpression")?.to_owned();
            Some((e.name.clone(), (kind, props::read_export(data, pkg, e).ok()?.values)))
        };
        Self { nodes: pkg.exports.iter().filter_map(node).collect() }
    }

    /// What comes over a link, for one of a material's inputs when it carries them all. None when nothing is linked.
    fn link(&self, link: &Value, attribute: Option<&str>, left: &mut Left) -> Option<Expr> {
        let flag = |k: &str| link.get(k).is_some_and(|v| v == true || v.as_i64().is_some_and(|v| v != 0));
        if let Some(c) = link.get("constant").or_else(|| link.get("Constant").filter(|_| flag("UseConstant"))) {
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
        let node = self.nodes.get(linked(link)?);
        let read = node.and_then(|(kind, p)| left.node(|left| self.node(kind, p, output(link), attribute, left)));
        let expr = read.unwrap_or(Expr::Other);
        let plain = || {
            let channels = [("MaskR", 'r'), ("MaskG", 'g'), ("MaskB", 'b'), ("MaskA", 'a')];
            flag("Mask").then(|| channels.iter().filter(|(k, _)| flag(k)).map(|(_, c)| c).collect::<String>())
        };
        let mask = link.get("mask").and_then(Value::as_str).map(str::to_owned).or_else(plain);
        Some(match mask.as_deref() {
            None | Some("rgb" | "rgba") => expr,
            // All there is of it.
            Some("rg") if node.is_some_and(|(kind, _)| kind == "Constant2Vector") => expr,
            Some(m) if m.len() == 1 => "rgba".find(m).map_or(Expr::Other, |c| Expr::channel(c, expr)),
            Some(_) => Expr::Other,
        })
    }

    fn node(
        &self,
        kind: &str,
        p: &Map<String, Value>,
        output: usize,
        attribute: Option<&str>,
        left: &mut Left,
    ) -> Expr {
        let number = |k: &str| p.get(k).and_then(Value::as_f64).map(|v| v as f32);
        let color = |k: &str| p.get(k).map_or([0.0, 0.0, 0.0, 1.0], rgba);
        let name = || p.get("ParameterName").and_then(Value::as_str).unwrap_or_default().to_owned();
        match kind {
            "Constant" => Expr::Value([number("R").unwrap_or(0.0); 4]),
            "Constant2Vector" => Expr::Value([number("R").unwrap_or(0.0), number("G").unwrap_or(0.0), 0.0, 1.0]),
            "Constant3Vector" | "Constant4Vector" => Expr::Value(color("Constant")),
            "ScalarParameter" => Expr::Scalar { name: name(), value: number("DefaultValue").unwrap_or(0.0) },
            "VectorParameter" => Expr::Vector { name: name(), value: color("DefaultValue") },
            "TextureSample" | "TextureSampleParameter2D" => {
                let own = || {
                    let name = Some(name()).filter(|n| !n.is_empty() && kind != "TextureSample");
                    Some((name, p.get("Texture")?.as_str()?.to_owned()))
                };
                let given = p.get("TextureObject").filter(|l| linked(l).is_some());
                match given.map_or_else(own, |l| self.texture_object(l)) {
                    Some((name, path)) => Expr::Texture {
                        name,
                        path,
                        tiling: p.get("Coordinates").and_then(|l| self.tiling(l, left)).map(Box::new),
                    },
                    None => Expr::Other,
                }
            }
            "ComponentMask" => {
                let of = p.get("Input").and_then(|l| self.link(l, None, left)).unwrap_or(Expr::Other);
                match ["R", "G", "B", "A"].map(|k| p.get(k).and_then(Value::as_bool).unwrap_or(false)) {
                    [true, true, true, _] => of,
                    [true, false, false, false] => Expr::channel(0, of),
                    [false, true, false, false] => Expr::channel(1, of),
                    [false, false, true, false] => Expr::channel(2, of),
                    [false, false, false, true] => Expr::channel(3, of),
                    _ => Expr::Other,
                }
            }
            // White on a model: only a particle system gives it another.
            "ParticleColor" => Expr::Value([1.0; 4]),
            "AppendVector" => {
                let mut side = |k: &str| p.get(k).and_then(|l| self.link(l, None, left)).unwrap_or(Expr::Other);
                Expr::append(side("A"), side("B"))
            }
            "LinearInterpolate" => {
                let mut side = |link: &str, own: &str, or: f32| {
                    let linked = p.get(link).and_then(|l| self.link(l, None, left));
                    linked.unwrap_or_else(|| Expr::Value([number(own).unwrap_or(or); 4]))
                };
                Expr::lerp(side("A", "ConstA", 0.0), side("B", "ConstB", 1.0), side("Alpha", "ConstAlpha", 0.5))
            }
            // Fades out near whatever is behind it, and there's nothing behind a swatch.
            "DepthFade" => p
                .get("InOpacity")
                .and_then(|l| self.link(l, None, left))
                .unwrap_or_else(|| Expr::Value([number("OpacityDefault").unwrap_or(1.0); 4])),
            "Multiply" => {
                // A side with nothing linked is a number of the node's own.
                let mut side = |link: &str, own: &str, or: f32| {
                    p.get(link)
                        .and_then(|l| self.link(l, None, left))
                        .unwrap_or_else(|| Expr::Value([number(own).unwrap_or(or); 4]))
                };
                Expr::multiply(side("A", "ConstA", 0.0), side("B", "ConstB", 1.0))
            }
            "Reroute" | "NamedRerouteDeclaration" => {
                p.get("Input").and_then(|l| self.link(l, attribute, left)).unwrap_or(Expr::Other)
            }
            "NamedRerouteUsage" => self.link(&declared(p), attribute, left).unwrap_or(Expr::Other),
            "MakeMaterialAttributes" => attribute.map_or(Expr::Other, |k| {
                p.get(k).and_then(|l| self.link(l, None, left)).unwrap_or_else(|| unlinked(k))
            }),
            "StaticSwitchParameter" => {
                let mut side =
                    |k: &str| Box::new(p.get(k).and_then(|l| self.link(l, attribute, left)).unwrap_or(Expr::Other));
                let on = p.get("DefaultValue").and_then(Value::as_bool).unwrap_or(false);
                // The side in use by default first: an effect that's off can be big enough to use up what's left.
                let (a, b) = if on {
                    let a = side("A");
                    (a, side("B"))
                } else {
                    let b = side("B");
                    (side("A"), b)
                };
                Expr::Switch { name: name(), on, a, b }
            }
            "FunctionInput" => {
                let Some(id) = p.get("Id").and_then(Value::as_str) else { return Expr::Other };
                let default = p.get("Preview").and_then(|l| self.link(l, attribute, left));
                Expr::Input { id: id.to_owned(), default: Box::new(default.unwrap_or_else(|| preview(p, attribute))) }
            }
            "MaterialFunctionCall" => self.call(p, output, attribute, left),
            _ => Expr::Other,
        }
    }

    fn call(&self, p: &Map<String, Value>, output: usize, attribute: Option<&str>, left: &mut Left) -> Expr {
        let Some(function) = p.get("MaterialFunction").and_then(Value::as_str) else { return Expr::Other };
        let mut given = |attribute: Option<&str>| -> BTreeMap<String, Expr> {
            let inputs = p.get("FunctionInputs").and_then(Value::as_array).into_iter().flatten();
            let input = |i: &Value| {
                let id = i.get("ExpressionInputId")?.as_str()?.to_owned();
                // A wire with all the inputs on it is followed for the one asked for; a value is the same whichever that is.
                let link = i.get("Input")?;
                let coords = attribute == Some(COORDINATES) && self.is_coords(link);
                Some((id, if coords { self.tiling(link, left)? } else { self.link(link, attribute, left)? }))
            };
            inputs.filter_map(input).collect()
        };
        let mut inputs = given(attribute);
        // Fine detail on top of a normal map, which is left out here.
        if function.ends_with("/BlendAngleCorrectedNormals.BlendAngleCorrectedNormals") {
            return inputs.remove("e5651947275dc54883d306e6d30a492c").unwrap_or(Expr::Other);
        }
        if let Some(name) = function.strip_prefix("/Engine/Functions/MaterialLayerFunctions/")
            && let Some(k) = attribute
        {
            let name = name.split('.').next().unwrap_or_default();
            return layered(name, k, inputs, || given(Some("Metallic")));
        }
        let outputs = p.get("FunctionOutputs").and_then(Value::as_array);
        match outputs.and_then(|o| o.get(output)?.get("ExpressionOutputId")?.as_str()) {
            Some(id) => Expr::Call {
                function: function.to_owned(),
                output: id.to_owned(),
                attribute: attribute.map(str::to_owned),
                inputs,
            },
            None => Expr::Other,
        }
    }

    /// The texture a sampler is given over a link, rather than having one: its parameter's name, and its path. That's empty
    /// when it's up to the instances.
    fn texture_object(&self, link: &Value) -> Option<(Option<String>, String)> {
        let mut link = link.clone();
        for _ in 0..MAX_NODES {
            let (kind, p) = self.nodes.get(linked(&link)?)?;
            let text = |k: &str| p.get(k).and_then(Value::as_str).filter(|t| !t.is_empty()).map(str::to_owned);
            link = match kind.as_str() {
                "TextureObject" => return Some((None, text("Texture")?)),
                "TextureObjectParameter" => {
                    return Some((Some(text("ParameterName")?), text("Texture").unwrap_or_default()));
                }
                "Reroute" | "NamedRerouteDeclaration" => p.get("Input")?.clone(),
                "NamedRerouteUsage" => declared(p),
                _ => return None,
            };
        }
        None
    }

    /// Whether texture coordinates come over a link, rather than what they're multiplied by or moved.
    fn is_coords(&self, link: &Value) -> bool {
        linked(link).and_then(|n| self.nodes.get(n)).is_some_and(|(kind, p)| match kind.as_str() {
            "TextureCoordinate" | "Panner" | "Multiply" | "Add" | "Reroute" => true,
            "FunctionInput" => p.get("InputType").is_some_and(|t| t == "FunctionInput_Vector2"),
            _ => false,
        })
    }

    /// How many times the texture coordinates over a link repeat. None when nothing is linked: once.
    fn tiling(&self, link: &Value, left: &mut Left) -> Option<Expr> {
        let node = self.nodes.get(linked(link)?);
        node.and_then(|(kind, p)| left.node(|left| self.repeats(kind, p, link, left))).unwrap_or(Some(Expr::Other))
    }

    /// What node `link` comes from makes of texture coordinates, for [`Graph::tiling`].
    fn repeats(&self, kind: &str, p: &Map<String, Value>, link: &Value, left: &mut Left) -> Option<Expr> {
        let number = |k: &str, or: f32| p.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
        Some(match kind {
            "TextureCoordinate" if number("CoordinateIndex", 0.0) == 0.0 => {
                Expr::Value([number("UTiling", 1.0), number("VTiling", 1.0), 1.0, 1.0])
            }
            // Slides over time, from where it would be without it.
            "Panner" => return p.get("Coordinate").and_then(|l| self.tiling(l, left)),
            "Reroute" | "NamedRerouteDeclaration" => return p.get("Input").and_then(|l| self.tiling(l, left)),
            "NamedRerouteUsage" => return self.tiling(&declared(p), left),
            // Moved, which doesn't change how often it repeats.
            "Add" => {
                let coords = ["A", "B"].into_iter().filter_map(|k| p.get(k)).find(|l| self.is_coords(l));
                coords.and_then(|l| self.tiling(l, left)).unwrap_or(Expr::Other)
            }
            "MaterialFunctionCall" => self.call(p, output(link), Some(COORDINATES), left),
            // A function given no coordinates uses the ones it has.
            "FunctionInput" => match (p.get("Id").and_then(Value::as_str), p.get("Preview")) {
                (Some(id), Some(own)) => {
                    let default = Box::new(self.tiling(own, left).unwrap_or(Expr::Other));
                    Expr::Input { id: id.to_owned(), default }
                }
                _ => Expr::Other,
            },
            "Multiply" => {
                let (a, b) = (p.get("A"), p.get("B"));
                let (coords, by, own) =
                    if a.is_some_and(|l| self.is_coords(l)) { (a, b, "ConstB") } else { (b, a, "ConstA") };
                let by =
                    by.and_then(|l| self.link(l, None, left)).unwrap_or_else(|| Expr::Value([number(own, 1.0); 4]));
                coords.and_then(|l| self.tiling(l, left)).map_or(Expr::Other, |c| Expr::multiply(c, by))
            }
            _ => Expr::Other,
        })
    }
}

/// What a function's input is when nothing is linked to it, there or where it's called.
fn preview(p: &Map<String, Value>, attribute: Option<&str>) -> Expr {
    let kind = p.get("InputType").and_then(Value::as_str);
    if let Some(k) = attribute.filter(|_| kind == Some("FunctionInput_MaterialAttributes")) {
        return unlinked(k);
    }
    let v: Vec<f32> = p.get("PreviewValue").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    Expr::Value(match v.first() {
        Some(x) if kind == Some("FunctionInput_Scalar") => [*x; 4],
        _ => v.try_into().unwrap_or([0.0, 0.0, 0.0, 1.0]),
    })
}

/// What the engine's own functions for putting layers together do with input `k`: packs use them without having them.
/// `inputs` are by the IDs the engine gives them. `metallic` is the same with the layers followed for their metalness.
fn layered(
    name: &str,
    k: &str,
    mut inputs: BTreeMap<String, Expr>,
    metallic: impl FnOnce() -> BTreeMap<String, Expr>,
) -> Expr {
    const ALPHA: &str = "c644ab586f08d94fb0b1aac62e2cb342";
    const AO_MATERIAL: &str = "75605175884e1740a7fefd477d5c97e6";
    let mut layer = |id: &str| inputs.remove(id).unwrap_or_else(|| unlinked(k));
    match name {
        // The one over the other where a mask says, with the normal map of the one under.
        "MatLayerBlend_Simple" => {
            let base = layer("904f58c704f60c439c43db0eebe1d4b5");
            if !matches!(k, "BaseColor" | "Metallic" | "Roughness" | "EmissiveColor") {
                return base;
            }
            let top = layer("b2016c9466b9a24ca24034e33dcd32d4");
            Expr::lerp(base, top, inputs.remove(ALPHA).unwrap_or(Expr::Other))
        }
        "MatLayerBlend_Standard" => {
            let (base, top) = (layer("0b3da6ef2803ef469e19e837e0b3365b"), layer("b875b635d2ae41409b21887635111785"));
            Expr::lerp(base, top, inputs.remove(ALPHA).unwrap_or(Expr::Other))
        }
        // A normal map for the whole, with the layers' own fine detail on it, which is left out here.
        "MatLayerBlend_NormalBlend" => {
            let of = layer("7864a6b69d333f429e9914d97ca10852");
            inputs.remove("68fafef914e300408d9a6c748dce3e4e").filter(|_| k == "Normal").unwrap_or(of)
        }
        // Takes reflections away in the corners: metal's by its color, the rest's by its specular.
        "MatLayerBlend_AO" => {
            let of = layer(AO_MATERIAL);
            let Some(ao) = inputs.remove("9ee986525a5da54184b79ca031275e76") else { return of };
            let one = Expr::Value([1.0; 4]);
            let (dull, metal) = match k {
                "BaseColor" => (one, ao),
                "Specular" => (ao, one),
                _ => return of,
            };
            let by = metallic().remove(AO_MATERIAL).unwrap_or_else(|| unlinked("Metallic"));
            Expr::multiply(of, Expr::lerp(dull, metal, by))
        }
        _ => Expr::Other,
    }
}

/// Whether it's a single number rather than a color.
#[expect(clippy::float_cmp, reason = "a single number is copied to all four")]
fn is_number(e: &Expr) -> bool {
    match e {
        // What a function gives isn't known until it's put in place.
        Expr::Scalar { .. } | Expr::Channel(..) | Expr::Input { .. } | Expr::Call { .. } => true,
        Expr::Switch { a, b, .. } => is_number(a) && is_number(b),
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
        g.link(link, None, &mut Left::default())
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

    /// An effect that's off and never ends, beside what's drawn: Medieval Docks', and the Retro Eighties props' dust.
    #[test]
    fn what_is_switched_off_leaves_room_for_the_rest() {
        let switch = |on: bool| {
            let (a, b) = if on { (".Tex", ".Dust") } else { (".Dust", ".Tex") };
            json!({ "ParameterName": "Use", "DefaultValue": on, "A": { "node": a }, "B": { "node": b } })
        };
        let g = graph(&[
            ("Off", "StaticSwitchParameter", switch(false)),
            ("On", "StaticSwitchParameter", switch(true)),
            ("Dust", "LinearInterpolate", json!({ "A": { "node": ".Dust" }, "B": { "node": ".Dust" } })),
            ("Tex", "TextureSample", json!({ "Texture": "/Game/T.T" })),
        ]);
        let tex = Expr::Texture { name: None, path: "/Game/T.T".into(), tiling: None };
        let Some(Expr::Switch { b, .. }) = follow(&g, &json!({ "node": ".Off" })) else { panic!() };
        assert_eq!(*b, tex);
        let Some(Expr::Switch { a, .. }) = follow(&g, &json!({ "node": ".On" })) else { panic!() };
        assert_eq!(*a, tex);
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

    /// A leaf's color through `SpeedTreeColorVariation`, which no pack has, is the color it's given.
    #[test]
    fn an_engine_function_passes_its_color_through() {
        let color = Expr::Vector { name: "Leaf".into(), value: [0.0, 0.8, 0.2, 1.0] };
        let (variation, input) = PASSED_THROUGH[0];
        let call = |function: String| Expr::Call {
            function,
            output: "out".into(),
            attribute: None,
            inputs: [(input.to_owned(), color.clone())].into(),
        };
        let none = |_: &str| None;
        assert_eq!(expand(&call(format!("{variation}.SpeedTreeColorVariation")), &none), color);
        assert_eq!(expand(&call("/Game/Pack/MF_Other.MF_Other".into()), &none), Expr::Other);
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

    /// Synty's `M_GenericBase`: a texture given to its sampler as a parameter, repeated by a function, times a tint, with
    /// everything else switched off.
    #[test]
    fn one_material_for_everything() {
        let g = graph(&[
            ("Tinted", "Multiply", json!({ "A": { "node": ".Layers" }, "B": { "node": ".Rgb" } })),
            ("Layers", "Multiply", json!({ "A": { "node": ".Extra" }, "B": { "node": ".Tex", "mask": "rgb" } })),
            (
                "Extra",
                "StaticSwitchParameter",
                json!({ "ParameterName": "EnableExtra", "A": { "node": ".Odd" }, "B": { "node": ".White" } }),
            ),
            ("Odd", "Noise", json!({})),
            ("White", "ComponentMask", json!({ "R": true, "G": true, "B": true, "Input": { "node": ".Ones" } })),
            ("Ones", "Constant4Vector", json!({ "Constant": { "r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0 } })),
            ("Rgb", "ComponentMask", json!({ "R": true, "G": true, "B": true, "Input": { "node": ".Tint" } })),
            ("Tint", "NamedRerouteUsage", json!({ "Declaration": ".Named" })),
            ("Named", "NamedRerouteDeclaration", json!({ "Input": { "node": ".Color" } })),
            (
                "Color",
                "VectorParameter",
                json!({ "ParameterName": "Tint", "DefaultValue": { "r": 1.0, "g": 0.5, "b": 0.0, "a": 1.0 } }),
            ),
            (
                "Tex",
                "TextureSample",
                json!({ "TextureObject": { "node": ".Object" }, "Coordinates": { "node": ".Uv", "output": 0 } }),
            ),
            ("Object", "TextureObjectParameter", json!({ "ParameterName": "BaseTexture" })),
            (
                "Uv",
                "MaterialFunctionCall",
                json!({ "MaterialFunction": "/Game/F.F", "FunctionOutputs": [{ "ExpressionOutputId": "out" }],
                        "FunctionInputs": [{ "ExpressionInputId": "uv", "Input": { "node": null } },
                                           { "ExpressionInputId": "by", "Input": { "node": ".Times" } }] }),
            ),
            (
                "Times",
                "VectorParameter",
                json!({ "ParameterName": "Tiling", "DefaultValue": { "r": 2.0, "g": 3.0, "b": 0.0, "a": 0.0 } }),
            ),
        ]);
        let f = Rc::new(Function(graph(&[
            ("Out", "FunctionOutput", json!({ "Id": "out", "A": { "node": ".Mul" } })),
            ("Mul", "Multiply", json!({ "A": { "node": ".Moved" }, "B": { "node": ".By" } })),
            ("Moved", "Add", json!({ "A": { "node": ".In" }, "B": { "node": ".Off" } })),
            (
                "In",
                "FunctionInput",
                json!({ "Id": "uv", "InputType": "FunctionInput_Vector2", "Preview": { "node": ".Own" } }),
            ),
            ("Own", "TextureCoordinate", json!({})),
            ("Off", "FunctionInput", json!({ "Id": "off", "InputType": "FunctionInput_Vector2" })),
            ("By", "FunctionInput", json!({ "Id": "by", "InputType": "FunctionInput_Vector2" })),
        ])));
        let read = follow(&g, &json!({ "node": ".Tinted" })).unwrap();
        let times = Expr::Vector { name: "Tiling".into(), value: [2.0, 3.0, 0.0, 0.0] };
        let tex = Expr::Texture {
            name: Some("BaseTexture".into()),
            path: String::new(),
            tiling: Some(Box::new(Expr::multiply(Expr::Value([1.0; 4]), times))),
        };
        let extra = Expr::Switch {
            name: "EnableExtra".into(),
            on: false,
            a: Box::new(Expr::Other),
            b: Box::new(Expr::Value([1.0; 4])),
        };
        let tint = Expr::Vector { name: "Tint".into(), value: [1.0, 0.5, 0.0, 1.0] };
        assert_eq!(
            expand(&read, &|path| (path == "/Game/F.F").then(|| Rc::clone(&f))),
            Expr::multiply(Expr::multiply(extra, tex), tint)
        );
    }

    /// The UE4 mannequin: plastic with rubber where a mask's blue says, or all plastic, under a normal map for the whole.
    #[test]
    fn layers_from_functions() {
        let input = |id: &str, link: Value| json!({ "ExpressionInputId": id, "Input": link });
        let layer = |name: &str, inputs: Value| {
            json!({ "MaterialFunction": format!("/Game/{name}.{name}"), "FunctionInputs": inputs,
                    "FunctionOutputs": [{ "ExpressionOutputId": "out" }] })
        };
        let blend = |name: &str, inputs: Value| {
            let path = format!("/Engine/Functions/MaterialLayerFunctions/{name}.{name}");
            json!({ "MaterialFunction": path, "FunctionInputs": inputs })
        };
        let whole = blend(
            "MatLayerBlend_NormalBlend",
            json!([
                input("7864a6b69d333f429e9914d97ca10852", json!({ "node": ".Pick", "output": 0 })),
                input("68fafef914e300408d9a6c748dce3e4e", json!({ "node": ".N", "mask": "rgb" })),
            ]),
        );
        let both = blend(
            "MatLayerBlend_Simple",
            json!([
                input("904f58c704f60c439c43db0eebe1d4b5", json!({ "node": ".Plastic" })),
                input("b2016c9466b9a24ca24034e33dcd32d4", json!({ "node": ".Rubber" })),
                input("c644ab586f08d94fb0b1aac62e2cb342", json!({ "Expression": ".Mask", "Mask": 1, "MaskB": 1 })),
            ]),
        );
        // Its links as older packages have them.
        let pick =
            json!({ "ParameterName": "AllPlastic", "A": { "Expression": ".Plastic" }, "B": { "Expression": ".Both" } });
        let material = graph(&[
            ("Whole", "MaterialFunctionCall", whole),
            ("N", "TextureSampleParameter2D", json!({ "ParameterName": "NormalMap", "Texture": "/Game/N.N" })),
            ("Pick", "StaticSwitchParameter", pick),
            ("Both", "MaterialFunctionCall", both),
            ("Mask", "TextureSample", json!({ "Texture": "/Game/M.M" })),
            ("Plastic", "MaterialFunctionCall", layer("Plastic", json!([input("color", json!({ "node": ".Body" }))]))),
            ("Body", "VectorParameter", json!({ "ParameterName": "Body", "DefaultValue": { "r": 0.5 } })),
            ("Rubber", "MaterialFunctionCall", layer("Rubber", json!([input("times", json!({ "node": null }))]))),
        ]);
        let plastic = graph(&[
            ("Out", "FunctionOutput", json!({ "Id": "out", "A": { "node": ".Make" } })),
            (
                "Make",
                "MakeMaterialAttributes",
                json!({ "BaseColor": { "node": ".In" }, "Roughness": { "node": ".R" } }),
            ),
            ("In", "FunctionInput", json!({ "Id": "color", "PreviewValue": [1.0, 1.0, 1.0, 1.0] })),
            ("R", "Constant", json!({ "R": 0.1 })),
        ]);
        let times =
            json!({ "Id": "times", "InputType": "FunctionInput_Scalar", "PreviewValue": [50.0, 0.0, 0.0, 1.0] });
        let coords = json!({ "Id": "uv", "InputType": "FunctionInput_Vector2", "Preview": { "node": ".Own" } });
        let rubber = graph(&[
            ("Out", "FunctionOutput", json!({ "Id": "out", "A": { "node": ".Make" } })),
            ("Make", "MakeMaterialAttributes", json!({ "BaseColor": { "node": ".Tex" } })),
            ("Tex", "TextureSample", json!({ "Texture": "/Game/R.R", "Coordinates": { "node": ".Uv" } })),
            ("Uv", "Multiply", json!({ "A": { "node": ".In" }, "B": { "node": ".Coords" } })),
            ("In", "FunctionInput", times),
            ("Coords", "FunctionInput", coords),
            ("Own", "TextureCoordinate", json!({})),
        ]);
        let (plastic, rubber) = (Rc::new(Function(plastic)), Rc::new(Function(rubber)));
        let find = |path: &str| match path {
            "/Game/Plastic.Plastic" => Some(Rc::clone(&plastic)),
            "/Game/Rubber.Rubber" => Some(Rc::clone(&rubber)),
            _ => None,
        };
        let of = |k: &str, find: &dyn Fn(&str) -> Option<Rc<Function>>| {
            expand(&material.link(&json!({ "node": ".Whole" }), Some(k), &mut Left::default()).unwrap(), find)
        };
        let tex = |name: Option<&str>, path: &str, tiling: Option<Expr>| Expr::Texture {
            name: name.map(str::to_owned),
            path: path.to_owned(),
            tiling: tiling.map(Box::new),
        };
        let pick = |a: Expr, b: Expr| {
            let both = Expr::lerp(a.clone(), b, Expr::channel(2, tex(None, "/Game/M.M", None)));
            Expr::Switch { name: "AllPlastic".into(), on: false, a: Box::new(a), b: Box::new(both) }
        };
        let body = Expr::Vector { name: "Body".into(), value: [0.5, 0.0, 0.0, 0.0] };
        let tiling = Expr::multiply(Expr::Value([1.0; 4]), Expr::Value([50.0; 4]));
        assert_eq!(of("BaseColor", &find), pick(body.clone(), tex(None, "/Game/R.R", Some(tiling))));
        assert_eq!(of("Roughness", &find), pick(Expr::Value([0.1; 4]), Expr::Value([0.5; 4])), "or Unreal's default");
        assert_eq!(of("Normal", &find), tex(Some("NormalMap"), "/Game/N.N", None));
        // Without its function, a layer is unknown; what doesn't come from it isn't.
        let partly = of("BaseColor", &|path| find(path).filter(|_| path.contains("Plastic")));
        assert_eq!(partly, pick(body, Expr::Other));
    }

    #[test]
    fn functions_without_end_end() {
        let me = json!({ "MaterialFunction": "/Game/F.F", "FunctionOutputs": [{ "ExpressionOutputId": "out" }] });
        let f = Rc::new(Function(graph(&[
            ("Out", "FunctionOutput", json!({ "Id": "out", "A": { "node": ".Twice" } })),
            ("Twice", "Multiply", json!({ "A": { "node": ".Me" }, "B": { "node": ".Me" } })),
            ("Me", "MaterialFunctionCall", me),
        ])));
        assert_eq!(expand(&f.output("out", None), &|_| Some(Rc::clone(&f))), Expr::Other);
    }
}
