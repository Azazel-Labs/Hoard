//! What a model is made of, what it weighs and which side is its front: what a person or an agent placing it needs
//! beside its size. Each is a person's when they set it (the asset's own fields `material`, `weight_kg` and
//! `front`), and otherwise worked out where it can be: the material guessed from the words in its name, tags and
//! materials; the weight from how much material its mesh holds (see `hoard_render::measured`) and how heavy
//! that material is. A guess says what it went on, so it can be told apart from a fact.
//!
//! Shown as the model's `physical` facts, made when it's read, so a person's change shows at once.

use serde_json::{Map, Value, json};

/// The asset fields a person sets these with.
pub(crate) const FRONT_FIELD: &str = "front";
pub(crate) const MATERIAL_FIELD: &str = "material";
pub(crate) const WEIGHT_FIELD: &str = "weight_kg";

/// A material things are made of: how heavy it is solid, how thick a wall of it usually is (for a model that is
/// only its outside, like most game props), and the words that name it.
pub(crate) struct Material {
    pub(crate) name: &'static str,
    /// Kilograms per cubic metre.
    pub(crate) density: f64,
    /// Metres: a typical wall or sheet of it, as a model draws it (often both faces of the wall, so about half).
    pub(crate) wall: f64,
    words: &'static [&'static str],
}

/// The materials, the commonest first, so a name that says two (`wood_and_metal_table`) takes the first.
pub(crate) const MATERIALS: &[Material] = &[
    Material {
        name: "wood",
        density: 600.0,
        wall: 0.015,
        words: &[
            "wood", "wooden", "oak", "pine", "walnut", "birch", "maple", "plank", "planks", "timber", "plywood", "mdf",
        ],
    },
    Material {
        name: "metal",
        density: 7850.0,
        wall: 0.0005,
        words: &["metal", "steel", "iron", "chrome", "brass", "copper", "aluminium", "aluminum", "tin", "zinc"],
    },
    Material { name: "plastic", density: 950.0, wall: 0.002, words: &["plastic", "pvc", "vinyl", "acrylic", "nylon"] },
    Material { name: "glass", density: 2500.0, wall: 0.002, words: &["glass", "glasses", "mirror"] },
    Material {
        name: "ceramic",
        density: 2300.0,
        wall: 0.004,
        words: &["ceramic", "porcelain", "pottery", "clay", "terracotta", "tile", "tiles"],
    },
    Material {
        name: "stone",
        density: 2600.0,
        wall: 0.025,
        words: &["stone", "marble", "granite", "rock", "brick", "slate"],
    },
    Material { name: "concrete", density: 2400.0, wall: 0.025, words: &["concrete", "cement"] },
    Material {
        name: "fabric",
        density: 300.0,
        wall: 0.003,
        words: &[
            "fabric",
            "cloth",
            "cotton",
            "linen",
            "textile",
            "velvet",
            "wool",
            "upholstery",
            "cushion",
            "pillow",
            "carpet",
            "rug",
            "curtain",
            "towel",
            "blanket",
            "duvet",
        ],
    },
    Material {
        name: "paper",
        density: 700.0,
        wall: 0.0005,
        words: &["paper", "cardboard", "carton", "card", "newspaper", "magazine", "magazines"],
    },
    Material { name: "rubber", density: 1200.0, wall: 0.005, words: &["rubber", "tyre", "tire", "tires", "tyres"] },
    Material { name: "leather", density: 900.0, wall: 0.002, words: &["leather"] },
    Material {
        name: "food",
        density: 900.0,
        wall: 0.005,
        words: &["food", "fruit", "apple", "lemon", "banana", "bread", "cheese"],
    },
];

/// The material of this name (any case), or none.
pub(crate) fn material(name: &str) -> Option<&'static Material> {
    let name = name.trim();
    MATERIALS.iter().find(|m| m.name.eq_ignore_ascii_case(name))
}

/// The material the words name, and the word that named it. Words are split at anything not a letter and at a
/// lower-to-upper case change (`T_WoodPlanks_BC` says wood), and each is matched whole.
pub(crate) fn guess(texts: &[&str]) -> Option<(&'static str, String)> {
    let words: Vec<String> = texts.iter().flat_map(|t| split_words(t)).collect();
    MATERIALS.iter().find_map(|m| words.iter().find(|w| m.words.contains(&w.as_str())).map(|w| (m.name, w.clone())))
}

fn split_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut prev_lower = false;
    for c in text.chars() {
        if (!c.is_alphabetic() || (c.is_uppercase() && prev_lower)) && !word.is_empty() {
            words.push(std::mem::take(&mut word).to_lowercase());
        }
        if c.is_alphabetic() {
            word.push(c);
        }
        prev_lower = c.is_lowercase();
    }
    if !word.is_empty() {
        words.push(word.to_lowercase());
    }
    words
}

/// The side of the file that is the model's front, as `+z` (glTF's own), `+x`, `-z` or `-x`; a view's name
/// (`front`, `right`, `back`, `left`) is read as the side that view shows. `None` for anything else.
pub(crate) fn front_side(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().as_str() {
        "+z" | "z" | "front" => Some("+z"),
        "+x" | "x" | "right" => Some("+x"),
        "-z" | "back" => Some("-z"),
        "-x" | "left" => Some("-x"),
        _ => None,
    }
}

/// Degrees to turn a model about its up axis, counterclockwise seen from above, to bring `side` to the front.
pub(crate) fn turn_for(side: &str) -> f32 {
    match side {
        "+x" => -90.0,
        "-x" => 90.0,
        "-z" => 180.0,
        _ => 0.0,
    }
}

/// The model's `physical` facts from its measured facts (`measured`, see `api::measured`) and a person's fields.
pub(crate) fn facts(meta: &Value, fields: &std::collections::BTreeMap<String, String>) -> Value {
    let measured = meta.get("measured");
    let mut out = Map::new();

    let set_front = fields.get(FRONT_FIELD).and_then(|f| front_side(f));
    out.insert(
        "front".into(),
        match set_front {
            Some(side) => json!({ "value": side, "source": "set" }),
            None => json!({ "value": "+z", "source": "file", "how": "glTF's forward, as the file has it" }),
        },
    );

    let set_material = fields.get(MATERIAL_FIELD).map(|m| m.trim()).filter(|m| !m.is_empty());
    let guessed = measured.and_then(|m| m.get("material_guess"));
    let mat_name = match (set_material, guessed) {
        (Some(m), _) => {
            out.insert("material".into(), json!({ "value": m, "source": "set" }));
            Some(m.to_owned())
        }
        (None, Some(g)) => {
            out.insert("material".into(), json!({ "value": g["material"], "source": "guessed", "how": g["how"] }));
            g["material"].as_str().map(str::to_owned)
        }
        (None, None) => None,
    };

    let set_weight = fields.get(WEIGHT_FIELD).and_then(|w| w.trim().trim_end_matches("kg").trim().parse::<f64>().ok());
    if let Some(kg) = set_weight {
        out.insert("weight_kg".into(), json!({ "value": kg, "source": "set" }));
    } else if let (Some(m), Some(measured)) = (mat_name.as_deref().and_then(material), measured) {
        let volume = measured.get("volume_m3").and_then(Value::as_f64);
        let area = measured.get("area_m2").and_then(Value::as_f64);
        let estimate = match (volume, area) {
            (Some(v), _) => Some((v * m.density, format!("{v:.4} m³ of solid {} at {} kg/m³", m.name, m.density))),
            (None, Some(a)) if a > 0.0 => Some((
                a * m.wall * m.density,
                format!(
                    "its surface isn't closed, so {a:.2} m² of {} {} mm thick at {} kg/m³: rough",
                    m.name,
                    m.wall * 1000.0,
                    m.density
                ),
            )),
            _ => None,
        };
        if let Some((kg, how)) = estimate {
            out.insert("weight_kg".into(), json!({ "value": round_kg(kg), "source": "estimated", "how": how }));
        }
    }
    Value::Object(out)
}

/// Two significant figures: an estimate claims no more.
fn round_kg(kg: f64) -> f64 {
    if kg <= 0.0 {
        return 0.0;
    }
    let scale = 10f64.powi(1 - kg.log10().floor() as i32);
    (kg * scale).round() / scale
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materials_are_guessed_from_whole_words_in_any_naming() {
        assert_eq!(guess(&["T_WoodPlanks_BC"]).map(|g| g.0), Some("wood"));
        assert_eq!(guess(&["coffee_table", "MI_Oak"]).map(|g| g.0), Some("wood"));
        assert_eq!(guess(&["metal_trash_can"]).map(|g| g.0), Some("metal"));
        // A word inside another isn't the material: "tin" in "tinted", "card" in "cardigan".
        assert_eq!(guess(&["tinted_cardigan"]), None);
        assert_eq!(guess(&["MI_Dumpster", "dumpster"]), None);
    }

    #[test]
    fn a_persons_values_win_and_a_guess_says_what_it_went_on() {
        let meta = json!({ "measured": {
            "volume_m3": 0.05, "area_m2": 4.0, "material_guess": { "material": "wood", "how": "the word \"pallet\"" }
        }});
        let none = std::collections::BTreeMap::new();
        let f = facts(&meta, &none);
        assert_eq!(f["material"]["value"], "wood");
        assert_eq!(f["material"]["source"], "guessed");
        assert_eq!(f["weight_kg"]["value"], 30.0);
        assert_eq!(f["weight_kg"]["source"], "estimated");
        assert_eq!(f["front"]["value"], "+z");

        let mut set = std::collections::BTreeMap::new();
        set.insert("material".to_owned(), "metal".to_owned());
        set.insert("front".to_owned(), "right".to_owned());
        let f = facts(&meta, &set);
        assert_eq!(f["material"]["source"], "set");
        // The weight follows the material a person set.
        assert_eq!(f["weight_kg"]["value"], 390.0);
        assert_eq!(f["front"]["value"], "+x");
        set.insert("weight_kg".to_owned(), "25 kg".to_owned());
        assert_eq!(facts(&meta, &set)["weight_kg"], json!({ "value": 25.0, "source": "set" }));
    }

    #[test]
    fn an_open_surface_is_weighed_as_walls() {
        let meta = json!({ "measured": { "area_m2": 3.9, "material_guess": { "material": "metal", "how": "x" } } });
        let f = facts(&meta, &std::collections::BTreeMap::new());
        // 3.9 m² × 0.5 mm × 7850 kg/m³ ≈ 15 kg.
        assert_eq!(f["weight_kg"]["value"], 15.0);
        assert!(f["weight_kg"]["how"].as_str().unwrap().contains("rough"));
    }

    #[test]
    fn fronts_read_as_sides_and_turn_to_face_forward() {
        assert_eq!(front_side("right"), Some("+x"));
        assert_eq!(front_side(" -X "), Some("-x"));
        assert_eq!(front_side("sideways"), None);
        assert_eq!(turn_for("+x"), -90.0);
    }
}
