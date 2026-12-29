
/// First `draw_order` owned by the BOM table; the sheet's frame/title rows stay
/// below it, so a rebuild can delete exactly the BOM rows.
const BOM_ORDER_BASE: i64 = 1000;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// The active sheet's editable BOM table, or the stable sheet/missing/roll-up
/// refusals every row editor shares.
fn editable_table(session: &SessionState, command_name: &str) -> CadResult<crate::DrawingBomTable> {
    let SpaceId::Paper(layout) = session.active_space else {
        return Err(invalid(
            "drawing.no_sheet",
            format!("{command_name} edits the active paper sheet's BOM"),
        ));
    };
    let table = session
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
    if table.rollup {
        return Err(invalid(
            "drawing.bom_rollup",
            "a cross-sheet roll-up table is read-only; run BOMROLLUP again to refresh it",
        ));
    }
    Ok(table)
}

/// The next free item number: `max(existing) + 1`, or `1` for an empty row set.
fn next_item(table: &crate::DrawingBomTable) -> CadResult<u32> {
    let max = table.rows.iter().map(|row| row.item).max().unwrap_or(0);
    max.checked_add(1)
        .ok_or_else(|| invalid("drawing.bom_item", "the BOM item counter is exhausted"))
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
                    format!(
                        "unknown BOM field {other:?} (expected QTY, PART or a defined extra column)"
                    ),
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

    /// `BOMCLEAR`: remove the active sheet's whole BOM table and its paper rows.
    ///
    /// Every entity on the layout with `draw_order >= BOM_ORDER_BASE` is deleted
    /// in one transaction through the same funnel `rebuild_table` uses, and the
    /// session row for the sheet is dropped. A table with no paper rows still
    /// drops its session row: this is a real clear, never a silent no-op. As with
    /// `BOMSET`/`BOMDELETE`, only the paper geometry is an undo patch — the
    /// session row is not reverted by undo.
    pub(crate) fn bom_clear(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BOMCLEAR clears the active paper sheet's BOM",
            ));
        };
        let table = session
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
        if table.rollup {
            return Err(invalid(
                "drawing.bom_rollup",
                "a cross-sheet roll-up table is read-only; run BOMROLLUP again to refresh it",
            ));
        }
        let document_id = command.document;
        let mut candidate = self.drawing(document_id)?.clone();
        let old: Vec<DbEntity> = candidate
            .layout_entities(layout)
            .into_iter()
            .filter(|entity| entity.draw_order >= BOM_ORDER_BASE)
            .cloned()
            .collect();
        let transaction = next_transaction_id();
        let changes: Vec<(EntityId, Option<DbEntity>)> =
            old.iter().map(|entity| (entity.id, None)).collect();
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "BOMCLEAR",
            transaction,
            &[],
            changes,
            &[],
            &[],
            &[],
        )?;
        let patches: Vec<DrawingPatch> = old
            .iter()
            .map(|entity| drawing_patch(entity.id, Some(entity.clone()), None))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "BOMCLEAR", patches),
        )?;
        session
            .drawing_bom
            .retain(|existing| existing.sheet != layout);
        Ok(CommandOutcome {
            objects: old.iter().map(|entity| ObjectId(entity.id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.bom_cleared".into(),
                message: format!("BOMCLEAR: removed the BOM table on layout {}", layout.0),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `BOMRENUMBER`: renumber the active sheet's BOM items sequentially.
    ///
    /// The row order is preserved and the paper table is rebuilt through the
    /// same `rebuild_table` path `BOMSET`/`BOMDELETE` use. An already sequential
    /// table reports `unchanged` with no revision bump and no undo entry. As with
    /// the other BOM edits, only the paper geometry is an undo patch — the
    /// session row is not reverted by undo.
    pub(crate) fn bom_renumber(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BOMRENUMBER renumbers the active paper sheet's BOM",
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
        if table.rollup {
            return Err(invalid(
                "drawing.bom_rollup",
                "a cross-sheet roll-up table is read-only; run BOMROLLUP again to refresh it",
            ));
        }
        let before: Vec<u32> = table.rows.iter().map(|row| row.item).collect();
        table.renumber();
        let after: Vec<u32> = table.rows.iter().map(|row| row.item).collect();
        if before == after {
            return Ok(unchanged_outcome(
                "BOMRENUMBER",
                "BOMRENUMBER: items are already sequential".to_string(),
            ));
        }
        rebuild_table(self, session, command, table, "BOMRENUMBER")
    }
}
