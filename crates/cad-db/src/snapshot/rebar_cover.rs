//! `tables/rebar-cover.json` row codec (rebar cover settings, `.ymodel`
//! minor 102).
//!
//! One singleton row `{ "distance": <f64>, "name": <String> }`. The writer
//! emits the table only when a record exists, so an absent table decodes as
//! `None`; a present table with zero rows also decodes as `None` (the store
//! never writes one), while two or more rows or a malformed row are refused.

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{DrawingDatabase, RebarCover};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::RebarCover)
}

/// Encode the one row, or nothing when the document has no cover setting.
pub(crate) fn encode_rebar_cover(db: &DrawingDatabase) -> Vec<Value> {
    db.rebar_cover()
        .map(|cover| cover.to_json())
        .into_iter()
        .collect()
}

/// Decode the optional cover record; an absent table is `None`.
pub(crate) fn decode_rebar_cover(
    tables: &TableSnapshot,
) -> Result<Option<RebarCover>, SnapshotError> {
    let rows = tables.get(TableKind::RebarCover).unwrap_or(&[]);
    match rows {
        [] => Ok(None),
        [row] => RebarCover::from_json(row)
            .map(Some)
            .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table()))),
        _ => Err(SnapshotError::invalid(format!(
            "{}: holds {} rows; the rebar cover record is one row",
            table(),
            rows.len()
        ))),
    }
}
