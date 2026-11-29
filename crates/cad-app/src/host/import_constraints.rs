//! Install a connector's imported constraint rows into the session graph.
//!
//! The connector has already mapped the source nodes to shared rows. Here the
//! rows are validated and re-solved against the freshly built database; the
//! re-solved geometry is written back before publication. A malformed or
//! conflicting graph is reported and skipped, never half-installed.

use cad_connector_acadrust::ImportedDrawing;
use cad_domain::constraint::ConstraintTable;
use cad_domain::Diagnostic;

use crate::ConstraintRelation;

/// Take the imported rows, apply them to `imported.database`, and return the
/// session relations to install (empty when the graph was skipped).
pub(super) fn take_imported_constraints(imported: &mut ImportedDrawing) -> Vec<ConstraintRelation> {
    if imported.constraint_rows.is_empty() {
        return Vec::new();
    }
    let rows = std::mem::take(&mut imported.constraint_rows);
    let table = match ConstraintTable::from_rows(rows) {
        Ok(table) => table,
        Err(error) => {
            imported.report.diagnostics.push(Diagnostic {
                object: None,
                code: "import.constraint.invalid".into(),
                message: format!("imported constraint rows were rejected: {error}"),
            });
            return Vec::new();
        }
    };
    let relations = crate::constraint::relations_from_table(&table);
    match crate::constraint::solve_imported_relations(&relations, &imported.database) {
        Ok(database) => {
            imported.database = database;
            relations
        }
        Err(error) => {
            imported.report.diagnostics.push(Diagnostic {
                object: None,
                code: "import.constraint.conflict".into(),
                message: format!(
                    "the imported constraint graph is not solvable and was skipped: {error}"
                ),
            });
            Vec::new()
        }
    }
}
