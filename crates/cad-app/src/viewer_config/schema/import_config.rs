//! Import budgets a user may raise (`import.maxMeshEdges`).
//!
//! One leaf, one meaning: the total number of **stored edge segments** one
//! staged edge import may emit before the connector refuses the file by name.
//! The connector's own reader default is 16,000,000 (ADR-0049 D5, calibrated on
//! a real 90 MB site model that needed 2,525,302 segments); this preference is
//! the host-writable override for larger models. `0` is deliberately not a
//! sentinel: the reader default is the default value, so the Options row shows
//! the number actually in force.
//!
//! The value is refused outside [`ImportConfig::RANGE`], never clamped: a
//! budget the user did not type must not silently become the accepted one.
use super::*;

/// The persisted edge-segment import budget (`import.maxMeshEdges`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportConfig {
    /// Total stored edge segments one import may emit, across every placement
    /// and material group of the file.
    pub max_mesh_edges: u32,
}
impl Default for ImportConfig {
    fn default() -> Self {
        // The connector's own reader default (ADR-0049 D5). Keeping the two in
        // sync here is what makes "unset" and "the default" the same number.
        Self {
            max_mesh_edges: 16_000_000,
        }
    }
}
impl ImportConfig {
    /// The accepted segment-count range: `100,000..=100,000,000`.
    ///
    /// The floor keeps an accidental `1` from refusing nearly every model; the
    /// ceiling is a finite guard far above any observed file (a 90 MB model
    /// emitted 2.5 M segments) so a corrupt value cannot turn the budget off by
    /// accident. Out-of-range values are refused, never clamped.
    pub const RANGE: std::ops::RangeInclusive<u32> = 100_000..=100_000_000;
}
