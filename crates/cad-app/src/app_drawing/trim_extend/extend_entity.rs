#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Extend one LINE/ARC/ELLIPSE/open SPLINE target to the nearest boundary
    /// crossing ahead.
    ///
    /// The target may be a LINE, an ARC, an ELLIPSE, an elliptical arc or an **open**
    /// SPLINE, and every boundary may be a LINE, ARC, CIRCLE, ELLIPSE, LWPOLYLINE
    /// (straight or bulged) or SPLINE, in any mix. A SPLINE boundary is sampled, so a
    /// cut it contributes always adds an approximation note (`drawing.extend`). The
    /// pick is projected onto the target and that projection chooses the end to grow.
    /// A LINE's picked endpoint moves along its own infinite line; an ARC's or an
    /// ELLIPSE's picked end moves along its own circle/ellipse and keeps the sweep's
    /// sign, so they only ever get longer — up to (but not including) a **full turn**,
    /// where the target would close on itself and have no ends left (2026-11-11: the
    /// earlier half-turn cap is gone, because a crossing more than half a turn away is
    /// still mathematically defined on the target's own curve).
    ///
    /// A **SPLINE** target now has one declared continuation rule
    /// (`super::super::extend_spline`): the picked end grows along its own **end tangent**
    /// as a straight tangent tail, appended as one extra clamped knot span with the
    /// source control points/weights/degree preserved (C0/G1 at the joint, never a
    /// refit). A closed *frame* (first control point == last), an unclamped end, a
    /// degenerate tangent, a boundary through the end and "nothing crosses the
    /// tangent ray ahead" are named refusals that change nothing.
    ///
    /// A CIRCLE or a full ELLIPSE target has no end and is refused, as are the named
    /// target gaps ([`extend_target_gap`]: INSERT/HATCH/POLYLINE/MESH/OPAQUE/
    /// COMPOUND), unsupported boundaries, a pick whose projection falls outside the
    /// target's span, a target that already touches or reaches the boundary, and a
    /// boundary that never lies ahead.
    pub(crate) fn extend_entity(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::Extend {
            target,
            boundary,
            pick_point,
        } = &command.payload
        else {
            return Err(CadError::InvalidInput(
                "ExtendEntity needs an Extend { target, boundary, pick_point } payload".into(),
            ));
        };
        if target.document != command.document {
            return Err(CadError::InvalidInput(
                "ExtendEntity target belongs to another document".into(),
            ));
        }
        if boundary.is_empty() {
            return Err(CadError::InvalidInput(
                "ExtendEntity needs at least one boundary reference".into(),
            ));
        }
        if !is_finite_point(*pick_point) {
            return Err(CadError::InvalidInput(
                "ExtendEntity pick point must be finite".into(),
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
                CadError::InvalidInput(format!("extend target {} does not exist", target.entity.0))
            })?;
        if let Some(error) = extend_target_gap(&target_entity.geometry) {
            return Err(error);
        }
        let curve = TargetCurve::new_trim_extend(
            &target_entity.geometry,
            "EXTEND",
            "a LINE, ARC, ELLIPSE, CIRCLE or SPLINE",
        )?;
        if curve.is_periodic() {
            return Err(CadError::Unsupported(format!(
                "EXTEND target {} is closed and has no endpoint; only LINE, ARC, ELLIPTICAL \
                 ARC and an open SPLINE are supported",
                geometry_kind(&target_entity.geometry)
            )));
        }
        let mut boundaries = BoundarySet::default();
        for reference in boundary {
            if reference.document != document_id {
                return Err(CadError::InvalidInput(
                    "ExtendEntity boundary belongs to another document".into(),
                ));
            }
            let entity = document.drawing.entity(reference.entity).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "extend boundary {} does not exist",
                    reference.entity.0
                ))
            })?;
            collect_boundaries(&entity.geometry, &mut boundaries, &policy, "EXTEND")?;
        }
        if boundaries.is_empty() {
            return Err(CadError::Unsupported(
                "EXTEND boundary has no supported geometry to extend to".into(),
            ));
        }

        // A SPLINE target has its own continuation rule (end-tangent ray), so it is
        // planned by `extend_spline`; every other kind keeps the shared
        // parameter-window plan. The dispatch is the shared `plan_extend_target`,
        // so BEXTEND cannot drift from it.
        let TargetPlan { plan, notes, label } = plan_extend_target(
            &target_entity.geometry,
            *pick_point,
            &boundaries,
            &policy,
            tol,
        )?;
        let TrimPlan::Replace(geometry) = plan else {
            return Err(CadError::Invariant(
                "EXTEND resolved to a delete plan; the shared planner never deletes".into(),
            ));
        };
        let geometry = *geometry;

        let transaction = next_transaction_id();
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;
        let mut after = target_entity.clone();
        after.geometry = geometry;
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("extend entity", transaction)?;
            staged.update_entity(after)?;
            staged.commit()?
        };
        let target_id = target_entity.id;
        // Read the committed entity back so the undo patch's `after` is the exact
        // stored value, never a re-derivation.
        let stored = drawing
            .entity(target_id)
            .cloned()
            .ok_or_else(|| CadError::Invariant("extended entity vanished after commit".into()))?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "extend entity".into(),
                patches: vec![drawing_patch(target_id, Some(target_entity), Some(stored))],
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
            code: "drawing.extend".into(),
            message: format!("EXTEND: {label} extended to the nearest boundary ahead"),
        }];
        diagnostics.extend(notes.into_iter().map(|message| Diagnostic {
            object: Some(ObjectId(target_id.0)),
            code: "drawing.extend".into(),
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

    /// Shared insert path for LINE/CIRCLE/ARC creation (active layer, model space,
    /// the session `COLOR` colour).
    pub(crate) fn commit_new_entity(
        &mut self,
        session: &SessionState,
        command: &Command,
        geometry: SemanticGeometry,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let geometry = Self::elevate_new_geometry(geometry, session.drafting_extras.elev())?;
        let style = self.current_create_style(session, command)?;
        self.commit_new_entity_in(
            command,
            geometry,
            session.active_layer,
            SpaceId::Model,
            None,
            style,
            label,
        )
    }

    /// The same insert path with an explicit **stored type key** override.
    ///
    /// Every geometry gets its `type_key` from [`class_name`], which is right for
    /// the analytic entities but cannot express "this `Text` geometry came from
    /// MTEXT" — both would be `AcDbText`. MTEXT creation passes `AcDbMText` here
    /// so the newline policy, the export path and `TEXTEDIT` agree on the same
    /// entity. Everything else (active layer, model space, the session `COLOR`
    /// colour, one transaction, one undo step, all-or-nothing) is the shared
    /// funnel.
    pub(crate) fn commit_new_entity_typed(
        &mut self,
        session: &SessionState,
        command: &Command,
        geometry: SemanticGeometry,
        type_key: &str,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let geometry = Self::elevate_new_geometry(geometry, session.drafting_extras.elev())?;
        let style = self.current_create_style(session, command)?;
        self.insert_new_entities(
            command,
            vec![geometry],
            NewEntityInsert {
                layer: session.active_layer,
                space: SpaceId::Model,
                display: None,
                style,
                type_key: Some(type_key),
                construct: None,
                label,
            },
        )
    }

    /// [`Self::commit_new_entity_typed`] that also stores a retained construct
    /// record (`XLINE` / `RAY` base point, unit direction, ray flag) beside the
    /// new entity row in the same transaction / undo step.
    ///
    /// The geometry still elevates by the session `ELEV` token exactly like
    /// every other created entity; the construct record's base point is moved
    /// by the same elevation so the retained definition stays on the stored
    /// display segment. The direction is unchanged by an elevation.
    pub(crate) fn commit_new_entity_typed_with_construct(
        &mut self,
        session: &SessionState,
        command: &Command,
        geometry: SemanticGeometry,
        type_key: &str,
        construct: cad_domain::ConstructLine,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let elevation = session.drafting_extras.elev();
        let geometry = Self::elevate_new_geometry(geometry, elevation)?;
        let style = self.current_create_style(session, command)?;
        let construct = if elevation == 0.0 {
            construct
        } else {
            cad_domain::ConstructLine::from_base_direction(
                Point3 {
                    x: construct.base.x,
                    y: construct.base.y,
                    z: construct.base.z + elevation,
                },
                construct.direction,
                construct.ray,
            )?
        };
        self.insert_new_entities(
            command,
            vec![geometry],
            NewEntityInsert {
                layer: session.active_layer,
                space: SpaceId::Model,
                display: None,
                style,
                type_key: Some(type_key),
                construct: Some(construct),
                label,
            },
        )
    }

    /// Shared insert path for a **batch** of new entities on the active layer in
    /// model space (DIMCENTER inserts several plain LINEs in one transaction /
    /// one undo step).
    ///
    /// Same single funnel as [`Self::commit_new_entity`]: the layer must exist (a
    /// missing layer is an explicit error), every entity lands in one transaction
    /// and one undo step, the whole batch is all-or-nothing, and every row gets
    /// the session `COLOR` colour (one token, one batch). An empty batch is an
    /// explicit refusal, never a silent empty success.
    pub(crate) fn commit_new_entities(
        &mut self,
        session: &SessionState,
        command: &Command,
        geometries: Vec<SemanticGeometry>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let geometries = Self::elevate_new_geometries(geometries, session.drafting_extras.elev())?;
        let style = self.current_create_style(session, command)?;
        self.commit_new_entities_in(
            command,
            geometries,
            session.active_layer,
            SpaceId::Model,
            None,
            style,
            label,
        )
    }

    /// Insert a new entity into `layer`/`space` with a captured display state and
    /// an optional stored `type_key`.
    ///
    /// The same single create funnel as every other insert (one transaction, one
    /// undo step, all-or-nothing), exposed to the sibling ADDSELECTED handler so
    /// it can preserve the source row's layer, render attributes and stored type
    /// key instead of re-deriving them. `type_key: None` stamps
    /// [`class_name`]; a batch of more than one entity would be refused, so this
    /// deliberately inserts exactly one.
    ///
    /// The session `COLOR` colour is deliberately **not** applied here: this is
    /// the copy path, and the captured `display` already is the source row's own
    /// colour. Stamping the current token over it would recolour the copy instead
    /// of matching the source, which is the opposite of ADDSELECTED's contract.
    // The batch shape is the contract here too: one argument per stored field,
    // so the caller cannot silently drop the type key or the display state.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn commit_new_entity_with_display(
        &mut self,
        command: &Command,
        geometry: SemanticGeometry,
        layer: LayerId,
        space: SpaceId,
        display: Option<cad_db::EntityDisplayState>,
        type_key: Option<&str>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        self.insert_new_entities(
            command,
            vec![geometry],
            NewEntityInsert {
                layer,
                space,
                display,
                style: None,
                type_key,
                construct: None,
                label,
            },
        )
    }

    /// Insert a new entity into `layer`/`space`, optionally carrying a captured
    /// display state (render attributes + dynamic-visibility membership).
    ///
    /// A thin wrapper over [`Self::commit_new_entities_in`] for the single-entity
    /// callers; the display state (used by OFFSET) applies to that one entity.
    // clippy counts `self`: the session's create inputs are exactly these seven.
    #[allow(clippy::too_many_arguments)]
    fn commit_new_entity_in(
        &mut self,
        command: &Command,
        geometry: SemanticGeometry,
        layer: LayerId,
        space: SpaceId,
        display: Option<cad_db::EntityDisplayState>,
        style: Option<cad_db::EntityDisplayState>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        self.commit_new_entities_in(command, vec![geometry], layer, space, display, style, label)
    }

    /// The session current-property style (`COLOR`/`CELTYPE`/`CELWEIGHT`)
    /// resolved against the command document's own linetype table.
    fn current_create_style(
        &self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<Option<cad_db::EntityDisplayState>> {
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| {
                CadError::InvalidInput(format!("document {} is not open", command.document.0))
            })?;
        new_entity_style(document.drawing.as_ref(), session)
    }

    /// Insert a batch of new entities into `layer`/`space` in one transaction.
    ///
    /// The layer must exist: a missing layer is an explicit error, never a silent
    /// fallback. A captured display state (captured only by the single-entity
    /// OFFSET path) is restored on the **first** inserted entity after commit and recorded on its patch's
    /// `after_state` so a redo re-applies it; a batch (DIMCENTER) passes `None`.
    /// `color` is the session `COLOR` value and applies to **every** row (see
    /// [`Self::insert_new_entities`]).
    ///
    /// Every entity's stored `type_key` is [`class_name`]'s answer; the
    /// type-key-carrying variant [`Self::commit_new_entity_typed`] is what MTEXT
    /// creation uses and every caller here keeps exactly that behaviour.
    // clippy counts `self`: the session's create inputs are exactly these seven.
    #[allow(clippy::too_many_arguments)]
    fn commit_new_entities_in(
        &mut self,
        command: &Command,
        geometries: Vec<SemanticGeometry>,
        layer: LayerId,
        space: SpaceId,
        display: Option<cad_db::EntityDisplayState>,
        style: Option<cad_db::EntityDisplayState>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        self.insert_new_entities(
            command,
            geometries,
            NewEntityInsert {
                layer,
                space,
                display,
                style,
                type_key: None,
                construct: None,
                label,
            },
        )
    }
}
