impl Application {
    /// `INTERFERENCECHECK`: read-only interference evaluation of two to eight
    /// selected bodies/meshes, pairwise in selection order. With no selection
    /// the model-space top-level `Body3d`/`Mesh` rows are collected
    /// automatically in ascending entity id order; an explicit selection keeps
    /// its pick order and is validated byte-for-byte as before. With
    /// `ignore_hidden` the validated rows whose layer is not visible or that the
    /// session `hidden_entities` set names are dropped, and the 2..=8 limit is
    /// applied to the surviving rows; a hidden non-body still reports its old
    /// validation error first.
    pub(crate) fn interference_check(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let ignore_hidden = match &command.payload {
            CommandPayload::None => false,
            CommandPayload::InterferenceCheck { ignore_hidden } => *ignore_hidden,
            _ => {
                return Err(invalid(
                    "interference.invalid_payload",
                    "INTERFERENCECHECK takes no payload; select 2 to 8 bodies/meshes",
                ))
            }
        };
        let mut references = session.selection.refs().to_vec();
        let mut auto_drawing = None;
        if references.is_empty() {
            // No selection means "check the whole model": collect only the
            // top-level bodies/meshes of the model space, never block members
            // or paper/drawing-copy entities. Without IGNOREHIDDEN layer
            // visibility is deliberately not filtered, matching the
            // explicit-selection validation below.
            let drawing = self.drawing(command.document)?.clone();
            references = drawing
                .entities()
                .filter(|entity| entity.space == SpaceId::Model)
                .filter(|entity| {
                    matches!(
                        &entity.geometry,
                        SemanticGeometry::Body3d(_) | SemanticGeometry::Mesh(_)
                    )
                })
                .map(|entity| SelectionRef {
                    document: command.document,
                    entity: entity.id,
                    instance: InstancePath::default(),
                    sub_element: None,
                })
                .collect();
            references.sort_by_key(|reference| reference.entity.0);
            auto_drawing = Some(drawing);
        }
        // Bare checks keep the original arity-first order. With IGNOREHIDDEN
        // the 2..=8 limit applies to the surviving visible rows, so it is
        // checked after per-reference validation and filtering below.
        if !ignore_hidden && (references.len() < 2 || references.len() > INTERFERENCE_MAX_ENTITIES)
        {
            return Err(selection_error(references.len()));
        }
        let drawing = match auto_drawing {
            Some(drawing) => drawing,
            None => self.drawing(command.document)?.clone(),
        };
        let mut rows = Vec::with_capacity(references.len());
        for reference in &references {
            if reference.document != command.document {
                return Err(invalid(
                    "interference.foreign_document",
                    "a selected body belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "interference.not_addressable",
                    "INTERFERENCECHECK reads whole body/mesh rows, never a block member or face/edge",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "interference.missing",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            let (min, max) = entity_bounds(entity).ok_or_else(|| {
                invalid(
                    "interference.not_solid",
                    format!(
                        "entity {} is not a body or mesh with a finite display box",
                        entity.id.0
                    ),
                )
            })?;
            if ignore_hidden && reference_is_hidden(session, &drawing, command.document, entity) {
                continue;
            }
            rows.push((entity.id, min, max));
        }
        if ignore_hidden && (rows.len() < 2 || rows.len() > INTERFERENCE_MAX_ENTITIES) {
            return Err(selection_error(rows.len()));
        }
        for (i, row) in rows.iter().enumerate() {
            for other in &rows[i + 1..] {
                if row.0 == other.0 {
                    // Two-body selections keep the original wording; a larger
                    // selection names the per-row rule.
                    let message = if rows.len() == 2 {
                        "select two different bodies/meshes"
                    } else {
                        "select each body or mesh once"
                    };
                    return Err(invalid("interference.same_entity", message));
                }
            }
        }
        let mut diagnostics = Vec::with_capacity(rows.len() + 8);
        for (id, min, max) in &rows {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "interference.bounds".into(),
                message: format!(
                    "INTERFERENCECHECK: entity {} AABB min=({:.6}, {:.6}, {:.6}) \
                     max=({:.6}, {:.6}, {:.6})",
                    id.0, min.x, min.y, min.z, max.x, max.y, max.z
                ),
            });
        }
        let mut context = PairContext {
            drawing: &drawing,
            stamp: TaskStamp::new(command.document, session.generation),
            command: "INTERFERENCECHECK",
            exact_pairs_used: 0,
            diagnostics: &mut diagnostics,
            create: None,
        };
        for (i, a) in rows.iter().enumerate() {
            for b in &rows[i + 1..] {
                self.check_interference_pair(&mut context, a, b)?;
            }
        }
        Ok(selected_outcome(&rows, diagnostics))
    }

    /// Evaluate one selected pair `a, b` in selection order and append its
    /// diagnostics. Only an `execute_solid` transport error propagates; every
    /// geometric outcome is a diagnostic.
    fn check_interference_pair(
        &mut self,
        context: &mut PairContext<'_>,
        a: &(EntityId, Point3, Point3),
        b: &(EntityId, Point3, Point3),
    ) -> CadResult<()> {
        let tolerance = 1e-9;
        let id_a = a.0 .0;
        let id_b = b.0 .0;
        let separated = a.1.x > b.2.x + tolerance
            || b.1.x > a.2.x + tolerance
            || a.1.y > b.2.y + tolerance
            || b.1.y > a.2.y + tolerance
            || a.1.z > b.2.z + tolerance
            || b.1.z > a.2.z + tolerance;
        if separated {
            context.diagnostics.push(Diagnostic {
                object: None,
                code: "interference.none".into(),
                message: format!(
                    "{}: entities {} and {} are AABB-disjoint, so they cannot \
                     interfere (an exact boolean check is unnecessary)",
                    context.command, id_a, id_b
                ),
            });
            return Ok(());
        }
        let overlap_min = Point3 {
            x: a.1.x.max(b.1.x),
            y: a.1.y.max(b.1.y),
            z: a.1.z.max(b.1.z),
        };
        let overlap_max = Point3 {
            x: a.2.x.min(b.2.x),
            y: a.2.y.min(b.2.y),
            z: a.2.z.min(b.2.z),
        };

        // Route the pair. Mesh / non-exact operands keep the candidate report
        // with a named reason; no kernel is asked to approximate them and the
        // exact-pair budget is not consumed.
        let drawing = context.drawing;
        let first = exact_solid(drawing.entity(a.0).expect("validated above"));
        let second = exact_solid(drawing.entity(b.0).expect("validated above"));
        let (brep_a, brep_b) = match (first, second) {
            (Ok(brep_a), Ok(brep_b)) => (brep_a, brep_b),
            (Err((code, detail)), _) | (_, Err((code, detail))) => {
                context.diagnostics.push(candidate(
                    context.command,
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    code,
                    &detail,
                ));
                return Ok(());
            }
        };

        // The exact path shares the process-global kernel mutex with background
        // booleans: fail fast by name instead of blocking the command thread.
        if self.solid_boolean_running() {
            context.diagnostics.push(Diagnostic {
                object: None,
                code: "interference.kernel_busy".into(),
                message: format!(
                    "{}: a background solid boolean is running; the exact \
                     intersection of entities {} and {} is not evaluated (the bounded \
                     synchronous read refuses instead of queueing behind the kernel)",
                    context.command, id_a, id_b
                ),
            });
            context.diagnostics.push(candidate(
                context.command,
                id_a,
                id_b,
                overlap_min,
                overlap_max,
                REASON_KERNEL_BUSY,
                "a solid boolean is running; wait for it to settle",
            ));
            return Ok(());
        }
        let Some(modeler) = self.solid_modeler.clone() else {
            context.diagnostics.push(candidate(
                context.command,
                id_a,
                id_b,
                overlap_min,
                overlap_max,
                REASON_NO_MODELER,
                "no exact B-rep kernel in this carrier; the display meshes are never substituted",
            ));
            return Ok(());
        };
        if context.exact_pairs_used >= INTERFERENCE_MAX_EXACT_PAIRS {
            context.diagnostics.push(candidate(
                context.command,
                id_a,
                id_b,
                overlap_min,
                overlap_max,
                REASON_PAIR_BUDGET,
                "the exact intersection budget of 4 pairs is exhausted; rerun with a smaller \
                 selection",
            ));
            return Ok(());
        }
        context.exact_pairs_used += 1;

        // One read-only intersection followed by one integration per exact pair.
        // The stamp is the current document/generation because the seam is
        // synchronous: there is no late result to reject.
        let stamp = context.stamp.clone();
        let intersect = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: stamp.clone(),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Intersect,
                    left: brep_a,
                    right: brep_b,
                },
            },
            &|| false,
        )?;
        let intersection = match intersect.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                context.diagnostics.push(candidate(
                    context.command,
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_KERNEL_UNEXPECTED,
                    "the modeler answered the intersection with mass properties instead of a body",
                ));
                return Ok(());
            }
            SolidOutcome::Unsupported { reason } => {
                let detail = format!("{}: {}", reason.code, reason.detail);
                context.diagnostics.push(candidate(
                    context.command,
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_KERNEL_REFUSED,
                    &detail,
                ));
                return Ok(());
            }
            SolidOutcome::Failed {
                diagnostics: kernel,
            } => {
                // An empty boolean result is a correct geometric answer: the
                // bodies only touch or do not actually overlap. Never a
                // zero-volume candidate success.
                if kernel
                    .first()
                    .is_some_and(|diagnostic| diagnostic.code == KERNEL_EMPTY_RESULT)
                {
                    context.diagnostics.push(Diagnostic {
                        object: None,
                        code: "interference.none".into(),
                        message: format!(
                            "{}: entities {} and {} have overlapping AABBs, but \
                             the exact boolean intersection is empty (the solids only touch or \
                             do not actually overlap); no interference volume and no temporary \
                             entity",
                            context.command, id_a, id_b
                        ),
                    });
                    return Ok(());
                }
                let detail = kernel_detail(&kernel);
                context.diagnostics.push(candidate(
                    context.command,
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_KERNEL_FAILED,
                    &detail,
                ));
                return Ok(());
            }
        };

        let mass_result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp,
                operation: SolidOperation::MassProperties {
                    brep: &intersection,
                    density: INTERSECTION_DENSITY,
                },
            },
            &|| false,
        )?;
        let mass: SolidMassProperties = match mass_result.outcome {
            SolidOutcome::Success(SolidProduct::Mass(mass)) => mass,
            SolidOutcome::Success(SolidProduct::Body { .. }) => {
                context.diagnostics.push(candidate(
                    context.command,
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_MASS_UNEXPECTED,
                    "the modeler answered the intersection mass-properties request with a body",
                ));
                return Ok(());
            }
            SolidOutcome::Unsupported { reason } => {
                let detail = format!("{}: {}", reason.code, reason.detail);
                context.diagnostics.push(candidate(
                    context.command,
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_MASS_REFUSED,
                    &detail,
                ));
                return Ok(());
            }
            SolidOutcome::Failed {
                diagnostics: kernel,
            } => {
                let detail = kernel_detail(&kernel);
                context.diagnostics.push(candidate(
                    context.command,
                    id_a,
                    id_b,
                    overlap_min,
                    overlap_max,
                    REASON_MASS_FAILED,
                    &detail,
                ));
                return Ok(());
            }
        };
        let centroid = mass.centroid;
        let centroid_finite =
            centroid.x.is_finite() && centroid.y.is_finite() && centroid.z.is_finite();
        if !mass.volume.is_finite()
            || !mass.surface_area.is_finite()
            || mass.surface_area < 0.0
            || !centroid_finite
            || mass.volume < 0.0
        {
            context.diagnostics.push(candidate(
                context.command,
                id_a,
                id_b,
                overlap_min,
                overlap_max,
                REASON_MASS_INVALID,
                &format!(
                    "the kernel returned non-finite or negative mass properties \
                     (volume={}, surface_area={})",
                    mass.volume, mass.surface_area
                ),
            ));
            return Ok(());
        }
        if mass.volume <= VOLUME_TOLERANCE {
            context.diagnostics.push(Diagnostic {
                object: None,
                code: "interference.none".into(),
                message: format!(
                    "{}: entities {} and {} have overlapping AABBs, but the \
                     exact boolean intersection encloses zero volume (contact or degenerate \
                     overlap, volume={:.6}); no interference volume and no temporary entity",
                    context.command, id_a, id_b, mass.volume
                ),
            });
            return Ok(());
        }
        let accuracy = match mass.accuracy {
            MassAccuracy::Requested { relative } => format!(
                "kernel estimate at requested relative accuracy {relative:e}, not a proved bound"
            ),
        };
        // INTERFERE's `Create` answer: the pair engine hands the exact
        // intersection body back to the caller, which commits one new solid per
        // pair in a single transaction. A read-only checker passes `None`.
        let create_requested = context.create.is_some();
        if let Some(sink) = context.create.as_deref_mut() {
            sink.push(CreatedIntersection {
                first: a.0,
                second: b.0,
                brep: intersection,
            });
        }
        let tail = if context.command == "INTERFERENCECHECK" {
            "no temporary entity is created and the drawing, revision and undo history are \
             unchanged"
        } else if create_requested {
            "one new intersection solid is added to this command's creation batch"
        } else {
            "no entity is created and the drawing, revision and undo history are unchanged"
        };
        context.diagnostics.push(Diagnostic {
            object: None,
            code: "interference.volume".into(),
            message: format!(
                "{}: entities {} and {} intersect; exact boolean intersection \
                 volume={:.6} surface_area={:.6} centroid={} (drawing units); {accuracy}; \
                 {tail}",
                context.command,
                id_a,
                id_b,
                mass.volume,
                mass.surface_area,
                crate::app_massprop::format_point(centroid),
            ),
        });
        Ok(())
    }
}
