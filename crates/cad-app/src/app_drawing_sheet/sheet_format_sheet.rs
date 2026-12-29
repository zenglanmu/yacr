
impl Application {
    /// `SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> [ALL]`:
    /// migrate the active sheet's frame, view frame, title block and anchored
    /// title texts to the target paper format; `ALL` migrates every drawing
    /// layout instead.
    pub(crate) fn sheet_format(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let target = match &command.payload {
            CommandPayload::SheetFormat(format) | CommandPayload::SheetFormatAll(format) => *format,
            _ => {
                return Err(invalid(
                    "drawing.sheet_format_payload",
                    "SHEETFORMAT takes a required sheet format A4, A3, A2, A1 or A0 \
                     or ANSI_A, ANSI_B, ANSI_C, ANSI_D or ANSI_E [ALL]",
                ))
            }
        };
        if matches!(&command.payload, CommandPayload::SheetFormatAll(_)) {
            return self.sheet_format_all(command, target);
        }
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "SHEETFORMAT changes the active paper sheet; switch to a sheet first",
            ));
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let Some(current) = current_sheet_format(&drawing, layout) else {
            return Err(invalid(
                "drawing.sheet_frame_missing",
                "the active sheet has no standard frame",
            ));
        };
        if current == target && sheet_format_is_clean(&drawing, layout, target) {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "drawing.sheet_format_unchanged".into(),
                    message: format!(
                        "SHEETFORMAT: layout {} is already {}",
                        layout.0,
                        target.token()
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let old_width = current.width();
        let new_width = target.width();
        // Every standard format's template is stale: a sheet can carry more
        // than one complete or residual standard frame (copied, hand-drawn or
        // left behind by earlier behaviour), and any template line left in
        // place would duplicate or bloat the target frame. Match the union of
        // all ten standard templates (140 segments); a custom layer-0 paper
        // line is not any standard template line and stays.
        let mut old_segments: Vec<PaperSegment> = Vec::new();
        for format in SheetFormat::ALL {
            old_segments.extend(template_lines(format));
        }
        let mut deleted: Vec<(EntityId, DbEntity)> = drawing
            .entities()
            .filter_map(|entity| {
                let actual = paper_line(entity, layout)?;
                old_segments
                    .iter()
                    .any(|expected| same_segment(actual, *expected))
                    .then(|| (entity.id, entity.clone()))
            })
            .collect();

        // The field identity is the anchor (see `drawing_title`). The field's
        // source is, in order: the first TEXT at the old format's anchor, else
        // the first TEXT already at the target anchor, else the first TEXT at
        // any standard format's anchor. The source is kept or moved to the
        // target anchor, and every other TEXT at a standard format's anchor
        // for that field is deleted as stale. A field with no standard-anchor
        // text is left untouched (no text is invented, moved or deleted). A
        // title row the user dragged off every standard anchor is not found
        // and is skipped.
        let mut moved: Vec<(EntityId, DbEntity, DbEntity)> = Vec::new();
        for field in DrawingTitleField::ALL {
            let anchored: Vec<DbEntity> = drawing
                .entities()
                .filter(|entity| entity.space == SpaceId::Paper(layout))
                .filter(|entity| match &entity.geometry {
                    SemanticGeometry::Text { position, .. } => SheetFormat::ALL
                        .into_iter()
                        .any(|format| anchor_matches(position, field, format.width())),
                    _ => false,
                })
                .cloned()
                .collect();
            let source = anchored
                .iter()
                .find(|entity| match &entity.geometry {
                    SemanticGeometry::Text { position, .. } => {
                        anchor_matches(position, field, old_width)
                    }
                    _ => false,
                })
                .or_else(|| {
                    anchored.iter().find(|entity| match &entity.geometry {
                        SemanticGeometry::Text { position, .. } => {
                            anchor_matches(position, field, new_width)
                        }
                        _ => false,
                    })
                })
                .or_else(|| anchored.first());
            let Some(before) = source.cloned() else {
                continue;
            };
            for entity in anchored.iter().filter(|entity| entity.id != before.id) {
                if !deleted.iter().any(|(existing, _)| *existing == entity.id) {
                    deleted.push((entity.id, entity.clone()));
                }
            }
            let mut after = before.clone();
            if let SemanticGeometry::Text { position, .. } = &mut after.geometry {
                *position = field.anchor_on(new_width);
            }
            if after != before {
                moved.push((before.id, before, after));
            }
        }

        let mut candidate = drawing;
        let template = template_lines(target);
        // Every template line moves to the target format: border (orders 0-3),
        // view-region frame (4-7) and title block (8-13). A missing old line
        // simply matches nothing and is skipped; the target always writes 14.
        let mut inserted: Vec<DbEntity> = Vec::new();
        for (index, (a, b)) in template.iter().enumerate() {
            let id = candidate.allocate_entity_id();
            inserted.push(line_entity(id, layout, *a, *b, index as i64));
        }

        let transaction = next_transaction_id();
        let mut change_set = {
            let mut staged = candidate.begin_drawing_transaction("sheetformat", transaction)?;
            for (id, _) in &deleted {
                staged.delete_entity(*id)?;
            }
            for (_, _, after) in &moved {
                staged.update_entity(after.clone())?;
            }
            for entity in &inserted {
                staged.insert_entity(entity.clone())?;
            }
            staged.commit()?
        };
        // The new ids were allocated before the staged batch, so the database's
        // watermark diff cannot see them; the header (id counters) is dirty and
        // must be rewritten or a reopened document would reuse them.
        change_set.scope.header();

        let mut patches: Vec<DrawingPatch> = deleted
            .iter()
            .map(|(id, before)| drawing_patch(*id, Some(before.clone()), None))
            .collect();
        patches.extend(moved.iter().map(|(id, before, after)| {
            drawing_patch(*id, Some(before.clone()), Some(after.clone()))
        }));
        patches.extend(
            inserted
                .iter()
                .map(|entity| drawing_patch(entity.id, None, Some(entity.clone()))),
        );
        let mut objects: Vec<ObjectId> = inserted
            .iter()
            .map(|entity| ObjectId(entity.id.0))
            .collect();
        objects.extend(moved.iter().map(|(id, _, _)| ObjectId(id.0)));
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "sheetformat".into(),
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
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.sheet_format".into(),
                message: format!(
                    "SHEETFORMAT: sheet format {} -> {} on layout {} ({} border, view-frame and \
                     title-block lines replaced, {} title text rows moved); existing views and \
                     viewports keep their coordinates",
                    current.token(),
                    target.token(),
                    layout.0,
                    inserted.len(),
                    moved.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> ALL`:
    /// migrate every paper layout in the document to the target format in one
    /// transaction. A layout without a recognisable standard frame refuses the
    /// whole command before any write; a layout already clean at the target is
    /// skipped. The active space is never read or changed.
    fn sheet_format_all(
        &mut self,
        command: &Command,
        target: SheetFormat,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut layout_ids: Vec<LayoutId> = drawing.layouts().map(|layout| layout.id).collect();
        layout_ids.sort_by_key(|layout| layout.0);
        if layout_ids.is_empty() {
            return Err(invalid(
                "drawing.no_sheet",
                "SHEETFORMAT ALL needs at least one drawing layout; this document has none",
            ));
        }
        let mut currents: Vec<(LayoutId, SheetFormat)> = Vec::with_capacity(layout_ids.len());
        for layout in &layout_ids {
            let Some(current) = current_sheet_format(&drawing, *layout) else {
                return Err(invalid(
                    "drawing.sheet_frame_missing",
                    format!(
                        "SHEETFORMAT ALL: layout {} has no standard frame; no layout was changed",
                        layout.0
                    ),
                ));
            };
            currents.push((*layout, current));
        }
        let total = layout_ids.len();
        let pending: Vec<(LayoutId, SheetFormat)> = currents
            .iter()
            .copied()
            .filter(|(layout, current)| {
                *current != target || !sheet_format_is_clean(&drawing, *layout, target)
            })
            .collect();
        if pending.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "drawing.sheet_format_unchanged".into(),
                    message: format!(
                        "SHEETFORMAT ALL: all {} layout(s) are already {}",
                        total,
                        target.token()
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let mut candidate = drawing.clone();
        let mut deleted: Vec<(EntityId, DbEntity)> = Vec::new();
        let mut moved: Vec<(EntityId, DbEntity, DbEntity)> = Vec::new();
        let mut inserted: Vec<DbEntity> = Vec::new();
        let mut detail: Vec<String> = Vec::new();
        for (layout, current) in &pending {
            let (layout_deleted, layout_moved, layout_inserted) =
                plan_layout_sheet_format(&drawing, &mut candidate, *layout, *current, target);
            detail.push(format!(
                "layout {} {} -> {}",
                layout.0,
                current.token(),
                target.token()
            ));
            deleted.extend(layout_deleted);
            moved.extend(layout_moved);
            inserted.extend(layout_inserted);
        }

        let transaction = next_transaction_id();
        let mut change_set = {
            let mut staged = candidate.begin_drawing_transaction("sheetformat", transaction)?;
            for (id, _) in &deleted {
                staged.delete_entity(*id)?;
            }
            for (_, _, after) in &moved {
                staged.update_entity(after.clone())?;
            }
            for entity in &inserted {
                staged.insert_entity(entity.clone())?;
            }
            staged.commit()?
        };
        change_set.scope.header();

        let mut patches: Vec<DrawingPatch> = deleted
            .iter()
            .map(|(id, before)| drawing_patch(*id, Some(before.clone()), None))
            .collect();
        patches.extend(moved.iter().map(|(id, before, after)| {
            drawing_patch(*id, Some(before.clone()), Some(after.clone()))
        }));
        patches.extend(
            inserted
                .iter()
                .map(|entity| drawing_patch(entity.id, None, Some(entity.clone()))),
        );
        let mut objects: Vec<ObjectId> = inserted
            .iter()
            .map(|entity| ObjectId(entity.id.0))
            .collect();
        objects.extend(moved.iter().map(|(id, _, _)| ObjectId(id.0)));
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "sheetformat".into(),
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
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.sheet_format".into(),
                message: format!(
                    "SHEETFORMAT {} ALL: migrated {} of {} layout(s) to {} ({} border, view-frame \
                     and title-block lines replaced, {} title text rows moved; {}); existing views \
                     and viewports keep their coordinates",
                    target.token(),
                    pending.len(),
                    total,
                    target.token(),
                    inserted.len(),
                    moved.len(),
                    detail.join("; ")
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
