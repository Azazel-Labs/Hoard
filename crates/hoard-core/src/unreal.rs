//! Unreal packages and turning them into models.

use serde::{Deserialize, Serialize};

/// Why an Unreal package hasn't been converted.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UnrealStatus {
    /// `needs_editor`, `unsupported` or `failed`.
    pub status: String,
    pub class: Option<String>,
    pub reason: String,
}

/// Unreal conversion progress for a pack.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UnrealPackStatus {
    pub packages: i64,
    pub converted: i64,
    pub originals_kept: i64,
    pub needs_editor: i64,
    pub unsupported: i64,
    pub failed: i64,
    /// Packages not looked at yet.
    pub pending: i64,
    /// `(reason, count)`, most common first.
    #[serde(default)]
    pub reasons: Vec<(String, i64)>,
}

/// A package waiting for Unreal Editor (`hoard unreal-worker`).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PendingPackage {
    pub asset_id: String,
    pub pack_id: String,
    pub path: String,
    pub class: Option<String>,
    pub reason: String,
}

/// Options for converting a pack's Unreal packages.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UnrealConvertRequest {
    /// Discard each original package once its content is out.
    #[serde(default)]
    pub discard_originals: bool,
    /// Delete packages with no common format (Blueprints, levels, …).
    #[serde(default)]
    pub drop_unsupported: bool,
}

/// The copies of a pack's content made for Fortnite's editor (UEFN), when the pack also has them for Unreal Engine.
/// A UEFN copy is the folder holding a `.uefnproject`. It has the same packages under the same names, so laid out
/// together for the editor it overwrites the Unreal Engine ones, and it's never better: UEFN has extra
/// restrictions and may need Fortnite's own content. So it's left alone, unless it's all the pack has.
#[derive(Debug, Default, Clone)]
pub struct UefnCopies {
    /// The UEFN copies' folders, lowercase, each ending in `/` (empty for one at the pack's top).
    roots: Vec<String>,
}

impl UefnCopies {
    /// From the paths of every file in a pack.
    pub fn of<'a>(paths: impl IntoIterator<Item = &'a str>) -> Self {
        let paths: Vec<String> = paths.into_iter().map(normal).collect();
        let roots: Vec<String> = paths
            .iter()
            .filter(|p| ext_is(p, &["uefnproject"]))
            .map(|p| p.rsplit_once('/').map_or_else(String::new, |(dir, _)| format!("{dir}/")))
            .collect();
        let under = |p: &str| roots.iter().any(|r| p.starts_with(r.as_str()));
        let regular = paths.iter().any(|p| ext_is(p, &["uasset", "umap"]) && !under(p));
        Self { roots: if regular { roots } else { Vec::new() } }
    }

    /// Whether the file at `path` belongs to a UEFN copy that's left alone.
    pub fn skips(&self, path: &str) -> bool {
        let p = normal(path);
        self.roots.iter().any(|r| p.starts_with(r.as_str()))
    }
}

/// Whether a lowercased path's extension is one of `exts`.
fn ext_is(path: &str, exts: &[&str]) -> bool {
    std::path::Path::new(path).extension().and_then(|e| e.to_str()).is_some_and(|e| exts.contains(&e))
}

/// A path with forward slashes, lowercase, for comparing.
fn normal(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::UefnCopies;

    const UEFN: &str = "uefn-source/uefn_kit_v10/Kit/";

    #[test]
    fn a_uefn_copy_is_left_alone_beside_the_unreal_engine_one() {
        let paths = [
            "UE_5.8/Content/Kit/Meshes/SM_Chair.uasset",
            "uefn-source/uefn_kit_v10/Kit/Kit.uefnproject",
            "uefn-source/uefn_kit_v10/Kit/Content/Kit/Meshes/SM_Chair.uasset",
        ];
        let copies = UefnCopies::of(paths);
        assert!(!copies.skips(paths[0]));
        assert!(copies.skips(paths[2]));
        assert!(copies.skips(&format!("{UEFN}Content/Kit/Maps/Demo.umap")));
    }

    #[test]
    fn a_uefn_copy_alone_is_used() {
        let paths = ["Kit/Kit.uefnproject", "Kit/Content/Kit/Meshes/SM_Chair.uasset", "Kit/readme.txt"];
        let copies = UefnCopies::of(paths);
        assert!(!copies.skips(paths[1]));
    }

    #[test]
    fn a_pack_without_uefn_skips_nothing() {
        let paths = ["Content/Kit/Meshes/SM_Chair.uasset"];
        assert!(!UefnCopies::of(paths).skips(paths[0]));
    }
}
