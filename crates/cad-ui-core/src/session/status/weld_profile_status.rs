//! The document weldment profile catalog projection (`cad_status.weldProfiles[]`).

use serde::Serialize;

/// One document weldment profile catalog row (`cad_status.weldProfiles[]`).
///
/// Projected from the session's authoritative `weld_profiles` catalog in
/// insertion order. `kind` is `"tube"` when the profile carries a wall (a square
/// tube: `width == height == size`) and `"rect"` for a solid rectangle; `wall`
/// is present only for a tube. Additive status read only: the whole key is
/// omitted while the catalog is empty (no document or no defined profile),
/// which the chrome reads as an empty list.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadWeldProfileStatus {
    /// The stored catalog name.
    pub name: String,
    /// `rect` | `tube`.
    pub kind: String,
    /// Stored width (the side length for a tube).
    pub width: f64,
    /// Stored height (the side length for a tube).
    pub height: f64,
    /// Wall thickness for a tube; omitted for a solid rectangle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall: Option<f64>,
}

impl CadWeldProfileStatus {
    /// Project one real catalog entry; the kind follows the wall, never a guess.
    pub fn from_profile(profile: &cad_app::WeldProfile) -> Self {
        let kind = if profile.wall.is_some() {
            "tube"
        } else {
            "rect"
        };
        Self {
            name: profile.name.clone(),
            kind: kind.to_string(),
            width: profile.width,
            height: profile.height,
            wall: profile.wall,
        }
    }
}
