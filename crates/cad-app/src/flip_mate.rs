
impl Application {
    /// `MATEFLIP`: flip the alignment of the last flippable session mate.
    ///
    /// Payload-free flips the last row; `CommandPayload::MateFlip(n)` flips 1-based mate `n`. The target row of `session.assembly_mates` must be an
    /// origin or face/edge/axis `PARALLEL`, a face/edge `COINCIDENT`, a
    /// cylindrical-or-conical-face `CONCENTRIC` (a `CONCENTRIC` that names a
    /// spherical face has no direction to reverse and is refused with
    /// `mateflip.unsupported_reference`), a `TANGENT` between a cylinder, a cone
    /// or a sphere and a plane, a cylinder and a cone (cylinder first), a cone and
    /// a sphere, two cylinders of different radii, or two spheres of different radii, an
    /// origin, face/edge or axis-pair `ANGLE`, origin, face/edge or axis-pair
    /// `PERPENDICULAR`, or an origin, face/face, axis/axis, edge/edge,
    /// planar-face/parallel-axis or planar-face/parallel-edge `DISTANCE`;
    /// origin `COINCIDENT`, `LOCK`, `LOCKROTATION` and `SYMMETRIC` are refused
    /// by kind token (`mateflip.unsupported_kind`). A `TANGENT` that has no flipped
    /// solution (a conical axis with no known half angle, a tangency point
    /// below the apex, a cone first and a cylinder second, a sphere and a cylinder,
    /// two equal-radius cylinders or spheres whose internal tangency is degenerate, or an unresolvable reference) is
    /// refused with `mateflip.tangent_unsupported`; an `ANGLE`/`PERPENDICULAR`/
    /// `DISTANCE` with no flipped solution (unresolvable references, a 0°/180°
    /// angle whose mirror is the same direction, or a zero distance with no
    /// side) is refused with `mateflip.unsupported_reference`. Those checks,
    /// and the spherical-face concentric check, run before anything is toggled
    /// and write nothing. A plane/cylinder, plane/cone, plane/sphere or cone/sphere
    /// tangent moves to the opposite side/family once (the steady-state solver
    /// keeps the side it is on); two cylinders (`r1 + r2`/`|r1 - r2|`), two
    /// spheres (centre line kept) or a cylinder-first cone/cylinder pair keep `flipped` as a
    /// steady choice (other side or other tangent plane). An
    /// angle/perpendicular mirror and a distance's opposite side are one-shot
    /// side moves (their mirror has no fixed point, so the solver keeps the stored side).
    /// The toggled `flipped` flag stays in the session mate table (the next
    /// save writes it); every mate is re-solved and the geometry change commits
    /// as one transaction / one undo step. Matching `MATE`/`DELMATE`, the
    /// session mate metadata is not part of the undo record: undo restores the
    /// geometry, not the mate list or its flag.
    pub(crate) fn flip_last_mate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let total = session.assembly_mates.len();
        let requested = match &command.payload {
            CommandPayload::None => {
                if total == 0 {
                    return Err(CadError::InvalidInput(
                        "mateflip.no_mate: there is no session mate to flip".into(),
                    ));
                }
                None
            }
            CommandPayload::MateFlip(number) => {
                if *number == 0 || *number as usize > total {
                    return Err(CadError::InvalidInput(format!(
                        "mateflip.unknown_mate: MATEFLIP has no mate {number} (the session has {total} mate(s))"
                    )));
                }
                Some(*number)
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "mateflip.invalid_payload: MATEFLIP takes no payload or one mate number".into(),
                ));
            }
        };
        let index = requested.map_or(total - 1, |number| number as usize - 1);
        let last = &session.assembly_mates[index];
        let flippable = matches!(
            (last.kind, last.sub_elements.len()),
            (MateKind::Parallel, _)
                | (MateKind::Coincident, 2)
                | (MateKind::Concentric, 2)
                | (MateKind::Tangent, 2)
                | (MateKind::Angle, _)
                | (MateKind::Perpendicular, _)
                | (MateKind::Distance, _)
        );
        if !flippable {
            return Err(CadError::InvalidInput(format!(
                "mateflip.unsupported_kind: {} has no flip alignment",
                last.kind.token()
            )));
        }
        let last_kind = last.kind;
        let last_components = last.components.clone();
        let last_keys = last.sub_elements.clone();
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        // Validate a tangent flip before toggling the session flag: the result
        // must be a real flipped solution, otherwise the command writes nothing.
        let tangent_refs = if last_kind == MateKind::Tangent {
            let resolve = |component: Option<&EntityId>,
                           key: Option<&Option<String>>|
             -> Option<crate::assembly::MateRef> {
                let id = *component?;
                let key = key?.as_deref()?;
                document
                    .drawing
                    .entity(id)
                    .and_then(|entity| crate::assembly::resolve_mate_ref(entity, key))
            };
            let (Some(first_ref), Some(second_ref)) = (
                resolve(last_components.first(), last_keys.first()),
                resolve(last_components.get(1), last_keys.get(1)),
            ) else {
                return Err(CadError::InvalidInput(
                    "mateflip.tangent_unsupported: the last tangent mate has no resolvable axis/sphere/plane references"
                        .into(),
                ));
            };
            if crate::assembly::tangent_delta(first_ref, second_ref, true).is_none() {
                return Err(CadError::InvalidInput(
                    "mateflip.tangent_unsupported: a tangent flip needs a cylinder, a cone or a sphere and a plane, a cone and a cylinder, a cone and a sphere, two cones, two cylinders of different radii, or two spheres of different radii (a sphere and a cylinder has no other side)"
                        .into(),
                ));
            }
            Some((first_ref, second_ref, last_components.get(1).copied()))
        } else {
            None
        };
        // An angle/perpendicular mirror and a distance's opposite side are
        // one-shot moves: applying the flag again returns to the old side, so
        // the steady-state solver keeps the side the geometry is on. Validate
        // the real flipped placement before toggling the session flag; a
        // degenerate or unresolvable reference writes nothing.
        let side_flip = match last_kind {
            MateKind::Angle | MateKind::Perpendicular | MateKind::Distance => {
                let second_id = last_components.get(1).copied();
                let delta = last_components.first().copied().zip(second_id).and_then(
                    |(first_id, second_id)| {
                        let first = document.drawing.entity(first_id)?;
                        let second = document.drawing.entity(second_id)?;
                        crate::assembly::flipped_mate_delta(last, first, second)
                    },
                );
                let Some((delta, second_id)) = delta.zip(second_id) else {
                    return Err(CadError::InvalidInput(format!(
                        "mateflip.unsupported_reference: the last {} mate has no flipped solution",
                        last_kind.token()
                    )));
                };
                Some((delta, second_id))
            }
            _ => None,
        };
        // A concentric mate that names a spherical face (a `Center` reference)
        // has no flipped solution: a sphere centre is a point, not a direction,
        // so there is no axis reversal to apply. Validate before toggling the
        // session flag so a refused flip writes nothing.
        if last_kind == MateKind::Concentric {
            let names_center =
                |component: Option<&EntityId>, key: Option<&Option<String>>| -> bool {
                    let Some(id) = component.copied() else {
                        return false;
                    };
                    let Some(key) = key.and_then(|key| key.as_deref()) else {
                        return false;
                    };
                    document
                        .drawing
                        .entity(id)
                        .and_then(|entity| crate::assembly::resolve_mate_ref(entity, key))
                        .is_some_and(|reference| {
                            matches!(reference, crate::assembly::MateRef::Center { .. })
                        })
                };
            if names_center(last_components.first(), last_keys.first())
                || names_center(last_components.get(1), last_keys.get(1))
            {
                return Err(CadError::InvalidInput(
                    "mateflip.unsupported_reference: the last concentric mate has no flipped solution"
                        .into(),
                ));
            }
        }
        let mut relations = session.assembly_mates.clone();
        let last_index = index;
        relations[last_index].flipped = !relations[last_index].flipped;
        let flipped = relations[last_index].flipped;
        let kind = relations[last_index].kind;
        let first_id = relations[last_index]
            .components
            .first()
            .map(|id| id.0)
            .unwrap_or_default();
        let second_id = relations[last_index]
            .components
            .get(1)
            .map(|id| id.0)
            .unwrap_or_default();
        // A plane/cylinder, plane/cone or plane/sphere tangent has no fixed "flipped" side
        // of its own: the opposite-current target the flip uses is one-shot, so
        // apply it here and let the steady-state solver (which keeps the
        // current side for this pair) settle every other mate on the result.
        // Two cylinders, two spheres, cone/cone and cylinder-first cone/cylinder
        // use the flipped flag inside the solver (internal radius difference or other family).
        let original = &*document.drawing;
        let mut working = (*original).clone();
        let mut pre_moved: Vec<EntityId> = Vec::new();
        if let Some((delta, second_component)) = &side_flip {
            let entity = working.entity(*second_component).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "mateflip: component {} vanished",
                    second_component.0
                ))
            })?;
            let after = cad_db::DbEntity {
                geometry: cad_db::transform_geometry(&entity.geometry, delta)?,
                ..entity
            };
            let transaction = crate::app_drawing::next_transaction_id();
            let mut staged = working.begin_drawing_transaction("flip mate side", transaction)?;
            staged.update_entity(after)?;
            staged.commit()?;
            pre_moved.push(*second_component);
        }
        if let Some((first_ref, second_ref, Some(second_component))) = tangent_refs {
            if crate::assembly::tangent_is_plane_cylinder(first_ref, second_ref) {
                let delta = crate::assembly::tangent_delta(first_ref, second_ref, true)
                    .ok_or_else(|| {
                        CadError::InvalidInput(
                            "mateflip.tangent_unsupported: the tangent mate has no flipped solution"
                                .into(),
                        )
                    })?;
                let entity = working.entity(second_component).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "mateflip: component {} vanished",
                        second_component.0
                    ))
                })?;
                let after = cad_db::DbEntity {
                    geometry: cad_db::transform_geometry(&entity.geometry, &delta)?,
                    ..entity
                };
                let transaction = crate::app_drawing::next_transaction_id();
                let mut staged =
                    working.begin_drawing_transaction("flip tangent side", transaction)?;
                staged.update_entity(after)?;
                staged.commit()?;
                pre_moved.push(second_component);
            }
        }
        let updated = crate::assembly::solved_mate_entities(&working, &relations)?;
        let mut finals: std::collections::HashMap<EntityId, cad_db::DbEntity> = updated
            .into_iter()
            .map(|entity| (entity.id, entity))
            .collect();
        for id in pre_moved {
            if let Some(entity) = working.entity(id) {
                finals.entry(id).or_insert_with(|| entity.clone());
            }
        }
        let mut changed: Vec<cad_db::DbEntity> = finals
            .into_values()
            .filter(|after| {
                original
                    .entity(after.id)
                    .is_some_and(|before| crate::assembly::insert_placement_differs(before, after))
            })
            .collect();
        changed.sort_by_key(|entity| entity.id.0);
        let mut outcome = if changed.is_empty() {
            CommandOutcome::none()
        } else {
            let mut candidate = (*original).clone();
            let transaction = crate::app_drawing::next_transaction_id();
            let mut patches = Vec::with_capacity(changed.len());
            let mut objects = Vec::with_capacity(changed.len());
            {
                let mut staged =
                    candidate.begin_drawing_transaction("flip mate alignment", transaction)?;
                for after in changed {
                    let before = original.entity(after.id).cloned().ok_or_else(|| {
                        CadError::Invariant(format!("mateflip: component {} vanished", after.id.0))
                    })?;
                    staged.update_entity(after.clone())?;
                    patches.push(drawing_patch(after.id, Some(before), Some(after.clone())));
                    objects.push(ObjectId(after.id.0));
                }
                let change_set = staged.commit()?;
                self.publish_candidate(
                    command.document,
                    candidate,
                    DrawingUndoRecord::entity_only(transaction, "flip mate alignment", patches),
                )?;
                CommandOutcome {
                    objects,
                    changes: Some(Arc::new(change_set)),
                    diagnostics: Vec::new(),
                    measurement: None,
                    point_report: None,
                }
            }
        };
        session.assembly_mates = relations;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "mateflip.applied".into(),
            message: match requested {
                Some(number) => format!(
                    "MATEFLIP set mate {number} of {total} ({} between components {} and {}) to flipped={} ({} session mate(s))",
                    kind.token(), first_id, second_id, flipped, session.assembly_mates.len()
                ),
                None => format!(
                    "MATEFLIP set the last mate ({} between components {} and {}) to flipped={} ({} session mate(s))",
                    kind.token(), first_id, second_id, flipped, session.assembly_mates.len()
                ),
            },
        });
        Ok(outcome)
    }

    /// `DELMATE`: drop every mate that names a selected component.
    ///
    /// Session metadata only: placements are not moved back, no revision or
    /// history entry is written, and the next save persists the shorter table.
    pub(crate) fn delete_mates(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(CadError::InvalidInput(
                "assembly.mate.delete_takes_no_argument: DELMATE uses the current selection".into(),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "assembly.mate.selection_required: DELMATE needs selected components".into(),
            ));
        }
        let targets: Vec<EntityId> = refs.iter().map(|reference| reference.entity).collect();
        let before = session.assembly_mates.len();
        session.assembly_mates.retain(|mate| {
            !mate
                .components
                .iter()
                .any(|component| targets.contains(component))
        });
        let removed = before - session.assembly_mates.len();
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "assembly.mate.deleted".into(),
                message: format!(
                    "DELMATE removed {removed} mate(s); {} remain, saved with the document",
                    session.assembly_mates.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
