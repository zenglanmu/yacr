//! `UPDATEFIELD`: evaluate the selected field hosts on demand.
//!
//! One command re-evaluates every selected field host in a single drawing
//! transaction (one revision / one undo step). The hosts are:
//!
//! * a `TEXT`/`MTEXT` entity whose body carries a modeled field row;
//! * an `ATTDEF` entity whose default value carries a modeled field row;
//! * a `TABLE` entity whose cell field rows name one or more cells (each cell
//!   text is rewritten through `TableGeometry::with_cell_texts`);
//! * an `INSERT` entity whose attribute field rows name concrete ATTRIB values
//!   (each value is rewritten in place; an array insert's shared attribute list
//!   is updated on every instance cell).
//!
//! Only the supported acadrust subset is evaluated — `AcVar Date` (the host
//! clock) and the document-summary properties `Title`/`Author`/`Subject`/
//! `Keywords`/`Comments` plus `CustomDP.<name>` — and the `AnnotationScale`
//! addition: `\AcVar AnnotationScale` reads the drawing's active annotation
//! scale (`CANNOSCALE`), because a field row carries no layout-viewport link. A
//! viewport `\AcObjProp ...AnnotationScale` field is therefore reported as
//! `updatefield.not_evaluated` and keeps its cached text instead of borrowing
//! the document scale. The `AcExpr` numeric formula subset is added on the same
//! shared path: arithmetic, `pi`, `abs`/`sqrt`/`round`, nested operands
//! (`%<\_FldIdx N>%` resolves the row's flat child slot, or the formula's
//! modeled nested children when present) and — for a TABLE
//! cell formula only — A1-style cell references/ranges with `sum`,
//! `average`/`mean`, `count`, `min`, `max`, `product`. An `AcExpr` field with
//! modeled nested children (its own operand fields, `.ymodel` minor 125)
//! resolves `%<\_FldIdx N>%` against those children, evaluated recursively
//! through the same bounded path (8 levels), instead of the row's flat slots;
//! the nested cached displays are refreshed beside the formula's own display.
//! The bounded `AcDiesel` macro subset is evaluated on the same shared path
//! (see the connector's `diesel` module): arithmetic/comparison/logic,
//! `if`/`nth`/`index`, `getvar` over the document metadata (`Title`/`Author`/
//! `Subject`/`Keywords`/`Comments`/`CustomDP.<name>`), the supplied clock
//! (`date`/`cdate`), the drawing's annotation scale (`cannoscale`) and the
//! date formatting/string macros; a variable this context has no source for
//! (for example `ctab`) is `updatefield.not_evaluated`, a malformed expression
//! or an explicit bound is `updatefield.unsupported`. Both keep the cache.
//! All of it goes through
//! [`cad_connector_acadrust::field_eval`]. A host with an unsupported evaluator
//! or a malformed/unsupported formula keeps its cached display text and gets a
//! stable `updatefield.unsupported` diagnostic; a formula whose source is
//! absent (no host table, missing child, circular cell reference) gets
//! `updatefield.not_evaluated` and also keeps its cache. Nothing is rewritten
//! to `####`.
//!
//! A host's child values are evaluated in the FIELD child-list order the
//! connector imported (`FieldRow::fields`); the template's inline
//! `%<\_FldIdx N>%` markers are then substituted by `FieldRow::with_values` in
//! that same order, so an out-of-handle-order FIELD list keeps its template
//! order.
//!
//! Automatic field update (`FIELDEVAL`) and field display shading
//! (`FIELDDISPLAY`) are NOT modeled: this command runs only when the user
//! invokes `UPDATEFIELD`. A table-cell formula (`AcExpr` over cell references)
//! is recomputed in dependency order within this one command: a referenced
//! formula cell contributes its full-precision result, a plain numeric cell its
//! parsed number (see the `formula` helper). A circular or unresolvable reference keeps
//! every affected cell's cached text and is reported
//! `updatefield.not_evaluated`. Cross-table `table(%<\_ObjIdx n>%)` references
//! are supported through the field's resolved `object_refs` (target TABLE
//! entities) and the drawing-wide table engine below: the target table's plain
//! numeric cells and its formula cells are read recursively through the same
//! bounded evaluator (with a per-`(table, row, column)` cycle guard), in a
//! TEXT/MTEXT/ATTDEF/ATTRIB/TABLE-cell row or a nested operand field; a
//! missing/non-TABLE/out-of-grid target or an absent object reference is
//! `updatefield.not_evaluated` and keeps the cache. The table has no separate
//! refresh entry point: the recomputation happens in this same single
//! transaction.
//!
//! Undo restores the entity rows through the ordinary drawing patches. The
//! field rows stay as the host metadata (template + field definitions); a stale
//! cached display is re-derived from the restored host text by
//! [`cad_domain::FieldRow::reconcile_with_text`] on the next update/save, so an
//! undo cannot leave a saved archive whose spans disagree with its text.

use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_reports_ext::diagnostic;
use cad_connector_acadrust::field_eval::{
    evaluate_field_child_tree, evaluate_field_code_with_context, julian_from_unix_seconds,
    AcExprCell, AcExprContext, AcExprTableSource, FieldEvalOutcome, FieldEvalSource,
};
use cad_db::{DbEntity, DrawingDatabase, TableKind};
use cad_domain::{AttributeValue, FieldChild, FieldHostKind, FieldRow, SemanticGeometry};
use cad_history::{drawing_patch, DrawingUndoRecord};
use std::collections::BTreeMap;

#[path = "app_update_field_formula.rs"]
mod formula;

struct UpdatePlan {
    before: DbEntity,
    after: DbEntity,
    rows: Vec<FieldRow>,
}

enum RowEval {
    Updated(String, FieldRow),
    Unchanged,
    Unsupported(String, String),
    NotEvaluated(String, String),
    Stale(String),
}

fn host_label(id: EntityId, host: FieldHostKind) -> String {
    match host {
        FieldHostKind::Entity => format!("entity {}", id.0),
        FieldHostKind::AttributeDefinition => format!("entity {} attribute definition", id.0),
        FieldHostKind::TableCell { row, column } => {
            format!("entity {} cell ({row}, {column})", id.0)
        }
        FieldHostKind::Attribute { index } => format!("entity {} attribute {index}", id.0),
    }
}

fn replace_text(entity: &DbEntity, text: String) -> CadResult<DbEntity> {
    let SemanticGeometry::Text {
        position,
        style,
        height,
        rotation,
        font,
        h_align,
        v_align,
        wrap_width,
        width_factor,
        line_spacing,
        mirrored,
        ..
    } = &entity.geometry
    else {
        return Err(CadError::Invariant(
            "UPDATEFIELD plan was built from a non-text entity".into(),
        ));
    };
    let mut after = entity.clone();
    after.geometry = SemanticGeometry::Text {
        text,
        position: *position,
        style: *style,
        height: *height,
        rotation: *rotation,
        font: font.clone(),
        h_align: *h_align,
        v_align: *v_align,
        wrap_width: *wrap_width,
        width_factor: *width_factor,
        line_spacing: *line_spacing,
        mirrored: *mirrored,
    };
    Ok(after)
}

fn replace_attribute_definition_value(entity: &DbEntity, text: String) -> CadResult<DbEntity> {
    let mut after = entity.clone();
    let SemanticGeometry::AttributeDefinition(definition) = &mut after.geometry else {
        return Err(CadError::Invariant(
            "UPDATEFIELD plan was built from a non-ATTDEF entity".into(),
        ));
    };
    definition.default_value = text;
    Ok(after)
}

fn replace_table_cell_texts(
    entity: &DbEntity,
    changes: Vec<(usize, usize, String)>,
) -> CadResult<DbEntity> {
    let SemanticGeometry::Table(table) = &entity.geometry else {
        return Err(CadError::Invariant(
            "UPDATEFIELD plan was built from a non-TABLE entity".into(),
        ));
    };
    let updated = table.with_cell_texts(changes)?;
    let mut after = entity.clone();
    after.geometry = SemanticGeometry::Table(Box::new(updated));
    Ok(after)
}

fn first_insert_attributes(entity: &DbEntity) -> Option<&Vec<AttributeValue>> {
    match &entity.geometry {
        SemanticGeometry::Insert { attributes, .. } => Some(attributes),
        SemanticGeometry::Compound(parts) => parts.iter().find_map(|part| match part {
            SemanticGeometry::Insert { attributes, .. } => Some(attributes),
            _ => None,
        }),
        _ => None,
    }
}

fn apply_attribute_values(
    attributes: &mut [AttributeValue],
    changes: &[(usize, String)],
) -> CadResult<()> {
    for (index, text) in changes {
        let Some(attribute) = attributes.get_mut(*index) else {
            return Err(CadError::Invariant(
                "UPDATEFIELD attribute plan named an attribute that does not exist".into(),
            ));
        };
        attribute.value = text.clone();
    }
    Ok(())
}

fn replace_attribute_value_texts(
    entity: &DbEntity,
    changes: &[(usize, String)],
) -> CadResult<DbEntity> {
    let mut after = entity.clone();
    match &mut after.geometry {
        SemanticGeometry::Insert { attributes, .. } => apply_attribute_values(attributes, changes)?,
        SemanticGeometry::Compound(parts) => {
            let mut applied = false;
            for part in parts {
                if let SemanticGeometry::Insert { attributes, .. } = part {
                    apply_attribute_values(attributes, changes)?;
                    applied = true;
                }
            }
            if !applied {
                return Err(CadError::Invariant(
                    "UPDATEFIELD plan was built from a compound entity with no INSERT".into(),
                ));
            }
        }
        _ => {
            return Err(CadError::Invariant(
                "UPDATEFIELD plan was built from a non-INSERT entity".into(),
            ))
        }
    }
    Ok(after)
}

fn current_julian() -> f64 {
    let seconds = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0);
    julian_from_unix_seconds(seconds)
}

/// Evaluate one child field of `row` by index, memoizing the outcome and
/// guarding against a cycle between the row's child fields. An `AcExpr` field
/// receives its own modeled nested child fields (`FieldSpan::children`,
/// evaluated recursively by the connector) when it has any, else the row's
/// other children's evaluated display values (the flat pre-125 `FieldRow`
/// shape); a `TABLE` host also supplies the table's cell resolver.
fn evaluate_field_at(
    index: usize,
    row: &FieldRow,
    metadata: &cad_db::DocumentMetadata,
    now_julian: f64,
    source: &FieldEvalSource<'_>,
    engine: &formula::TableFormulas<'_, '_>,
    host_table: Option<EntityId>,
    outcomes: &mut [Option<FieldEvalOutcome>],
    visiting: &mut [bool],
) -> FieldEvalOutcome {
    if let Some(done) = outcomes.get(index).and_then(Option::as_ref) {
        return done.clone();
    }
    if visiting.get(index).copied().unwrap_or(false) {
        return FieldEvalOutcome::NotEvaluated(format!(
            "field {index} takes part in a circular reference between the row's child fields"
        ));
    }
    if let Some(flag) = visiting.get_mut(index) {
        *flag = true;
    }
    let field = &row.fields[index];
    let outcome = if field.evaluator.starts_with("AcExpr") {
        let resolver = host_table.map(|table| {
            move |column: usize, row_index: usize| engine.cell_value(table, column, row_index)
        });
        let cell = resolver
            .as_ref()
            .map(|f| f as &dyn Fn(usize, usize) -> AcExprCell);
        if !field.children.is_empty() {
            // The formula's own modeled nested child fields (an `AcExpr`
            // field's operand fields) replace the row's flat slots: the
            // connector evaluates them recursively, bounded to 8 levels.
            let context = AcExprContext {
                children: &[],
                self_index: None,
                in_table: host_table.is_some(),
                cell,
                nested: &field.children,
                object_refs: &field.object_refs,
                tables: Some(engine as &dyn AcExprTableSource),
            };
            evaluate_field_code_with_context(&field.code, metadata, now_julian, source, &context)
        } else {
            // A pre-125 flat row: `%<\_FldIdx N>%` names the row's other
            // children, and the formula's own slot is unresolved (never
            // recursive).
            let mut children: Vec<Option<String>> = Vec::with_capacity(row.fields.len());
            for other in 0..row.fields.len() {
                if other == index {
                    children.push(None);
                    continue;
                }
                let value = evaluate_field_at(
                    other, row, metadata, now_julian, source, engine, host_table, outcomes,
                    visiting,
                );
                children.push(match value {
                    FieldEvalOutcome::Evaluated(text) => Some(text),
                    _ => None,
                });
            }
            let context = AcExprContext {
                children: &children,
                self_index: Some(index),
                in_table: host_table.is_some(),
                cell,
                nested: &[],
                object_refs: &field.object_refs,
                tables: Some(engine as &dyn AcExprTableSource),
            };
            evaluate_field_code_with_context(&field.code, metadata, now_julian, source, &context)
        }
    } else {
        evaluate_field_code_with_context(
            &field.code,
            metadata,
            now_julian,
            source,
            &AcExprContext::empty(),
        )
    };
    if let Some(flag) = visiting.get_mut(index) {
        *flag = false;
    }
    if let Some(slot) = outcomes.get_mut(index) {
        *slot = Some(outcome.clone());
    }
    outcome
}

fn evaluate_row(
    row: &FieldRow,
    current_text: &str,
    metadata: &cad_db::DocumentMetadata,
    now_julian: f64,
    source: &FieldEvalSource<'_>,
    engine: &formula::TableFormulas<'_, '_>,
    host_table: Option<EntityId>,
) -> RowEval {
    let Some(row) = row.reconcile_with_text(current_text) else {
        return RowEval::Stale(
            "no longer matches its field template; the cached text is kept and no field is \
             evaluated"
                .into(),
        );
    };
    let count = row.fields.len();
    let mut outcomes: Vec<Option<FieldEvalOutcome>> = vec![None; count];
    let mut visiting = vec![false; count];
    let mut values: Vec<String> = Vec::with_capacity(count);
    let mut nested_children: Vec<Vec<FieldChild>> = row
        .fields
        .iter()
        .map(|field| field.children.clone())
        .collect();
    for (index, field) in row.fields.iter().enumerate() {
        match evaluate_field_at(
            index,
            &row,
            metadata,
            now_julian,
            source,
            engine,
            host_table,
            &mut outcomes,
            &mut visiting,
        ) {
            FieldEvalOutcome::Evaluated(value) => {
                if !field.children.is_empty() {
                    // Refresh the cached displays of the formula's nested
                    // operands (the same bounded evaluation the formula used),
                    // so the row persisted beside the new text carries current
                    // child caches. A failed operand keeps its imported cache.
                    let resolver = host_table.map(|table| {
                        move |column: usize, row_index: usize| {
                            engine.cell_value(table, column, row_index)
                        }
                    });
                    let cell = resolver
                        .as_ref()
                        .map(|f| f as &dyn Fn(usize, usize) -> AcExprCell);
                    nested_children[index] = field
                        .children
                        .iter()
                        .map(|child| {
                            evaluate_field_child_tree(
                                child,
                                metadata,
                                now_julian,
                                source,
                                host_table.is_some(),
                                cell,
                                Some(engine as &dyn AcExprTableSource),
                                1,
                            )
                            .0
                        })
                        .collect();
                }
                values.push(value);
            }
            FieldEvalOutcome::Unsupported(reason) => {
                return RowEval::Unsupported(field.evaluator.clone(), reason)
            }
            FieldEvalOutcome::NotEvaluated(reason) => {
                return RowEval::NotEvaluated(field.evaluator.clone(), reason)
            }
        }
    }
    let Some((new_text, new_row)) = row.with_values_and_children(&values, &nested_children) else {
        return RowEval::Stale(
            "field template cannot be rebuilt from the evaluated values; the cached display text \
             is kept"
                .into(),
        );
    };
    if new_text == current_text {
        RowEval::Unchanged
    } else {
        RowEval::Updated(new_text, new_row)
    }
}

fn report_row_outcome(
    diagnostics: &mut Vec<Diagnostic>,
    id: EntityId,
    host: FieldHostKind,
    outcome: RowEval,
) -> Option<(String, FieldRow)> {
    let label = host_label(id, host);
    match outcome {
        RowEval::Updated(text, row) => Some((text, row)),
        RowEval::Unchanged => None,
        RowEval::Unsupported(evaluator, reason) => {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "updatefield.unsupported".into(),
                message: format!(
                    "{label} field evaluator '{evaluator}' is outside the supported AcVar \
                     Date/Document-summary/AnnotationScale, bounded AcExpr numeric-formula and \
                     bounded AcDiesel macro subsets, or its formula/expression is malformed; \
                     the cached display text is kept: {reason}"
                ),
            });
            None
        }
        RowEval::NotEvaluated(evaluator, reason) => {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "updatefield.not_evaluated".into(),
                message: format!(
                    "{label} field evaluator '{evaluator}' is supported but needs a value source \
                     this document context does not provide (for example a host table, a child \
                     field, a non-circular cell reference or a DIESEL getvar variable with no \
                     document source); the cached display text is kept: {reason}"
                ),
            });
            None
        }
        RowEval::Stale(reason) => {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "updatefield.stale".into(),
                message: format!("{label} {reason}"),
            });
            None
        }
    }
}

pub(crate) fn update_fields(
    app: &mut Application,
    session: &SessionState,
    command: &Command,
) -> CadResult<CommandOutcome> {
    if !matches!(command.payload, CommandPayload::None) {
        return Err(CadError::InvalidInput(
            "updatefield.payload: UPDATEFIELD takes no payload; the current selection is its \
             input"
                .into(),
        ));
    }
    if session.app_mode() == AppMode::Viewer {
        return Err(CadError::PermissionDenied);
    }
    let document_id = command.document;
    let drawing: Arc<DrawingDatabase> = app
        .workspace
        .documents
        .get(&document_id)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
        .drawing
        .clone();

    if session.selection.refs().is_empty() {
        return Err(CadError::InvalidInput(
            "updatefield.selection: the current selection is empty; select field hosts \
             (TEXT/MTEXT/ATTDEF/TABLE/INSERT) first"
                .into(),
        ));
    }
    let mut ids: Vec<EntityId> = Vec::new();
    for reference in session.selection.refs() {
        if reference.document != document_id {
            return Err(CadError::InvalidInput(
                "updatefield.not_addressable: the selection contains an entity from another \
                 document"
                    .into(),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(CadError::Unsupported(
                "updatefield.not_addressable: block-instance members and sub-element references \
                 cannot be updated"
                    .into(),
            ));
        }
        if !ids.contains(&reference.entity) {
            ids.push(reference.entity);
        }
    }

    let metadata = drawing.document_metadata().clone();
    // A field row carries field codes, not the parsed viewport XRecord/Scale
    // link, so only the document's active annotation scale (`CANNOSCALE`) is a
    // real source here; a viewport annotation-scale property stays
    // `NotEvaluated` rather than guessing the document value.
    let annotation_scale = drawing.annotation_scale_name().map(str::to_owned);
    let source = FieldEvalSource {
        viewport_annotation_scale: None,
        document_annotation_scale: annotation_scale.as_deref(),
    };
    let now_julian = current_julian();
    // One drawing-wide table engine per run: it resolves a host table's own
    // formula cells and any cross-table `table(%<\_ObjIdx n>%)` operand, with
    // one memo and one (table, row, column) visiting set shared by all hosts.
    let engine = formula::TableFormulas::new(drawing.as_ref(), &metadata, now_julian, &source);
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut field_hosts = 0usize;
    let mut plans: Vec<UpdatePlan> = Vec::new();
    for id in &ids {
        let Some(entity) = drawing.entity(*id) else {
            continue;
        };
        match &entity.geometry {
            SemanticGeometry::Text { text, .. } => {
                let Some(row) = drawing.field_row(*id) else {
                    continue;
                };
                field_hosts += 1;
                let host = row.host;
                let outcome =
                    evaluate_row(row, text, &metadata, now_julian, &source, &engine, None);
                if let Some((new_text, new_row)) =
                    report_row_outcome(&mut diagnostics, *id, host, outcome)
                {
                    let after = replace_text(entity, new_text)?;
                    plans.push(UpdatePlan {
                        before: entity.clone(),
                        after,
                        rows: vec![new_row],
                    });
                }
            }
            SemanticGeometry::AttributeDefinition(definition) => {
                let Some(row) = drawing.field_row_at(*id, FieldHostKind::AttributeDefinition)
                else {
                    continue;
                };
                field_hosts += 1;
                let host = row.host;
                let outcome = evaluate_row(
                    row,
                    &definition.default_value,
                    &metadata,
                    now_julian,
                    &source,
                    &engine,
                    None,
                );
                if let Some((new_text, new_row)) =
                    report_row_outcome(&mut diagnostics, *id, host, outcome)
                {
                    let after = replace_attribute_definition_value(entity, new_text)?;
                    plans.push(UpdatePlan {
                        before: entity.clone(),
                        after,
                        rows: vec![new_row],
                    });
                }
            }
            SemanticGeometry::Table(table) => {
                let rows = drawing.table_cell_field_rows(*id);
                if rows.is_empty() {
                    continue;
                }
                field_hosts += 1;
                let mut cell_rows: BTreeMap<(usize, usize), FieldRow> = BTreeMap::new();
                for (position, row) in rows {
                    cell_rows.insert(position, row);
                }
                let mut changes: Vec<(usize, usize, String)> = Vec::new();
                let mut new_rows: Vec<FieldRow> = Vec::new();
                for (&(row_index, column_index), row) in &cell_rows {
                    let Some(cell) = table.cell(row_index, column_index) else {
                        continue;
                    };
                    let host = row.host;
                    let outcome = evaluate_row(
                        row,
                        &cell.text,
                        &metadata,
                        now_julian,
                        &source,
                        &engine,
                        Some(*id),
                    );
                    if let Some((new_text, new_row)) =
                        report_row_outcome(&mut diagnostics, *id, host, outcome)
                    {
                        changes.push((row_index, column_index, new_text));
                        new_rows.push(new_row);
                    }
                }
                if !changes.is_empty() {
                    let after = replace_table_cell_texts(entity, changes)?;
                    plans.push(UpdatePlan {
                        before: entity.clone(),
                        after,
                        rows: new_rows,
                    });
                }
            }
            SemanticGeometry::Insert { .. } | SemanticGeometry::Compound(_) => {
                let rows = drawing.insert_attribute_field_rows(*id);
                if rows.is_empty() {
                    continue;
                }
                let Some(attributes) = first_insert_attributes(entity) else {
                    continue;
                };
                field_hosts += 1;
                let mut changes: Vec<(usize, String)> = Vec::new();
                let mut new_rows: Vec<FieldRow> = Vec::new();
                for (index, row) in rows {
                    let Some(attribute) = attributes.get(index) else {
                        continue;
                    };
                    let host = row.host;
                    let outcome = evaluate_row(
                        &row,
                        &attribute.value,
                        &metadata,
                        now_julian,
                        &source,
                        &engine,
                        None,
                    );
                    if let Some((new_text, new_row)) =
                        report_row_outcome(&mut diagnostics, *id, host, outcome)
                    {
                        changes.push((index, new_text));
                        new_rows.push(new_row);
                    }
                }
                if !changes.is_empty() {
                    let after = replace_attribute_value_texts(entity, &changes)?;
                    plans.push(UpdatePlan {
                        before: entity.clone(),
                        after,
                        rows: new_rows,
                    });
                }
            }
            _ => continue,
        }
    }

    if field_hosts == 0 {
        return Err(CadError::InvalidInput(
            "updatefield.no_fields: no selected entity carries a modeled field \
             (TEXT/MTEXT/ATTDEF/TABLE cell/INSERT attribute); fields are imported by DXF/DWG \
             import and updated manually, not created here"
                .into(),
        ));
    }
    if plans.is_empty() {
        diagnostics.push(diagnostic(
            "updatefield.unchanged",
            format!(
                "no field text changed; {field_hosts} selected field host(s) kept their cached \
                 text"
            ),
        ));
        return Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        });
    }

    let mut candidate = drawing.as_ref().clone();
    let transaction = next_transaction_id();
    let mut change_set = {
        let mut staged = candidate.begin_drawing_transaction("update fields", transaction)?;
        for plan in &plans {
            staged.update_entity(plan.after.clone())?;
        }
        staged.commit()?
    };
    let mut patches = Vec::with_capacity(plans.len());
    let mut objects = Vec::with_capacity(plans.len());
    for plan in plans {
        let id = plan.before.id;
        let after = candidate.entity(id).cloned().ok_or_else(|| {
            CadError::Invariant("updated field host vanished after commit".into())
        })?;
        patches.push(drawing_patch(id, Some(plan.before), Some(after)));
        for row in plan.rows {
            candidate.set_field_row(row);
        }
        objects.push(ObjectId(id.0));
    }
    // The field rows themselves changed (cached displays and spans), so the
    // Fields table is part of the committed change scope beside the entity
    // shards.
    change_set.scope.table(TableKind::Fields);
    let updated = objects.len();
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord {
            transaction: change_set.transaction,
            label: "update fields".into(),
            patches,
            block_patches: Vec::new(),
            layer_patches: Vec::new(),
            style_patches: Vec::new(),
            dim_style_patches: Vec::new(),
            mleader_style_patches: Vec::new(),
            layout_patches: Vec::new(),
            merge_key: None,
        },
    )?;
    diagnostics.push(diagnostic(
        "drawing.updatefield",
        format!(
            "UPDATEFIELD: re-evaluated {updated} field host(s) in one transaction; unsupported \
             evaluators kept their cached text"
        ),
    ));
    Ok(CommandOutcome {
        objects,
        changes: Some(Arc::new(change_set)),
        diagnostics,
        measurement: None,
        point_report: None,
    })
}
