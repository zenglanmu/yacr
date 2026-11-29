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
                    _ => self.table_edit_merge(session, command),
                },
                _ => Err(table_refusal(
                    "tabledit.payload",
                    "TABLEDIT needs a table payload (MERGE/UNMERGE/FORMAT) or the cell-text form",
                )),
            },
            ExtendedCommandId::MatchCell => self.match_cell(session, command),
            ExtendedCommandId::TableStyleList => self.table_style(session, command),
            other => Err(CadError::Invariant(format!(
                "not a table operation: {other:?}"
            ))),
        }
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
        {
            return Err(table_refusal(
                "tabledit.format_empty",
                "TABLEDIT FORMAT needs at least one of ALIGN <code>, ROTATION <degrees>, \
                 COLOR <aci|BYLAYER>, FILL <aci|NONE>, LINEWEIGHT <mm|BYLAYER>, \
                 BORDERCOLOR <aci|BYLAYER>, BORDER <ON|OFF|SINGLE|DOUBLE> [<spacing>] or \
                 MARGIN <l> <t> <r> <b>|INHERIT",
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
        // The state the write would produce, so an identical re-write is
        // `tabledit.unchanged` and opens no transaction.
        let mut wanted = before.clone();
        if let Some(value) = alignment {
            wanted.alignment = *value;
        }
        if let Some(value) = rotation {
            wanted.rotation = *value;
        }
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
                 lineweight {}, borders {}, margins {}; one transaction / one undo step",
                address_label(*cell),
                selection.before.id.0,
                after.alignment.label(),
                after.rotation.to_degrees(),
                color_label(after.text_color, "BYLAYER"),
                color_label(after.fill_color, "NONE"),
                borders_color_label(&after.borders),
                borders_lineweight_label(&after.borders),
                borders_label(&after.borders),
                after_margins.label()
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
                 {}, fill {}, margins {}) onto {addresses} of table {}; one transaction / one undo \
                 step",
                address_label(*source),
                source_style.0,
                source_style.1,
                source_style.5.label(),
                source_style.6.to_degrees(),
                color_label(source_style.7, "BYLAYER"),
                color_label(source_style.8, "NONE"),
                source_margins.unwrap_or(TableCellMargins::INHERIT).label(),
                selection.before.id.0
            ),
        )
    }
}
