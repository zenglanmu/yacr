//! `tables/project-info.json` codec (document-level project information,
//! `.ymodel` minor 114).
//!
//! The table is one JSON object row holding the seven optional project
//! information fields (see [`ProjectInfo`]). The writer emits the table only
//! when a non-empty record exists, so an absent table decodes as `None`; a
//! present empty row array or an empty object row also decodes as `None` (the
//! store never writes one), while two or more rows, an unknown key, a
//! non-string value or an invalid field value is refused (the codec does not
//! guess a setting).

use serde_json::Value;

use super::{table_entry, SnapshotError, TableSnapshot};
use crate::drawing::{DrawingDatabase, ProjectInfo};
use crate::scope::TableKind;

fn table() -> &'static str {
    table_entry(TableKind::ProjectInfo)
}

/// Encode the one object row, or nothing when the document has no project
/// information.
pub(crate) fn encode_project_info(db: &DrawingDatabase) -> Vec<Value> {
    db.project_info()
        .filter(|info| !info.is_empty())
        .map(|info| info.to_json())
        .into_iter()
        .collect()
}

/// Decode the optional project-information record; an absent table (or an
/// empty table/object) is `None`, while a present table must hold exactly one
/// valid row.
pub(crate) fn decode_project_info(
    tables: &TableSnapshot,
) -> Result<Option<ProjectInfo>, SnapshotError> {
    let Some(rows) = tables.get(TableKind::ProjectInfo) else {
        return Ok(None);
    };
    match rows {
        [] => Ok(None),
        [row] => {
            let info = ProjectInfo::from_json(row)
                .map_err(|error| SnapshotError::invalid(format!("{}: {error}", table())))?;
            Ok((!info.is_empty()).then_some(info))
        }
        _ => Err(SnapshotError::invalid(format!(
            "{}: holds {} rows; the project information record is one row",
            table(),
            rows.len()
        ))),
    }
}
