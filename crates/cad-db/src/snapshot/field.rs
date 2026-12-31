//! `tables/fields.json` codec (dynamic field hosts, minor 72; the table-cell
//! and insert-attribute host locations are minor 120; nested child fields of a
//! field object — an `AcExpr` field's operand fields — are minor 125).
//!
//! The database is the authority. Encoding writes only rows whose host still
//! exists and whose current host text exists (the `TEXT`/`MTEXT` body, an
//! `ATTDEF` default value, a `TABLE` cell's text or an `INSERT` attribute
//! value) and whose cached displays still reconstruct that text (reconciling
//! after an undo or a plain edit); a stale row is dropped instead of
//! persisting a display that no longer matches the host. Decoding is strict:
//! every row goes through [`cad_domain::FieldRow::from_json`], duplicates are
//! refused, the host must exist with the named shape, and its text must
//! reconstruct exactly from the stored template and displays.

use super::*;
use crate::DrawingDatabase;
use cad_domain::{FieldHostKind, FieldRow};

/// Encode the document's field rows, or `None` when no consistent row remains.
pub(crate) fn encode_fields(database: &DrawingDatabase) -> Option<Vec<serde_json::Value>> {
    let mut rows = Vec::new();
    for ((entity, host), row) in &database.fields {
        let Some(text) = database.current_field_host_text(*entity, *host) else {
            continue;
        };
        let Some(mut reconciled) = row.reconcile_with_text(text.as_str()) else {
            continue;
        };
        reconciled.entity = *entity;
        reconciled.host = *host;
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

/// A stable reason why a row's host location names nothing in the database.
fn missing_host_reason(database: &DrawingDatabase, row: &FieldRow) -> String {
    match row.host {
        FieldHostKind::Entity => {
            if database.entity(row.entity).is_none() {
                format!("row names entity {} which does not exist", row.entity.0)
            } else {
                format!("entity {} is not a TEXT/MTEXT host", row.entity.0)
            }
        }
        FieldHostKind::AttributeDefinition => {
            if database.entity(row.entity).is_none() {
                format!("row names entity {} which does not exist", row.entity.0)
            } else {
                format!("entity {} is not an ATTDEF host", row.entity.0)
            }
        }
        FieldHostKind::TableCell { row: r, column: c } => format!(
            "row names entity {} cell ({r}, {c}) which does not exist on a TABLE",
            row.entity.0
        ),
        FieldHostKind::Attribute { index } => format!(
            "row names entity {} attribute {index} which does not exist on an INSERT",
            row.entity.0
        ),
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
    let mut decoded: BTreeMap<(EntityId, FieldHostKind), FieldRow> = BTreeMap::new();
    for (index, value) in rows.iter().enumerate() {
        let row = FieldRow::from_json(value).map_err(|error| {
            SnapshotError::invalid(format!(
                "{} row {index}: {error}",
                table_entry(TableKind::Fields)
            ))
        })?;
        let key = (row.entity, row.host);
        if decoded.contains_key(&key) {
            return Err(SnapshotError::invalid(format!(
                "{}: duplicate row for entity {}",
                table_entry(TableKind::Fields),
                row.entity.0
            )));
        }
        let Some(text) = database.current_field_host_text(row.entity, row.host) else {
            return Err(SnapshotError::invalid(format!(
                "{} row {index}: {}",
                table_entry(TableKind::Fields),
                missing_host_reason(database, &row)
            )));
        };
        if !row.validate_against_text(text.as_str()) {
            return Err(SnapshotError::invalid(format!(
                "{}: the cached fields of entity {} do not reconstruct its text",
                table_entry(TableKind::Fields),
                row.entity.0
            )));
        }
        decoded.insert(key, row);
    }
    database.fields = decoded;
    Ok(())
}
