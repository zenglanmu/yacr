
/// Replace the target body row in place with `result`, in one transaction/undo
/// step, and append the `hole.applied` diagnostic with `applied_message`.
fn commit_hole_body(
    app: &mut Application,
    command: &Command,
    target: &crate::app_chamfer_edge::SolidEditTarget,
    result: BrepData,
    mut diagnostics: Vec<Diagnostic>,
    applied_message: String,
    decoration: Option<thread::CosmeticThread>,
) -> CadResult<CommandOutcome> {
    let after_body =
        crate::app_drawing::solids::solid_body(result, app.solid_tessellator.as_deref())?;
    let document_id = command.document;
    let mut candidate = {
        let document = app
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing.as_ref().clone()
    };
    let (change_set, before, stored, id, thread_entity, thread_display) = {
        let drawing = &mut candidate;
        let before = drawing.entity(target.entity.id).cloned().ok_or_else(|| {
            invalid(
                "hole.selection_changed",
                format!(
                    "entity {} vanished before the hole could be committed",
                    target.entity.id.0
                ),
            )
        })?;
        let id = before.id;
        let mut after = before.clone();
        after.geometry = SemanticGeometry::Body3d(Box::new(after_body));
        let thread_entity = decoration.map(|decoration| thread::build_circle(drawing, decoration));
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("hole", transaction)?;
            staged.update_entity(after)?;
            if let Some(entity) = &thread_entity {
                staged.insert_entity(entity.clone())?;
                staged.update_entity_display(entity.id, thread::construction_attributes())?;
            }
            staged.commit()?
        };
        let stored = drawing.entity(id).cloned().ok_or_else(|| {
            CadError::Invariant(format!("HOLE: entity {} vanished after commit", id.0))
        })?;
        let stored_thread = thread_entity
            .as_ref()
            .map(|entity| {
                drawing.entity(entity.id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "HOLE: entity {} vanished after commit",
                        entity.id.0
                    ))
                })
            })
            .transpose()?;
        let thread_display = stored_thread
            .as_ref()
            .map(|entity| drawing.entity_display_state(entity.id));
        (
            change_set,
            before,
            stored,
            id,
            stored_thread,
            thread_display,
        )
    };
    let mut patches = vec![drawing_patch(id, Some(before), Some(stored))];
    if let Some(entity) = &thread_entity {
        patches.push(DrawingPatch {
            id: entity.id,
            before: None,
            after: Some(entity.clone()),
            before_state: None,
            after_state: thread_display,
        });
    }
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord {
            transaction: change_set.transaction,
            label: "hole".into(),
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
        object: Some(ObjectId(id.0)),
        code: "hole.applied".into(),
        message: applied_message,
    });
    let mut objects = vec![ObjectId(id.0)];
    if let (Some(entity), Some(decoration)) = (&thread_entity, decoration) {
        objects.push(ObjectId(entity.id.0));
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "hole.thread".into(),
            message: format!(
                "cosmetic thread Ø{} (construction circle) at the hole top",
                decoration.nominal
            ),
        });
    }
    Ok(CommandOutcome {
        objects,
        changes: Some(Arc::new(change_set)),
        diagnostics,
        measurement: None,
        point_report: None,
    })
}

impl Application {
    /// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
    /// CSINK <diameter> <angle>]`, `HOLE POINT <diameter> <depth|THROUGH>
    /// [...]` or `HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]`:
    /// cut one hole. The explicit and `POINT` forms cut a vertical cylinder
    /// along world -Z from the body's top display bound (explicit form) or,
    /// for `POINT`, from the selected sketch point's z plane when that z lies
    /// strictly inside the body's z span (otherwise the body top), preceded
    /// by the optional counterbore cylinder or countersink cone; the `FACE`
    /// form cuts along the inward normal of one selected planar face starting
    /// at its centroid, with the same optional feature pair. The `POINT` form
    /// resolves the centre from the selected sketch point.
    pub(crate) fn hole_selected_body(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Hole(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "hole.invalid_payload",
                    "HOLE takes <x> <y> <diameter> <depth|THROUGH> \
                     [CBORE <diameter> <depth> | CSINK <diameter> <angle>] \
                     [THREAD <nominal>] or \
                     HOLE POINT <diameter> <depth|THROUGH> [...] or \
                     HOLE FACE <diameter> <depth|THROUGH> \
                     [CBORE <diameter> <depth> | CSINK <diameter> <angle>] \
                     [THREAD <nominal>]",
                ))
            }
        };
        if input.center_from_point && input.center_from_face {
            return Err(invalid(
                "hole.invalid_payload",
                "HOLE cannot combine the POINT and FACE forms; give at most one",
            ));
        }
        if !input.center_from_point
            && !input.center_from_face
            && !(input.x.is_finite() && input.y.is_finite())
        {
            return Err(invalid(
                "hole.coordinate",
                format!(
                    "the hole centre ({}, {}) must be a finite world point",
                    input.x, input.y
                ),
            ));
        }
        if !(input.diameter.is_finite() && input.diameter > 0.0) {
            return Err(invalid(
                "hole.diameter",
                format!(
                    "the hole diameter must be finite and positive, got {}",
                    input.diameter
                ),
            ));
        }
        if let Some(depth) = input.depth {
            if !(depth.is_finite() && depth > 0.0 && depth <= MAX_EXTRUDE_DISTANCE) {
                return Err(invalid(
                    "hole.depth",
                    format!(
                        "the blind depth must be finite, positive and at most \
                         {MAX_EXTRUDE_DISTANCE}, got {depth}"
                    ),
                ));
            }
        }
        let features = face_cutters::validate_features(input.clone())?;
        let thread_nominal = thread::validate_thread(&input)?;
        let feature_note = match (features.counterbore, features.countersink) {
            (Some(counterbore), _) => format!(
                " with a counterbore of diameter {} and depth {}",
                counterbore.diameter, counterbore.depth
            ),
            (None, Some(countersink)) => format!(
                " with a countersink of diameter {} and angle {}",
                countersink.diameter, countersink.angle
            ),
            (None, None) => String::new(),
        };

        let refs = session.selection.refs().to_vec();
        if input.center_from_face {
            let (target, face) = hole_face_selection(self, command.document, &refs)?;
            let mut radius = input.diameter * 0.5;
            if let Some(counterbore) = features.counterbore {
                radius = radius.max(counterbore.diameter * 0.5);
            }
            if let Some(countersink) = features.countersink {
                radius = radius.max(countersink.diameter * 0.5);
            }
            face.region.ensure_radius_fits(radius)?;
            let through = input.depth.is_none();
            let distance = match input.depth {
                Some(depth) => depth,
                None => face_through_distance(&target, face.centroid, face.inward)?,
            };
            let Some(modeler) = self.solid_modeler.clone() else {
                return Err(CadError::Unsupported(
                    crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
                ));
            };
            if self.solid_boolean_running() {
                return Err(CadError::Unsupported(
                    "hole.kernel_busy: a solid boolean is running; wait for it to settle before \
                     cutting the hole"
                        .into(),
                ));
            }
            let stamp = TaskStamp::new(command.document, session.generation);
            let (mut diagnostics, base) = match (
                features.counterbore,
                features.countersink,
                features.countersink_height,
            ) {
                (Some(counterbore), _, _) => {
                    let (intermediate, diagnostics) = face_cutters::subtract_face_cutter(
                        modeler.as_ref(),
                        &stamp,
                        &target.brep,
                        face.centroid,
                        face.inward,
                        counterbore.diameter * 0.5,
                        counterbore.depth,
                    )?;
                    (diagnostics, intermediate)
                }
                (None, Some(countersink), Some(height)) => {
                    let (intermediate, diagnostics) = face_cutters::subtract_face_cone(
                        modeler.as_ref(),
                        &stamp,
                        &target.brep,
                        face.centroid,
                        face.inward,
                        input.diameter * 0.5,
                        countersink.diameter * 0.5,
                        height,
                    )?;
                    (diagnostics, intermediate)
                }
                _ => (Vec::new(), target.brep.clone()),
            };
            let (result, main_diagnostics) = face_cutters::subtract_face_cutter(
                modeler.as_ref(),
                &stamp,
                &base,
                face.centroid,
                face.inward,
                input.diameter * 0.5,
                distance,
            )?;
            diagnostics.extend(main_diagnostics);
            let message = format!(
                "HOLE: cut a {} face-normal hole of diameter {} at face centroid ({}, {}, {}) \
                 along inward ({}, {}, {}) into body {} (depth {distance}){feature_note}",
                if through { "through" } else { "blind" },
                input.diameter,
                face.centroid.x,
                face.centroid.y,
                face.centroid.z,
                face.inward.x,
                face.inward.y,
                face.inward.z,
                target.entity.id.0,
            );
            let decoration = thread_nominal.map(|nominal| thread::CosmeticThread {
                center: face.centroid,
                nominal,
            });
            return commit_hole_body(
                self,
                command,
                &target,
                result,
                diagnostics,
                message,
                decoration,
            );
        }
        let (target, input, point_z) = if input.center_from_point {
            let (target, point) = hole_point_selection(self, command.document, &refs)?;
            if !(point.x.is_finite() && point.y.is_finite()) {
                return Err(invalid(
                    "hole.coordinate",
                    format!(
                        "the selected sketch point ({}, {}) must have a finite world XY",
                        point.x, point.y
                    ),
                ));
            }
            (
                target,
                HoleInput {
                    x: point.x,
                    y: point.y,
                    ..input
                },
                Some(point.z),
            )
        } else {
            (
                crate::app_chamfer_edge::hole_target(self, command.document, &refs)?,
                input,
                None,
            )
        };
        let (min, max) =
            crate::app_extrude::body_display_bounds(&target.entity).ok_or_else(|| {
                invalid(
                    "hole.target_empty",
                    "the selected target body has no display vertices to place a hole on",
                )
            })?;
        if input.x < min.x || input.x > max.x || input.y < min.y || input.y > max.y {
            return Err(invalid(
                "hole.outside_body",
                format!(
                    "the hole centre ({}, {}) is outside the body's XY display bounds \
                     [{}, {}] x [{}, {}]",
                    input.x, input.y, min.x, max.x, min.y, max.y
                ),
            ));
        }

        let top_z = point_top::top_z(point_z, min.z, max.z);
        let through = input.depth.is_none();
        let distance = point_top::vertical_distance(top_z, min.z, input.depth);
        if !(distance.is_finite() && distance > 0.0 && distance <= MAX_EXTRUDE_DISTANCE) {
            return Err(invalid(
                "hole.distance_invalid",
                format!("the cut depth {distance} is outside (0, {MAX_EXTRUDE_DISTANCE}]"),
            ));
        }
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "hole.kernel_busy: a solid boolean is running; wait for it to settle before \
                 cutting the hole"
                    .into(),
            ));
        }

        let stamp = TaskStamp::new(command.document, session.generation);
        let (mut diagnostics, base) = match (
            input.counterbore,
            input.countersink,
            features.countersink_height,
        ) {
            (Some(counterbore), _, _) => {
                let (intermediate, diagnostics) = subtract_cylinder(
                    modeler.as_ref(),
                    &stamp,
                    &target.brep,
                    input.x,
                    input.y,
                    top_z,
                    counterbore.diameter * 0.5,
                    counterbore.depth,
                )?;
                (diagnostics, intermediate)
            }
            (None, Some(countersink), Some(height)) => {
                let (intermediate, diagnostics) = subtract_cone(
                    modeler.as_ref(),
                    &stamp,
                    &target.brep,
                    input.x,
                    input.y,
                    top_z,
                    input.diameter * 0.5,
                    countersink.diameter * 0.5,
                    height,
                )?;
                (diagnostics, intermediate)
            }
            _ => (Vec::new(), target.brep.clone()),
        };
        let (result, main_diagnostics) = subtract_cylinder(
            modeler.as_ref(),
            &stamp,
            &base,
            input.x,
            input.y,
            top_z,
            input.diameter * 0.5,
            distance,
        )?;
        diagnostics.extend(main_diagnostics);

        let message = format!(
            "HOLE: cut a {} vertical hole of diameter {} at ({}, {}) from z={top_z} along -Z \
             into body {} (depth {distance}){}",
            if through { "through" } else { "blind" },
            input.diameter,
            input.x,
            input.y,
            target.entity.id.0,
            feature_note
        );
        let decoration = thread_nominal.map(|nominal| thread::CosmeticThread {
            center: Point3 {
                x: input.x,
                y: input.y,
                z: top_z,
            },
            nominal,
        });
        commit_hole_body(
            self,
            command,
            &target,
            result,
            diagnostics,
            message,
            decoration,
        )
    }
}
