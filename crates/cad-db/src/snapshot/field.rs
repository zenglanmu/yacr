//! `tables/fields.json` codec (dynamic text field hosts, minor 72).
//!
//! The database is the authority. Encoding writes only rows whose host still
//! exists, is a TEXT/MTEXT row, and whose cached displays still reconstruct its
//! current text (reconciling after an undo or a plain text edit); a stale row is
//! dropped instead of persisting a display that no longer matches the host.
//! Decoding is strict: every row goes through [`cad_domain::FieldRow::from_json`],
//! duplicates are refused, the host must exist and be text, and its text must
//! reconstruct exactly from the stored template and displays.

use super::*;
use cad_domain::{FieldRow, SemanticGeometry};
use crate::DrawingDatabase;

/// Encode the document's field rows, or `None` when no consistent row remains.
pub(crate) fn encode_fields(database: &DrawingDatabase) -> Option<Vec<serde_json::Value>> {
    let mut rows = Vec::new();
    for (entity, row) in &database.fields {
        let Some(stored) = database.entity(*entity) else {
            continue;
        };
        let SemanticGeometry::Text { text, .. } = &stored.geometry else {
            continue;
        };
        let Some(mut reconciled) = row.reconcile_with_text(text.as_str()) else {
            continue;
        };
        reconciled.entity = *entity;
        if reconciled.validate_structure().is_err() {
            continue;
        }
        rows.push(reconciled.to_json());
    }
    if rows.is_empty() {
        None
    } else {
        Some(rows)
    }
}

/// Strictly decode `tables/fields.json` into the finished database.
pub(crate) fn install_fields(
    database: &mut DrawingDatabase,
    tables: &crate::snapshot::TableSnapshot,
) -> Result<(), SnapshotError> {
    let Some(rows) = tables.get(TableKind::Fields) else {
        return Ok(());
    };
    if rows.is_empty() {
        return Err(SnapshotError::invalid(format!(
            "{}: the table is present but empty",
            table_entry(TableKind::Fields)
        )));
    }
    let mut decoded: BTreeMap<EntityId, FieldRow> = BTreeMap::new();
    for (index, value) in rows.iter().enumerate() {
        let row = FieldRow::from_json(value).map_err(|error| {
            SnapshotError::invalid(format!(
                "{} row {index}: {error}",
                table_entry(TableKind::Fields)
            ))
        })?;
        if decoded.contains_key(&row.entity) {
            return Err(SnapshotError::invalid(format!(
                "{}: duplicate row for entity {}",
                table_entry(TableKind::Fields),
                row.entity.0
            )));
        }
        let Some(entity) = database.entity(row.entity) else {
            return Err(SnapshotError::invalid(format!(
                "{}: row names entity {} which does not exist",
                table_entry(TableKind::Fields),
                row.entity.0
            )));
        };
        let SemanticGeometry::Text { text, .. } = &entity.geometry else {
            return Err(SnapshotError::invalid(format!(
                "{}: entity {} is not a TEXT/MTEXT host",
                table_entry(TableKind::Fields),
                row.entity.0
            )));
        };
        if !row.validate_against_text(text.as_str()) {
            return Err(SnapshotError::invalid(format!(
                "{}: the cached fields of entity {} do not reconstruct its text",
                table_entry(TableKind::Fields),
                row.entity.0
            )));
        }
        decoded.insert(row.entity, row);
    }
    database.fields = decoded;
    Ok(())
}
