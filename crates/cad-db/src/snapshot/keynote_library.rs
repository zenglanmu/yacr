//! `tables/keynote-library.json` row-array codec (document-level keynote
//! library, `.ymodel` minor 111).
//!
//! The table is one row array of `{ key, text }` entries sorted by key (see
//! [`KeynoteLibrary`]). The writer emits the table only when a table exists, so
//! an absent table decodes as `None`. A present table with zero rows or a
//! malformed, unsorted, duplicate or invalid row is refused (the store never
//! writes an empty table and the codec does not guess an entry).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{DrawingDatabase, KeynoteLibrary};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::KeynoteLibrary)
}

/// Encode the row array, or nothing when the document has no keynote library.
pub(crate) fn encode_keynote_library(db: &DrawingDatabase) -> Vec<Value> {
    db.keynote_library()
        .map(|table| table.to_json())
        .unwrap_or_default()
}

/// Decode the optional keynote-library table; an absent table is `None`, while
/// a present table must hold at least one valid, strictly key-sorted row.
pub(crate) fn decode_keynote_library(
    tables: &TableSnapshot,
) -> Result<Option<KeynoteLibrary>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::KeynoteLibrary) else {
        return Ok(None);
    };
    if rows.is_empty() {
        return Err(SnapshotError::invalid(format!(
            "{}: holds no rows; the keynote library table is one row array",
            table()
        )));
    }
    KeynoteLibrary::from_json(rows)
        .map(Some)
        .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table())))
}
