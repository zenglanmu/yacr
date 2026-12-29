//! `tables/phases.json` row codec (project phase settings, `.ymodel`
//! minor 103).
//!
//! One singleton row
//! `{ "active": <String>, "phases": [<String>, ...] }`. The writer emits the
//! table only when a record exists, so an absent table decodes as `None`. A
//! present table with zero rows, two or more rows, or a malformed/duplicate/
//! invalid row is refused (the store never writes an empty table and the
//! codec does not guess a setting).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{DrawingDatabase, Phasing};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::Phasing)
}

/// Encode the one row, or nothing when the document has no phase record.
pub(crate) fn encode_phasing(db: &DrawingDatabase) -> Vec<Value> {
    db.phasing()
        .map(|phasing| phasing.to_json())
        .into_iter()
        .collect()
}

/// Decode the optional phase record; an absent table is `None`, while a
/// present table must hold exactly one valid row.
pub(crate) fn decode_phasing(tables: &TableSnapshot) -> Result<Option<Phasing>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::Phasing) else {
        return Ok(None);
    };
    match rows {
        [row] => Phasing::from_json(row)
            .map(Some)
            .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table()))),
        [] => Err(SnapshotError::invalid(format!(
            "{}: holds no rows; the project phases record is one row",
            table()
        ))),
        _ => Err(SnapshotError::invalid(format!(
            "{}: holds {} rows; the project phases record is one row",
            table(),
            rows.len()
        ))),
    }
}
