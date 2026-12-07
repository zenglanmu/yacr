//! `tables/source-views.json`: imported source views/sheets/viewports (minor 58;
//! derived camera/work plane minor 59).
//!
//! The row shape and its strictness live in [`cad_domain::view::source_surface`];
//! this module only maps the table entry to a [`cad_domain::SourceSurfaceTable`]
//! and back. An absent table is an empty document table (a document written
//! before minor 58), and the writer emits the entry only when the table holds a
//! row.

use serde_json::Value;

use cad_domain::SourceSurfaceTable;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::DrawingDatabase;
use crate::scope::TableKind;

/// The table entry this codec owns.
fn table() -> &'static str {
    table_entry(TableKind::SourceSurfaces)
}

/// Encode every source row, in stored order.
pub(crate) fn encode_source_surfaces(db: &DrawingDatabase) -> Vec<Value> {
    db.source_surfaces().to_json()
}

/// Decode the source-surface table.
///
/// Every refusal (duplicate id, over-cap table, unknown field, invalid kind) is a
/// malformed document; a row is never silently skipped.
pub(crate) fn decode_source_surfaces(
    tables: &TableSnapshot,
) -> Result<SourceSurfaceTable, SnapshotError> {
    let rows = tables.get(TableKind::SourceSurfaces).unwrap_or(&[]);
    SourceSurfaceTable::from_json(rows)
        .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table())))
}
