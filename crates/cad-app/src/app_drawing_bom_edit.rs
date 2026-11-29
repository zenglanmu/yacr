//! `BOMSET` / `BOMDELETE`: edit the inserted drawing BOM rows.
//!
//! The row set is session metadata (`SessionState.drawing_bom`, persisted as
//! `tables/drawing-bom.json`); the paper table is rebuilt from it in one
//! transaction. The row edit itself is not an undo patch (documented): an undo
//! restores the previous paper geometry, while the table remains the last edit.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

/// First `draw_order` owned by the BOM table; the sheet's frame/title rows stay
/// below it, so a rebuild can delete exactly the BOM rows.
const BOM_ORDER_BASE: i64 = 1000;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

pub(crate) fn rebuild_table(
    app: &mut Application,
    session: &mut SessionState,
    command: &Command,
    table: crate::DrawingBomTable,
    label: &str,
) -> CadResult<CommandOutcome> {
    if table.rollup {
        return Err(invalid(
            "drawing.bom_rollup",
            "a cross-sheet roll-up table is read-only; run BOMROLLUP again to refresh it",
        ));
    }
    table.validate().map_err(CadError::Unsupported)?;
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
    let document_id = command.document;
    let drawing = app.drawing(document_id)?.clone();
    let layout = table.sheet;
    let mut candidate = drawing;
    let old: Vec<DbEntity> = candidate
        .layout_entities(layout)
        .into_iter()
        .filter(|entity| entity.draw_order >= BOM_ORDER_BASE)
        .cloned()
        .collect();
    let new = crate::app_drawing_bom::render_rows(
        &mut candidate,
        layout,
        &table.rows,
        &table.template,
        &session.bom_columns,
        &session.bom_derived,
    );
    let transaction = next_transaction_id();
    let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
    for entity in &old {
        changes.push((entity.id, None));
    }
    for entity in &new {
        changes.push((entity.id, Some(entity.clone())));
    }
    let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
        label,
        transaction,
        &[],
        changes,
        &[],
        &[],
        &[],
    )?;
    let mut patches: Vec<DrawingPatch> = old
        .iter()
        .map(|entity| drawing_patch(entity.id, Some(entity.clone()), None))
        .collect();
    patches.extend(
        new.iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone()))),
    );
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord::entity_only(transaction, label, patches),
    )?;
    session
        .drawing_bom
        .retain(|existing| existing.sheet != table.sheet);
    session.drawing_bom.push(table);
    Ok(CommandOutcome {
        objects: new.iter().map(|entity| ObjectId(entity.id.0)).collect(),
        changes: Some(Arc::new(change_set)),
        diagnostics: vec![Diagnostic {
            object: None,
            code: "drawing.bom_edited".into(),
            message: format!("{label}: rebuilt the BOM table on layout {}", layout.0),
        }],
        measurement: None,
        point_report: None,
    })
}

impl Application {
    pub(crate) fn bom_set(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomSet(input) => input,
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMSET takes a BomSet { item, field, value } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BOMSET edits the active paper sheet's BOM",
            ));
        };
        let (item, field, value) = (input.item, input.field.as_str(), input.value.as_str());
        let mut table = session
            .drawing_bom
            .iter()
            .find(|table| table.sheet == layout)
            .cloned()
            .ok_or_else(|| {
                invalid(
                    "drawing.bom_missing",
                    "this sheet has no editable BOM; run DRAWBOM first",
                )
            })?;
        let row = table.row_mut(item).ok_or_else(|| {
            invalid(
                "drawing.bom_item",
                format!("item {item} is not in this BOM"),
            )
        })?;
        match field.to_ascii_uppercase().as_str() {
            "QTY" => {
                let quantity = value.parse::<u64>().map_err(|_| {
                    invalid("drawing.bom_quantity", "QTY needs an unsigned integer")
                })?;
                if quantity > 1_000_000 {
                    return Err(invalid(
                        "drawing.bom_quantity",
                        "quantity exceeds the BOM budget",
                    ));
                }
                row.quantity = quantity;
            }
            "PART" => {
                let part = value.trim();
                if part.is_empty() || part.len() > 128 {
                    return Err(invalid(
                        "drawing.bom_part",
                        "PART needs a non-empty name of at most 128 bytes",
                    ));
                }
                row.part = part.to_string();
            }
            other if session.bom_derived.iter().any(|column| column.key == other) => {
                return Err(invalid(
                    "drawing.bom_derived",
                    "a derived column is computed and cannot be edited",
                ))
            }
            other if session.bom_columns.iter().any(|column| column.key == other) => {
                let text = value.trim();
                if text.len() > 128 || text.chars().any(char::is_control) {
                    return Err(invalid(
                        "drawing.bom_column",
                        "an extra column value is limited to 128 bytes of printable text",
                    ));
                }
                if text.is_empty() {
                    row.values.remove(other);
                } else {
                    row.values.insert(other.to_string(), text.to_string());
                }
            }
            other => {
                return Err(invalid(
                    "drawing.bom_field",
                    format!("unknown BOM field {other:?} (expected QTY or PART)"),
                ))
            }
        }
        let label = format!("BOMSET {item}");
        rebuild_table(self, session, command, table, &label)
    }

    pub(crate) fn bom_delete(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let item = match &command.payload {
            CommandPayload::BomDelete(item) => *item,
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMDELETE takes a BomDelete(item) payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BOMDELETE edits the active paper sheet's BOM",
            ));
        };
        let mut table = session
            .drawing_bom
            .iter()
            .find(|table| table.sheet == layout)
            .cloned()
            .ok_or_else(|| {
                invalid(
                    "drawing.bom_missing",
                    "this sheet has no editable BOM; run DRAWBOM first",
                )
            })?;
        let before = table.rows.len();
        table.rows.retain(|row| row.item != item);
        if table.rows.len() == before {
            return Err(invalid(
                "drawing.bom_item",
                format!("item {item} is not in this BOM"),
            ));
        }
        if table.rows.is_empty() {
            return Err(invalid(
                "drawing.bom_empty",
                "deleting the last BOM row would leave an empty table",
            ));
        }
        table.renumber();
        rebuild_table(self, session, command, table, "BOMDELETE")
    }
}

impl Application {
    /// `BOMTEMPLATE HEADER|WIDTH|HEIGHT|RESET`: reformat the inserted table.
    pub(crate) fn bom_template(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::BomTemplate(input) => input,
            _ => {
                return Err(invalid(
                    "drawing.bom_payload",
                    "BOMTEMPLATE takes a BomTemplate { field, slot, value } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BOMTEMPLATE reformats the active paper sheet's BOM",
            ));
        };
        let mut table = session
            .drawing_bom
            .iter()
            .find(|table| table.sheet == layout)
            .cloned()
            .ok_or_else(|| {
                invalid(
                    "drawing.bom_missing",
                    "this sheet has no editable BOM; run DRAWBOM first",
                )
            })?;
        let mut template = table.template.clone();
        let field = input.field.to_ascii_uppercase();
        match field.as_str() {
            "RESET" => template = crate::BomTemplate::default(),
            "HEIGHT" => {
                let height = input.value.trim().parse::<f64>().map_err(|_| {
                    invalid(
                        "drawing.bom_text_height",
                        "HEIGHT needs a finite millimetre value",
                    )
                })?;
                if !height.is_finite() {
                    return Err(invalid(
                        "drawing.bom_text_height",
                        "HEIGHT needs a finite millimetre value",
                    ));
                }
                template.text_height = height;
            }
            "HEADER" | "WIDTH" => {
                let slot = input
                    .slot
                    .as_deref()
                    .map(str::to_ascii_uppercase)
                    .ok_or_else(|| {
                        invalid(
                            "drawing.bom_slot",
                            format!("{field} needs a column slot, got {:?}", input.slot),
                        )
                    })?;
                let extra = session.bom_columns.iter().any(|column| column.key == slot);
                let builtin = crate::DrawingBomTable::slot_index(&slot);
                if field == "HEADER" {
                    let Some(index) = builtin else {
                        return Err(invalid(
                            "drawing.bom_slot",
                            format!(
                                "HEADER edits the built-in ITEM/PART/QTY labels; extra column {} \
                                 keeps the header from BOMCOLUMN",
                                input.slot.as_deref().unwrap_or_default()
                            ),
                        ));
                    };
                    template.headers[index] = input.value.trim().to_string();
                } else {
                    let width = input.value.trim().parse::<f64>().map_err(|_| {
                        invalid("drawing.bom_width", "WIDTH needs a finite millimetre value")
                    })?;
                    if !width.is_finite() {
                        return Err(invalid(
                            "drawing.bom_width",
                            "WIDTH needs a finite millimetre value",
                        ));
                    }
                    match builtin {
                        Some(index) => template.widths[index] = width,
                        None if extra => {
                            template.extra_widths.insert(slot, width);
                        }
                        None => {
                            return Err(invalid(
                                "drawing.bom_slot",
                                format!(
                                    "WIDTH needs ITEM, PART, QTY or a defined extra column; \
                                     got {:?}",
                                    input.slot
                                ),
                            ))
                        }
                    }
                }
            }
            other => {
                return Err(invalid(
                    "drawing.bom_template_field",
                    format!(
                    "unknown BOMTEMPLATE field {other:?} (expected HEADER, WIDTH, HEIGHT or RESET)"
                ),
                ))
            }
        }
        table = table
            .with_template(template)
            .map_err(CadError::Unsupported)?;
        let label = format!("BOMTEMPLATE {field}");
        rebuild_table(self, session, command, table, &label)
    }
}
