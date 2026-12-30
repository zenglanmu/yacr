//! `tables/global-parameters.json` row-array codec (document-level global
//! parameters, `.ymodel` minor 109).
//!
//! The table is one row array of named formula parameters (see
//! [`GlobalParameters`]). The writer emits the table only when a table exists,
//! so an absent table decodes as `None`. A present table with zero rows, more
//! than the row cap, a malformed/duplicate/unsorted row, an invalid name or
//! formula, or a stored `value` that does not match its formula's recomputed
//! value is refused (the store never writes an empty table and the codec does
//! not guess a parameter).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{DrawingDatabase, GlobalParameters};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::GlobalParameters)
}

/// Encode the row array, or nothing when the document has no global
/// parameters.
pub(crate) fn encode_global_parameters(db: &DrawingDatabase) -> Vec<Value> {
    db.global_parameters()
        .map(|table| table.to_json())
        .unwrap_or_default()
}

/// Decode the optional global-parameter table; an absent table is `None`,
/// while a present table must hold valid, strictly name-sorted rows whose
/// stored values match their formulas.
pub(crate) fn decode_global_parameters(
    tables: &TableSnapshot,
) -> Result<Option<GlobalParameters>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::GlobalParameters) else {
        return Ok(None);
    };
    if rows.is_empty() {
        return Err(SnapshotError::invalid(format!(
            "{}: holds no rows; the global parameter table is one row array",
            table()
        )));
    }
    GlobalParameters::from_json(rows)
        .map(Some)
        .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table())))
}
