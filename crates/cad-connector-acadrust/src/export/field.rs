//! Export dynamic text field hosts as `FIELD`/`FIELDLIST` objects.
//!
//! One row in the database's field table becomes one acadrust attach call. The
//! upstream writer then emits the `FIELD`/`FIELDLIST` objects and the host's
//! own field link:
//!
//! * [`FieldHostKind::Entity`] — `set_text_field` on the `TEXT`/`MTEXT` handle
//!   (the host's `ACAD_XDICTIONARY` → `ACAD_FIELD` chain);
//! * [`FieldHostKind::AttributeDefinition`] — `set_text_field` on the `ATTDEF`
//!   handle; the host text is the entity's default value;
//! * [`FieldHostKind::TableCell`] — `set_table_cell_field` on the written
//!   `TABLE`: the addressed cell's content becomes a field content carrying the
//!   container handle, and the table's field list names it;
//! * [`FieldHostKind::Attribute`] — the addressed `ATTRIB` child of the written
//!   `INSERT` gets its own handle (allocated through the document when the
//!   record has none) and `set_text_field` on it.
//!
//! The evaluator, code, format, evaluation option and cached display of every
//! child are written from the row; nothing is re-evaluated during export. A
//! child the model can only name by a code (an unknown evaluator, for example)
//! is still written with its cached display, exactly like a `TEXT`/`MTEXT` row.
//!
//! A row that cannot be represented is reported, never silently dropped or
//! flattened into static text: a row that is not the modeled marker form
//! (`export.field_invalid_row`), a host whose shape changed (the entity is no
//! longer the host kind, the cell or attribute is gone:
//! `export.field_host_not_text`), a host that was not written (paper space, an
//! exploded reference, an unreferenced block: `export.field_host_not_written`),
//! a row whose template and cached fields no longer reconstruct the host text
//! (`export.field_stale`), a child code with referenced-object/field operands
//! (`export.field_referenced_objects_not_modeled`), an MTEXT row on a host that
//! is written as single-line text (`export.field_mtext_mismatch`), or a host
//! record acadrust refuses to attach a field container to
//! (`export.field_host_unsupported`) each get their own `export.field_*`
//! diagnostic and count as dropped; the host keeps its static text.

#![allow(unused_imports, unused_macros)]
use super::{ExportDiagnostic, ExportOutcome, ExportReport};
use acadrust::entities::table::CellValue;
use acadrust::fields::NewField;
use acadrust::types::Handle;
use acadrust::{CadDocument, EntityType};
use cad_db::DrawingDatabase;
use cad_domain::{EntityId, FieldHostKind, FieldRow, ObjectId, SemanticGeometry};
use std::collections::BTreeMap;

fn host_label(entity: EntityId, host: FieldHostKind) -> String {
    match host {
        FieldHostKind::Entity => format!("entity {}", entity.0),
        FieldHostKind::AttributeDefinition => format!("entity {} attribute definition", entity.0),
        FieldHostKind::TableCell { row, column } => {
            format!("entity {} table cell ({row}, {column})", entity.0)
        }
        FieldHostKind::Attribute { index } => format!("entity {} attribute {index}", entity.0),
    }
}

fn host_shape(host: FieldHostKind) -> &'static str {
    match host {
        FieldHostKind::Entity => "a TEXT/MTEXT entity",
        FieldHostKind::AttributeDefinition => "an ATTDEF entity",
        FieldHostKind::TableCell { .. } => "a TABLE entity with that cell",
        FieldHostKind::Attribute { .. } => "an INSERT entity with that attribute",
    }
}

fn drop_field(
    report: &mut ExportReport,
    code: &str,
    entity: EntityId,
    host: FieldHostKind,
    message: String,
) {
    report.counts.dropped += 1;
    report.notes.push(ExportDiagnostic {
        object: Some(ObjectId(entity.0)),
        code: code.to_string(),
        outcome: ExportOutcome::Dropped,
        message: format!(
            "field row for {} was not written: {message}",
            host_label(entity, host)
        ),
    });
}

/// The current text of one row's host location, or `None` when the host entity
/// no longer has that shape (a removed cell/attribute, a changed entity kind).
///
/// This mirrors `cad_db`'s own host-location lookup: the export reconciles and
/// writes exactly the host text the database currently addresses.
fn host_text(database: &DrawingDatabase, entity: EntityId, host: FieldHostKind) -> Option<String> {
    let stored = database.entity(entity)?;
    match host {
        FieldHostKind::Entity => match &stored.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        },
        FieldHostKind::AttributeDefinition => match &stored.geometry {
            SemanticGeometry::AttributeDefinition(definition) => {
                Some(definition.default_value.clone())
            }
            _ => None,
        },
        FieldHostKind::TableCell { row, column } => match &stored.geometry {
            SemanticGeometry::Table(table) => table.cell(row, column).map(|cell| cell.text.clone()),
            _ => None,
        },
        FieldHostKind::Attribute { index } => match &stored.geometry {
            SemanticGeometry::Insert { attributes, .. } => {
                attributes.get(index).map(|value| value.value.clone())
            }
            SemanticGeometry::Compound(parts) => parts.iter().find_map(|part| match part {
                SemanticGeometry::Insert { attributes, .. } => {
                    attributes.get(index).map(|value| value.value.clone())
                }
                _ => None,
            }),
            _ => None,
        },
    }
}

/// Build the child fields of one row from its stored metadata and cached
/// displays (the same shape every host kind writes).
fn children_for(row: &FieldRow) -> Vec<NewField> {
    row.fields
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
        .collect()
}

/// Attach a field container to one concrete `ATTRIB` of a written `INSERT`.
///
/// The attribute is stored inline in `Insert::attributes`; its handle is null
/// until something names it. acadrust's own `attach_attribute_fields` allocates
/// it the same way (through the document's allocator, with the INSERT as
/// owner), so this does too before calling `set_text_field`.
fn attach_attribute_field(
    doc: &mut CadDocument,
    insert: Handle,
    index: usize,
    template: &str,
    children: Vec<NewField>,
) -> bool {
    let mut present = false;
    let mut existing = None;
    if let Some(EntityType::Insert(record)) = doc.get_entity(insert) {
        if let Some(attribute) = record.attributes.get(index) {
            present = true;
            if !attribute.common.handle.is_null() {
                existing = Some(attribute.common.handle);
            }
        }
    }
    if !present {
        return false;
    }
    let attribute_handle = match existing {
        Some(handle) => handle,
        None => {
            let handle = doc.allocate_handle();
            if let Some(EntityType::Insert(record)) = doc.get_entity_mut(insert) {
                if let Some(attribute) = record.attributes.get_mut(index) {
                    attribute.common.handle = handle;
                    attribute.common.owner_handle = insert;
                }
            }
            handle
        }
    };
    doc.set_text_field(attribute_handle, template, children)
        .is_some()
}

/// Attach a field container to one `TABLE` cell content.
///
/// `set_table_cell_field` replaces the cell's contents with a bare field
/// content. The grid export wrote the cell content's text height, style name
/// and format triple from the domain cell; put those back on the field content
/// so a field cell keeps the appearance a static cell writes.
fn attach_table_cell_field(
    doc: &mut CadDocument,
    table: Handle,
    row: usize,
    column: usize,
    template: &str,
    children: Vec<NewField>,
) -> bool {
    let previous = match doc.get_entity(table) {
        Some(EntityType::Table(record)) => record.cell(row, column).and_then(|cell| {
            cell.contents.first().map(|content| {
                (
                    content.text_height,
                    content.text_style_name.clone(),
                    content.format_value_data_type,
                    content.format_value_unit_type,
                    content.value_format.clone(),
                )
            })
        }),
        _ => None,
    };
    if doc
        .set_table_cell_field(table, row, column, template, children)
        .is_none()
    {
        return false;
    }
    if let Some((text_height, style_name, data_type, unit_type, value_format)) = previous {
        if let Some(EntityType::Table(record)) = doc.get_entity_mut(table) {
            if let Some(content) = record
                .cell_mut(row, column)
                .and_then(|cell| cell.contents.first_mut())
            {
                content.text_height = text_height;
                content.text_style_name = style_name;
                content.format_value_data_type = data_type;
                content.format_value_unit_type = unit_type;
                content.value_format = value_format;
            }
        }
    }
    true
}

/// Write every field row whose host was exported. Returns the number of rows
/// written.
pub(crate) fn write_fields(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    handles: &BTreeMap<EntityId, Handle>,
    block_members: &BTreeMap<EntityId, Handle>,
    report: &mut ExportReport,
) -> usize {
    let rows = database.field_rows();
    if rows.is_empty() {
        return 0;
    }
    let mut written = 0usize;
    for ((entity_id, host), row) in &rows {
        let entity_id = *entity_id;
        let host = *host;
        if database.entity(entity_id).is_none() {
            drop_field(
                report,
                "export.field_host_missing",
                entity_id,
                host,
                "the host entity no longer exists".into(),
            );
            continue;
        }
        let Some(text) = host_text(database, entity_id, host) else {
            drop_field(
                report,
                "export.field_host_not_text",
                entity_id,
                host,
                format!("the host entity is no longer {}", host_shape(host)),
            );
            continue;
        };
        let Some(handle) = handles
            .get(&entity_id)
            .or_else(|| block_members.get(&entity_id))
            .copied()
        else {
            drop_field(
                report,
                "export.field_host_not_written",
                entity_id,
                host,
                "the host is not in an exported model-space record or written block definition \
                 (paper-space entities, exploded references and unreferenced blocks are deferred)"
                    .into(),
            );
            continue;
        };
        if host != FieldHostKind::Entity && row.mtext {
            drop_field(
                report,
                "export.field_mtext_mismatch",
                entity_id,
                host,
                "the row flags the host as MTEXT, but an ATTDEF default, TABLE cell or ATTRIB \
                 value is written as single-line text and cannot carry MTEXT escaping; the host \
                 text is written as static text"
                    .into(),
            );
            continue;
        }
        if let Err(reason) = row.validate_structure() {
            drop_field(
                report,
                "export.field_invalid_row",
                entity_id,
                host,
                format!(
                    "the stored row is not a well-formed field template ({reason}); the host \
                     text is written as static text"
                ),
            );
            continue;
        }
        let Some(reconciled) = row.reconcile_with_text(&text) else {
            drop_field(
                report,
                "export.field_stale",
                entity_id,
                host,
                "its template and cached fields no longer reconstruct the host text; the host \
                 text is written as static text"
                    .into(),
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
                entity_id,
                host,
                "a child code references nested fields or objects, and this model stores no \
                 referenced handles; the host text is written as static text"
                    .into(),
            );
            continue;
        }
        let children = children_for(&reconciled);
        let attached = match host {
            FieldHostKind::Entity | FieldHostKind::AttributeDefinition => doc
                .set_text_field(handle, &reconciled.template, children)
                .is_some(),
            FieldHostKind::TableCell { row, column } => {
                attach_table_cell_field(doc, handle, row, column, &reconciled.template, children)
            }
            FieldHostKind::Attribute { index } => {
                attach_attribute_field(doc, handle, index, &reconciled.template, children)
            }
        };
        if !attached {
            drop_field(
                report,
                "export.field_host_unsupported",
                entity_id,
                host,
                "the written host record is not a shape acadrust can attach a field container to, \
                 or the addressed cell/attribute does not exist on it; the host text is written \
                 as static text"
                    .into(),
            );
            continue;
        }
        written += 1;
    }
    if written > 0 {
        report.notes.push(ExportDiagnostic {
            object: None,
            code: "export.note.fields_written".into(),
            outcome: ExportOutcome::Note,
            message: format!(
                "{written} field host(s) (TEXT/MTEXT, ATTDEF default, INSERT attribute value and \
                 TABLE cell) were written as FIELD/FIELDLIST objects with their cached display \
                 values; field codes are not re-evaluated by the export"
            ),
        });
    }
    written
}
