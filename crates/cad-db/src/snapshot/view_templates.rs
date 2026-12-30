//! `tables/view-templates.json` row-array codec (document-level view templates,
//! `.ymodel` minor 106; rows carrying `detail_level` require minor 112 and rows
//! carrying `filters` require minor 113).
//!
//! The table is one row array of named view templates (see [`ViewTemplates`]).
//! The writer emits the table only when a table exists, so an absent table
//! decodes as `None`. A present table with zero rows or a malformed, unsorted,
//! duplicate or invalid row is refused (the store never writes an empty table
//! and the codec does not guess a template).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{DrawingDatabase, ViewTemplates};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::ViewTemplates)
}

/// Encode the row array, or nothing when the document has no view templates.
pub(crate) fn encode_view_templates(db: &DrawingDatabase) -> Vec<Value> {
    db.view_templates()
        .map(|table| table.to_json())
        .unwrap_or_default()
}

/// Decode the optional view-template table; an absent table is `None`, while a
/// present table must hold at least one valid, strictly name-sorted row.
pub(crate) fn decode_view_templates(
    tables: &TableSnapshot,
) -> Result<Option<ViewTemplates>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::ViewTemplates) else {
        return Ok(None);
    };
    if rows.is_empty() {
        return Err(SnapshotError::invalid(format!(
            "{}: holds no rows; the view template table is one row array",
            table()
        )));
    }
    ViewTemplates::from_json(rows)
        .map(Some)
        .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table())))
}
