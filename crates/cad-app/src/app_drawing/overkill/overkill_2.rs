#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `OVERKILL`: remove duplicates / combine collinear objects / optimise
    /// polyline segments over the current selection, in **one** transaction.
    ///
    /// The selection is the whole input (AutoCAD's select-objects prompt is the
    /// declared divergence). Every selected ref must be directly addressable and
    /// resolve to a stored entity; the first violation refuses the whole command
    /// before a write. See the module docs for the comparison and repair rules.
    pub(crate) fn overkill(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let settings = overkill_settings(command)?;
        if !settings.tolerance.is_finite() || settings.tolerance < 0.0 {
            return Err(CadError::InvalidInput(
                "overkill.tolerance: the comparison tolerance must be finite and non-negative \
                 (0 means exact)"
                    .into(),
            ));
        }
        if !settings.ignore_thickness {
            return Err(CadError::Unsupported(
                "overkill.thickness_not_modelled: entities in this build have no thickness \
                 field, so thickness cannot be compared"
                    .into(),
            ));
        }
        if !settings.ignore_plot_style {
            return Err(CadError::Unsupported(
                "overkill.plot_style_not_modelled: entities in this build have no plot-style \
                 field, so plot style cannot be compared"
                    .into(),
            ));
        }
        if !settings.ignore_material {
            return Err(CadError::Unsupported(
                "overkill.material_not_modelled: entities in this build have no material field, \
                 so material cannot be compared"
                    .into(),
            ));
        }
        let references = session.selection.refs();
        if references.is_empty() {
            return Err(CadError::InvalidInput(
                "overkill.selection: OVERKILL needs at least one selected entity".into(),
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

        // Resolve the directly addressable rows first; a foreign or
        // block-instance/sub-element ref is a named refusal (never silently
        // skipped, because the user asked to compare that object).
        let mut seen: Vec<EntityId> = Vec::new();
        let mut candidates: Vec<Candidate> = Vec::new();
        for reference in references {
            if reference.document != document_id {
                return Err(CadError::InvalidInput(format!(
                    "overkill.not_addressable: entity {} belongs to another document",
                    reference.entity.0
                )));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(CadError::InvalidInput(format!(
                    "overkill.not_addressable: entity {} is referenced through a block instance \
                     or a sub-element; only directly addressable entities can be compared",
                    reference.entity.0
                )));
            }
            if seen.contains(&reference.entity) {
                continue;
            }
            seen.push(reference.entity);
            let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "overkill.target_missing: entity {} does not exist in this drawing",
                    reference.entity.0
                ))
            })?;
            candidates.push(Candidate {
                before: entity.clone(),
                working: entity,
                deleted: false,
                updated: false,
            });
        }
        // Deterministic keeper order: the lowest draw order, ties on the id.
        candidates.sort_by_key(|candidate| (candidate.before.draw_order, candidate.before.id.0));
        let mut diagnostics = Vec::new();
        if settings.maintain_associative {
            diagnostics.push(Diagnostic {
                object: None,
                code: "overkill.associative_noop".into(),
                message: "OVERKILL: 'maintain associative objects' is a no-op; this build has no \
                          association model"
                    .into(),
            });
        }
        if settings.optimize_segments && settings.ignore_polyline_segment_width {
            diagnostics.push(Diagnostic {
                object: None,
                code: "overkill.segment_width_not_modelled".into(),
                message: "OVERKILL: polyline segment width is not modelled; the 'ignore polyline \
                          segment width' sub-option changes nothing"
                    .into(),
            });
        }

        let mut counts = Counts::default();

        // 1. Polyline segment optimisation (before the duplicate pass so two
        //    polylines that differ only by zero-length segments still compare
        //    equal).
        if settings.optimize_segments && !settings.do_not_break_polylines {
            for candidate in &mut candidates {
                if candidate.deleted {
                    continue;
                }
                let SemanticGeometry::Polyline {
                    points,
                    bulges,
                    closed,
                    ..
                } = &candidate.working.geometry
                else {
                    continue;
                };
                let optimized = optimize_polyline(points, bulges, *closed, settings.tolerance);
                let (new_points, new_bulges) = match optimized {
                    PolylineOptimization::Unchanged => continue,
                    PolylineOptimization::UnsupportedLayout => {
                        counts.polyline_layout_unsupported += 1;
                        continue;
                    }
                    PolylineOptimization::Changed(points, bulges) => (points, bulges),
                };
                if new_points.len() < 2 {
                    candidate.deleted = true;
                    candidate.updated = false;
                    counts.polyline_collapsed += 1;
                    continue;
                }
                candidate.working.geometry = SemanticGeometry::Polyline {
                    points: new_points,
                    bulges: new_bulges,
                    closed: *closed,
                    width: 0.0,
                };
                candidate.updated = true;
                counts.polylines_optimized += 1;
            }
        }

        // 2. Duplicate objects.
        for i in 0..candidates.len() {
            if candidates[i].deleted {
                continue;
            }
            for j in 0..i {
                if candidates[j].deleted {
                    continue;
                }
                if properties_match(
                    drawing,
                    &candidates[j].before,
                    &candidates[i].before,
                    &settings,
                ) && same_duplicate_geometry(
                    &candidates[j].working.geometry,
                    &candidates[i].working.geometry,
                    settings.tolerance,
                ) {
                    candidates[i].deleted = true;
                    candidates[i].updated = false;
                    counts.duplicates += 1;
                    break;
                }
            }
        }

        // 3. Collinear LINE combines, repeated until no pair merges (a chain of
        //    overlapping segments can merge several times into one union).
        if settings.combine_partial_overlap || settings.combine_end_to_end {
            loop {
                let mut merged = false;
                'outer: for i in 0..candidates.len() {
                    if candidates[i].deleted {
                        continue;
                    }
                    for j in 0..i {
                        if candidates[j].deleted {
                            continue;
                        }
                        if !properties_match(
                            drawing,
                            &candidates[j].before,
                            &candidates[i].before,
                            &settings,
                        ) {
                            continue;
                        }
                        let Some(combined) = collinear_merge(
                            &candidates[j].working.geometry,
                            &candidates[i].working.geometry,
                            settings.tolerance,
                        ) else {
                            continue;
                        };
                        let allowed = match combined {
                            Collinear::Partial(_) => settings.combine_partial_overlap,
                            Collinear::EndToEnd(_) => settings.combine_end_to_end,
                        };
                        if !allowed {
                            continue;
                        }
                        let union = match combined {
                            Collinear::Partial(union) | Collinear::EndToEnd(union) => union,
                        };
                        candidates[i].deleted = true;
                        candidates[i].updated = false;
                        counts.merged += 1;
                        if !same_duplicate_geometry(
                            &candidates[j].working.geometry,
                            &union,
                            settings.tolerance,
                        ) {
                            candidates[j].working.geometry = union;
                            candidates[j].updated = true;
                        }
                        merged = true;
                        break 'outer;
                    }
                }
                if !merged {
                    break;
                }
            }
        }

        // 4. Arcs drawn over circles.
        for i in 0..candidates.len() {
            if candidates[i].deleted {
                continue;
            }
            let SemanticGeometry::Arc {
                center,
                normal,
                radius,
                ..
            } = &candidates[i].working.geometry
            else {
                continue;
            };
            for j in 0..candidates.len() {
                if i == j || candidates[j].deleted {
                    continue;
                }
                let SemanticGeometry::Circle {
                    center: circle_center,
                    normal: circle_normal,
                    radius: circle_radius,
                } = &candidates[j].working.geometry
                else {
                    continue;
                };
                if properties_match(
                    drawing,
                    &candidates[j].before,
                    &candidates[i].before,
                    &settings,
                ) && points_equal(*center, *circle_center, settings.tolerance)
                    && points_equal(*normal, *circle_normal, settings.tolerance)
                    && within(*radius, *circle_radius, settings.tolerance)
                {
                    candidates[i].deleted = true;
                    candidates[i].updated = false;
                    counts.arcs_over_circles += 1;
                    break;
                }
            }
        }

        // 5. Standalone LINE/ARC segments duplicated by a polyline segment.
        if settings.optimize_segments {
            for i in 0..candidates.len() {
                if candidates[i].deleted {
                    continue;
                }
                if !matches!(
                    candidates[i].working.geometry,
                    SemanticGeometry::Line { .. } | SemanticGeometry::Arc { .. }
                ) {
                    continue;
                }
                let duplicate = candidates.iter().enumerate().any(|(j, polyline)| {
                    if j == i || polyline.deleted {
                        return false;
                    }
                    let SemanticGeometry::Polyline {
                        points,
                        bulges,
                        closed,
                        ..
                    } = &polyline.working.geometry
                    else {
                        return false;
                    };
                    if !properties_match(
                        drawing,
                        &polyline.before,
                        &candidates[i].before,
                        &settings,
                    ) {
                        return false;
                    }
                    let Some(segments) = polyline_segments(points, bulges, *closed) else {
                        return false;
                    };
                    segments.iter().any(|segment| {
                        same_duplicate_geometry(
                            segment,
                            &candidates[i].working.geometry,
                            settings.tolerance,
                        )
                    })
                });
                if duplicate {
                    candidates[i].deleted = true;
                    candidates[i].updated = false;
                    counts.duplicate_segments += 1;
                }
            }
        }

        // Nothing to do: no transaction, no revision bump, no undo entry.
        if counts.polyline_layout_unsupported > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "overkill.polyline_bulge_layout".into(),
                message: format!(
                    "OVERKILL: {} polyline(s) store a per-segment bulge array; segment \
                     optimisation left them unchanged",
                    counts.polyline_layout_unsupported
                ),
            });
        }
        let deletes: Vec<EntityId> = candidates
            .iter()
            .filter(|candidate| candidate.deleted)
            .map(|candidate| candidate.before.id)
            .collect();
        let updates: Vec<(EntityId, DbEntity)> = candidates
            .iter()
            .filter(|candidate| candidate.updated && !candidate.deleted)
            .map(|candidate| (candidate.before.id, candidate.working.clone()))
            .collect();
        if deletes.is_empty() && updates.is_empty() {
            diagnostics.push(Diagnostic {
                object: None,
                code: "overkill.unchanged".into(),
                message: "OVERKILL: nothing to delete or combine among the selected entities"
                    .into(),
            });
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics,
                measurement: None,
                point_report: None,
            });
        }

        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate_drawing = document.drawing.as_ref().clone();
        let drawing = &mut candidate_drawing;
        // Capture the display state each delete prunes, so undo restores it.
        let mut display_states = Vec::with_capacity(deletes.len());
        for id in &deletes {
            display_states.push(drawing.entity_display_state(*id));
        }
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("overkill", transaction)?;
            for (_, after) in &updates {
                staged.update_entity(after.clone())?;
            }
            for id in &deletes {
                staged.delete_entity(*id)?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(updates.len() + deletes.len());
        for (id, after) in &updates {
            let stored = drawing.entity(*id).cloned().ok_or_else(|| {
                CadError::Invariant(format!("OVERKILL: entity {} vanished after commit", id.0))
            })?;
            let before = candidates
                .iter()
                .find(|candidate| candidate.before.id == *id)
                .map(|candidate| candidate.before.clone())
                .ok_or_else(|| {
                    CadError::Invariant(format!("OVERKILL: entity {} lost its before state", id.0))
                })?;
            let _ = after;
            patches.push(drawing_patch(*id, Some(before), Some(stored)));
        }
        for (id, state) in deletes.iter().zip(display_states) {
            let before = candidates
                .iter()
                .find(|candidate| candidate.before.id == *id)
                .map(|candidate| candidate.before.clone())
                .ok_or_else(|| {
                    CadError::Invariant(format!("OVERKILL: entity {} lost its before state", id.0))
                })?;
            patches.push(drawing_patch_deleted(*id, before, state));
        }
        self.publish_candidate(
            document_id,
            candidate_drawing,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "overkill".into(),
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

        let mut objects: Vec<ObjectId> = updates.iter().map(|(id, _)| ObjectId(id.0)).collect();
        objects.extend(deletes.iter().map(|id| ObjectId(id.0)));
        diagnostics.push(Diagnostic {
            object: None,
            code: "overkill.applied".into(),
            message: format!(
                "OVERKILL: deleted {} object(s) ({} duplicate(s), {} collinear merge(s), {} arc(s) \
                 over circles, {} duplicate segment object(s), {} collapsed polyline(s)); \
                 optimized {} polyline(s); tolerance {}",
                deletes.len(),
                counts.duplicates,
                counts.merged,
                counts.arcs_over_circles,
                counts.duplicate_segments,
                counts.polyline_collapsed,
                counts.polylines_optimized,
                settings.tolerance
            ),
        });
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
