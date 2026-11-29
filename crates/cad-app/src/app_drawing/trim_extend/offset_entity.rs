#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Create an offset copy of a single selected LINE, CIRCLE, ARC, ELLIPSE,
    /// elliptical arc, LWPOLYLINE (straight or bulged) or SPLINE.
    ///
    /// This is the **bare** entry point: it is exactly the legacy behaviour
    /// ([`OffsetMode::Through`], no erase, source layer, sharp joins) and
    /// delegates to [`Self::offset_entities_with_options`], so the two can never
    /// disagree. See that method for the documented option set and the selected
    /// geometry contract.
    pub(crate) fn offset_entity(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let options = match &command.payload {
            CommandPayload::Offset { refs, side_point } => OffsetOptions {
                refs: refs.clone(),
                side_points: vec![*side_point],
                mode: OffsetMode::Through,
                erase_source: false,
                layer: OffsetLayer::Source,
                gap: OffsetGapType::Sharp,
            },
            CommandPayload::OffsetOptions(options) => {
                return self.offset_entities_with_options(command, options);
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "OffsetEntity needs an Offset { refs, side_point } or OffsetOptions payload"
                        .into(),
                ));
            }
        };
        self.offset_entities_with_options(command, &options)
    }

    /// Trim one LINE/ARC/CIRCLE/ELLIPSE/SPLINE/POLYLINE target against a supported
    /// boundary set.
    ///
    /// Supported subset: the target may be a LINE, an ARC, a CIRCLE, an ELLIPSE
    /// (or an elliptical arc), a SPLINE or an open/closed LWPOLYLINE, and every
    /// boundary may be a LINE, ARC, CIRCLE, ELLIPSE, LWPOLYLINE (straight or
    /// bulged) or SPLINE, in any mix. The target is cut at the intersections with
    /// the boundary and the piece containing the **projection** of `pick_point` is
    /// *kept* for a single-curve target — the pick is projected onto the target
    /// ([`TargetCurve::project_param`]) because the host resolves the target with
    /// its own pickbox, so a click a few pixels off the curve is still a pick of
    /// this entity. A LINE keeps the sub-segment, an ARC keeps a shorter arc with
    /// the same centre/normal/radius and the same sweep sign, an ELLIPSE keeps the
    /// elliptical arc between the two cuts around the pick (same stored frame and
    /// ratio), and a CIRCLE/full ELLIPSE becomes the one arc between the two cuts
    /// that bracket the pick. A LINE with no cut that lies wholly inside a closed
    /// boundary is deleted.
    ///
    /// An LWPOLYLINE target is resolved by the shared polyline parameter model
    /// ([`super::super::trim_polyline`]): the window containing the pick's projection is
    /// **kept** in place, exactly like every other target here (a twice-cut open
    /// polyline keeps one of its windows; a twice-cut closed polyline keeps the
    /// picked window as one open polyline). Surviving vertices/bulges are exact
    /// (`PolylineCurve::sub_curve`), the original vertex order and direction are
    /// preserved, no new entity is created, and everything lands in one transaction
    /// and one undo step.
    ///
    /// A SPLINE target is replaced by an **exact B-spline sub-curve** of itself (see
    /// `super::super::trim_spline`): same degree, same weights, both ends clamped, never a
    /// polyline and never a refit. The two precisions are reported separately: the
    /// **cut parameter** comes from the sampled intersection fallback and is noted
    /// per contributing pair, while the sub-curve itself is exact and gets its own
    /// `drawing.trim` note.
    ///
    /// A SPLINE boundary is **sampled**, not analytic: every cut it contributes
    /// adds a `drawing.trim` diagnostic saying the cut point is approximate. It is
    /// also excluded from the "wholly inside" delete rule (TRIM treats it as an
    /// open sampled curve with no boundary plane), so a target wholly inside a
    /// closed spline is refused explicitly (`Unsupported`) rather than deleted.
    ///
    /// A **HATCH** target is trimmed through its boundary loop: the loop is a
    /// closed polyline in the hatch plane, so the same shared polyline planner
    /// resolves the kept window and the hatch is rebuilt from it
    /// (`super::super::trim_hatch`). The window is re-closed along the straight cutting
    /// edge between its two cut points, which is the exact boundary of the kept
    /// region; a curved cutting edge, a loop set with islands, a tilted bulged
    /// loop and a region the hatch domain rejects are named refusals that write
    /// nothing. The rebuilt hatch keeps its id/layer/space/draw order/display
    /// state and its pattern phase, and the fill display is rebuilt from the new
    /// loop.
    ///
    /// INSERT/Opaque/Mesh **targets** (each refused by name, see
    /// [`trim_target_gap`]), INSERT/Opaque/Mesh boundaries, degenerate input, a
    /// pick whose projection falls outside the target's span, a pick with no radial
    /// direction on an ARC/CIRCLE/ELLIPSE (it lies on the target's axis) and
    /// intersection-free cases are explicit refusals that change nothing; the whole
    /// command is one transaction and one undo step.
    pub(crate) fn trim_entity(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::Trim {
            target,
            boundary,
            pick_point,
        } = &command.payload
        else {
            return Err(CadError::InvalidInput(
                "TrimEntity needs a Trim { target, boundary, pick_point } payload".into(),
            ));
        };
        if target.document != command.document {
            return Err(CadError::InvalidInput(
                "TrimEntity target belongs to another document".into(),
            ));
        }
        if boundary.is_empty() {
            return Err(CadError::InvalidInput(
                "TrimEntity needs at least one boundary reference".into(),
            ));
        }
        if !is_finite_point(*pick_point) {
            return Err(CadError::InvalidInput(
                "TrimEntity pick point must be finite".into(),
            ));
        }

        let document_id = command.document;
        let policy = TolerancePolicy::default();
        let tol = cut_tolerance();
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;

        // Resolve every input to plain data before mutating anything: an
        // unsupported boundary or target is a refusal with zero database change.
        let target_entity = document
            .drawing
            .entity(target.entity)
            .cloned()
            .ok_or_else(|| {
                CadError::InvalidInput(format!("trim target {} does not exist", target.entity.0))
            })?;
        // The kinds TRIM cannot cut are named here, before the shared constructor,
        // so the refusal states *that kind's* missing model instead of a generic
        // "not supported" string.
        if let Some(error) = trim_target_gap(&target_entity.geometry) {
            return Err(error);
        }
        let mut boundaries = BoundarySet::default();
        for reference in boundary {
            if reference.document != document_id {
                return Err(CadError::InvalidInput(
                    "TrimEntity boundary belongs to another document".into(),
                ));
            }
            let entity = document.drawing.entity(reference.entity).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "trim boundary {} does not exist",
                    reference.entity.0
                ))
            })?;
            collect_boundaries(&entity.geometry, &mut boundaries, &policy, "TRIM")?;
        }
        if boundaries.is_empty() {
            return Err(CadError::Unsupported(
                "TRIM boundary has no supported geometry to cut against".into(),
            ));
        }

        // A POLYLINE is a chain, not one parameterised curve, and a HATCH has no
        // parameterised source curve at all (its loop is the target): both go
        // through the shared `plan_trim_target` dispatch, exactly like every other
        // supported kind. That is the one target policy BTRIM also uses, so the
        // two commands cannot drift.
        let TargetPlan { plan, notes, label } = plan_trim_target(
            &target_entity.geometry,
            *pick_point,
            &boundaries,
            &policy,
            tol,
        )?;
        // Capture the display state a full delete will prune, so undo restores it.
        let target_state = document.drawing.entity_display_state(target_entity.id);

        let transaction = next_transaction_id();
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("trim entity", transaction)?;
            match &plan {
                TrimPlan::Delete => staged.delete_entity(target_entity.id)?,
                TrimPlan::Replace(geometry) => {
                    let mut after = target_entity.clone();
                    after.geometry = (**geometry).clone();
                    staged.update_entity(after)?;
                }
            }
            staged.commit()?
        };

        let target_id = target_entity.id;
        let patch = match &plan {
            TrimPlan::Delete => drawing_patch_deleted(target_id, target_entity, target_state),
            TrimPlan::Replace(_) => {
                // Read the committed entity back so the patch is the exact stored
                // value, never a re-derivation.
                let after = drawing.entity(target_id).cloned().ok_or_else(|| {
                    CadError::Invariant("trimmed entity vanished after commit".into())
                })?;
                drawing_patch(target_id, Some(target_entity.clone()), Some(after))
            }
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "trim entity".into(),
                patches: vec![patch],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        let mut diagnostics = vec![Diagnostic {
            object: Some(ObjectId(target_id.0)),
            code: "drawing.trim".into(),
            message: match &plan {
                TrimPlan::Delete => "TRIM：目标完全位于边界内，整段删除".to_string(),
                TrimPlan::Replace(_) => format!("TRIM: kept the picked piece ({label} target)"),
            },
        }];
        diagnostics.extend(notes.into_iter().map(|message| Diagnostic {
            object: Some(ObjectId(target_id.0)),
            code: "drawing.trim".into(),
            message,
        }));
        Ok(CommandOutcome {
            objects: vec![ObjectId(target_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
