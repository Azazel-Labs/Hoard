//! Units: a named thing (a character "Bob", a soda can) and the assets that make it up, each in one role.

use serde::{Deserialize, Serialize};

/// What an asset is to a unit it's in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum UnitRole {
    /// The thing itself: its model, or its picture for a 2D one. At most one a unit.
    Main,
    /// How it looks: a material, a texture set.
    Look,
    /// Its skeleton or rig.
    Rig,
    /// Something it does.
    Animation,
    /// A piece of it (a hat, a wheel) kept in a file of its own.
    Part,
    /// Another way it looks, named by its label (`red`, `winter`).
    Skin,
    /// Another version of it (a damaged one, a lower-detail one).
    Variant,
    /// A sound it makes.
    Sound,
    /// Anything else that goes with it.
    Extra,
}

impl UnitRole {
    /// Every role, in the order a unit lists its members.
    pub const ALL: [UnitRole; 9] = [
        UnitRole::Main,
        UnitRole::Look,
        UnitRole::Rig,
        UnitRole::Animation,
        UnitRole::Part,
        UnitRole::Skin,
        UnitRole::Variant,
        UnitRole::Sound,
        UnitRole::Extra,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            UnitRole::Main => "main",
            UnitRole::Look => "look",
            UnitRole::Rig => "rig",
            UnitRole::Animation => "animation",
            UnitRole::Part => "part",
            UnitRole::Skin => "skin",
            UnitRole::Variant => "variant",
            UnitRole::Sound => "sound",
            UnitRole::Extra => "extra",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.as_str().eq_ignore_ascii_case(s.trim()))
    }
}

impl std::fmt::Display for UnitRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A label as units keep it: trimmed, lowercase, its spaces one each, at most 60 characters; none when that leaves
/// nothing.
pub fn normalize_unit_label(label: &str) -> Option<String> {
    let label: String =
        label.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase().chars().take(60).collect();
    (!label.is_empty()).then_some(label)
}

/// A named thing and the assets that make it up, across packs.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Unit {
    pub id: String,
    pub name: String,
    /// What sort of thing it is, in a word or two (`character`, `prop`), if anyone's said.
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    /// The asset whose thumbnail stands for it, when one's been picked; otherwise its main member's.
    #[serde(default)]
    pub cover_id: Option<String>,
    pub member_count: u64,
    /// Up to four member ids with thumbnails, the cover first, for a cover.
    #[serde(default)]
    pub preview: Vec<String>,
    /// Its members, in role order (see [`UnitRole::ALL`]), then by label and name. Only when one unit is asked for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<UnitMember>,
    pub created_at: String,
    pub updated_at: String,
}

/// One asset in a unit.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UnitMember {
    pub asset_id: String,
    pub name: String,
    /// The asset's kind (`model`, `texture`…).
    pub kind: String,
    pub pack_id: String,
    pub has_thumb: bool,
    pub role: UnitRole,
    /// Which skin or variant it is (`red`, `winter`), lowercase.
    #[serde(default)]
    pub label: Option<String>,
    /// Who put it in.
    #[serde(default)]
    pub who: Option<String>,
    /// How: `human`, `app` or `mcp`.
    pub source: String,
    /// Put in by a suggestion no one has confirmed yet.
    #[serde(default)]
    pub suggested: bool,
    /// The asset is in the archive (it's left out of searches until it's restored).
    #[serde(default)]
    pub archived: bool,
    pub added_at: String,
}

/// A unit an asset is in, as the asset lists it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, schemars::JsonSchema)]
pub struct UnitRef {
    pub id: String,
    pub name: String,
    pub role: UnitRole,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Make, rename or describe a unit. Each field left out stays as it is; an empty text clears it.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UnitPatch {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    /// An asset id for its cover (a member or not), or empty for its main member's.
    #[serde(default)]
    pub cover_id: Option<String>,
    /// Making one: an asset to start it with, as its main member.
    #[serde(default)]
    pub asset: Option<String>,
}

/// An asset to put in a unit, or whose role or label to change.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UnitMemberAdd {
    /// The asset's id.
    pub asset: String,
    pub role: UnitRole,
    /// Which skin or variant it is (`red`, `winter`). Kept lowercase.
    #[serde(default)]
    pub label: Option<String>,
}

/// Put assets in a unit (or change their role), or take them out. Those taken out go first, then those put in, in
/// order, so a unit's main member can be swapped in one request.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UnitMembers {
    #[serde(default)]
    pub add: Vec<UnitMemberAdd>,
    /// Asset ids.
    #[serde(default)]
    pub remove: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_read_back_and_labels_are_kept_one_way() {
        for r in UnitRole::ALL {
            assert_eq!(UnitRole::parse(r.as_str()), Some(r));
            assert_eq!(serde_json::to_value(r).unwrap(), serde_json::json!(r.as_str()));
        }
        assert_eq!(UnitRole::parse(" Skin "), Some(UnitRole::Skin));
        assert_eq!(UnitRole::parse("hat"), None);
        assert_eq!(normalize_unit_label("  Dark   RED "), Some("dark red".into()));
        assert_eq!(normalize_unit_label("   "), None);
    }
}
