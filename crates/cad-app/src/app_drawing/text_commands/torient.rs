#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `TORIENT`: Most Readable (bare), one absolute rotation, or Reverse.
    ///
    /// Reverse (`CommandPayload::TorientReverse`) adds 180° to each stored
    /// rotation — the rotation-only representation of the Express Tools reverse
    /// mode. One transaction / one undo step for every changed Text entity; a
    /// non-Text selection is reported, never fatal. A selection with no Text
    /// change is `torient.unchanged` and writes nothing.
    pub(crate) fn torient(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let mode = match &command.payload {
            CommandPayload::None => TorientMode::MostReadable,
            CommandPayload::Torient { angle_degrees } => match angle_degrees {
                Some(degrees) => {
                    if !degrees.is_finite() {
                        return Err(refusal(
                            "torient.invalid_angle",
                            format!("TORIENT angle must be finite, got {degrees}"),
                        ));
                    }
                    TorientMode::Absolute(degrees.to_radians())
                }
                None => TorientMode::MostReadable,
            },
            CommandPayload::TorientReverse => TorientMode::Reverse,
            _ => {
                return Err(refusal(
                    "torient.invalid_payload",
                    "TORIENT takes no payload (Most Readable), one Torient { angle_degrees } \
                     payload (absolute angle) or TorientReverse",
                ));
            }
        };
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(refusal(
                "torient.needs_selection",
                "TORIENT needs at least one selected Text/MText entity",
            ));
        }
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        let mut diagnostics = Vec::new();
        let mut planned: Vec<(DbEntity, DbEntity)> = Vec::new();
        for reference in &references {
            if reference.document != document_id {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "torient.not_reset".into(),
                    message: format!(
                        "torient.not_reset: entity {} belongs to another document",
                        reference.entity.0
                    ),
                });
                continue;
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                diagnostics.push(not_reset(
                    "torient.not_reset",
                    reference.entity,
                    "block-instance member or sub-element",
                    "only a directly addressable Text/MText entity has a writable rotation",
                ));
                continue;
            }
            let Some(before) = drawing.entity(reference.entity).cloned() else {
                diagnostics.push(not_reset(
                    "torient.not_reset",
                    reference.entity,
                    "missing",
                    "the selected entity does not resolve",
                ));
                continue;
            };
            let SemanticGeometry::Text { rotation, .. } = &before.geometry else {
                diagnostics.push(not_reset(
                    "torient.not_reset",
                    before.id,
                    kind_name(&before.geometry),
                    "TORIENT resets Text/MText rotations only in this build",
                ));
                continue;
            };
            let target = match mode {
                TorientMode::Absolute(radians) => radians,
                TorientMode::MostReadable => most_readable_rotation(*rotation),
                // Reverse is representable purely as a 180° rotation. A true
                // mirror (negative scale / MIRRTEXT) has no model field, so it is
                // not faked here; only the rotation is changed.
                TorientMode::Reverse => *rotation + std::f64::consts::PI,
            };
            if !target.is_finite() {
                diagnostics.push(not_reset(
                    "torient.not_reset",
                    before.id,
                    "TEXT",
                    "the stored rotation is not finite",
                ));
                continue;
            }
            if target == *rotation {
                continue;
            }
            let mut after = before.clone();
            if let SemanticGeometry::Text { rotation, .. } = &mut after.geometry {
                *rotation = target;
            }
            planned.push((before, after));
        }
        let selected = references.len();
        if planned.is_empty() {
            return Ok(unchanged(
                "torient.unchanged",
                format!(
                    "TORIENT ({}): none of the {selected} selected entities changed; \
                     nothing was written",
                    mode.label()
                ),
                diagnostics,
            ));
        }

        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged =
                candidate.begin_drawing_transaction("text orientation", transaction)?;
            for (_, after) in &planned {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(planned.len());
        let mut objects = Vec::with_capacity(planned.len());
        for (before, _) in &planned {
            let after = candidate
                .entity(before.id)
                .cloned()
                .ok_or_else(|| CadError::Invariant("oriented text vanished after commit".into()))?;
            patches.push(drawing_patch(before.id, Some(before.clone()), Some(after)));
            objects.push(ObjectId(before.id.0));
        }
        let changed = objects.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "text orientation".into(),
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
        let mut all_diagnostics = diagnostics;
        all_diagnostics.push(Diagnostic {
            object: None,
            code: "drawing.torient".into(),
            message: format!(
                "TORIENT: reset {changed} of {selected} selected text entities to {}",
                mode.label()
            ),
        });
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: all_diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// `TCASE`: change the case of the selected text (Title by default).
    ///
    /// One transaction / one undo step; non-text targets are `tcase.not_reset`
    /// diagnostics and never fail the command when at least one target changed.
    pub(crate) fn tcase(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let mode = match &command.payload {
            CommandPayload::None => TextCaseMode::Title,
            CommandPayload::TCase { mode } => *mode,
            _ => {
                return Err(refusal(
                    "tcase.invalid_payload",
                    "TCASE takes no payload, or one TCase { mode } payload",
                ));
            }
        };
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(refusal(
                "tcase.needs_selection",
                "TCASE needs at least one selected text entity",
            ));
        }
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        let mut diagnostics = Vec::new();
        let mut planned: Vec<(DbEntity, DbEntity)> = Vec::new();
        for reference in &references {
            if reference.document != document_id {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "tcase.not_reset".into(),
                    message: format!(
                        "tcase.not_reset: entity {} belongs to another document",
                        reference.entity.0
                    ),
                });
                continue;
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                diagnostics.push(not_reset(
                    "tcase.not_reset",
                    reference.entity,
                    "block-instance member or sub-element",
                    "only a directly addressable text entity has a writable string",
                ));
                continue;
            }
            let Some(before) = drawing.entity(reference.entity).cloned() else {
                diagnostics.push(not_reset(
                    "tcase.not_reset",
                    reference.entity,
                    "missing",
                    "the selected entity does not resolve",
                ));
                continue;
            };
            match &before.geometry {
                SemanticGeometry::Text { text, .. } => {
                    let changed = apply_text_case(text, mode);
                    if changed == *text {
                        continue;
                    }
                    let mut after = before.clone();
                    if let SemanticGeometry::Text { text, .. } = &mut after.geometry {
                        *text = changed;
                    }
                    planned.push((before, after));
                }
                SemanticGeometry::MultiLeader(leader)
                    if leader.content().kind() == MLeaderContentKind::Text =>
                {
                    let changed = apply_text_case(&leader.text().string, mode);
                    if changed == leader.text().string {
                        continue;
                    }
                    match leader.with_text(&changed) {
                        Ok(geometry) => {
                            let mut after = before.clone();
                            after.geometry = SemanticGeometry::MultiLeader(Box::new(geometry));
                            planned.push((before, after));
                        }
                        Err(error) => diagnostics.push(not_reset(
                            "tcase.not_reset",
                            before.id,
                            "MULTILEADER",
                            &format!("its text could not be rewritten: {error:?}"),
                        )),
                    }
                }
                other => diagnostics.push(not_reset(
                    "tcase.not_reset",
                    before.id,
                    kind_name(other),
                    "TCASE changes Text/MText and MULTILEADER text only in this build \
                     (attribute and dimension text are not modelled)",
                )),
            }
        }
        let selected = references.len();
        if planned.is_empty() {
            return Ok(unchanged(
                "tcase.unchanged",
                format!(
                    "TCASE {}: none of the {selected} selected entities changed; nothing was written",
                    case_mode_name(mode)
                ),
                diagnostics,
            ));
        }
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("text case", transaction)?;
            for (_, after) in &planned {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(planned.len());
        let mut objects = Vec::with_capacity(planned.len());
        for (before, _) in &planned {
            let after = candidate.entity(before.id).cloned().ok_or_else(|| {
                CadError::Invariant("case-changed text vanished after commit".into())
            })?;
            patches.push(drawing_patch(before.id, Some(before.clone()), Some(after)));
            objects.push(ObjectId(before.id.0));
        }
        let changed = objects.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "text case".into(),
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
        let mut all_diagnostics = diagnostics;
        all_diagnostics.push(Diagnostic {
            object: None,
            code: "drawing.tcase".into(),
            message: format!(
                "TCASE {}: changed {changed} of {selected} selected text entities",
                case_mode_name(mode)
            ),
        });
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: all_diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
