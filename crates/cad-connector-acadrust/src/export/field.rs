//! Export dynamic text field hosts as `FIELD`/`FIELDLIST` objects.
//!
//! One row in the database's field table becomes one acadrust
//! `set_text_field(host, template, children)` call: the upstream writer then
//! emits the `FIELD`/`FIELDLIST` objects and the host's `ACAD_FIELD`
//! xdictionary entry. The evaluator, code, format, evaluation option and
//! cached display of every child are written from the row; nothing is
//! re-evaluated during export.
//!
//! A row that cannot be represented is reported, never silently dropped or
//! flattened into static text: a missing host handle, a host that is no longer
//! TEXT/MTEXT, a stale cached span that no longer reconstructs the host text,
//! or a child code with referenced-object/field operands (this model stores no
//! referenced handles) each get their own `export.field_*` diagnostic and
//! count as dropped.

#![allow(unused_imports, unused_macros)]
use super::{ExportDiagnostic, ExportOutcome, ExportReport};
use acadrust::CadDocument;
use cad_db::DrawingDatabase;
use acadrust::entities::table::CellValue;
use acadrust::fields::NewField;
use acadrust::types::Handle;
use cad_domain::{EntityId, ObjectId, SemanticGeometry};
use std::collections::BTreeMap;

fn drop_field(
    report: &mut ExportReport,
    code: &str,
    entity: EntityId,
    message: String,
) {
    report.counts.dropped += 1;
    report.notes.push(ExportDiagnostic {
        object: Some(ObjectId(entity.0)),
        code: code.to_string(),
        outcome: ExportOutcome::Dropped,
        message,
    });
}

/// Write every field row whose host was exported. Returns the number of rows
/// written.
pub(crate) fn write_fields(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    handles: &BTreeMap<EntityId, Handle>,
    report: &mut ExportReport,
) -> usize {
    if database.fields().is_empty() {
        return 0;
    }
    let mut written = 0usize;
    for (entity_id, row) in database.fields() {
        let Some(stored) = database.entity(*entity_id) else {
            drop_field(
                report,
                "export.field_host_missing",
                *entity_id,
                format!(
                    "field row for entity {} was not written: the entity no longer exists",
                    entity_id.0
                ),
            );
            continue;
        };
        let SemanticGeometry::Text { text, .. } = &stored.geometry else {
            drop_field(
                report,
                "export.field_host_not_text",
                *entity_id,
                format!(
                    "field row for entity {} was not written: the host is no longer TEXT/MTEXT",
                    entity_id.0
                ),
            );
            continue;
        };
        let Some(handle) = handles.get(entity_id).copied() else {
            drop_field(
                report,
                "export.field_host_not_written",
                *entity_id,
                format!(
                    "field row for entity {} was not written: the host is not in the exported \
                     model space (paper-space and block-member hosts are deferred)",
                    entity_id.0
                ),
            );
            continue;
        };
        let Some(reconciled) = row.reconcile_with_text(text.as_str()) else {
            drop_field(
                report,
                "export.field_stale",
                *entity_id,
                format!(
                    "field row for entity {} was not written: its template and cached fields no \
                     longer reconstruct the host text; the text is written as static text",
                    entity_id.0
                ),
            );
            continue;
        };
        if reconciled
            .fields
            .iter()
            .any(|field| field.code.contains("%<\\_ObjIdx") || field.code.contains("%<\\_FldIdx"))
        {
            drop_field(
                report,
                "export.field_referenced_objects_not_modeled",
                *entity_id,
                format!(
                    "field row for entity {} was not written: a child code references nested \
                     fields or objects, and this model stores no referenced handles; the text is \
                     written as static text",
                    entity_id.0
                ),
            );
            continue;
        }
        let children: Vec<NewField> = reconciled
            .fields
            .iter()
            .map(|field| {
                let mut value = CellValue::text(&field.display);
                value.flags = 4;
                value.format = field.format.clone();
                NewField {
                    evaluator: field.evaluator.clone(),
                    code: field.code.clone(),
                    objects: Vec::new(),
                    value,
                    evaluation_option: field.evaluation_option,
                }
            })
            .collect();
        let Some(_) = doc.set_text_field(handle, &reconciled.template, children) else {
            drop_field(
                report,
                "export.field_host_unsupported",
                *entity_id,
                format!(
                    "field row for entity {} was not written: the exported host record is not a \
                     TEXT/MTEXT entity acadrust can attach a field container to",
                    entity_id.0
                ),
            );
            continue;
        };
        written += 1;
    }
    if written > 0 {
        report.notes.push(ExportDiagnostic {
            object: None,
            code: "export.note.fields_written".into(),
            outcome: ExportOutcome::Note,
            message: format!(
                "{written} TEXT/MTEXT field host(s) were written as FIELD/FIELDLIST objects with \
                 their cached display values; field codes are not re-evaluated by the export"
            ),
        });
    }
    written
}
