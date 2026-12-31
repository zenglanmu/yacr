//! `tables/georeference.json` codec (document-level georeference, `.ymodel`
//! minor 117).
//!
//! The table is one JSON object row holding the model-space georeference (see
//! [`GeoReference`]). The writer emits the table only when the database holds a
//! georeference, so an absent table decodes as `None`; a present empty row
//! array also decodes as `None` (the store never writes one), while two or more
//! rows or a malformed row are refused (the codec does not guess a
//! georeference).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::DrawingDatabase;
use crate::scope::TableKind;
use cad_domain::GeoReference;

fn table() -> &'static str {
    table_entry(TableKind::Georeference)
}

/// Encode the one object row, or nothing when the document has no
/// georeference.
pub(crate) fn encode_georeference(db: &DrawingDatabase) -> Vec<Value> {
    db.georeference()
        .map(|georeference| georeference.to_json())
        .into_iter()
        .collect()
}

/// Decode the optional georeference; an absent table (or an empty table) is
/// `None`, while a present table must hold exactly one valid row.
pub(crate) fn decode_georeference(
    tables: &TableSnapshot,
) -> Result<Option<GeoReference>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::Georeference) else {
        return Ok(None);
    };
    match rows {
        [] => Ok(None),
        [row] => GeoReference::from_json(row)
            .map(Some)
            .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table()))),
        _ => Err(SnapshotError::invalid(format!(
            "{}: holds {} rows; the georeference record is one row",
            table(),
            rows.len()
        ))),
    }
}
