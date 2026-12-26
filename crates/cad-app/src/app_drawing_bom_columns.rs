//! `BOMCOLUMN`: document-defined extra BOM columns (`DESCRIPTION`, `MATERIAL`, …).
//!
//! Definitions are document state (`tables/drawing-bom-columns.json`, minor 41);
//! the per-row values live on the BOM rows (`BOMSET <item> <KEY> <value>`). Every
//! existing sheet's table is re-rendered inside one transaction, so all sheets
//! show the same column set. Deleting a column keeps its dormant row values
//! (re-adding the key shows them again).

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

/// First `draw_order` of the BOM band; the same constant the row editor uses.
const BOM_ORDER_BASE: i64 = 1000;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// The payload of one `BOMCOLUMN` definition edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomColumnInput {
    pub action: String,
    pub key: String,
    pub header: String,
}

impl Application {
    /// `BOMCOLUMN ADD <KEY> [HEADER]` / `BOMCOLUMN DELETE <KEY>`.
    pub(crate) fn bom_column(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomColumn(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMCOLUMN takes a BomColumn { action, key, header } payload",
                ))
            }
        };
        let action = input.action.to_ascii_uppercase();
        let key = input.key.trim().to_ascii_uppercase();
        match action.as_str() {
            "ADD" => {
                let header = if input.header.trim().is_empty() {
                    key.clone()
                } else {
                    input.header.trim().to_string()
                };
                crate::BomColumn {
                    key: key.clone(),
                    header,
                }
                .validate()
                .map_err(CadError::Unsupported)?;
                if session.bom_columns.iter().any(|column| column.key == key) {
                    return Err(invalid(
                        "drawing.bom_column_exists",
                        format!("column {key} is already defined"),
                    ));
                }
                if session.bom_columns.len() >= crate::drawing_bom::BOM_COLUMN_CAP {
                    return Err(invalid(
                        "drawing.bom_cap",
                        format!(
                            "at most {} extra columns are supported",
                            crate::drawing_bom::BOM_COLUMN_CAP
                        ),
                    ));
                }
                session.bom_columns.push(crate::BomColumn {
                    key: key.clone(),
                    header: if input.header.trim().is_empty() {
                        key
                    } else {
                        input.header.trim().to_string()
                    },
                });
            }
            "DELETE" => {
                if session
                    .bom_derived
                    .iter()
                    .any(|column| column.source == key)
                {
                    return Err(invalid(
                        "drawing.bom_source_in_use",
                        format!("column {key} is the source of a derived column"),
                    ));
                }
                let before = session.bom_columns.len();
                session.bom_columns.retain(|column| column.key != key);
                if session.bom_columns.len() == before {
                    return Err(invalid(
                        "drawing.bom_column_missing",
                        format!("column {key} is not defined"),
                    ));
                }
                for table in &mut session.drawing_bom {
                    table.template.extra_widths.remove(&key);
                }
            }
            other => {
                return Err(invalid(
                    "drawing.bom_column_action",
                    format!("unknown BOMCOLUMN action {other:?} (expected ADD or DELETE)"),
                ))
            }
        }
        let label = format!("BOMCOLUMN {action}");
        let outcome = rebuild_every_table(self, session, command, &label)?;
        Ok(outcome)
    }
}

pub(crate) fn rebuild_every_table(
    app: &mut Application,
    session: &mut SessionState,
    command: &Command,
    label: &str,
) -> CadResult<CommandOutcome> {
    if session.drawing_bom.is_empty() {
        return Ok(CommandOutcome::none());
    }
    let document_id = command.document;
    let drawing = app.drawing(document_id)?.clone();
    let mut candidate = drawing;
    let transaction = next_transaction_id();
    let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
    let mut patches: Vec<DrawingPatch> = Vec::new();
    for table in &session.drawing_bom {
        // Roll-up tables now print the document's extra and derived columns
        // too, so a column-definition change re-renders them like any other
        // sheet's table (their rows stay read-only).
        let width = crate::drawing_bom::total_width(
            &table.template,
            &session.bom_columns,
            &session.bom_derived,
        );
        if width > 400.0 {
            return Err(invalid(
                "drawing.bom_width",
                format!("the BOM columns total {width} mm, over the 400 mm sheet budget"),
            ));
        }
        let layout = table.sheet;
        let old: Vec<DbEntity> = candidate
            .layout_entities(layout)
            .into_iter()
            .filter(|entity| entity.draw_order >= BOM_ORDER_BASE)
            .cloned()
            .collect();
        let rows = crate::app_drawing_bom::render_rows(
            &mut candidate,
            layout,
            &table.rows,
            &table.template,
            &session.bom_columns,
            &session.bom_derived,
        );
        for entity in &old {
            changes.push((entity.id, None));
            patches.push(drawing_patch(entity.id, Some(entity.clone()), None));
        }
        for entity in &rows {
            changes.push((entity.id, Some(entity.clone())));
            patches.push(drawing_patch(entity.id, None, Some(entity.clone())));
        }
    }
    let mut change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
        label,
        transaction,
        &[],
        changes,
        &[],
        &[],
        &[],
    )?;
    change_set.scope.header();
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord::entity_only(transaction, label, patches),
    )?;
    Ok(CommandOutcome {
        objects: Vec::new(),
        changes: Some(Arc::new(change_set)),
        diagnostics: vec![Diagnostic {
            object: None,
            code: "drawing.bom_columns".into(),
            message: format!(
                "{label}: re-rendered {} sheet table(s) with {} extra column(s)",
                session.drawing_bom.len(),
                session.bom_columns.len()
            ),
        }],
        measurement: None,
        point_report: None,
    })
}
