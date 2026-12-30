//! `tables/view-filters.json` row-array codec (document-level view filters,
//! `.ymodel` minor 108 for category-only rows and minor 110 when any row
//! carries a parameter condition).
//!
//! The table is one row array of named BIM category filters (see
//! [`ViewFilters`]). The writer emits the table only when a table exists, so an
//! absent table decodes as `None`. A present table with zero rows or a
//! malformed, unsorted, duplicate or invalid row is refused (the store never
//! writes an empty table and the codec does not guess a filter).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{DrawingDatabase, ViewFilters};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::ViewFilters)
}

/// Encode the row array, or nothing when the document has no view filters.
pub(crate) fn encode_view_filters(db: &DrawingDatabase) -> Vec<Value> {
    db.view_filters()
        .map(|table| table.to_json())
        .unwrap_or_default()
}

/// Decode the optional view-filter table; an absent table is `None`, while a
/// present table must hold at least one valid, strictly name-sorted row.
pub(crate) fn decode_view_filters(
    tables: &TableSnapshot,
) -> Result<Option<ViewFilters>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::ViewFilters) else {
        return Ok(None);
    };
    if rows.is_empty() {
        return Err(SnapshotError::invalid(format!(
            "{}: holds no rows; the view filter table is one row array",
            table()
        )));
    }
    ViewFilters::from_json(rows)
        .map(Some)
        .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table())))
}
