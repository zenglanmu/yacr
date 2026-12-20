//! Read-only style usage counts for `cad_status` (`Styles in Use` filters).
//!
//! One pass over the database's stored entities counts every reference the
//! style tables can ask about:
//!
//! * `SemanticGeometry::Text` (both `AcDbText` and `AcDbMText` share this
//!   variant) -> its `style` text-style id;
//! * `SemanticGeometry::Dimension` -> its stored dimension style name and the
//!   resolved text-style id of its snapshot;
//! * `SemanticGeometry::MultiLeader` -> its stored multileader style name and
//!   the resolved text-style id of its snapshot.
//!
//! Scope is the reliable stored-entity scope: model space, paper layouts and
//! every block definition (including nested definitions) are all present in the
//! database's entity table and each stored entity record is counted once. An
//! `INSERT` is not expanded, so block members are counted at their definition,
//! not once per reference. That matches the existing in-use deletion checks
//! (`ensure_style_deletable` / the style-table validators), which also scan the
//! stored entities.
//!
//! Dangling references (a dimension or multileader naming a style row that is
//! not in the table, or a text entity naming a missing style id) are left in
//! their own lookup key and never attributed to another row. A current or
//! default (`Standard`) style is counted only when real entities reference it;
//! current/default status is projected separately and is never converted into a
//! fabricated usage count.

use std::collections::BTreeMap;

use cad_db::DrawingDatabase;
use cad_domain::{SemanticGeometry, StyleId};

/// One-pass usage totals for the three style tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StyleUsageCounts {
    /// Text-style references keyed by `StyleId`.
    pub text_styles: BTreeMap<StyleId, usize>,
    /// Dimension-style references keyed by the normalized stored name.
    pub dimension_styles: BTreeMap<String, usize>,
    /// Multileader-style references keyed by the normalized stored name.
    pub multileader_styles: BTreeMap<String, usize>,
}

impl StyleUsageCounts {
    /// Number of stored entities that reference this text-style id.
    pub fn text_style_usage(&self, id: StyleId) -> usize {
        self.text_styles.get(&id).copied().unwrap_or(0)
    }

    /// Number of stored dimensions whose snapshot names this dimension style.
    pub fn dimension_style_usage(&self, name: &str) -> usize {
        let key = name_key(name);
        self.dimension_styles.get(&key).copied().unwrap_or(0)
    }

    /// Number of stored multileaders that name this multileader style.
    pub fn multileader_style_usage(&self, name: &str) -> usize {
        let key = name_key(name);
        self.multileader_styles.get(&key).copied().unwrap_or(0)
    }
}

/// Count every style reference in one pass over the stored entities.
pub fn style_usage_counts(database: &DrawingDatabase) -> StyleUsageCounts {
    let mut counts = StyleUsageCounts::default();
    for entity in database.entities() {
        match &entity.geometry {
            SemanticGeometry::Text { style, .. } => {
                *counts.text_styles.entry(*style).or_insert(0) += 1;
            }
            SemanticGeometry::Dimension(dimension) => {
                *counts
                    .dimension_styles
                    .entry(name_key(dimension.style_name()))
                    .or_insert(0) += 1;
                *counts
                    .text_styles
                    .entry(dimension.style().text_style)
                    .or_insert(0) += 1;
            }
            SemanticGeometry::MultiLeader(leader) => {
                *counts
                    .multileader_styles
                    .entry(name_key(leader.style_name()))
                    .or_insert(0) += 1;
                *counts
                    .text_styles
                    .entry(leader.style().text_style)
                    .or_insert(0) += 1;
            }
            _ => {}
        }
    }
    counts
}

/// The same trimmed ASCII-case-insensitive comparison the style-table
/// validators use for stored style names.
fn name_key(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}
