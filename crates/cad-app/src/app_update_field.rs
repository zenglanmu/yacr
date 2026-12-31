//! `UPDATEFIELD`: evaluate the selected TEXT/MTEXT field hosts on demand.
//!
//! One command re-evaluates every selected field-bearing TEXT/MTEXT host in a
//! single drawing transaction (one revision / one undo step). Only the
//! supported acadrust subset is evaluated — `AcVar Date` (the host clock) and
//! the document-summary properties `Title`/`Author`/`Subject`/`Keywords`/
//! `Comments` plus `CustomDP.<name>` — and the `AnnotationScale` addition:
//! `\AcVar AnnotationScale` reads the drawing's active annotation scale
//! (`CANNOSCALE`), because a field row carries no layout-viewport link. A
//! viewport `\AcObjProp ...AnnotationScale` field is therefore reported as
//! `updatefield.not_evaluated` and keeps its cached text instead of borrowing
//! the document scale. All of it goes through
//! [`cad_connector_acadrust::field_eval`]. A host with an unsupported evaluator
//! keeps its cached display text and gets a stable `updatefield.unsupported`
//! diagnostic; nothing is rewritten to `####`.
//!
//! A host's child values are evaluated in the FIELD child-list order the
//! connector imported (`FieldRow::fields`); the template's inline
//! `%<\_FldIdx N>%` markers are then substituted by `FieldRow::with_values` in
//! that same order, so an out-of-handle-order FIELD list keeps its template
//! order.
//!
//! Automatic field update (`FIELDEVAL`) and field display shading
//! (`FIELDDISPLAY`) are NOT modeled: this command runs only when the user
//! invokes `UPDATEFIELD`. `FIELD` creation lives in `crate::app_field` and
//! writes the same supported subset.
//!
//! Undo restores the entity rows through the ordinary drawing patches. The
//! field row stays as the host metadata (template + field definitions); a stale
//! cached display is re-derived from the restored text by
//! [`cad_domain::FieldRow::reconcile_with_text`] on the next update/save, so an
//! undo cannot leave a saved archive whose spans disagree with its text.

use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_reports_ext::diagnostic;
use cad_connector_acadrust::field_eval::{
    evaluate_field_code_with_source, julian_from_unix_seconds, FieldEvalOutcome, FieldEvalSource,
};
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::FieldRow;
use cad_history::{drawing_patch, DrawingUndoRecord};

struct UpdatePlan {
    before: DbEntity,
    after: DbEntity,
    row: FieldRow,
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

fn current_julian() -> f64 {
    let seconds = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0);
    julian_from_unix_seconds(seconds)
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
            "updatefield.selection: the current selection is empty; select TEXT/MTEXT field \
             hosts first"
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
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut field_hosts = 0usize;
    let mut plans: Vec<UpdatePlan> = Vec::new();
    for id in &ids {
        let Some(entity) = drawing.entity(*id) else {
            continue;
        };
        let SemanticGeometry::Text { text, .. } = &entity.geometry else {
            continue;
        };
        let Some(row) = drawing.field_row(*id) else {
            continue;
        };
        field_hosts += 1;
        let Some(row) = row.reconcile_with_text(text.as_str()) else {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "updatefield.stale".into(),
                message: format!(
                    "entity {} no longer matches its field template; the cached text is kept and \
                     no field is evaluated",
                    id.0
                ),
            });
            continue;
        };
        let mut values: Vec<String> = Vec::with_capacity(row.fields.len());
        let mut unsupported: Option<(String, String)> = None;
        let mut not_evaluated: Option<(String, String)> = None;
        for field in &row.fields {
            match evaluate_field_code_with_source(&field.code, &metadata, now_julian, &source) {
                FieldEvalOutcome::Evaluated(value) => values.push(value),
                FieldEvalOutcome::Unsupported(reason) => {
                    unsupported = Some((field.evaluator.clone(), reason));
                    break;
                }
                FieldEvalOutcome::NotEvaluated(reason) => {
                    not_evaluated = Some((field.evaluator.clone(), reason));
                    break;
                }
            }
        }
        if let Some((evaluator, reason)) = unsupported {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "updatefield.unsupported".into(),
                message: format!(
                    "entity {} field evaluator '{evaluator}' is outside the supported \
                     AcVar Date/Document-summary/AnnotationScale subset; the cached display \
                     text is kept: {reason}",
                    id.0
                ),
            });
            continue;
        }
        if let Some((evaluator, reason)) = not_evaluated {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "updatefield.not_evaluated".into(),
                message: format!(
                    "entity {} field evaluator '{evaluator}' is supported but has no value \
                     source in this document context; the cached display text is kept: {reason}",
                    id.0
                ),
            });
            continue;
        }
        let Some((new_text, new_row)) = row.with_values(&values) else {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "updatefield.stale".into(),
                message: format!(
                    "entity {} field template cannot be rebuilt from the evaluated values; the \
                     cached display text is kept",
                    id.0
                ),
            });
            continue;
        };
        if new_text == *text {
            continue;
        }
        let after = replace_text(entity, new_text)?;
        plans.push(UpdatePlan {
            before: entity.clone(),
            after,
            row: new_row,
        });
    }

    if field_hosts == 0 {
        return Err(CadError::InvalidInput(
            "updatefield.no_fields: no selected TEXT/MTEXT entity carries a modeled field; \
             fields are imported by DXF/DWG import and updated manually, not created here"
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
    let change_set = {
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
        candidate.set_field_row(plan.row);
        objects.push(ObjectId(id.0));
    }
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
            "UPDATEFIELD: re-evaluated {updated} TEXT/MTEXT field host(s) in one transaction; \
             unsupported evaluators kept their cached text"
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
