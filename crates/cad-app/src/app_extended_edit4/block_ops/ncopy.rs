#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `NCOPY`: copy the member geometry of selected INSERTs into model space.
    pub(crate) fn ncopy(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, "NCOPY")?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("ncopy", "not_addressable", "document not open"))?
            .drawing
            .clone();
        let entities = resolve_direct(session, &drawing, command, "ncopy", true)?;

        let mut products = Vec::new();
        for entity in &entities {
            let SemanticGeometry::Insert {
                block, transform, ..
            } = &entity.geometry
            else {
                return Err(unsupported(
                    "ncopy",
                    "unsupported",
                    format!(
                        "entity {} is {}; NCOPY requires selected INSERT references",
                        entity.id.0,
                        class_name(&entity.geometry)
                    ),
                ));
            };
            for (layer, geometry) in insert_member_geometry(&drawing, *block, transform, "ncopy")? {
                products.push(NewProduct {
                    layer,
                    type_key: class_name(&geometry).to_string(),
                    geometry,
                });
            }
        }
        if products.is_empty() {
            return Err(invalid(
                "ncopy",
                "empty",
                "the selected block reference has no visible member geometry to copy",
            ));
        }
        let mut outcome = self.insert_products(command, products, "ncopy")?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "ncopy.partial".into(),
            message:
                "NCOPY: member geometry copied at its world transform; nested-selection UI is \
                      NOT IMPLEMENTED"
                    .into(),
        });
        Ok(outcome)
    }

    /// `FLATTEN`: set the supported selected geometry's z to 0.
    pub(crate) fn flatten(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command, "FLATTEN")?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("flatten", "not_addressable", "document not open"))?
            .drawing
            .clone();
        let entities = resolve_direct(session, &drawing, command, "flatten", false)?;

        let mut planned: Vec<(DbEntity, SemanticGeometry)> = Vec::new();
        for entity in entities {
            let geometry = flatten_geometry(&drawing, &entity.geometry, &mut Vec::new())?;
            if geometry == entity.geometry {
                continue;
            }
            planned.push((entity, geometry));
        }
        if planned.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "flatten.unchanged".into(),
                    message: "FLATTEN: every selected entity is already at z = 0".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let mut candidate = drawing.as_ref().clone();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("flatten", transaction)?;
            for (before, geometry) in &planned {
                let mut after = before.clone();
                after.geometry = geometry.clone();
                staged.update_entity(after)?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(planned.len());
        let mut objects = Vec::with_capacity(planned.len());
        for (before, _) in planned {
            let after = candidate.entity(before.id).cloned().ok_or_else(|| {
                CadError::Invariant("FLATTEN: entity vanished after commit".into())
            })?;
            objects.push(ObjectId(before.id.0));
            patches.push(drawing_patch(before.id, Some(before), Some(after)));
        }
        let count = objects.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "flatten".into(),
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
                code: "flatten.applied".into(),
                message: format!(
                    "FLATTEN: set z = 0 on {count} entity/entities (Express-tool behaviour \
                     reduced to z = 0); INSERT references move their insertion z to 0 without \
                     editing the block definition, and a reference whose members are not already \
                     flat is refused by name"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `BTRIM` / `BEXTEND`: trim/extend the selection against the first selected
    /// INSERT's member geometry.
    pub(crate) fn block_trim_extend(
        &mut self,
        session: &SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        let (prefix, label) = if ext == ExtendedCommandId::BTrim {
            ("btrim", "BTRIM")
        } else {
            ("bextend", "BEXTEND")
        };
        require_none_payload(command, label)?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid(prefix, "not_addressable", "document not open"))?
            .drawing
            .clone();
        let entities = resolve_direct(session, &drawing, command, prefix, true)?;
        if entities.len() < 2 {
            return Err(invalid(
                prefix,
                "selection",
                format!(
                    "{label} needs the first selected INSERT boundary plus at least one target, \
                     got {}",
                    entities.len()
                ),
            ));
        }
        let SemanticGeometry::Insert {
            block, transform, ..
        } = &entities[0].geometry
        else {
            return Err(unsupported(
                prefix,
                "boundary",
                format!(
                    "the first selected entity is {}; {label} needs an INSERT boundary",
                    class_name(&entities[0].geometry)
                ),
            ));
        };

        let mut boundaries = BoundarySet::default();
        let policy = TolerancePolicy::default();
        for (_, geometry) in insert_member_geometry(&drawing, *block, transform, prefix)? {
            collect_boundaries(&geometry, &mut boundaries, &policy, label).map_err(|error| {
                match error {
                    CadError::Unsupported(message) | CadError::InvalidInput(message) => {
                        unsupported(prefix, "boundary", message)
                    }
                    other => other,
                }
            })?;
        }
        if boundaries.is_empty() {
            return Err(unsupported(
                prefix,
                "boundary",
                "the selected INSERT has no member geometry that can bound a cut",
            ));
        }

        let tol = cut_tolerance();
        let mut changes = Vec::new();
        let diagnostics = Vec::new();
        for target in &entities[1..] {
            // The pick channel: TRIM/BEXTEND have no interactive pick, so the
            // target's own curve supplies one deterministic point — the arc-length
            // midpoint for a TRIM (the point a user would click to select the
            // object, exactly like `EXTRIM`), the far end for an EXTEND (the end
            // the planner would grow from an end pick).
            let pick = if ext == ExtendedCommandId::BTrim {
                trim_pick(&target.geometry, prefix)?
            } else {
                extend_pick(&target.geometry, prefix)?
            };
            let plan = if ext == ExtendedCommandId::BTrim {
                plan_trim_target(&target.geometry, pick, &boundaries, &policy, tol)
            } else {
                plan_extend_target(&target.geometry, pick, &boundaries, &policy, tol)
            }
            .map_err(|error| match error {
                CadError::Unsupported(message) | CadError::InvalidInput(message) => {
                    unsupported(prefix, "target", message)
                }
                other => other,
            })?;
            match plan.plan {
                TrimPlan::Replace(geometry) => {
                    changes.push(CurveChange::Replace(target.clone(), *geometry))
                }
                TrimPlan::Delete => changes.push(CurveChange::Delete(
                    target.clone(),
                    drawing.entity_display_state(target.id),
                )),
            }
        }
        let standalone = if ext == ExtendedCommandId::BTrim {
            "TRIM"
        } else {
            "EXTEND"
        };
        let mut outcome = self.commit_curve_changes(document_id, changes, diagnostics, prefix)?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: format!("{prefix}.applied"),
            message: format!(
                "{label}: the boundary is the selected INSERT's member geometry and every target \
                 goes through the same planner and target set as the standalone {standalone} \
                 command; no interactive boundary prompt (global scope)"
            ),
        });
        Ok(outcome)
    }
}
/// The deterministic TRIM pick for one block-boundary target.
///
/// The target kinds are exactly `TRIM`'s own (the shared planner names any other
/// kind), so this only computes the pick: the arc-length midpoint of an
/// LWPOLYLINE, the midpoint of a HATCH boundary loop, or the parameter midpoint
/// of the single-curve targets.
pub(crate) fn trim_pick(geometry: &SemanticGeometry, prefix: &str) -> CadResult<Point3> {
    if let Some(error) = trim_target_gap(geometry) {
        return Err(map_target_error(prefix, error));
    }
    match geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => Ok(best_effort_midpoint(points, bulges, *closed)),
        SemanticGeometry::Hatch(hatch) => Ok(hatch_pick(hatch)),
        other => TargetCurve::new_trim_extend(
            other,
            "BTRIM",
            "a LINE, ARC, CIRCLE, ELLIPSE, SPLINE or LWPOLYLINE",
        )
        .map(|curve| curve.point_at(0.5))
        .map_err(|error| map_target_error(prefix, error)),
    }
}
/// The deterministic EXTEND pick for one block-boundary target.
///
/// The target kinds are exactly `EXTEND`'s own (the shared planner refuses a
/// closed target and names every kind it cannot extend); the pick is the target's
/// far end, the point an end pick would project onto.
pub(crate) fn extend_pick(geometry: &SemanticGeometry, prefix: &str) -> CadResult<Point3> {
    if let Some(error) = extend_target_gap(geometry) {
        return Err(map_target_error(prefix, error));
    }
    TargetCurve::new_trim_extend(
        geometry,
        "BEXTEND",
        "a LINE, ARC, ELLIPSE, CIRCLE or SPLINE",
    )
    .map(|curve| curve.point_at(1.0))
    .map_err(|error| map_target_error(prefix, error))
}
/// The arc-length midpoint of a stored polyline, or its first vertex when the
/// polyline is degenerate (the shared planner then names the real refusal, e.g.
/// `trim.polyline_degenerate`; a placeholder pick is never used to decide a valid
/// trim because a valid polyline always has a midpoint).
pub(crate) fn best_effort_midpoint(points: &[Point3], bulges: &[f64], closed: bool) -> Point3 {
    polyline_midpoint(points, bulges, closed)
        .ok()
        .or_else(|| points.first().copied())
        .unwrap_or(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        })
}
/// The midpoint of a HATCH boundary loop, or its first world vertex when the loop
/// is degenerate; the hatch planner owns the named refusal either way.
pub(crate) fn hatch_pick(hatch: &cad_domain::HatchGeometry) -> Point3 {
    let plane = hatch.plane();
    let Some(loop_) = hatch.loops().first() else {
        return Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
    };
    let points: Vec<Point3> = loop_
        .points
        .iter()
        .map(|point| plane.to_world(*point))
        .collect();
    best_effort_midpoint(&points, &loop_.bulges, true)
}
/// Prefix a shared-planner target refusal with the command name, keeping the
/// planner's own stable reason string as the detail.
pub(crate) fn map_target_error(prefix: &str, error: CadError) -> CadError {
    match error {
        CadError::Unsupported(message) => unsupported(prefix, "target", message),
        CadError::InvalidInput(message) => invalid(prefix, "target", message),
        other => other,
    }
}
