#![allow(unused_imports, unused_macros)]
use super::*;

/// The target kinds `EXTRIM` cuts, named in the one refusal that lists them.
pub(crate) const EXTRIM_TARGETS: &str =
    "a LINE, ARC, CIRCLE, ELLIPSE (or elliptical arc), LWPOLYLINE or SPLINE";
pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
pub(crate) fn unsupported(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("{code}: {detail}"))
}
pub(crate) fn skipped(code: &str, entity: EntityId, detail: &str) -> Diagnostic {
    Diagnostic {
        object: Some(ObjectId(entity.0)),
        code: code.into(),
        message: format!("{code}: entity {} skipped: {detail}", entity.0),
    }
}
/// The exact `PEDITACCEPT` conversion MPEDIT applies to a batch selection.
///
/// A LINE becomes its two endpoints; an ARC of the `+Z` plane becomes one bulge
/// segment (start point → end point). SPLINE tessellation and every other kind
/// stay PEDIT's single-object `convert` answer, never a silent approximation
/// here. The error text is the per-object skip reason.
pub(crate) fn convert_mpedit_object(
    geometry: &SemanticGeometry,
) -> Result<SemanticGeometry, String> {
    match geometry {
        SemanticGeometry::Line { start, end } => {
            if distance(*start, *end) <= 1e-9 {
                return Err("the LINE has no length".into());
            }
            Ok(SemanticGeometry::Polyline {
                points: vec![*start, *end],
                bulges: vec![0.0],
                closed: false,
                width: 0.0,
            })
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let radius = radius.abs();
            if radius <= 1e-9 || !sweep.is_finite() || sweep.abs() <= 1e-12 {
                return Err("the ARC has no radius or sweep".into());
            }
            if normal.z < 1.0 - 1e-9 {
                return Err("an ARC outside the +Z plane cannot become a bulged polyline".into());
            }
            let Some(bulge) = cad_geometry::arc_sweep_to_bulge(*sweep) else {
                return Err(
                    "an ARC of one full turn or more cannot be one polyline bulge segment".into(),
                );
            };
            Ok(SemanticGeometry::Polyline {
                points: vec![
                    arc_endpoint(*center, *normal, radius, *start),
                    arc_endpoint(*center, *normal, radius, start + sweep),
                ],
                bulges: vec![bulge],
                closed: false,
                width: 0.0,
            })
        }
        other => Err(format!("{} is not an LWPOLYLINE", class_name(other))),
    }
}
/// The point at `angle` on an arc in its own plane.
pub(crate) fn arc_endpoint(center: Point3, normal: Point3, radius: f64, angle: f64) -> Point3 {
    let (axis_x, axis_y, _) = cad_geometry::arbitrary_axis(normal);
    Point3 {
        x: center.x + radius * (axis_x.x * angle.cos() + axis_y.x * angle.sin()),
        y: center.y + radius * (axis_x.y * angle.cos() + axis_y.y * angle.sin()),
        z: center.z + radius * (axis_x.z * angle.cos() + axis_y.z * angle.sin()),
    }
}
/// One staged trim change, built before the transaction opens.
pub(crate) enum CurveChange {
    Replace(DbEntity, SemanticGeometry),
    Delete(DbEntity, cad_db::EntityDisplayState),
}
impl Application {
    /// `TREX TRIM|EXTEND` over the current selection.
    pub(crate) fn trex(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let mode = match &command.payload {
            CommandPayload::Draw2(payload) => match **payload {
                Draw2Payload::Trex(mode) => mode,
                _ => {
                    return Err(refusal(
                        "trex.payload",
                        "TREX needs a Draw2::Trex(mode) payload",
                    ))
                }
            },
            _ => {
                return Err(refusal(
                    "trex.payload",
                    "TREX needs a Draw2::Trex(mode) payload",
                ))
            }
        };
        let mut refs = session.selection.refs().to_vec();
        if refs.len() < 2 {
            return Err(refusal(
                "trex.selection",
                format!(
                    "TREX needs at least two selected objects (targets and boundaries), got {} \
                     (there is no boundary prompt)",
                    refs.len()
                ),
            ));
        }
        let document_id = command.document;
        let (targets, diagnostics) = self.resolve_batch(document_id, &refs, "trex")?;
        refs.clear();
        if targets.len() < 2 {
            return Err(refusal(
                "trex.selection",
                "TREX needs at least two distinct selected objects",
            ));
        }
        let policy = TolerancePolicy::default();
        let tol = cut_tolerance();
        let changes = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| refusal("trex.not_addressable", "document not open"))?;
            let drawing = document.drawing.as_ref();
            let mut changes = Vec::new();
            let mut diagnostics = diagnostics;
            for target in &targets {
                let curve =
                    TargetCurve::new(&target.geometry, "TREX", "a LINE, ARC, CIRCLE or SPLINE")
                        .map_err(|error| match error {
                            CadError::Unsupported(message) | CadError::InvalidInput(message) => {
                                refusal("trex.unsupported_target", message)
                            }
                            other => other,
                        })?;
                let mut boundaries = BoundarySet::default();
                for other in &targets {
                    if other.id == target.id {
                        continue;
                    }
                    collect_boundaries(&other.geometry, &mut boundaries, &policy, "TREX").map_err(
                        |error| match error {
                            CadError::Unsupported(message) | CadError::InvalidInput(message) => {
                                refusal("trex.unsupported_boundary", message)
                            }
                            other => other,
                        },
                    )?;
                }
                if boundaries.is_empty() {
                    diagnostics.push(skipped(
                        "trex.skipped",
                        target.id,
                        "no other selected object can bound a cut",
                    ));
                    continue;
                }
                let plan = match mode {
                    TrexMode::Trim => {
                        match plan_trim(&curve, curve.point_at(0.5), &boundaries, &policy, tol) {
                            Ok(resolution) => Some(resolution.plan),
                            Err(reason) => {
                                diagnostics.push(skipped(
                                    "trex.skipped",
                                    target.id,
                                    &plan_reason(reason),
                                ));
                                None
                            }
                        }
                    }
                    TrexMode::Extend => {
                        match plan_extend(&curve, curve.point_at(1.0), &boundaries, &policy, tol) {
                            Ok(resolution) => {
                                Some(TrimPlan::Replace(Box::new(resolution.geometry)))
                            }
                            Err(reason) => {
                                diagnostics.push(skipped("trex.skipped", target.id, &reason));
                                None
                            }
                        }
                    }
                };
                if let Some(plan) = plan {
                    match plan {
                        TrimPlan::Replace(geometry) => {
                            changes.push(CurveChange::Replace(target.clone(), *geometry))
                        }
                        TrimPlan::Delete => changes.push(CurveChange::Delete(
                            target.clone(),
                            drawing.entity_display_state(target.id),
                        )),
                    }
                }
            }
            (changes, diagnostics)
        };
        let (changes, diagnostics) = changes;
        self.commit_curve_changes(document_id, changes, diagnostics, "trex")
    }

    /// `EXTRIM`: trim every crossing object at one boundary.
    pub(crate) fn extrim(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let (boundary, targets) = match &command.payload {
            CommandPayload::Draw2(payload) => match **payload {
                Draw2Payload::Extrim {
                    ref boundary,
                    ref targets,
                } => (boundary.clone(), targets.clone()),
                _ => {
                    return Err(refusal(
                        "extrim.payload",
                        "EXTRIM needs a Draw2::Extrim { boundary, targets } payload",
                    ));
                }
            },
            CommandPayload::None => {
                let refs = session.selection.refs();
                let Some((boundary, rest)) = refs.split_first() else {
                    return Err(refusal(
                        "extrim.selection",
                        "EXTRIM needs a boundary plus at least one target; the first selected \
                         object is the boundary",
                    ));
                };
                (boundary.clone(), rest.to_vec())
            }
            _ => {
                return Err(refusal(
                    "extrim.payload",
                    "EXTRIM takes a Draw2::Extrim payload or no payload (selection form)",
                ));
            }
        };
        if targets.is_empty() {
            return Err(refusal(
                "extrim.selection",
                "EXTRIM needs at least one crossing target",
            ));
        }
        let (target_entities, mut diagnostics) =
            self.resolve_batch(document_id, &targets, "extrim")?;
        if target_entities
            .iter()
            .any(|entity| entity.id == boundary.entity)
        {
            return Err(refusal(
                "extrim.boundary_is_target",
                "the EXTRIM boundary cannot also be a target",
            ));
        }
        let policy = TolerancePolicy::default();
        let tol = cut_tolerance();
        let changes = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| refusal("extrim.not_addressable", "document not open"))?;
            let drawing = document.drawing.as_ref();
            let boundary_entity = drawing.entity(boundary.entity).ok_or_else(|| {
                refusal(
                    "extrim.not_addressable",
                    format!("boundary {} does not exist", boundary.entity.0),
                )
            })?;
            if boundary_entity.space != SpaceId::Model {
                return Err(refusal(
                    "extrim.not_addressable",
                    format!("boundary {} is not in model space", boundary.entity.0),
                ));
            }
            let mut boundaries = BoundarySet::default();
            collect_boundaries(
                &boundary_entity.geometry,
                &mut boundaries,
                &policy,
                "EXTRIM",
            )
            .map_err(|error| match error {
                CadError::Unsupported(message) | CadError::InvalidInput(message) => {
                    refusal("extrim.unsupported_boundary", message)
                }
                other => other,
            })?;
            if boundaries.is_empty() {
                return Err(unsupported(
                    "extrim.unsupported_boundary",
                    "the boundary geometry cannot bound a cut",
                ));
            }
            let mut changes = Vec::new();
            for target in &target_entities {
                // The support domain is exactly the geometry TRIM can cut: the
                // shared parameter planner for LINE/ARC/CIRCLE/ELLIPSE(+elliptical
                // arc)/SPLINE, and the shared polyline planner for LWPOLYLINE.
                // Anything else is a *named per-target skip* — the boundary stays a
                // whole-command refusal — so one un-cuttable neighbour (an INSERT,
                // HATCH, POINT, …) can neither abort the rest of the trim nor be
                // silently ignored.
                let resolved = match &target.geometry {
                    SemanticGeometry::Polyline {
                        points,
                        bulges,
                        closed,
                        ..
                    } => match polyline_midpoint(points, bulges, *closed) {
                        Ok(pick) => plan_trim_polyline(
                            points,
                            bulges,
                            *closed,
                            pick,
                            &boundaries,
                            &policy,
                            tol,
                        )
                        .map_err(plan_reason),
                        Err(reason) => {
                            diagnostics.push(skipped(
                                "extrim.unsupported_target",
                                target.id,
                                &reason,
                            ));
                            continue;
                        }
                    },
                    other => match TargetCurve::new_trim_extend(other, "EXTRIM", EXTRIM_TARGETS) {
                        Ok(curve) => {
                            plan_trim(&curve, curve.point_at(0.5), &boundaries, &policy, tol)
                                .map_err(plan_reason)
                        }
                        Err(error) => {
                            diagnostics.push(skipped(
                                "extrim.unsupported_target",
                                target.id,
                                &refusal_detail(error),
                            ));
                            continue;
                        }
                    },
                };
                match resolved {
                    Ok(resolution) => {
                        // A sampled SPLINE cut is approximate in the same way TRIM
                        // reports it; EXTRIM must not drop that note.
                        for note in resolution.notes {
                            diagnostics.push(Diagnostic {
                                object: Some(ObjectId(target.id.0)),
                                code: "extrim.approximate_cut".into(),
                                message: note,
                            });
                        }
                        match resolution.plan {
                            TrimPlan::Replace(geometry) => {
                                changes.push(CurveChange::Replace(target.clone(), *geometry))
                            }
                            TrimPlan::Delete => changes.push(CurveChange::Delete(
                                target.clone(),
                                drawing.entity_display_state(target.id),
                            )),
                        }
                    }
                    Err(reason) => diagnostics.push(skipped("extrim.skipped", target.id, &reason)),
                }
            }
            changes
        };
        self.commit_curve_changes(document_id, changes, diagnostics, "extrim")
    }
}
