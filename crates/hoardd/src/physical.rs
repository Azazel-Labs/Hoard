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
    /// Kilograms per cubic meter.
    pub(crate) density: f64,
    /// Meters: a typical wall or sheet of it, as a model draws it (often both faces of the wall, so about half).
    pub(crate) wall: f64,
    /// Words that say a name means something else when they're beside one of `words`: a `power_plant` is no plant,
    /// and a `soda_bottle_lemon` no lemon.
    unless: &'static [&'static str],
    words: &'static [&'static str],
}

/// The materials, the commonest first, so a name that says two (`wood_and_metal_table`) takes the first.
pub(crate) const MATERIALS: &[Material] = &[
    Material {
        name: "wood",
        density: 600.0,
        wall: 0.015,
        unless: &[],
        words: &[
            "wood", "wooden", "oak", "pine", "walnut", "birch", "maple", "plank", "planks", "timber", "plywood", "mdf",
        ],
    },
    Material {
        name: "metal",
        density: 7850.0,
        wall: 0.0005,
        unless: &[],
        words: &["metal", "steel", "iron", "chrome", "brass", "copper", "aluminium", "aluminum", "tin", "zinc"], // spelling: allow (a file named the British way)
    },
    Material {
        name: "plastic",
        density: 950.0,
        wall: 0.002,
        unless: &[],
        words: &["plastic", "pvc", "vinyl", "acrylic", "nylon"],
    },
    Material {
        name: "glass",
        density: 2500.0,
        wall: 0.002,
        unless: &[],
        words: &["glass", "mirror", "window", "pane"],
    },
    Material {
        name: "ceramic",
        density: 2300.0,
        wall: 0.004,
        unless: &[],
        words: &["ceramic", "porcelain", "pottery", "clay", "terracotta", "tile", "tiles"],
    },
    Material {
        name: "stone",
        density: 2600.0,
        wall: 0.025,
        unless: &[],
        words: &["stone", "marble", "granite", "rock", "brick", "slate"],
    },
    Material { name: "concrete", density: 2400.0, wall: 0.025, unless: &[], words: &["concrete", "cement"] },
    Material {
        name: "fabric",
        density: 300.0,
        wall: 0.003,
        unless: &[],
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
            "blanket",
        ],
    },
    Material {
        name: "paper",
        density: 700.0,
        wall: 0.0005,
        unless: &[],
        words: &["paper", "cardboard", "carton", "card", "newspaper"],
    },
    // Organic matter: houseplants, fruit and vegetables, as one material; a game that needs them apart sets its own.
    // Fresh plant tissue is mostly water: whole fruit runs from about 810 kg/m³ (apples and oranges, which float) to
    // 1078 (potatoes, which sink). No one wall suits both a leaf and an apple. A leaf is about 0.3 mm thick
    // (BioNumbers 105588) and is drawn as an open card, so it's weighed as walls; a fruit is closed, and taken as
    // hollow when walls are lighter than solid. A 5 mm wall is the middle way: an apple weighs about 100 g (a real
    // one 200 to 250), and a houseplant's leaves weigh about what the whole plant does in its pot, which a model
    // rarely says is anything else. It comes after the things a plant may be made of instead (`plastic_plant`,
    // `ceramic_pot_plant`) and before rubber, for the `rubber_plant`. Words that are as often something else aren't
    // counted: "leaf" (`leaf_blower`), "tree", "grass", "palm", and fruit that are as often a color or a flavor
    // (orange, lime, peach, cherry, which is also a wood). A word beside one that says the thing is something else
    // (`power_plant`, `potato_masher`, `juice_jug_lemon`) keeps it from being guessed.
    Material {
        name: "organic",
        density: 950.0,
        wall: 0.005,
        unless: &[
            "power",
            "nuclear",
            "factory",
            "industrial",
            "chemical",
            "treatment",
            "processing",
            "refinery",
            "sewage",
            "manufacturing",
            "bomb",
            "juice",
            "soda",
            "drink",
            "smoothie",
            "flavor",
            "flavored",
            "scented",
            "candle",
            "soap",
            "shampoo",
            "candy",
            "chips",
            "soup",
            "sauce",
            "seeds",
            "packet",
            "sticker",
            "logo",
            "sign",
            "poster",
            "label",
            "print",
            "pattern",
            "plush",
            "toy",
            "bottle",
            "jug",
            "jar",
            "can",
            "carton",
            "box",
            "crate",
            "bag",
            "board",
            "knife",
            "peeler",
            "slicer",
            "cutter",
            "grater",
            "masher",
            "corer",
            "press",
            "juicer",
            "baller",
        ],
        words: &[
            "organic",
            "plant",
            "plants",
            "houseplant",
            "houseplants",
            "foliage",
            "leaves",
            "fern",
            "ferns",
            "succulent",
            "succulents",
            "cactus",
            "cacti",
            "aloe",
            "bonsai",
            "ficus",
            "monstera",
            "pothos",
            "philodendron",
            "ivy",
            "vine",
            "vines",
            "shrub",
            "shrubs",
            "bush",
            "bushes",
            "flower",
            "flowers",
            "bouquet",
            "herb",
            "herbs",
            "moss",
            "seedling",
            "sapling",
            "fruit",
            "fruits",
            "vegetable",
            "vegetables",
            "veggie",
            "veggies",
            "apple",
            "apples",
            "banana",
            "bananas",
            "pear",
            "pears",
            "grapes",
            "mango",
            "mangoes",
            "pineapple",
            "lemon",
            "lemons",
            "strawberry",
            "strawberries",
            "watermelon",
            "melon",
            "pumpkin",
            "pumpkins",
            "coconut",
            "tomato",
            "tomatoes",
            "potato",
            "potatoes",
            "carrot",
            "carrots",
            "onion",
            "onions",
            "garlic",
            "cabbage",
            "lettuce",
            "cucumber",
            "eggplant",
            "zucchini",
            "broccoli",
            "cauliflower",
            "radish",
            "turnip",
        ],
    },
    Material {
        name: "rubber",
        density: 1200.0,
        wall: 0.005,
        unless: &[],
        words: &["rubber", "tyre", "tire", "tires", "tyres"], // spelling: allow (a file named the British way)
    },
    Material { name: "leather", density: 900.0, wall: 0.002, unless: &[], words: &["leather"] },
];

/// The material of this name (any case), or none.
pub(crate) fn material(name: &str) -> Option<&'static Material> {
    let name = name.trim();
    MATERIALS.iter().find(|m| m.name.eq_ignore_ascii_case(name))
}

/// The material the words name, and the word that named it. Words are split at anything not a letter and at a
/// lower-to-upper case change (`T_WoodPlanks_BC` says wood), and each is matched whole. A material isn't guessed
/// when a word that says the name means something else is there too (`power_plant`).
pub(crate) fn guess(texts: &[&str]) -> Option<(&'static str, String)> {
    let words: Vec<String> = texts.iter().flat_map(|t| split_words(t)).collect();
    MATERIALS
        .iter()
        .filter(|m| !words.iter().any(|w| m.unless.contains(&w.as_str())))
        .find_map(|m| words.iter().find(|w| m.words.contains(&w.as_str())).map(|w| (m.name, w.clone())))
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
    // The material whose weight is known: the one a person named, or the one a word they typed names (`oak` is
    // wood), or else the guess.
    let known = match (set_material, guessed) {
        (Some(m), _) => {
            out.insert("material".into(), json!({ "value": m, "source": "set" }));
            material(m).or_else(|| guess(&[m]).and_then(|(name, _)| material(name)))
        }
        (None, Some(g)) => {
            let mut v = json!({ "value": g["material"], "source": "guessed", "how": g["how"] });
            if let Some(word) = g.get("word") {
                v["word"] = word.clone();
            }
            out.insert("material".into(), v);
            g["material"].as_str().and_then(material)
        }
        (None, None) => None,
    };

    if let Some(kg) = fields.get(WEIGHT_FIELD).and_then(|w| parse_kg(w)) {
        out.insert("weight_kg".into(), json!({ "value": kg, "source": "set" }));
    } else if let (Some(m), Some(measured)) = (known, measured)
        && let Some(w) = estimate(m, measured)
    {
        out.insert("weight_kg".into(), w);
    }
    Value::Object(out)
}

/// A weight a person typed, in kilograms: `25`, `25 kg`, `25KG`, `1,5` (a decimal comma). `None` for anything else.
pub(crate) fn parse_kg(text: &str) -> Option<f64> {
    let t = text.trim().to_ascii_lowercase();
    let t = t.strip_suffix("kg").unwrap_or(&t).trim().replace(',', ".");
    t.parse::<f64>().ok().filter(|kg| kg.is_finite() && *kg >= 0.0)
}

/// A model's weight worked out from its measured facts and material `m`, with what it went on, both said in numbers
/// (for a page to put in words in its own language) and in English (`how`, for agents). A closed surface may be solid
/// (a brick) or hollow (a cabinet, a dumpster), and nothing says which, so it weighs the lighter of the two: its
/// volume of solid material, or its surface as walls of the material's usual thickness. An open surface has only its
/// walls to go on.
fn estimate(m: &Material, measured: &Value) -> Option<Value> {
    let volume = measured.get("volume_m3").and_then(Value::as_f64).filter(|v| *v > 0.0);
    let area = measured.get("area_m2").and_then(Value::as_f64).filter(|a| *a > 0.0);
    let solid = volume.map(|v| v * m.density);
    let walls = area.map(|a| a * m.wall * m.density);
    let wall_mm = m.wall * 1000.0;
    let (kg, basis, how) = match (solid, walls) {
        (Some(s), Some(w)) if w < s => (
            w,
            "walls",
            format!(
                "{:.2} m² of {} walls {wall_mm} mm thick at {} kg/m³ (lighter than solid, so taken as hollow): rough",
                area?, m.name, m.density
            ),
        ),
        (Some(s), _) => (s, "solid", format!("{:.4} m³ of solid {} at {} kg/m³", volume?, m.name, m.density)),
        (None, Some(w)) => (
            w,
            "walls",
            format!(
                "its surface isn't closed, so {:.2} m² of {} {wall_mm} mm thick at {} kg/m³: rough",
                area?, m.name, m.density
            ),
        ),
        (None, None) => return None,
    };
    let mut v = json!({
        "value": round_kg(kg), "source": "estimated", "how": how,
        "basis": basis, "material": m.name, "density_kg_m3": m.density,
    });
    if basis == "solid" {
        v["volume_m3"] = json!(volume);
    } else {
        v["area_m2"] = json!(area);
        v["wall_mm"] = json!(wall_mm);
    }
    Some(v)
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
    fn organic_things_are_guessed_only_where_the_name_means_them() {
        let g = |t: &[&str]| guess(t).map(|g| g.0);
        // From a real library: a houseplant, and the fruit whose only clue is its material's name.
        assert_eq!(g(&["apartment/apartment_pieces.glb/potted_fern.glb"]), Some("organic"));
        assert_eq!(g(&["succulent"]), Some("organic"));
        assert_eq!(g(&["orange", "m_orange_fruit"]), Some("organic"));
        assert_eq!(g(&["polyhaven/food_apple_01/food_apple_01.gltf"]), Some("organic"));
        // A plant named for what it's made of is that, and a rubber plant is a plant.
        assert_eq!(g(&["plastic_plant"]), Some("plastic"));
        assert_eq!(g(&["ceramic_pot_plant"]), Some("ceramic"));
        assert_eq!(g(&["RubberPlant"]), Some("organic"));
        assert_eq!(g(&["tomato_plant"]), Some("organic"));
        // Words beside it that say it's something else.
        assert_eq!(g(&["power_plant"]), None);
        assert_eq!(g(&["NuclearPlant_Cooling"]), None);
        assert_eq!(g(&["potato_masher"]), None);
        assert_eq!(g(&["soda_bottle_lemon"]), None);
        assert_eq!(g(&["juice_jug_orange"]), None);
        assert_eq!(g(&["carton_orange_juice"]), Some("paper"));
        // Words that are as often a color, a tool or a hedge's shears aren't counted.
        assert_eq!(g(&["cushion_orange"]), Some("fabric"));
        assert_eq!(g(&["leaf_blower"]), None);
        assert_eq!(g(&["hedge_shears"]), None);
        assert_eq!(g(&["produce_tray"]), None);
    }

    #[test]
    fn organic_things_are_weighed_with_one_wall_for_leaves_and_fruit_alike() {
        let none = std::collections::BTreeMap::new();
        let weigh = |measured: Value| {
            let w = facts(&json!({ "measured": measured }), &none)["weight_kg"].clone();
            (w["value"].as_f64().unwrap(), w["basis"].as_str().unwrap().to_owned())
        };
        let organic = json!({ "material": "organic" });
        // An 8 cm apple (measured from a real model): 0.0205 m² of 5 mm walls at 950 kg/m³ (97 g) is lighter than
        // 0.000258 m³ solid (250 g), so it's weighed as hollow, about half a real apple.
        let apple = json!({ "volume_m3": 0.000_258, "area_m2": 0.0205, "material_guess": organic });
        assert_eq!(weigh(apple), (0.097, "walls".to_owned()));
        // A potted fern 91 cm across, open leaf cards: 1.6 m² × 5 mm ≈ 7.6 kg, about the plant in its pot.
        let fern = json!({ "area_m2": 1.596, "material_guess": organic });
        assert_eq!(weigh(fern), (7.6, "walls".to_owned()));
        // A pumpkin 30 cm across: 0.28 m² of 5 mm walls, 1.3 kg, where a real one is 5 or more.
        let pumpkin = json!({ "volume_m3": 0.01414, "area_m2": 0.2827, "material_guess": organic });
        assert_eq!(weigh(pumpkin), (1.3, "walls".to_owned()));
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
        // 0.05 m³ of solid wood (30 kg) is lighter than 4 m² of 15 mm walls (36 kg).
        assert_eq!(f["weight_kg"]["value"], 30.0);
        assert_eq!(f["weight_kg"]["basis"], "solid");
        assert_eq!(f["weight_kg"]["source"], "estimated");
        assert_eq!(f["front"]["value"], "+z");

        let mut set = std::collections::BTreeMap::new();
        set.insert("material".to_owned(), "metal".to_owned());
        set.insert("front".to_owned(), "right".to_owned());
        let f = facts(&meta, &set);
        assert_eq!(f["material"]["source"], "set");
        // The weight follows the material a person set: as metal, 4 m² of 0.5 mm walls (16 kg) is lighter than
        // 0.05 m³ of solid steel, so it's taken as hollow.
        assert_eq!(f["weight_kg"]["value"], 16.0);
        assert_eq!(f["weight_kg"]["basis"], "walls");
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
    fn a_closed_hollow_thing_is_not_weighed_as_solid() {
        // A closed metal box about 2 × 1.2 × 1.2 m: 2.9 m³ of solid steel would be 22 tonnes.
        let meta =
            json!({ "measured": { "volume_m3": 2.88, "area_m2": 12.48, "material_guess": { "material": "metal" } } });
        let f = facts(&meta, &std::collections::BTreeMap::new());
        assert_eq!(f["weight_kg"]["value"], 49.0);
        assert_eq!(f["weight_kg"]["basis"], "walls");
    }

    #[test]
    fn typed_weights_and_materials_are_read_the_way_people_write_them() {
        assert_eq!(parse_kg("25KG"), Some(25.0));
        assert_eq!(parse_kg(" 1,5 kg "), Some(1.5));
        assert_eq!(parse_kg("heavy"), None);
        assert_eq!(parse_kg("-3"), None);
        let meta = json!({ "measured": { "volume_m3": 0.01, "area_m2": 1.0 } });
        let mut set = std::collections::BTreeMap::new();
        set.insert("material".to_owned(), "Oak".to_owned());
        let f = facts(&meta, &set);
        assert_eq!(f["material"]["value"], "Oak");
        // Oak is wood: 0.01 m³ at 600 kg/m³.
        assert_eq!(f["weight_kg"]["value"], 6.0);
        assert_eq!(f["weight_kg"]["material"], "wood");
    }

    #[test]
    fn fronts_read_as_sides_and_turn_to_face_forward() {
        assert_eq!(front_side("right"), Some("+x"));
        assert_eq!(front_side(" -X "), Some("-x"));
        assert_eq!(front_side("sideways"), None);
        assert_eq!(turn_for("+x"), -90.0);
    }
}
