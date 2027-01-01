//! `FIELD`: create one multiline text object carrying a dynamic field.
//!
//! Typed grammar (`cad-ui-core::session::commands::field`):
//!
//! ```text
//! FIELD <DATE|DOCUMENT> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]
//! ```
//!
//! Supported creation subset (`UPDATEFIELD` additionally evaluates an imported
//! `AcVar AnnotationScale` from the drawing's active annotation scale; no
//! AnnotationScale creation category is added here):
//!
//! * `DATE` / `Date` — `\AcVar Date`, with an optional real date picture from
//!   `FIELD_DATE_FORMATS` (`yyyy-MM-dd`, …); an empty `FORMAT` keeps the
//!   acadrust regional short-date picture and stores an empty format.
//! * `DOCUMENT` / `Title`, `Author`, `Subject`, `Keywords`, `Comments` —
//!   `\AcVar <property>`, with `(none)` or the four text-case pictures
//!   (`%tc1` uppercase, `%tc2` lowercase, `%tc3` first capital, `%tc4` title
//!   case; also accepted as `UPPERCASE`/`LOWERCASE`/`FIRSTCAPITAL`/`TITLECASE`).
//!
//! Everything else — another category, another AcVar name (`Login`,
//! `CustomDP.*`, `CreateDate`, …), another evaluator (`AcDiesel`, `AcExpr`,
//! `AcObjProp`, …) or another format — is refused by a stable reason
//! (`field.unsupported_category`, `field.unsupported_evaluator`,
//! `field.unsupported_format`) with **zero writes**.
//!
//! The write is one drawing transaction / one undo step:
//!
//! * the host is an `AcDbMText` on the session's active layer in model space;
//! * its text is the evaluated cached display (MTEXT backslash escaping is the
//!   `FieldRow` contract's), its template is `%<\_FldIdx 0>%`, and the single
//!   `FieldSpan` carries the real evaluator/code/format/evaluation option
//!   (`32` for Date, `63` for document properties, following the acadrust
//!   reference);
//! * `set_field_row` installs the row and the committed `ChangeScope` names
//!   [`TableKind::Fields`] beside the new entity shard, so a later save rewrites
//!   `tables/fields.json` instead of copying a stale shard;
//! * the insertion point comes only from `AT <x> <y>` (no default point is
//!   invented); the height comes from `HEIGHT` or the session `TEXTSIZE`; the
//!   text style/font come from the same style resolution MTEXT creation uses.
//!
//! Automatic update (`FIELDEVAL`), field shading (`FIELDDISPLAY`), other
//! categories, nested/table fields and in-place editor insertion are NOT
//! modeled. `UPDATEFIELD` evaluates the created field on demand like any
//! imported one.

use super::*;
use crate::app_drawing::text_policy::MTEXT_TYPE_KEY;
use crate::app_drawing::{next_transaction_id, resolve_created_text_style};
use cad_connector_acadrust::field_eval::{
    evaluate_field_code, julian_from_unix_seconds, FieldEvalOutcome,
};
use cad_db::{DbEntity, TableKind};
use cad_domain::{
    FieldRow, FieldSpan, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TextAlignH,
    TextAlignV,
};
use cad_history::{drawing_patch, DrawingUndoRecord};

const FIELD_TEMPLATE: &str = "%<\\_FldIdx 0>%";
const DATE_EVALUATION_OPTION: i32 = 32;
const DOCUMENT_EVALUATION_OPTION: i32 = 63;

fn current_julian() -> f64 {
    let seconds = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0);
    julian_from_unix_seconds(seconds)
}

/// Normalize the `FORMAT` token of one supported field.
fn resolve_format(category: &str, name: &str, raw: &str) -> CadResult<String> {
    let trimmed = raw.trim();
    match category {
        "DATE" => {
            if trimmed.is_empty() || crate::command_payload::FIELD_DATE_FORMATS.contains(&trimmed) {
                Ok(trimmed.to_string())
            } else {
                Err(CadError::Unsupported(format!(
                    "field.unsupported_format: '{trimmed}' is not a supported Date format; use \
                     one of {} (nothing was written)",
                    crate::command_payload::FIELD_DATE_FORMATS.join(", ")
                )))
            }
        }
        "DOCUMENT" => {
            let stored = match trimmed.to_ascii_lowercase().as_str() {
                "" | "none" | "(none)" => "",
                "%tc1" | "uppercase" | "upper" => "%tc1",
                "%tc2" | "lowercase" | "lower" => "%tc2",
                "%tc3" | "firstcapital" | "first_capital" | "first capital" => "%tc3",
                "%tc4" | "titlecase" | "title_case" | "title case" => "%tc4",
                _ => {
                    return Err(CadError::Unsupported(format!(
                        "field.unsupported_format: '{trimmed}' is not a supported format for \
                         document property '{name}'; use NONE, UPPERCASE, LOWERCASE, FIRSTCAPITAL \
                         or TITLECASE (nothing was written)"
                    )));
                }
            };
            Ok(stored.to_string())
        }
        other => Err(CadError::Unsupported(format!(
            "field.unsupported_category: '{other}' is outside the supported FIELD subset \
             (DATE, DOCUMENT); nothing was written"
        ))),
    }
}

/// Resolve the category/name/format triple into the field code pieces.
fn resolve_supported_field(payload: &crate::FieldCreate) -> CadResult<(String, String, i32)> {
    let category = payload.category.trim().to_ascii_uppercase();
    let name = payload.name.trim();
    let canonical: &str = match category.as_str() {
        "DATE" => {
            if name.eq_ignore_ascii_case("Date") {
                "Date"
            } else {
                return Err(CadError::Unsupported(format!(
                    "field.unsupported_evaluator: field '{name}' is outside the supported FIELD \
                     subset for category DATE (Date only); nothing was written"
                )));
            }
        }
        "DOCUMENT" => match crate::command_payload::FIELD_DOCUMENT_FIELDS
            .iter()
            .copied()
            .find(|field| (*field).eq_ignore_ascii_case(name))
        {
            Some(field) => field,
            None => {
                return Err(CadError::Unsupported(format!(
                    "field.unsupported_evaluator: field '{name}' is outside the supported FIELD \
                     subset for category DOCUMENT (Title, Author, Subject, Keywords, Comments); \
                     nothing was written"
                )));
            }
        },
        other => {
            return Err(CadError::Unsupported(format!(
                "field.unsupported_category: '{other}' is outside the supported FIELD subset \
                 (DATE, DOCUMENT); nothing was written"
            )));
        }
    };
    let stored_format = resolve_format(&category, canonical, &payload.format)?;
    let evaluation_option = if category == "DATE" {
        DATE_EVALUATION_OPTION
    } else {
        DOCUMENT_EVALUATION_OPTION
    };
    let mut code = format!("\\AcVar {canonical}");
    if !stored_format.is_empty() {
        code.push_str(&format!(" \\f \"{stored_format}\""));
    }
    Ok((code, stored_format, evaluation_option))
}

impl Application {
    /// Create one field-bearing MTEXT host on the session's active layer.
    pub(crate) fn create_field(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Field(payload) = &command.payload else {
            return Err(CadError::Unsupported(
                "field.needs_expression: FIELD requires `<DATE|DOCUMENT> <name> [FORMAT <fmt>] \
                 AT <x> <y> [HEIGHT <h>]`; nothing was written"
                    .into(),
            ));
        };
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        let (code, stored_format, evaluation_option) = resolve_supported_field(payload)?;
        let Some(position) = payload.position else {
            return Err(CadError::InvalidInput(
                "field.needs_point: FIELD requires `AT <x> <y>`; no insertion point is invented; \
                 nothing was written"
                    .into(),
            ));
        };
        if !position.x.is_finite() || !position.y.is_finite() || !position.z.is_finite() {
            return Err(CadError::InvalidInput(
                "field.invalid_point: the AT point must be finite; nothing was written".into(),
            ));
        }
        let height = match payload.height {
            Some(height) => height,
            None => session
                .tool_parameter(ToolParameter::TextHeight)
                .number()
                .unwrap_or(2.5),
        };
        if !height.is_finite() || height <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "field.invalid_height: FIELD height must be finite and positive, got {height}; \
                 nothing was written"
            )));
        }
        let document_id = command.document;
        let (mut candidate, metadata) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            (
                document.drawing.as_ref().clone(),
                document.drawing.document_metadata().clone(),
            )
        };
        if candidate.layer(session.active_layer).is_none() {
            return Err(CadError::InvalidInput(format!(
                "layer {} does not exist",
                session.active_layer.0
            )));
        }
        let display = match evaluate_field_code(&code, &metadata, current_julian()) {
            FieldEvalOutcome::Evaluated(value) => value,
            FieldEvalOutcome::Unsupported(reason) => {
                return Err(CadError::Unsupported(format!(
                    "field.evaluation_failed: {reason}; nothing was written"
                )));
            }
            FieldEvalOutcome::NotEvaluated(reason) => {
                return Err(CadError::Unsupported(format!(
                    "field.not_evaluated: {reason}; nothing was written"
                )));
            }
        };
        let (style, font) = resolve_created_text_style(&candidate, session);
        let entity_id = candidate.allocate_entity_id();
        let span = FieldSpan {
            start: 0,
            end: 0,
            evaluator: "AcVar".into(),
            code,
            format: stored_format,
            evaluation_option,
            display: display.clone(),
            children: Vec::new(),
            object_refs: Vec::new(),
        };
        let row = FieldRow::from_parts(entity_id, FIELD_TEMPLATE.to_string(), true, vec![span])
            .map_err(CadError::Invariant)?;
        let (text, row) = row.with_values(&[display]).ok_or_else(|| {
            CadError::Invariant("field.row: the one-field template could not be rebuilt".into())
        })?;
        let geometry = SemanticGeometry::Text {
            text,
            position: Point3 {
                x: position.x,
                y: position.y,
                z: position.z,
            },
            style,
            height,
            rotation: 0.0,
            font,
            h_align: TextAlignH::default(),
            v_align: TextAlignV::default(),
            wrap_width: None,
            width_factor: cad_domain::DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        };
        let base_order = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(entity_id.0),
                type_key: MTEXT_TYPE_KEY.into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: entity_id,
            layer: session.active_layer,
            space: SpaceId::Model,
            geometry,
            draw_order: base_order,
        };
        let transaction = next_transaction_id();
        let mut change_set = {
            let mut staged = candidate.begin_drawing_transaction("create field", transaction)?;
            staged.insert_entity(entity.clone())?;
            staged.commit()?
        };
        candidate.set_field_row(row);
        change_set.scope.table(TableKind::Fields);
        let after = candidate.entity(entity_id).cloned().ok_or_else(|| {
            CadError::Invariant("created field host vanished after commit".into())
        })?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "create field".into(),
                patches: vec![drawing_patch(entity_id, None, Some(after))],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(entity_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(entity_id.0)),
                code: "drawing.field_created".into(),
                message: format!(
                    "FIELD: one {MTEXT_TYPE_KEY} host with a cached field created in one \
                     transaction (supported AcVar Date/Document-summary subset)"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
