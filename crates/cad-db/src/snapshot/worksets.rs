//! `tables/worksets.json` row codec (document-level project worksets,
//! `.ymodel` minor 105).
//!
//! One singleton row `{ "active": <String>, "worksets": [<String>, ...],
//! "assignments": { "<entity id decimal>": <String>, ... },
//! "synced_revision": <u64> }`. The writer emits the table only when a record
//! exists, so an absent table decodes as `None`. A present table with zero rows,
//! two or more rows, or a malformed/duplicate/invalid row is refused (the store
//! never writes an empty table and the codec does not guess a configuration).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{DrawingDatabase, Worksets};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::Worksets)
}

/// Encode the one row, or nothing when the document has no worksets.
pub(crate) fn encode_worksets(db: &DrawingDatabase) -> Vec<Value> {
    db.worksets()
        .map(|worksets| worksets.to_json())
        .into_iter()
        .collect()
}

/// Decode the optional worksets record; an absent table is `None`, while a
/// present table must hold exactly one valid row.
pub(crate) fn decode_worksets(tables: &TableSnapshot) -> Result<Option<Worksets>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::Worksets) else {
        return Ok(None);
    };
    match rows {
        [row] => Worksets::from_json(row)
            .map(Some)
            .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table()))),
        [] => Err(SnapshotError::invalid(format!(
            "{}: holds no rows; the worksets record is one row",
            table()
        ))),
        _ => Err(SnapshotError::invalid(format!(
            "{}: holds {} rows; the worksets record is one row",
            table(),
            rows.len()
        ))),
    }
}
