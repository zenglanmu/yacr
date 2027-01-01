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
//! # Nested child fields
//!
//! A direct child that carries nested children (`FieldSpan::children`, an
//! `AcExpr` field's operand fields and their own operands, …) gets a real
//! FIELD child tree: each nested entry is written as a FIELD object owned by
//! its parent and listed in the parent's `child_fields` in `%<\_FldIdx N>%`
//! order, with the row's evaluator, code, format, evaluation option and cached
//! display. The tree is written recursively to the depth the row models
//! (`cad_domain::MAX_FIELD_NESTING_DEPTH` levels, every direct and nested entry
//! counted against `cad_domain::MAX_FIELDS_PER_HOST`), and `UPDATEFIELD` over
//! the re-imported row resolves the nested operands from the modeled children.
//! Evaluator-specific auxiliary FIELD child values (for example a variable
//! name record) are not synthesized for nested entries; acadrust's evaluation
//! reads the code and the child field list, and the nested entry's own cached
//! value/value string is written from the row. A row with no nested children
//! writes exactly what the flat path wrote before: no empty `children` key and
//! no extra FIELD object.
//!
//! The tree is written unchanged from the row; a code that references nested
//! operands the row does not carry is not repaired or flattened. A direct
//! child whose code writes operands inline (`%<\AcVar …>%`) while the row also
//! models nested children is refused, because acadrust would split the inline
//! operands into extra FIELD children beyond the modeled tree.
//!
//! A row that cannot be represented is reported, never silently dropped or
//! flattened into static text: a row that is not the modeled marker form
//! (`export.field_invalid_row`), a host whose shape changed (the entity is no
//! longer the host kind, the cell or attribute is gone:
//! `export.field_host_not_text`), a host that was not written (paper space, an
//! exploded reference, an unreferenced block: `export.field_host_not_written`),
//! a row whose template and cached fields no longer reconstruct the host text
//! (`export.field_stale`), a child code (direct or nested) with
//! referenced-object operands (`export.field_referenced_objects_not_modeled`),
//! a child field using the `_text` container evaluator
//! (`export.field_nested_container_not_modeled`), a child code naming a nested
//! operand the row does not store
//! (`export.field_nested_operand_missing`), inline operands on a direct child
//! that also models nested children (`export.field_nested_inline_operands`), a
//! nested tree over the depth/entry caps or with an empty evaluator/code
//! (`export.field_nested_depth` / `export.field_nested_count` /
//! `export.field_nested_invalid`), an MTEXT row on a host that is written as
//! single-line text (`export.field_mtext_mismatch`), a host record acadrust
//! refuses to attach a field container to (`export.field_host_unsupported`),
//! or a container whose written child list does not match the row
//! (`export.field_nested_attach_failed`) each get their own `export.field_*`
//! diagnostic and count as dropped; the host keeps its static text.

#![allow(unused_imports, unused_macros)]
use super::{ExportDiagnostic, ExportOutcome, ExportReport};
use acadrust::entities::table::CellValue;
use acadrust::fields::NewField;
use acadrust::objects::{Field as StoredField, ObjectType};
use acadrust::types::Handle;
use acadrust::{CadDocument, EntityType};
use cad_db::DrawingDatabase;
use cad_domain::{
    EntityId, FieldChild, FieldHostKind, FieldRow, FieldSpan, ObjectId, SemanticGeometry,
};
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

/// Resolve one field's modeled `%<\_ObjIdx N>%` object references into the
/// FIELD's referenced-object handle list.
///
/// `resolve` maps an imported entity id to the handle the entity was written
/// as. A field whose code names objects but carries no modeled reference keeps
/// the R57 refusal (`export.field_referenced_objects_not_modeled`); a partial
/// or non-contiguous reference list (`export.field_object_ref_gap`), a marker
/// with no entry (`export.field_object_ref_missing`) and a target entity that
/// was not written (`export.field_object_ref_not_written`) are refused by
/// name instead of writing a wrong handle list.
fn object_list_for(
    refs: &[cad_domain::FieldObjectRef],
    code: &str,
    resolve: &dyn Fn(EntityId) -> Option<Handle>,
) -> Result<Vec<Handle>, TreeProblem> {
    let mentions_objects = code.contains("%<\\_ObjIdx");
    let markers = crate::field_eval::object_index_markers(code);
    if refs.is_empty() {
        if !mentions_objects {
            return Ok(Vec::new());
        }
        return Err(TreeProblem {
            code: "export.field_referenced_objects_not_modeled",
            message: "a child code references objects through %<\\_ObjIdx N>%, and this field \
                      row stores no resolved object references; the host text is written as \
                      static text"
                .into(),
        });
    }
    if refs
        .iter()
        .enumerate()
        .any(|(position, reference)| reference.index != position)
    {
        return Err(TreeProblem {
            code: "export.field_object_ref_gap",
            message: "the stored object references do not cover indices 0..n in order, so the \
                      FIELD's referenced-object handle list cannot be rebuilt; the host text is \
                      written as static text"
                .into(),
        });
    }
    if markers.iter().any(|marker| *marker >= refs.len()) {
        return Err(TreeProblem {
            code: "export.field_object_ref_missing",
            message: format!(
                "a child code names %<\\_ObjIdx N>% outside the {} stored object reference(s); \
                 the host text is written as static text",
                refs.len()
            ),
        });
    }
    let mut handles = Vec::with_capacity(refs.len());
    for reference in refs {
        let Some(handle) = resolve(reference.entity) else {
            return Err(TreeProblem {
                code: "export.field_object_ref_not_written",
                message: format!(
                    "the object reference target entity {} was not written to the export \
                     document; the host text is written as static text",
                    reference.entity.0
                ),
            });
        };
        handles.push(handle);
    }
    Ok(handles)
}

/// Build the child fields of one row from its stored metadata and cached
/// displays (the same shape every host kind writes), including each field's
/// referenced-object handle list.
fn children_for(
    row: &FieldRow,
    resolve: &dyn Fn(EntityId) -> Option<Handle>,
) -> Result<Vec<NewField>, TreeProblem> {
    let mut children = Vec::with_capacity(row.fields.len());
    for field in &row.fields {
        let objects = object_list_for(&field.object_refs, &field.code, resolve)?;
        let mut value = CellValue::text(&field.display);
        value.flags = 4;
        value.format = field.format.clone();
        children.push(NewField {
            evaluator: field.evaluator.clone(),
            code: field.code.clone(),
            objects,
            value,
            evaluation_option: field.evaluation_option,
        });
    }
    Ok(children)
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
) -> Option<Handle> {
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
        return None;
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
) -> Option<Handle> {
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
    let container = doc.set_table_cell_field(table, row, column, template, children)?;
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
    Some(container)
}

/// One reason a child-field tree cannot be written faithfully.
struct TreeProblem {
    code: &'static str,
    message: String,
}

/// Classify a nested tree that breaks the row's depth/entry caps (or has an
/// empty evaluator/code) by its own name before the generic row validation
/// would collapse it into `export.field_invalid_row`.
///
/// The traversal mirrors `FieldRow::validate_nested_structure` exactly: a
/// direct child's children are level 1, every direct and nested entry counts
/// against `MAX_FIELDS_PER_HOST`, and a missing children list still checks the
/// level its parent reached. A direct field count over the cap is left to the
/// row validation (the flat path's existing diagnostic).
fn nested_shape_problem(row: &FieldRow) -> Option<TreeProblem> {
    if row.fields.len() > cad_domain::MAX_FIELDS_PER_HOST {
        return None;
    }
    let mut total = row.fields.len();
    for field in &row.fields {
        if field.children.is_empty() {
            continue;
        }
        if let Some(problem) = nested_cap_problem(&field.children, 1, &mut total) {
            return Some(problem);
        }
    }
    None
}

fn nested_cap_problem(
    children: &[FieldChild],
    depth: usize,
    total: &mut usize,
) -> Option<TreeProblem> {
    if depth > cad_domain::MAX_FIELD_NESTING_DEPTH {
        return Some(TreeProblem {
            code: "export.field_nested_depth",
            message: format!(
                "the nested child fields are deeper than the {}-level nesting cap; the host text \
                 is written as static text",
                cad_domain::MAX_FIELD_NESTING_DEPTH
            ),
        });
    }
    for (position, child) in children.iter().enumerate() {
        *total = total.saturating_add(1);
        if *total > cad_domain::MAX_FIELDS_PER_HOST {
            return Some(TreeProblem {
                code: "export.field_nested_count",
                message: format!(
                    "the direct and nested child fields together exceed the {} field-entry cap; \
                     the host text is written as static text",
                    cad_domain::MAX_FIELDS_PER_HOST
                ),
            });
        }
        if child.evaluator.is_empty() || child.code.is_empty() {
            return Some(TreeProblem {
                code: "export.field_nested_invalid",
                message: format!(
                    "nested child {position} at level {depth} has an empty evaluator or code and \
                     cannot be written as a FIELD object; the host text is written as static text"
                ),
            });
        }
        if let Some(problem) = nested_cap_problem(&child.children, depth + 1, total) {
            return Some(problem);
        }
    }
    None
}

/// The first nested-tree shape the FIELD objects cannot carry faithfully:
/// a `_text` container below the host row, a referenced-object operand, a
/// nested operand reference with no modeled child, or inline operands on a
/// direct child that also models nested children.
fn field_tree_problem(
    row: &FieldRow,
    resolve: &dyn Fn(EntityId) -> Option<Handle>,
) -> Option<TreeProblem> {
    for field in &row.fields {
        // A flat direct child keeps the flat path's behaviour (acadrust may
        // split inline operands there); only a child with modeled nested
        // children would collide with the split.
        let inline = if field.children.is_empty() {
            None
        } else {
            inline_operand_marker(&field.code)
        };
        if let Some(marker) = inline {
            return Some(TreeProblem {
                code: "export.field_nested_inline_operands",
                message: format!(
                    "the direct child field writes its nested operands inline ({marker}); \
                     acadrust would split them into FIELD children of its own beyond the \
                     row's modeled nested children, so the host text is written as static \
                     text"
                ),
            });
        }
        if let Some(problem) = entry_problem(
            &field.evaluator,
            &field.code,
            &field.children,
            &field.object_refs,
            resolve,
        ) {
            return Some(problem);
        }
    }
    None
}

fn entry_problem(
    evaluator: &str,
    code: &str,
    children: &[FieldChild],
    object_refs: &[cad_domain::FieldObjectRef],
    resolve: &dyn Fn(EntityId) -> Option<Handle>,
) -> Option<TreeProblem> {
    if evaluator == "_text" {
        return Some(TreeProblem {
            code: "export.field_nested_container_not_modeled",
            message: "a child field uses the `_text` container evaluator, which the field row \
                      does not model below the host container; the host text is written as \
                      static text"
                .into(),
        });
    }
    if let Err(problem) = object_list_for(object_refs, code, resolve) {
        return Some(problem);
    }
    if let Some(marker) = unresolved_operand_marker(code, children.len()) {
        return Some(TreeProblem {
            code: "export.field_nested_operand_missing",
            message: format!(
                "a child code references nested operand {marker}, but the row stores {} nested \
                 child field(s) for that entry; the host text is written as static text",
                children.len()
            ),
        });
    }
    for child in children {
        if let Some(problem) = entry_problem(
            &child.evaluator,
            &child.code,
            &child.children,
            &child.object_refs,
            resolve,
        ) {
            return Some(problem);
        }
    }
    None
}

/// The first `%<\_FldIdx N>%` marker of `code` that does not name one of the
/// `children` modeled nested child fields, as text for the diagnostic; `None`
/// when the code has no nested operand reference or every one resolves.
fn unresolved_operand_marker(code: &str, children: usize) -> Option<String> {
    const KEY: &str = "%<\\_FldIdx";
    let mut rest = code;
    while let Some(at) = rest.find(KEY) {
        let after = &rest[at + KEY.len()..];
        let (inner, next) = match after.find(">%") {
            Some(end) => (after[..end].trim(), &after[end + 2..]),
            None => (after.trim(), ""),
        };
        match inner.parse::<usize>() {
            Ok(index) if index < children => {}
            _ => return Some(format!("%<\\_FldIdx {inner}>%")),
        }
        rest = next;
    }
    None
}

/// The first inline field operand (`%<\AcVar …>%`) of a field code, if any.
/// acadrust splits such an operand into a child FIELD of its own when a direct
/// child is attached through `set_text_field`/`set_table_cell_field`.
fn inline_operand_marker(code: &str) -> Option<String> {
    let mut rest = code;
    while let Some(at) = rest.find("%<") {
        let after = &rest[at + 2..];
        let end = after.find(">%")?;
        let inner = after[..end].trim();
        if inner.starts_with('\\') && !inner.starts_with("\\_") {
            return Some(format!("%<{inner}>%"));
        }
        rest = &after[end + 2..];
    }
    None
}

/// The cached-display value of one nested child FIELD object.
fn nested_value(display: &str, format: &str) -> CellValue {
    let mut value = CellValue::text(display);
    value.flags = 4;
    value.format = format.to_string();
    value
}

/// One nested child as a FIELD object owned by its parent. The evaluator, code,
/// format, evaluation option and cached display/value string come from the
/// row; the state/status fields follow the values acadrust writes for an
/// evaluated child FIELD. Evaluator-specific auxiliary child values are left
/// empty (see the module docs).
fn nested_field_object(
    child: &FieldChild,
    handle: Handle,
    owner: Handle,
    resolve: &dyn Fn(EntityId) -> Option<Handle>,
) -> Result<StoredField, TreeProblem> {
    let referenced_objects = object_list_for(&child.object_refs, &child.code, resolve)?;
    Ok(StoredField {
        handle,
        owner,
        evaluator_id: child.evaluator.clone(),
        code: child.code.clone(),
        format: child.format.clone(),
        evaluation_option: child.evaluation_option,
        referenced_objects,
        state: 59,
        evaluation_status: 2,
        evaluation_error_code: 0,
        value: nested_value(&child.display, &child.format),
        value_string: child.display.clone(),
        value_string_length: child.display.encode_utf16().count() as i32,
        ..StoredField::default()
    })
}

/// Build a FIELD object for every nested entry below `children` (recursively)
/// and append them to `all`; returns the new handles in child-list order. The
/// objects are not installed yet: the caller sets each parent's `child_fields`
/// list and then registers the whole batch with
/// `CadDocument::register_fields` so the FIELDLIST and field index name them.
fn build_nested_objects(
    doc: &mut CadDocument,
    children: &[FieldChild],
    owner: Handle,
    all: &mut Vec<StoredField>,
    resolve: &dyn Fn(EntityId) -> Option<Handle>,
) -> Result<Vec<Handle>, TreeProblem> {
    let mut handles = Vec::with_capacity(children.len());
    for child in children {
        let handle = doc.allocate_handle();
        handles.push(handle);
        let index = all.len();
        all.push(nested_field_object(child, handle, owner, resolve)?);
        if !child.children.is_empty() {
            let nested = build_nested_objects(doc, &child.children, handle, all, resolve)?;
            all[index].child_fields = nested;
        }
    }
    Ok(handles)
}

/// Attach the modeled nested child tree below every direct child that carries
/// one, in the container's `child_fields` order (index `i` is the row's direct
/// field `i`). Returns `false` without changing any FIELD object when the
/// container's FIELD object does not list exactly one child per direct field or
/// a direct child with nested children is not a FIELD object; the caller then
/// removes the container so the host keeps its static text.
fn write_nested_children(
    doc: &mut CadDocument,
    container: Handle,
    fields: &[FieldSpan],
    resolve: &dyn Fn(EntityId) -> Option<Handle>,
) -> Result<bool, TreeProblem> {
    if fields.iter().all(|field| field.children.is_empty()) {
        return Ok(true);
    }
    let direct: Vec<Handle> = match doc.objects.get(&container) {
        Some(ObjectType::Field(stored)) => stored.child_fields.clone(),
        _ => return Ok(false),
    };
    if direct.len() != fields.len() {
        return Ok(false);
    }
    for (handle, field) in direct.iter().zip(fields) {
        if !field.children.is_empty()
            && !matches!(doc.objects.get(handle), Some(ObjectType::Field(_)))
        {
            return Ok(false);
        }
    }
    let mut all: Vec<StoredField> = Vec::new();
    let mut parent_children: Vec<(Handle, Vec<Handle>)> = Vec::new();
    for (handle, field) in direct.iter().zip(fields) {
        if field.children.is_empty() {
            continue;
        }
        let nested = build_nested_objects(doc, &field.children, *handle, &mut all, resolve)?;
        parent_children.push((*handle, nested));
    }
    for (parent, children) in parent_children {
        if let Some(ObjectType::Field(stored)) = doc.objects.get_mut(&parent) {
            stored.child_fields = children;
        }
    }
    doc.register_fields(all);
    Ok(true)
}

/// Remove a field container whose nested tree could not be written, so the
/// host keeps only the static text the export already wrote.
fn remove_attached_field(doc: &mut CadDocument, host: FieldHostKind, handle: Handle) {
    match host {
        FieldHostKind::Entity | FieldHostKind::AttributeDefinition => {
            doc.remove_text_field(handle);
        }
        FieldHostKind::TableCell { row, column } => {
            doc.remove_table_cell_field(handle, row, column);
        }
        FieldHostKind::Attribute { index } => {
            let attribute = match doc.get_entity(handle) {
                Some(EntityType::Insert(record)) => record
                    .attributes
                    .get(index)
                    .map(|attribute| attribute.common.handle)
                    .filter(|attribute| !attribute.is_null()),
                _ => None,
            };
            if let Some(attribute) = attribute {
                doc.remove_text_field(attribute);
            }
        }
    }
}

/// Number of nested child entries (all levels) in one list.
fn nested_entry_count(children: &[FieldChild]) -> usize {
    children
        .iter()
        .map(|child| 1 + nested_entry_count(&child.children))
        .sum()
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
    let mut nested_written = 0usize;
    // An object-reference target resolves to the handle its entity was
    // written as: a model-space record or a written block member.
    let resolve = |entity: EntityId| {
        handles
            .get(&entity)
            .or_else(|| block_members.get(&entity))
            .copied()
    };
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
        if let Some(problem) = nested_shape_problem(row) {
            drop_field(report, problem.code, entity_id, host, problem.message);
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
        if let Some(problem) = field_tree_problem(&reconciled, &resolve) {
            drop_field(report, problem.code, entity_id, host, problem.message);
            continue;
        }
        let children = match children_for(&reconciled, &resolve) {
            Ok(children) => children,
            Err(problem) => {
                drop_field(report, problem.code, entity_id, host, problem.message);
                continue;
            }
        };
        let attached = match host {
            FieldHostKind::Entity | FieldHostKind::AttributeDefinition => {
                doc.set_text_field(handle, &reconciled.template, children)
            }
            FieldHostKind::TableCell { row, column } => {
                attach_table_cell_field(doc, handle, row, column, &reconciled.template, children)
            }
            FieldHostKind::Attribute { index } => {
                attach_attribute_field(doc, handle, index, &reconciled.template, children)
            }
        };
        let Some(container) = attached else {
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
        };
        match write_nested_children(doc, container, &reconciled.fields, &resolve) {
            Ok(true) => {}
            Ok(false) => {
                remove_attached_field(doc, host, handle);
                drop_field(
                    report,
                    "export.field_nested_attach_failed",
                    entity_id,
                    host,
                    "the written host FIELD object does not carry the child list the row \
                     describes (acadrust built a different tree); the host text is written as \
                     static text"
                        .into(),
                );
                continue;
            }
            Err(problem) => {
                remove_attached_field(doc, host, handle);
                drop_field(report, problem.code, entity_id, host, problem.message);
                continue;
            }
        }
        nested_written += reconciled
            .fields
            .iter()
            .map(|field| nested_entry_count(&field.children))
            .sum::<usize>();
        written += 1;
    }
    if written > 0 {
        let nested_note = if nested_written > 0 {
            format!(
                "; {nested_written} nested child field(s) were written into the FIELD child lists \
                 with their evaluator, code, format, evaluation option and cached display"
            )
        } else {
            String::new()
        };
        report.notes.push(ExportDiagnostic {
            object: None,
            code: "export.note.fields_written".into(),
            outcome: ExportOutcome::Note,
            message: format!(
                "{written} field host(s) (TEXT/MTEXT, ATTDEF default, INSERT attribute value and \
                 TABLE cell) were written as FIELD/FIELDLIST objects with their cached display \
                 values; field codes are not re-evaluated by the export{nested_note}"
            ),
        });
    }
    written
}
