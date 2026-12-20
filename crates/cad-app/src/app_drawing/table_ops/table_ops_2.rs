#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Dispatch one post-creation table command.
    pub(crate) fn table_ops(
        &mut self,
        session: &SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        match ext {
            // `TABLEDIT` carries the merge forms, the format form and the style
            // assignment; which one this line is comes from its payload, so the
            // forms never answer each other's refusal.
            ExtendedCommandId::TableEdit => match &command.payload {
                CommandPayload::Table(payload) => match payload.as_ref() {
                    TablePayload::Style(_) => self.table_style(session, command),
                    TablePayload::Format { .. } => self.table_edit_format(session, command),
                    TablePayload::Lock { .. } => self.table_edit_lock(session, command),
                    TablePayload::Grid(_) => self.table_edit_grid(session, command),
                    _ => self.table_edit_merge(session, command),
                },
                _ => Err(table_refusal(
                    "tabledit.payload",
                    "TABLEDIT needs a table payload (MERGE/UNMERGE/FORMAT/INSERTROW/DELETEROW/INSERTCOL/DELETECOL) or the cell-text form",
                )),
            },
            ExtendedCommandId::MatchCell => self.match_cell(session, command),
            ExtendedCommandId::TableStyleList => self.table_style(session, command),
            other => Err(CadError::Invariant(format!(
                "not a table operation: {other:?}"
            ))),
        }
    }

    /// `TABLEDIT INSERTROW ABOVE|BELOW`, `TABLEDIT DELETEROW`,
    /// `TABLEDIT INSERTCOL LEFT|RIGHT`, `TABLEDIT DELETECOL`.
    ///
    /// Pre-selection: exactly one directly addressable table, and the session's
    /// current `tableCell` must belong to it (no cell is `tabledit.no_cell`, a
    /// stale out-of-grid address is `tabledit.out_of_range`). The pure
    /// `table_entity` operator produces the new grid (merge spans and margins
    /// remapped by its rule table); the whole definition is then written in
    /// one transaction / one undo step, keeping every cell's style and text.
    fn table_edit_grid(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Table(payload) = &command.payload else {
            return Err(table_refusal(
                "tabledit.payload",
                "TABLEDIT row/column edits need a table payload",
            ));
        };
        let TablePayload::Grid(operation) = payload.as_ref() else {
            return Err(table_refusal(
                "tabledit.payload",
                format!(
                    "the row/column edit does not accept the {} form",
                    payload_name(payload)
                ),
            ));
        };
        let operation = *operation;
        let selection = select_table(self, session, command, "tabledit")?;
        if selection.table.rows().is_empty() && selection.table.columns().is_empty() {
            return Err(table_refusal(
                "table.op_empty",
                format!(
                    "TABLEDIT {} cannot edit table {}: the table has no rows and no columns",
                    operation.label(),
                    selection.before.id.0
                ),
            ));
        }
        if selection.table.rows().is_empty() || selection.table.columns().is_empty() {
            return Err(table_refusal(
                "table.grid_ragged",
                format!(
                    "TABLEDIT {} cannot edit table {}: the table has {} rows x {} columns; a grid \
                     needs both rows and columns or neither",
                    operation.label(),
                    selection.before.id.0,
                    selection.table.rows().len(),
                    selection.table.columns().len()
                ),
            ));
        }
        let cell = session.table_cell().ok_or_else(|| {
            table_refusal(
                "tabledit.no_cell",
                format!(
                    "TABLEDIT {} needs a current table cell on table {}; pick a cell first \
                     (the ribbon assembles this command only when cad_status.tableCell reports one)",
                    operation.label(),
                    selection.before.id.0
                ),
            )
        })?;
        if cell.entity != selection.before.id {
            return Err(table_refusal(
                "tabledit.no_cell",
                format!(
                    "the current table cell belongs to table {}, not the selected table {}",
                    cell.entity.0, selection.before.id.0
                ),
            ));
        }
        let row_count = selection.table.rows().len();
        let column_count = selection.table.columns().len();
        let row = (cell.row as usize)
            .checked_sub(1)
            .filter(|row| *row < row_count);
        let column = (cell.column as usize)
            .checked_sub(1)
            .filter(|column| *column < column_count);
        let (Some(row), Some(column)) = (row, column) else {
            return Err(table_refusal(
                "tabledit.out_of_range",
                format!(
                    "the current cell ({}, {}) is outside table {}'s {row_count} rows x \
                     {column_count} columns; pick a cell that still exists",
                    cell.row, cell.column, selection.before.id.0
                ),
            ));
        };
        let (updated, change) = apply_grid_operation(&selection.table, operation, row, column)?;
        let rows = updated.rows().len();
        let columns = updated.columns().len();
        let total_cells = (rows as u64).saturating_mul(columns as u64);
        if rows > MAX_TABLE_ROWS as usize
            || columns > MAX_TABLE_COLS as usize
            || total_cells > MAX_TABLE_CELLS as u64
        {
            return Err(table_refusal(
                "tabledit.too_large",
                format!(
                    "TABLEDIT {} would leave a {rows} x {columns} table ({total_cells} cells); \
                     this build keeps tables within {MAX_TABLE_ROWS} x {MAX_TABLE_COLS} rows/\
                     columns and {MAX_TABLE_CELLS} cells",
                    operation.label()
                ),
            ));
        }
        let anchor_row = row + 1;
        let anchor_column = column + 1;
        commit_table_geometry(
            self,
            command.document,
            &selection,
            updated,
            match operation {
                crate::table_entity::TableGridOperation::InsertRowAbove => "insert table row",
                crate::table_entity::TableGridOperation::InsertRowBelow => "insert table row",
                crate::table_entity::TableGridOperation::DeleteRow => "delete table row",
                crate::table_entity::TableGridOperation::InsertColumnLeft => "insert table column",
                crate::table_entity::TableGridOperation::InsertColumnRight => "insert table column",
                crate::table_entity::TableGridOperation::DeleteColumn => "delete table column",
            },
            &format!("tabledit.{}", operation.label()),
            format!(
                "TABLEDIT {}: anchored at cell ({anchor_row}, {anchor_column}) of table {}; the \
                 table now has {} rows x {} columns (was {} x {}); {} merge(s) remapped, margins \
                 {} -> {}; existing cell text/style kept; one transaction / one undo step",
                operation.label(),
                selection.before.id.0,
                change.rows_after,
                change.columns_after,
                change.rows_before,
                change.columns_before,
                change.merge_remaps.len(),
                change.margin_cells_before,
                change.margin_cells_after
            ),
        )
    }

    /// `TABLEDIT FORMAT <row> <col> [ALIGN <code>] [ROTATION <degrees>]
    /// [COLOR <aci|BYLAYER>] [FILL <aci|NONE>] [LINEWEIGHT <mm|BYLAYER>]
    /// [BORDERCOLOR <aci|BYLAYER>] [BORDER <ON|OFF|SINGLE|DOUBLE> [<spacing>]]
    /// [MARGIN <l> <t> <r> <b>|INHERIT]`.
    ///
    /// Sets the per-cell formatting this build stores *and draws*: the text
    /// alignment, the text rotation (relative to the table frame), the cell's
    /// appearance — text colour, background fill, and the four border edges'
    /// colour, lineweight, visibility and type (double-line spacing) — and the
    /// cell's `GRIDFORMAT` margins. Every field combines in **one** write, so any
    /// combination is one transaction / one undo step. A field this build cannot
    /// represent (a border line type) is refused by the parser before this point,
    /// with its own named reason; the payload has no slot for it, so it can never
    /// be silently accepted here.
    fn table_edit_format(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Table(payload) = &command.payload else {
            return Err(table_refusal(
                "tabledit.payload",
                "TABLEDIT FORMAT needs a table payload (cell address, alignment, rotation, colour, \
                 fill, lineweight)",
            ));
        };
        let TablePayload::Format {
            cell,
            alignment,
            rotation,
            color,
            fill,
            lineweight,
            border_color,
            border,
            margin,
            data_format,
        } = payload.as_ref()
        else {
            return Err(table_refusal(
                "tabledit.payload",
                format!(
                    "TABLEDIT FORMAT does not accept the {} form",
                    payload_name(payload)
                ),
            ));
        };
        if alignment.is_none()
            && rotation.is_none()
            && color.is_none()
            && fill.is_none()
            && lineweight.is_none()
            && border_color.is_none()
            && border.is_none()
            && margin.is_none()
            && data_format.is_none()
        {
            return Err(table_refusal(
                "tabledit.format_empty",
                "TABLEDIT FORMAT needs at least one of ALIGN <code>, ROTATION <degrees>, \
                 COLOR <aci|BYLAYER>, FILL <aci|NONE>, LINEWEIGHT <mm|BYLAYER>, \
                 BORDERCOLOR <aci|BYLAYER>, BORDER <ON|OFF|SINGLE|DOUBLE> [<spacing>] or \
                 MARGIN <l> <t> <r> <b>|INHERIT, DATATYPE <type> [UNIT <unit>] or FMT <text>",
            ));
        }
        // Resolve every colour/lineweight/margin **before** the write: an ACI
        // index, a non-canonical weight or a negative margin is refused here, so
        // nothing half-applies.
        let appearance = TableCellAppearanceEdit {
            text_color: color_edit(*color)?,
            fill: color_edit(*fill)?,
            border_color: color_edit(*border_color)?,
            border_lineweight: lineweight_edit(*lineweight)?,
            border_visible: match border.and_then(|border| border.visible) {
                None => TableFieldEdit::Keep,
                Some(visible) => TableFieldEdit::Set(visible),
            },
            border_spacing: match border.and_then(|border| border.spacing) {
                None => TableFieldEdit::Keep,
                Some(spacing) => TableFieldEdit::Set(spacing),
            },
        };
        let margin_edit = margin_edit(*margin)?;
        let selection = select_table(self, session, command, "tabledit")?;
        let (row, column) = resolve_cell(*cell, &selection, "tabledit")?;
        let before = selection.table.cell(row, column).cloned().ok_or_else(|| {
            table_refusal(
                "tabledit.out_of_range",
                format!("the cell {} does not exist", address_label(*cell)),
            )
        })?;
        if before.state.blocks_format_edit() {
            return Err(table_refusal(
                "tabledit.format_locked",
                format!(
                    "cell {} of table {} has a locked or read-only format ({}) and TABLEDIT \
                     FORMAT does not change its formatting",
                    address_label(*cell),
                    selection.before.id.0,
                    before.state.label()
                ),
            ));
        }
        // The state the write would produce, so an identical re-write is
        // `tabledit.unchanged` and opens no transaction.
        let mut wanted = before.clone();
        if let Some(value) = alignment {
            wanted.alignment = *value;
        }
        if let Some(value) = rotation {
            wanted.rotation = *value;
        }
        if let Some(data_format) = data_format {
            let mut next_format = before.format.clone();
            if let Some(kind) = data_format.data_type {
                next_format.data_type = kind.canonical_name().to_string();
            }
            if let Some(kind) = data_format.unit_type {
                next_format.unit_type = kind.canonical_name().to_string();
            }
            if let Some(text) = &data_format.format_string {
                next_format.format_string = text.clone();
            }
            // When the data type changes without an explicit UNIT, the stored
            // unit is kept only when the new type still accepts it; otherwise it
            // falls back to Unitless (the default the dialog offers). An
            // explicitly typed incompatible pair is refused, never stored.
            if data_format.data_type.is_some() && data_format.unit_type.is_none() {
                let compatible = match (
                    cad_domain::TableCellDataType::parse(&next_format.data_type),
                    cad_domain::TableUnitType::parse(&next_format.unit_type),
                ) {
                    (Some(data_type), Some(unit_type)) => data_type.allows_unit(unit_type),
                    _ => false,
                };
                if !compatible {
                    next_format.unit_type = cad_domain::TableUnitType::Unitless
                        .canonical_name()
                        .to_string();
                }
            }
            next_format.resolve_kinds().map_err(|error| {
                table_refusal(
                    "tabledit.format_conflict",
                    format!(
                        "cell {} of table {} cannot store the data format `{}`/`{}`: {}",
                        address_label(*cell),
                        selection.before.id.0,
                        next_format.data_type,
                        next_format.unit_type,
                        error.detail
                    ),
                )
            })?;
            wanted.format = next_format;
        }
        let format_changed = wanted.format != before.format;
        appearance.text_color.apply(&mut wanted.text_color);
        appearance.fill.apply(&mut wanted.fill_color);
        appearance.apply_borders(&mut wanted.borders);
        let mut wanted_margins = selection
            .table
            .cell_margins(row, column)
            .unwrap_or(TableCellMargins::INHERIT);
        margin_edit.left.apply(&mut wanted_margins.left);
        margin_edit.top.apply(&mut wanted_margins.top);
        margin_edit.right.apply(&mut wanted_margins.right);
        margin_edit.bottom.apply(&mut wanted_margins.bottom);
        if wanted == before
            && wanted_margins
                == selection
                    .table
                    .cell_margins(row, column)
                    .unwrap_or(TableCellMargins::INHERIT)
        {
            return Err(table_refusal(
                "tabledit.unchanged",
                format!(
                    "cell {} of table {} already carries this format; nothing was written",
                    address_label(*cell),
                    selection.before.id.0
                ),
            ));
        }
        let mut updated = selection.table.clone();
        if !appearance.is_empty() {
            updated = updated.with_cell_appearance(row, column, appearance)?;
        }
        if alignment.is_some() || rotation.is_some() {
            updated = updated.with_cell_format(row, column, *alignment, *rotation)?;
        }
        if format_changed {
            updated = updated.with_cell_data_format(row, column, wanted.format.clone())?;
        }
        if !margin_edit.is_keep() || !wanted_margins.is_inherit() {
            updated = updated.with_cell_margins(row, column, margin_edit)?;
        }
        let after = updated.cell(row, column).cloned().unwrap_or(before);
        let after_margins = updated
            .cell_margins(row, column)
            .unwrap_or(TableCellMargins::INHERIT);
        commit_table_geometry(
            self,
            command.document,
            &selection,
            updated,
            "format table cell",
            "tabledit.format",
            format!(
                "TABLEDIT FORMAT: cell {} of table {} now has alignment {}, rotation {}° \
                 (relative to the table frame), text colour {}, fill {}, border colour {}, border \
                 lineweight {}, borders {}, margins {}, data format `{}`/`{}`/`{}` (state: {}); \
                 one transaction / one undo step",
                address_label(*cell),
                selection.before.id.0,
                after.alignment.label(),
                after.rotation.to_degrees(),
                color_label(after.text_color, "BYLAYER"),
                color_label(after.fill_color, "NONE"),
                borders_color_label(&after.borders),
                borders_lineweight_label(&after.borders),
                borders_label(&after.borders),
                after_margins.label(),
                after.format.data_type,
                after.format.unit_type,
                after.format.format_string,
                after.state.label()
            ),
        )
    }

    /// `TABLEDIT LOCK|UNLOCK <row> <col> [CONTENT|FORMAT|ALL]`.
    ///
    /// Sets or clears one cell's lock bit(s) in the cell state byte. The
    /// content and format classes are strictly separate: `CONTENT` touches only
    /// the content lock bit, `FORMAT` only the format lock bit, and `ALL`
    /// both. `UNLOCK` clears only the lock bit; the read-only and linked status
    /// bits are preserved, so a read-only cell stays read-only after an unlock.
    /// The command is a project extension (the ribbon has no such row); a
    /// no-op lock state is `tabledit.unchanged` and opens no transaction.
    fn table_edit_lock(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Table(payload) = &command.payload else {
            return Err(table_refusal(
                "tabledit.payload",
                "TABLEDIT LOCK|UNLOCK needs a table payload (cell, lock, scope)",
            ));
        };
        let TablePayload::Lock { cell, lock, scope } = payload.as_ref() else {
            return Err(table_refusal(
                "tabledit.payload",
                format!(
                    "TABLEDIT LOCK/UNLOCK does not accept the {} form",
                    payload_name(payload)
                ),
            ));
        };
        let selection = select_table(self, session, command, "tabledit")?;
        let (row, column) = resolve_cell(*cell, &selection, "tabledit")?;
        let before = selection.table.cell(row, column).cloned().ok_or_else(|| {
            table_refusal(
                "tabledit.out_of_range",
                format!("the cell {} does not exist", address_label(*cell)),
            )
        })?;
        let mut next_state = before.state;
        match scope {
            crate::TableCellLockScope::Content => {
                next_state = next_state.with_content_locked(*lock)
            }
            crate::TableCellLockScope::Format => next_state = next_state.with_format_locked(*lock),
            crate::TableCellLockScope::All => {
                next_state = next_state
                    .with_content_locked(*lock)
                    .with_format_locked(*lock)
            }
        }
        if next_state == before.state {
            return Err(table_refusal(
                "tabledit.unchanged",
                format!(
                    "cell {} of table {} already has state {}; nothing was written",
                    address_label(*cell),
                    selection.before.id.0,
                    before.state.label()
                ),
            ));
        }
        let updated = selection.table.with_cell_state(row, column, next_state)?;
        let verb = if *lock { "LOCK" } else { "UNLOCK" };
        commit_table_geometry(
            self,
            command.document,
            &selection,
            updated,
            "lock table cell",
            "tabledit.lock",
            format!(
                "TABLEDIT {verb}: cell {} of table {} now has {} lock state {} (content lock {}, \
                 format lock {}, state {}); UNLOCK clears only the lock bit and keeps read-only/\
                 linked bits; one transaction / one undo step",
                address_label(*cell),
                selection.before.id.0,
                scope.label(),
                next_state.label(),
                next_state.contains(cad_domain::TableCellState::CONTENT_LOCKED),
                next_state.contains(cad_domain::TableCellState::FORMAT_LOCKED),
                next_state.label()
            ),
        )
    }

    /// `TABLEDIT MERGE …` / `TABLEDIT UNMERGE …`.
    fn table_edit_merge(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Table(payload) = &command.payload else {
            return Err(table_refusal(
                "tabledit.payload",
                "TABLEDIT MERGE/UNMERGE needs a table payload (anchor, span) — the cell-text form \
                 keeps its own TableEdit payload",
            ));
        };
        let selection = select_table(self, session, command, "tabledit")?;
        let (updated, message) = match payload.as_ref() {
            TablePayload::Merge {
                anchor,
                height,
                width,
            } => {
                let (row, column) = resolve_cell(*anchor, &selection, "tabledit")?;
                let covered_text =
                    covered_text_count(&selection.table, row, column, *height, *width);
                let updated = selection.table.with_merge(row, column, *height, *width)?;
                let hidden = if covered_text == 0 {
                    String::new()
                } else {
                    format!(
                        "; {covered_text} covered cell(s) keep their stored text, which this \
                         build does not concatenate into the merged cell and therefore does not \
                         draw"
                    )
                };
                (
                    updated,
                    format!(
                        "TABLEDIT MERGE: merged {height} x {width} cells anchored at ({}, {}) of \
                         table {}; one transaction / one undo step{hidden}",
                        anchor.row, anchor.col, selection.before.id.0
                    ),
                )
            }
            TablePayload::Unmerge { cell } => {
                let (row, column) = resolve_cell(*cell, &selection, "tabledit")?;
                let updated = selection.table.with_unmerge(row, column)?;
                (
                    updated,
                    format!(
                        "TABLEDIT UNMERGE: split the merged range covering ({}, {}) of table {}; \
                         one transaction / one undo step",
                        cell.row, cell.col, selection.before.id.0
                    ),
                )
            }
            other => {
                return Err(table_refusal(
                    "tabledit.payload",
                    format!(
                        "TABLEDIT MERGE/UNMERGE does not accept the {} form",
                        payload_name(other)
                    ),
                ))
            }
        };
        commit_table_geometry(
            self,
            command.document,
            &selection,
            updated,
            "edit table cells (merge)",
            "tabledit.merge",
            message,
        )
    }

    /// `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> …`.
    fn match_cell(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Table(payload) = &command.payload else {
            return Err(table_refusal(
                "matchcell.payload",
                "MATCHCELL needs a table payload (source cell, destination cells)",
            ));
        };
        let TablePayload::MatchCell { source, targets } = payload.as_ref() else {
            return Err(table_refusal(
                "matchcell.payload",
                format!(
                    "MATCHCELL does not accept the {} form",
                    payload_name(payload)
                ),
            ));
        };
        if targets.is_empty() {
            return Err(table_refusal(
                "matchcell.no_targets",
                "MATCHCELL needs at least one destination cell after the source cell",
            ));
        }
        let selection = select_table(self, session, command, "matchcell")?;
        let (source_row, source_column) = resolve_cell(*source, &selection, "matchcell")?;
        let mut target_cells = Vec::with_capacity(targets.len());
        for target in targets {
            target_cells.push(resolve_cell(*target, &selection, "matchcell")?);
        }
        // A target with a locked or read-only format refuses MATCHCELL: the
        // command must not overwrite its format. A content lock does not matter
        // here because MATCHCELL copies format only, never text.
        for (target, (row, column)) in targets.iter().zip(target_cells.iter()) {
            if let Some(cell) = selection.table.cell(*row, *column) {
                if cell.state.blocks_format_edit() {
                    return Err(table_refusal(
                        "matchcell.format_locked",
                        format!(
                            "the target cell {} of table {} has a locked or read-only format \
                             ({}); MATCHCELL does not overwrite it",
                            address_label(*target),
                            selection.before.id.0,
                            cell.state.label()
                        ),
                    ));
                }
            }
        }
        // The whole per-cell format this build models — text height, text style
        // identity/name/font, the four border edges (visibility, spacing, colour
        // and lineweight), the text alignment, the text rotation, the cell's text
        // colour, its background fill and its `GRIDFORMAT` margin override. Text
        // and merge spans are not part of it.
        let source_style = selection
            .table
            .cell(source_row, source_column)
            .map(|cell| {
                (
                    cell.text_height,
                    cell.style_name.clone(),
                    cell.style,
                    cell.font.clone(),
                    cell.borders,
                    cell.alignment,
                    cell.rotation,
                    cell.text_color,
                    cell.fill_color,
                )
            })
            .ok_or_else(|| {
                table_refusal(
                    "matchcell.out_of_range",
                    format!("the source cell {} does not exist", address_label(*source)),
                )
            })?;
        let source_margins = selection.table.cell_margins(source_row, source_column);
        let source_format = selection
            .table
            .cell(source_row, source_column)
            .map(|cell| cell.format.clone())
            .unwrap_or_default();
        let unchanged = target_cells.iter().all(|(row, column)| {
            selection.table.cell(*row, *column).is_some_and(|cell| {
                (
                    cell.text_height,
                    cell.style_name.clone(),
                    cell.style,
                    cell.font.clone(),
                    cell.borders,
                    cell.alignment,
                    cell.rotation,
                    cell.text_color,
                    cell.fill_color,
                ) == source_style
                    && cell.format == source_format
                    && selection.table.cell_margins(*row, *column) == source_margins
            })
        });
        if unchanged {
            return Err(table_refusal(
                "matchcell.unchanged",
                format!(
                    "every destination cell already carries the format of {}; nothing was written",
                    address_label(*source)
                ),
            ));
        }
        let updated = selection
            .table
            .with_cell_styles((source_row, source_column), &target_cells)?;
        let addresses = targets
            .iter()
            .map(|target| address_label(*target))
            .collect::<Vec<_>>()
            .join(", ");
        commit_table_geometry(
            self,
            command.document,
            &selection,
            updated,
            "match table cell format",
            "matchcell.applied",
            format!(
                "MATCHCELL: copied the format of {} (text height {}, style `{}`, border \
                 visibility/spacing/colour/lineweight, alignment {}, rotation {}°, text colour \
                 {}, fill {}, margins {}, data format `{}`/`{}`/`{}`; the target cell state is \
                 not copied) onto {addresses} of table {}; one transaction / one undo step",
                address_label(*source),
                source_style.0,
                source_style.1,
                source_style.5.label(),
                source_style.6.to_degrees(),
                color_label(source_style.7, "BYLAYER"),
                color_label(source_style.8, "NONE"),
                source_margins.unwrap_or(TableCellMargins::INHERIT).label(),
                source_format.data_type,
                source_format.unit_type,
                source_format.format_string,
                selection.before.id.0
            ),
        )
    }
}
