//! `tables/color-schemes.json` row codec (document-level area color scheme,
//! `.ymodel` minor 104).
//!
//! One singleton row `{ "name": "Area", "rules": [{ "label": <String>,
//! "min": <f64>, "max": <f64>, "color": <String> }, ...] }`. The writer emits
//! the table only when a scheme exists, so an absent table decodes as `None`.
//! A present table with zero rows, two or more rows, or a malformed/unsorted/
//! duplicate/invalid row is refused (the store never writes an empty table and
//! the codec does not guess a scheme).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{ColorScheme, DrawingDatabase};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::ColorScheme)
}

/// Encode the one row, or nothing when the document has no color scheme.
pub(crate) fn encode_color_scheme(db: &DrawingDatabase) -> Vec<Value> {
    db.color_schemes()
        .map(|scheme| scheme.to_json())
        .into_iter()
        .collect()
}

/// Decode the optional color scheme; an absent table is `None`, while a
/// present table must hold exactly one valid row.
pub(crate) fn decode_color_scheme(
    tables: &TableSnapshot,
) -> Result<Option<ColorScheme>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::ColorScheme) else {
        return Ok(None);
    };
    match rows {
        [row] => ColorScheme::from_json(row)
            .map(Some)
            .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table()))),
        [] => Err(SnapshotError::invalid(format!(
            "{}: holds no rows; the color scheme record is one row",
            table()
        ))),
        _ => Err(SnapshotError::invalid(format!(
            "{}: holds {} rows; the color scheme record is one row",
            table(),
            rows.len()
        ))),
    }
}
