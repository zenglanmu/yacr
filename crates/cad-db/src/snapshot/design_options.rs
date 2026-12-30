//! `tables/design-options.json` row codec (document-level design options,
//! `.ymodel` minor 107).
//!
//! One singleton row `{ "active": <String>, "options": [<String>, ...],
//! "assignments": { "<entity id decimal>": <String>, ... } }`. The writer emits
//! the table only when a record exists, so an absent table decodes as `None`. A
//! present table with zero rows, two or more rows, or a malformed/duplicate/
//! invalid row is refused (the store never writes an empty table and the codec
//! does not guess a configuration).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{DesignOptions, DrawingDatabase};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::DesignOptions)
}

/// Encode the one row, or nothing when the document has no design options.
pub(crate) fn encode_design_options(db: &DrawingDatabase) -> Vec<Value> {
    db.design_options()
        .map(|options| options.to_json())
        .into_iter()
        .collect()
}

/// Decode the optional design-options record; an absent table is `None`, while
/// a present table must hold exactly one valid row.
pub(crate) fn decode_design_options(
    tables: &TableSnapshot,
) -> Result<Option<DesignOptions>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::DesignOptions) else {
        return Ok(None);
    };
    match rows {
        [row] => DesignOptions::from_json(row)
            .map(Some)
            .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table()))),
        [] => Err(SnapshotError::invalid(format!(
            "{}: holds no rows; the design options record is one row",
            table()
        ))),
        _ => Err(SnapshotError::invalid(format!(
            "{}: holds {} rows; the design options record is one row",
            table(),
            rows.len()
        ))),
    }
}
