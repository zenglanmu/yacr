#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `MPEDIT`: one typed polyline option over **every** selected object.
    ///
    /// `CLOSE` / `OPEN` / `REVERSE` are applied per selected polyline in one
    /// transaction / one undo step. `convert` (the `PEDITACCEPT` answer) first
    /// turns every selected LINE/ARC into an exact polyline — a LINE is its two
    /// endpoints, an ARC of the `+Z` plane is one bulge segment — so MPEDIT also
    /// performs AutoCAD's "Object selected is not a polyline. Do you want it to
    /// turn into one?" conversion for a batch.
    ///
    /// Every other PEDIT option (`JOIN`, `FIT`, `SPLINE`, `DECURVE`, `WIDTH`,
    /// `LTYPE GEN`, `UNDO`) delegates to [`Self::pedit_request`] and therefore
    /// keeps exactly PEDIT's planners, selection rules and refusals: a
    /// heterogeneous batch has no defined meaning for them, so a mismatch is a
    /// named refusal from `pedit`, never a silent partial edit. That includes
    /// `MPEDIT WIDTH <w>` (the multi-selection uniform-width write) and
    /// `MPEDIT LTYPE GEN` (the shared named refusal while the entity model has
    /// no linetype-generation flag). Objects that need no change are reported
    /// one by one (`mpedit.unchanged`) and write nothing.
    pub(crate) fn mpedit(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = match &command.payload {
            CommandPayload::Draw2(payload) => match **payload {
                Draw2Payload::Mpedit(request) => request,
                _ => {
                    return Err(refusal(
                        "mpedit.payload",
                        "MPEDIT needs a Draw2::Mpedit(PeditEditCommand) or PeditEdit payload",
                    ));
                }
            },
            CommandPayload::PeditEdit(request) => *request,
            _ => {
                return Err(refusal(
                    "mpedit.payload",
                    "MPEDIT needs a Draw2::Mpedit(PeditEditCommand) or PeditEdit payload",
                ));
            }
        };
        if !matches!(
            request.option,
            PeditEditOption::Close | PeditEditOption::Open | PeditEditOption::Reverse
        ) {
            // `JOIN`/`FIT`/`SPLINE`/`DECURVE`/`WIDTH`/`LTYPE GEN`/`UNDO` are
            // PEDIT's own plans; reuse them verbatim (one transaction there).
            return self.pedit_request(session, command, request);
        }
        let refs = session.selection.refs();
        if refs.is_empty() {
            return Err(refusal(
                "mpedit.selection",
                "MPEDIT needs at least one selected polyline",
            ));
        }
        let document_id = command.document;
        let (mut entities, mut diagnostics) = self.resolve_batch(document_id, refs, "mpedit")?;
        let mut changes = Vec::new();
        entities.sort_by_key(|entity| (entity.draw_order, entity.id.0));
        for entity in entities {
            // `convert` expands a LINE/ARC into the exact polyline form; an
            // unconverted object that is not a polyline is skipped by name.
            let mut converted = false;
            let source = match &entity.geometry {
                SemanticGeometry::Polyline { .. } => entity.geometry.clone(),
                other if request.convert => match convert_mpedit_object(other) {
                    Ok(geometry) => {
                        converted = true;
                        geometry
                    }
                    Err(reason) => {
                        diagnostics.push(skipped("mpedit.skipped", entity.id, &reason));
                        continue;
                    }
                },
                other => {
                    diagnostics.push(skipped(
                        "mpedit.skipped",
                        entity.id,
                        &format!(
                            "{} is not an LWPOLYLINE (pass convert = true to turn it into one)",
                            class_name(other)
                        ),
                    ));
                    continue;
                }
            };
            let (points, bulges, closed) = match &source {
                SemanticGeometry::Polyline {
                    points,
                    bulges,
                    closed,
                    ..
                } => (points.clone(), bulges.clone(), *closed),
                other => unreachable!("MPEDIT source is always a polyline, got {other:?}"),
            };
            let mut unchanged: Option<&str> = None;
            let geometry = match request.option {
                PeditEditOption::Close => {
                    if closed {
                        unchanged = Some("already closed");
                        source.clone()
                    } else if points.len() < 3 {
                        diagnostics.push(skipped(
                            "mpedit.skipped",
                            entity.id,
                            "fewer than three vertices cannot form a closed ring",
                        ));
                        continue;
                    } else {
                        SemanticGeometry::Polyline {
                            points,
                            bulges,
                            closed: true,
                            width: 0.0,
                        }
                    }
                }
                PeditEditOption::Open => {
                    if !closed {
                        unchanged = Some("already open");
                        source.clone()
                    } else {
                        SemanticGeometry::Polyline {
                            points,
                            bulges,
                            closed: false,
                            width: 0.0,
                        }
                    }
                }
                PeditEditOption::Reverse => {
                    match super::super::modify_extra::reverse_geometry(&source) {
                        Ok(geometry) => geometry,
                        Err(error) => {
                            diagnostics.push(skipped(
                                "mpedit.skipped",
                                entity.id,
                                &error.to_string(),
                            ));
                            continue;
                        }
                    }
                }
                _ => unreachable!("only CLOSE/OPEN/REVERSE reach the batch path"),
            };
            if converted || geometry != entity.geometry {
                changes.push(CurveChange::Replace(entity, geometry));
            } else if let Some(reason) = unchanged {
                diagnostics.push(skipped("mpedit.unchanged", entity.id, reason));
            }
        }
        self.commit_curve_changes_inner(document_id, changes, diagnostics, "mpedit", true)
    }

    /// Resolve refs to direct model-space entities, refusing anything else.
    ///
    /// `label` is the refusal prefix (`trex`, `extrim`, `mpedit`).
    pub(crate) fn resolve_batch(
        &self,
        document_id: DocumentId,
        refs: &[SelectionRef],
        label: &str,
    ) -> CadResult<(Vec<DbEntity>, Vec<Diagnostic>)> {
        let (entities, diagnostics) = self.resolve_batch_no_space(document_id, refs, label)?;
        if let Some(entity) = entities
            .iter()
            .find(|entity| entity.space != SpaceId::Model)
        {
            return Err(refusal(
                &format!("{label}.not_addressable"),
                format!(
                    "entity {} is not in model space; this command edits model space only",
                    entity.id.0
                ),
            ));
        }
        Ok((entities, diagnostics))
    }

    /// Resolve refs to direct entities in any space (DRAWORDER filters below).
    pub(crate) fn resolve_batch_no_space(
        &self,
        document_id: DocumentId,
        refs: &[SelectionRef],
        label: &str,
    ) -> CadResult<(Vec<DbEntity>, Vec<Diagnostic>)> {
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| refusal(&format!("{label}.not_addressable"), "document not open"))?
            .drawing
            .as_ref();
        let mut seen = BTreeSet::new();
        let mut entities = Vec::new();
        let mut diagnostics = Vec::new();
        for reference in refs {
            if reference.document != document_id {
                return Err(refusal(
                    &format!("{label}.not_addressable"),
                    format!("entity {} belongs to another document", reference.entity.0),
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(refusal(
                    &format!("{label}.not_addressable"),
                    format!(
                        "entity {} is referenced through a block instance or a sub-element",
                        reference.entity.0
                    ),
                ));
            }
            if !seen.insert(reference.entity) {
                continue;
            }
            let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                refusal(
                    &format!("{label}.not_addressable"),
                    format!(
                        "entity {} does not exist in this drawing",
                        reference.entity.0
                    ),
                )
            })?;
            entities.push(entity);
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: format!("{label}.selection"),
            message: format!(
                "{label}: {} distinct directly addressable object(s)",
                entities.len()
            ),
        });
        Ok((entities, diagnostics))
    }

    /// Stage a planned set of curve replacements/deletes in one transaction.
    pub(crate) fn commit_curve_changes(
        &mut self,
        document_id: DocumentId,
        changes: Vec<CurveChange>,
        diagnostics: Vec<Diagnostic>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        self.commit_curve_changes_inner(document_id, changes, diagnostics, label, false)
    }

    /// The one batch-commit funnel, with an option to re-derive the entity's
    /// `type_key` from the replacement geometry (needed when a command converts
    /// a LINE/ARC into a POLYLINE, which is what MPEDIT's `convert` answer does).
    fn commit_curve_changes_inner(
        &mut self,
        document_id: DocumentId,
        changes: Vec<CurveChange>,
        diagnostics: Vec<Diagnostic>,
        label: &str,
        retype: bool,
    ) -> CadResult<CommandOutcome> {
        if changes.is_empty() {
            let mut diagnostics = diagnostics;
            diagnostics.push(Diagnostic {
                object: None,
                code: format!("{label}.nothing_changed"),
                message: format!("{label}: no object needed a change; nothing was written"),
            });
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics,
                measurement: None,
                point_report: None,
            });
        }
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| refusal(&format!("{label}.not_addressable"), "document not open"))?
            .drawing
            .as_ref()
            .clone();
        let drawing = &mut candidate;
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction(label, transaction)?;
            for change in &changes {
                match change {
                    CurveChange::Replace(before, geometry) => {
                        let mut after = before.clone();
                        after.geometry = geometry.clone();
                        if retype {
                            after.object.type_key = class_name(geometry).to_string();
                        }
                        staged.update_entity(after)?;
                    }
                    CurveChange::Delete(before, _) => staged.delete_entity(before.id)?,
                }
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(changes.len());
        let mut ids = Vec::with_capacity(changes.len());
        for change in changes {
            match change {
                CurveChange::Replace(before, _) => {
                    let after = drawing.entity(before.id).cloned().ok_or_else(|| {
                        CadError::Invariant(format!(
                            "{label}: entity {} vanished after commit",
                            before.id.0
                        ))
                    })?;
                    ids.push(ObjectId(before.id.0));
                    patches.push(drawing_patch(before.id, Some(before), Some(after)));
                }
                CurveChange::Delete(before, state) => {
                    ids.push(ObjectId(before.id.0));
                    patches.push(drawing_patch_deleted(before.id, before, state));
                }
            }
        }
        let count = ids.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.into(),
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
        let mut diagnostics = diagnostics;
        diagnostics.push(Diagnostic {
            object: None,
            code: format!("{label}.applied"),
            message: format!("{label}: changed {count} object(s) in one transaction"),
        });
        Ok(CommandOutcome {
            objects: ids,
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
pub(crate) fn plan_reason(reason: PlanRefusal) -> String {
    match reason {
        PlanRefusal::Invalid(message) | PlanRefusal::Unsupported(message) => message,
    }
}
/// The human-readable detail of a per-target capability error, without the
/// `Unsupported:`/`Invalid input:` wrapper a [`CadError`] display carries.
pub(crate) fn refusal_detail(error: CadError) -> String {
    match error {
        CadError::Unsupported(message) | CadError::InvalidInput(message) => message,
        other => other.to_string(),
    }
}
