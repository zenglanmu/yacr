#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    pub fn has_bom_rollup(&self) -> bool {
        self.tables
            .get(TableKind::BomRollup)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether the rollback rows carry per-target `target` keys (minor 52).
    pub fn feature_rollback_has_targets(&self) -> bool {
        self.tables
            .get(TableKind::FeatureRollback)
            .is_some_and(|rows| rows.iter().any(|row| row.get("target").is_some()))
    }

    pub fn has_feature_rollback(&self) -> bool {
        self.tables
            .get(TableKind::FeatureRollback)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_drawing_bom_columns(&self) -> bool {
        self.tables
            .get(TableKind::DrawingBomColumns)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_drawing_bom_template(&self) -> bool {
        self.tables
            .get(TableKind::DrawingBomTemplate)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_drawing_bom(&self) -> bool {
        self.tables
            .get(TableKind::DrawingBom)
            .is_some_and(|rows| !rows.is_empty())
    }

    pub fn has_feature_history(&self) -> bool {
        self.tables
            .get(TableKind::FeatureHistory)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any applied feature-history row marks a mid-plane extrusion or
    /// cut (`symmetric: true`, minor 85). The writer omits the key unless true,
    /// so a present `true` is the only evidence of the tier.
    pub fn has_feature_extrude_symmetric(&self) -> bool {
        self.tables
            .get(TableKind::FeatureHistory)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    row.get("symmetric").and_then(serde_json::Value::as_bool) == Some(true)
                })
            })
    }

    /// Whether any applied feature-history row records the removed face of a
    /// SHELL feature (`opening`, minor 98). The writer emits the key only for a
    /// shell row with a non-default opening, so a present string is the only
    /// evidence of the tier; a default `+Z` opening omits the key.
    pub fn has_feature_history_shell_opening(&self) -> bool {
        self.tables
            .get(TableKind::FeatureHistory)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    row.get("opening")
                        .and_then(serde_json::Value::as_str)
                        .is_some()
                })
            })
    }

    /// Whether any applied feature-history row records an open/closed loft
    /// (`loft_closed`, minor 100). The writer emits the key for every recorded
    /// loft row (both `false` and `true`) and omits it for legacy loft rows and
    /// every non-loft row, so a present key is the only evidence of the tier.
    pub fn has_feature_history_loft_closed(&self) -> bool {
        self.tables
            .get(TableKind::FeatureHistory)
            .is_some_and(|rows| rows.iter().any(|row| row.get("loft_closed").is_some()))
    }

    /// Whether any applied feature-history row records sweep twist settings
    /// (`sweep_twist` or `sweep_twist_law`, minor 101). The writer emits both
    /// keys for every recorded sweep row and omits them for legacy sweep rows
    /// and every non-sweep row, so a present key is the only evidence.
    pub fn has_feature_history_sweep_settings(&self) -> bool {
        self.tables
            .get(TableKind::FeatureHistory)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    row.get("sweep_twist").is_some() || row.get("sweep_twist_law").is_some()
                })
            })
    }

    /// Whether this document carries construction guides (`tables/guides.json`,
    /// minor 26).
    pub fn has_guides(&self) -> bool {
        self.tables
            .get(TableKind::Guides)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any material row lists per-face paints (minor 25).
    ///
    /// The writer omits an empty `faces` array, so a material document with only
    /// whole-entity paints keeps the minor-19 tier.
    pub fn has_face_materials(&self) -> bool {
        self.tables.get(TableKind::Materials).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("faces")
                    .and_then(|faces| faces.as_array())
                    .is_some_and(|faces| !faces.is_empty())
            })
        })
    }

    /// Whether any scene row captures the Shadows/Fog record (minor 24).
    ///
    /// A missing key is a scene written before display capture and never costs
    /// the newer tier.
    pub fn has_scene_display(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| rows.iter().any(|row| row.get("display").is_some()))
    }

    /// Whether any scene row captures visible tags/layers (minor 23).
    ///
    /// The writer emits `tags` only for scenes saved by a build that captures
    /// tag visibility, so a missing key is a minor-20 row and never costs the
    /// newer tier.
    pub fn has_scene_tags(&self) -> bool {
        self.tables
            .get(TableKind::Scenes)
            .is_some_and(|rows| rows.iter().any(|row| row.get("tags").is_some()))
    }

    /// Whether any element carries a **Soften Edges** angle (minor 21).
    ///
    /// The writer omits `render_attributes.soften` unless it is set, so a
    /// present key is the only evidence of the tier; an ordinary document never
    /// pays the minor-21 gate.
    pub fn has_soften(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| {
                element
                    .payload
                    .get("render_attributes")
                    .and_then(|attributes| attributes.get("soften"))
                    .is_some_and(|value| !value.is_null())
            })
    }
    /// Whether any element is marked as sketch **construction geometry** (minor 81).
    ///
    /// The writer omits `render_attributes.construction` unless it is true, so a
    /// present `true` value is the only evidence of the tier; an ordinary
    /// document never pays the minor-81 gate.
    pub fn has_construction_geometry(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| shard.elements.iter())
            .any(|element| {
                element
                    .payload
                    .get("render_attributes")
                    .and_then(|attributes| attributes.get("construction"))
                    .and_then(|value| value.as_bool())
                    == Some(true)
            })
    }
}
/// Whether an encoded expression tree carries a P1-only tag.
///
/// This mirrors the tag names the `cad-db` parameter codec writes; the codec's
/// own strict decoder is the authority on legality, this is only a cheap
/// version-tier probe over bytes that were already validated.
pub(crate) fn uses_p1_tag(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            map.contains_key("neg")
                || map.contains_key("pow")
                || map.contains_key("fn")
                || map.contains_key("if")
                || map.values().any(uses_p1_tag)
        }
        serde_json::Value::Array(items) => items.iter().any(uses_p1_tag),
        _ => false,
    }
}
/// Why a snapshot could not be built or hydrated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotError {
    /// Stable marker (see `cad_domain::ymodel::markers`).
    pub marker: &'static str,
    /// What specifically failed.
    pub detail: String,
}
impl SnapshotError {
    pub fn new(marker: &'static str, detail: impl Into<String>) -> SnapshotError {
        SnapshotError {
            marker,
            detail: detail.into(),
        }
    }

    /// A row that could not be encoded or decoded.
    pub fn invalid(detail: impl Into<String>) -> SnapshotError {
        SnapshotError::new(cad_domain::ymodel::markers::INVALID_DOCUMENT, detail)
    }
}
impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.marker, self.detail)
    }
}
impl std::error::Error for SnapshotError {}
