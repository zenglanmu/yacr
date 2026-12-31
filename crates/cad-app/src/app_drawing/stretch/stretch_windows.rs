#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// The shared STRETCH planner over one or more crossing windows.
    ///
    /// `stretch_entities` calls it with one window (rectangle or polygon);
    /// `MSTRETCH` calls it with the typed rectangle list. An entity is fully
    /// enclosed when one window encloses it, is partial when any window hits it,
    /// and its vertices/endpoints move when they lie inside **any** window. The
    /// geometry edit itself is the existing [`stretched_geometry`] /
    /// [`moved_geometry`] planner, never a second copy.
    pub(crate) fn stretch_windows(
        &mut self,
        session: &SessionState,
        command: &Command,
        windows: Vec<StretchWindow>,
        translation: Point3,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        // The pick builder silently skips cycles/depth limits; preflight the same
        // visible tree `select_box` refuses on before trusting its catalogue.
        let scope = drawing.root_layer_scope();
        for entity in drawing.model_space() {
            crate::select_all::validate_branch(drawing, session, entity, scope, &mut Vec::new())
                .map_err(stretch_tree_refusal)?;
        }

        // Group the visible pick items by their top-level model-space owner: a
        // bare entity owns itself, an INSERT owns its expanded children (whose
        // `InstancePath` starts at the insert entity).
        let items = drawing_pick_items(drawing, document_id);
        let mut groups: Vec<(EntityId, Vec<usize>)> = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let visible = crate::picking::ref_visibility(
                drawing,
                &session.layer_overrides,
                &session.hidden_entities,
                scope,
                &item.source,
            )
            .ok_or(CadError::StaleResult)?;
            if !visible {
                continue;
            }
            let owner = item
                .source
                .instance
                .0
                .first()
                .copied()
                .unwrap_or(item.source.entity);
            match groups.iter_mut().find(|(id, _)| *id == owner) {
                Some((_, indices)) => indices.push(index),
                None => groups.push((owner, vec![index])),
            }
        }

        let mut diagnostics: Vec<Diagnostic> = Vec::new();
        let mut plan: Vec<(EntityId, StretchAction)> = Vec::new();
        for (owner, indices) in groups {
            let owner_entity = drawing
                .entity(owner)
                .cloned()
                .ok_or(CadError::StaleResult)?;
            let owner_items: Vec<&crate::PickItem> =
                indices.iter().map(|index| &items[*index]).collect();
            let enclosure = classify_enclosure(&owner_entity.geometry, &owner_items, &windows);
            if enclosure == Enclosure::Outside {
                continue;
            }
            match enclosure {
                Enclosure::Full => plan.push((owner, StretchAction::Move)),
                Enclosure::Partial => match &owner_entity.geometry {
                    // The per-vertex stretchable kinds: LINE and LWPOLYLINE
                    // (including bulge segments, whose stored bulges are kept),
                    // plus SPLINE (stored control points), ARC (stored
                    // start/end points on the unchanged circle) and DIMENSION
                    // (its definition points).
                    SemanticGeometry::Line { .. }
                    | SemanticGeometry::Polyline { .. }
                    | SemanticGeometry::Spline { .. }
                    | SemanticGeometry::Arc { .. }
                    | SemanticGeometry::Dimension(_) => {
                        plan.push((owner, StretchAction::Stretch));
                    }
                    // CIRCLE cannot be stretched at all. It moves as a whole only
                    // when its **centre** is enclosed (AutoCAD's documented rule);
                    // a circle whose centre is outside the crossing window is left
                    // unchanged with the named reason `circle_center_outside`.
                    SemanticGeometry::Circle { center, .. } => {
                        if windows.iter().any(|window| window.contains_point(*center)) {
                            plan.push((owner, StretchAction::Move));
                        } else {
                            diagnostics
                                .push(stretch_unchanged_diagnostic(owner, "circle_center_outside"));
                        }
                    }
                    // ELLIPSE cannot be stretched: move-only when fully enclosed,
                    // unchanged here. One in-window point does not determine new
                    // axes/ratio, so no per-vertex rule is invented.
                    SemanticGeometry::Ellipse { .. } => {
                        plan.push((owner, StretchAction::Unchanged("ellipse")));
                    }
                    // TEXT/MTEXT follow the **insertion-point** rule: move the whole
                    // run iff its stored anchor (`position`) is inside the crossing
                    // window; otherwise leave it unchanged with the named reason
                    // `text_outside`. Autodesk documents this rule for MTEXT and is
                    // silent for TEXT; using the same rule for both is our declared
                    // choice (and is the only rule this flat-text domain can state
                    // honestly, since it stores an anchor and no per-glyph vertices).
                    SemanticGeometry::Text { position, .. } => {
                        if windows
                            .iter()
                            .any(|window| window.contains_point(*position))
                        {
                            plan.push((owner, StretchAction::Move));
                        } else {
                            diagnostics.push(stretch_unchanged_diagnostic(owner, "text_outside"));
                        }
                    }
                    // INSERT: the reference has no per-vertex edit, so the declared
                    // rule is rigid: translate the whole reference by the
                    // displacement **iff** its insertion point (the transformed
                    // block-space origin) is inside the crossing window, otherwise
                    // leave it bit-identically unchanged and report the reason by
                    // name (`drawing.stretch.insert_outside`). Both arms are
                    // pre-existing paths — `Move` is the ordinary whole-entity
                    // `transform_geometry` translation (so the linear part of the
                    // placement is preserved bit for bit) and the diagnostic is an
                    // ordinary per-entity "unchanged" report, so nothing is staged.
                    SemanticGeometry::Insert { transform, .. } => {
                        if windows
                            .iter()
                            .any(|window| window.contains_point(insertion_point(transform)))
                        {
                            plan.push((owner, StretchAction::Move));
                        } else {
                            diagnostics.push(stretch_unchanged_diagnostic(owner, "insert_outside"));
                        }
                    }
                    // A dimension's **definition points** stretch: every point
                    // inside the crossing window moves by the displacement and the
                    // derived display is re-synthesized. Autodesk documents
                    // dimensions as stretchable; see `stretched_dimension`.
                    // (Handled by the per-vertex arm above.)
                    // A partially enclosed HATCH stretches its boundary loops:
                    // vertex/control points inside the crossing window move by
                    // the displacement (LINE/LWPOLYLINE vertices), a full-circle
                    // loop moves only when its centre is in the window, and an
                    // unsupported analytic boundary is refused by name. The
                    // hatch-specific work is resolved after the other entities
                    // so an associative hatch can defer to the R56 source
                    // rebuild when its associated source also changed here
                    // (never a double move). A fully enclosed hatch still moves
                    // as a whole through the ordinary `Move` arm.
                    SemanticGeometry::Hatch(_) => {
                        plan.push((owner, StretchAction::HatchStretch));
                    }
                    // Raster images, masks and tables have no per-vertex edit in
                    // this build: move-only, with their own named reason. (Their
                    // display is derived, so re-deriving it from partly moved
                    // children would be a fabricated edit.)
                    SemanticGeometry::Image { .. } => {
                        plan.push((owner, StretchAction::Unchanged("image")));
                    }
                    SemanticGeometry::Mask { .. } => {
                        plan.push((owner, StretchAction::Unchanged("mask")));
                    }
                    SemanticGeometry::Table(_) => {
                        plan.push((owner, StretchAction::Unchanged("table")));
                    }
                    // MULTILEADER still fails the whole command: the per-point
                    // definition (leader vertices, landing points, text location)
                    // *is* present in the domain variant, so this is a **contract**
                    // decision rather than a missing model — the refused-whole
                    // behaviour is pinned by
                    // `tests/drawing/multileader.rs::stretch_refuses_a_partially_enclosed_multileader_as_a_whole_command`,
                    // which lives outside this lane's file fence. Implementing the
                    // per-point rule is a separate, test-visible change.
                    SemanticGeometry::MultiLeader(_) => {
                        return Err(CadError::Unsupported(
                            "STRETCH cannot handle MULTILEADER: its display combines leader \
                             paths, arrowheads, a dogleg and text, and the whole-command refusal \
                             is the contract this build pins; the whole command is refused and \
                             nothing is written"
                                .into(),
                        ));
                    }
                    // MESH (a 3D face), OPAQUE (no semantic form) and COMPOUND (no
                    // single owner-level edit): no per-vertex rule exists, so the
                    // whole command fails rather than guessing (refusal
                    // granularity).
                    other => {
                        return Err(CadError::Unsupported(format!(
                            "STRETCH cannot handle {} inside the window",
                            geometry_kind(other)
                        )));
                    }
                },
                Enclosure::Outside => unreachable!("Outside was filtered above"),
            }
        }

        // R58: an associated dimension whose source CIRCLE/ARC also changes in
        // this same STRETCH is rebuilt from the **post-stretch** source by the
        // shared write path (`cad-db`'s `dimension_rebind` hook), so it must
        // stay out of the staged batch: if it were staged here the hook would
        // skip it and the dimension would follow the crossing window
        // point-by-point instead of its source. Only the per-point `Stretch`
        // action is dropped — a fully enclosed dimension moves rigidly with its
        // source by the same translation (the hook skips staged ids and the
        // association record is kept), and a dimension whose source is not
        // edited keeps the ordinary direct dimension stretch.
        let edited_entities: Vec<EntityId> = plan
            .iter()
            .filter(|(_, action)| !matches!(action, StretchAction::Unchanged(_)))
            .map(|(owner, _)| *owner)
            .collect();
        plan.retain(|(owner, action)| {
            if !matches!(action, StretchAction::Stretch) {
                return true;
            }
            let Some(entity) = drawing.entity(*owner) else {
                return true;
            };
            let SemanticGeometry::Dimension(dimension) = &entity.geometry else {
                return true;
            };
            match dimension.assoc() {
                Some(assoc) if edited_entities.contains(&assoc.source()) => false,
                _ => true,
            }
        });

        // Build the updates (pure). A fully enclosed entity that cannot be
        // translated fails the whole command (never a partial success).
        let mut before_states: Vec<DbEntity> = Vec::new();
        let mut updates: Vec<DbEntity> = Vec::new();
        // Entity ids whose geometry really changed in this STRETCH batch. The
        // HATCH pass uses it to detect an associated boundary that the R56
        // `append_hatch_updates` hook will rebuild.
        let mut changed: std::collections::BTreeSet<EntityId> = std::collections::BTreeSet::new();
        // Partial HATCH stretches are resolved after every other entity so the
        // associated-source check sees whether a source boundary changed.
        let mut hatch_stretch: Vec<EntityId> = Vec::new();
        let inside = |point: Point3| windows.iter().any(|window| window.contains_point(point));
        let shift = |point: Point3| Point3 {
            x: point.x + translation.x,
            y: point.y + translation.y,
            z: point.z + translation.z,
        };
        for (owner, action) in plan {
            let before = drawing
                .entity(owner)
                .cloned()
                .ok_or(CadError::StaleResult)?;
            match action {
                StretchAction::Move => {
                    let geometry = moved_geometry(&before.geometry, translation).map_err(
                        |error| match error {
                            CadError::Unsupported(reason) => CadError::Unsupported(format!(
                                "STRETCH cannot move {}: {reason}",
                                geometry_kind(&before.geometry)
                            )),
                            other => other,
                        },
                    )?;
                    let mut after = before.clone();
                    after.geometry = geometry;
                    before_states.push(before);
                    updates.push(after);
                    changed.insert(owner);
                }
                StretchAction::Stretch => {
                    // One containment rule for both window kinds, and one
                    // displacement: the per-vertex planner is shared.
                    match stretched_geometry(&before.geometry, &inside, &shift) {
                        Ok(geometry) => {
                            let mut after = before.clone();
                            after.geometry = geometry;
                            before_states.push(before);
                            updates.push(after);
                            changed.insert(owner);
                        }
                        // The window crosses the entity but nothing moved: the
                        // geometry is unchanged plus an explicit diagnostic
                        // (never silent, never a fabricated edit).
                        Err(reason) => {
                            diagnostics.push(stretch_unchanged_diagnostic(owner, reason))
                        }
                    }
                }
                StretchAction::HatchStretch => hatch_stretch.push(owner),
                StretchAction::Unchanged(reason) => {
                    diagnostics.push(stretch_unchanged_diagnostic(owner, reason));
                }
            }
        }
        // Partial HATCH stretch (declared rule): a non-associative hatch moves
        // its in-window boundary vertices through the domain helper; an
        // associative hatch whose source boundary changed in this same batch is
        // left to the R56 source rebuild (the hatch is NOT added to the batch,
        // so `append_hatch_updates` adds the rebuilt row in this transaction —
        // no double displacement); an associative hatch with no changed source
        // stays intact with a named reason.
        for owner in hatch_stretch {
            let before = drawing
                .entity(owner)
                .cloned()
                .ok_or(CadError::StaleResult)?;
            let stretched = match &before.geometry {
                SemanticGeometry::Hatch(hatch) => {
                    if let Some(assoc) = hatch.assoc() {
                        let source_changed = assoc
                            .paths()
                            .iter()
                            .any(|path| path.boundaries().iter().any(|id| changed.contains(id)));
                        if source_changed {
                            // The database hook rebuilds this hatch from its
                            // post-batch source entities below.
                            continue;
                        }
                        diagnostics.push(stretch_unchanged_diagnostic(owner, "hatch_associated"));
                        continue;
                    }
                    hatch
                        .stretched_boundaries(&inside, &shift)
                        .map(|stretched| SemanticGeometry::Hatch(Box::new(stretched)))
                }
                _ => Err("not_stretchable"),
            };
            match stretched {
                Ok(geometry) => {
                    let mut after = before.clone();
                    after.geometry = geometry;
                    before_states.push(before);
                    updates.push(after);
                }
                Err(reason) => diagnostics.push(stretch_unchanged_diagnostic(owner, reason)),
            }
        }

        if updates.is_empty() {
            // Nothing in the window changed: 0 is a result, reported explicitly,
            // and no transaction/history is recorded.
            diagnostics.push(Diagnostic {
                object: None,
                code: "drawing.stretch".into(),
                message: "STRETCH: nothing changed in the window".into(),
            });
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics,
                measurement: None,
                point_report: None,
            });
        }

        let changed_count = updates.len();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("stretch entities", transaction)?;
            for after in &updates {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        // Read each committed entity back so the undo patch's `after` is the exact
        // stored value, never a re-derivation.
        let patches: Vec<DrawingPatch> = before_states
            .into_iter()
            .map(|before| {
                let after = drawing.entity(before.id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "stretched entity {} vanished after commit",
                        before.id.0
                    ))
                })?;
                Ok(drawing_patch(before.id, Some(before), Some(after)))
            })
            .collect::<CadResult<Vec<_>>>()?;
        let changed_ids: Vec<ObjectId> = updates.iter().map(|after| ObjectId(after.id.0)).collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "stretch entities".into(),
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

        diagnostics.push(Diagnostic {
            object: None,
            code: "drawing.stretch".into(),
            message: format!("STRETCH: {changed_count} entity(ies) changed (crossing window)"),
        });
        Ok(CommandOutcome {
            objects: changed_ids,
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
/// The insertion point of an `INSERT`: the block-space origin mapped through the
/// placement (the translation column). Mapping the origin stays honest for any
/// affine placement; a non-finite placement lies in no window.
pub(crate) fn insertion_point(transform: &Transform3) -> Point3 {
    transform.apply_point(Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    })
}
