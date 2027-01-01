//! Tier predicate for the persisted model-document source-view records
//! (`.ymodel` minor 127, `tables/drawing-view-records.json`).
//!
//! Kept in its own module so the other snapshot files stay inside the code-size
//! gate. The writer omits an empty table, so a present non-empty row set is the
//! only evidence of the minor-127 tier.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether this document carries persisted model-document source-view
    /// records (`tables/drawing-view-records.json`, minor 127).
    pub fn has_drawing_view_records(&self) -> bool {
        self.tables
            .get(TableKind::DrawingViewRecords)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether this document carries persisted model-document detail/section
    /// view records: a row of `tables/drawing-view-records.json` with the
    /// minor-129 `kind`/`detail`/`section` keys (`VIEWDETAIL`/`VIEWSECTION`).
    /// A base/projected-only table keeps the lower minor-128 tier.
    pub fn has_drawing_view_detail_section_records(&self) -> bool {
        self.tables
            .get(TableKind::DrawingViewRecords)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    row.get("kind").is_some()
                        || row.get("detail").is_some()
                        || row.get("section").is_some()
                })
            })
    }
}
