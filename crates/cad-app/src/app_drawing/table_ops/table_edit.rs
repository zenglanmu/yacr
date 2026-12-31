impl Application {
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
                    cell.borders.clone(),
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
                    cell.borders.clone(),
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
