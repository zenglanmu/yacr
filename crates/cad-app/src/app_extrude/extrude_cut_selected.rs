#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `EXTRUDECUT [<depth>]`: extrude the selected closed profile into the
    /// selected exact solid and subtract the exact cutter, in one transaction.
    ///
    /// The profile comes from the non-body half of the selection and the target
    /// from the one `Body3d` half. A bare `EXTRUDECUT` is **through-all**: the
    /// distance and direction are computed from the target's display bounds and
    /// the profile plane. `EXTRUDECUT <depth>` is a **blind** cut: the cutter
    /// starts on the profile plane and extends the finite positive `depth`
    /// toward the target's centroid along the profile plane normal (`+Z` here,
    /// because only XY-parallel profiles are supported); a centroid within
    /// `1e-12` of the plane deterministically selects `+Z`. The mid-plane tool
    /// flag applies only to the bare through-all form. The result replaces the
    /// target row in place (same id/layer/space/draw order), one revision and
    /// one undo entry. Every refusal happens before the kernel or the
    /// transaction.
    pub(crate) fn extrude_cut_selected(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let blind_depth = match &command.payload {
            CommandPayload::None => None,
            CommandPayload::ExtrudeCutDepth(depth) => Some(validate_extrude_cut_depth(*depth)?),
            _ => {
                return Err(invalid(
                    "extrudecut.payload",
                    "EXTRUDECUT takes no payload or only a positive blind depth; the current \
                     selection is the input",
                ))
            }
        };
        // The mid-plane flag shapes only the bare through-all cutter; a blind
        // depth is always one-sided from the profile plane.
        let symmetric = if blind_depth.is_none() {
            extrude_symmetric(session)?
        } else {
            false
        };
        let refs = session.selection.refs().to_vec();
        let (profile_refs, body_refs) =
            self.split_extrude_cut_selection(command.document, &refs)?;
        let profile = self.profile_from_refs(command.document, &profile_refs)?;
        let target =
            crate::app_chamfer_edge::extrude_cut_target(self, command.document, &body_refs)?;
        let (min, max) = body_display_bounds(&target.entity).ok_or_else(|| {
            invalid(
                "extrudecut.target_empty",
                "the selected target body has no display vertices to bound a through-all cut",
            )
        })?;
        let profile_z = profile_plane_z(&profile).ok_or_else(|| {
            invalid(
                "extrudecut.profile_unsupported",
                "the selected profile has no XY-parallel plane this command can place",
            )
        })?;
        let margin = ((max.z - min.z).abs() * 0.25).max(1.0);
        let center_z = (min.z + max.z) * 0.5;
        let up = if blind_depth.is_some() {
            // dot(target centroid - profile plane anchor, +Z normal) >= -1e-12:
            // a target straddling the plane follows its centroid, and a
            // centroid exactly on the plane deterministically picks +Z.
            center_z - profile_z >= -1e-12
        } else {
            profile_z <= center_z
        };
        let (distance, direction, curves) = if let Some(depth) = blind_depth {
            (
                depth,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: if up { 1.0 } else { -1.0 },
                },
                profile.curves.clone(),
            )
        } else if symmetric {
            // A mid-plane through-all cut must still pass through the whole
            // target: reach to the farther side from the profile plane, add the
            // usual margin, then double it so the cutter spans both sides
            // equally about the profile plane.
            let reach = (max.z - profile_z).abs().max((profile_z - min.z).abs());
            let total = 2.0 * (reach + margin);
            if !(total.is_finite() && total > 0.0 && total <= MAX_EXTRUDE_DISTANCE) {
                return Err(invalid(
                    "extrudecut.distance_invalid",
                    format!(
                        "the symmetric through-all distance {total} is outside \
                         (0, {MAX_EXTRUDE_DISTANCE}]"
                    ),
                ));
            }
            let curves = translate_curves_z(&profile.curves, -total * 0.5)?;
            (
                total,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                curves,
            )
        } else {
            let reach = if up {
                (max.z - profile_z).abs()
            } else {
                (profile_z - min.z).abs()
            };
            let distance = reach + margin;
            if !(distance.is_finite() && distance > 0.0 && distance <= MAX_EXTRUDE_DISTANCE) {
                return Err(invalid(
                    "extrudecut.distance_invalid",
                    format!(
                        "the through-all distance {distance} is outside \
                         (0, {MAX_EXTRUDE_DISTANCE}]"
                    ),
                ));
            }
            let direction = Point3 {
                x: 0.0,
                y: 0.0,
                z: if up { 1.0 } else { -1.0 },
            };
            (distance, direction, profile.curves.clone())
        };
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "extrudecut.kernel_busy: a solid boolean is running; wait for it to settle                  before cutting"
                    .into(),
            ));
        }

        let extrusion = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::ExtrudeProfile {
                    profile: &curves,
                    direction,
                    distance,
                },
            },
            &|| false,
        )?;
        let (cutter, mut diagnostics) = match extrusion.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => (brep, diagnostics),
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "extrudecut.unexpected_mass: the modeler answered an extrusion with mass \
                     properties"
                        .into(),
                ))
            }
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
        };

        let subtraction = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Subtract,
                    left: &target.brep,
                    right: &cutter,
                },
            },
            &|| false,
        )?;
        let result = match subtraction.outcome {
            SolidOutcome::Success(SolidProduct::Body {
                brep,
                diagnostics: extra,
            }) => {
                diagnostics.extend(extra);
                brep
            }
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "extrudecut.unexpected_mass: the modeler answered the subtract with mass \
                     properties"
                        .into(),
                ))
            }
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
        };

        let after_body =
            crate::app_drawing::solids::solid_body(result, self.solid_tessellator.as_deref())?;
        let document_id = command.document;
        let mut candidate = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            document.drawing.as_ref().clone()
        };
        let (change_set, before, stored, id) = {
            let drawing = &mut candidate;
            let before = drawing.entity(target.entity.id).cloned().ok_or_else(|| {
                invalid(
                    "extrudecut.selection_changed",
                    format!(
                        "entity {} vanished before the cut could be committed",
                        target.entity.id.0
                    ),
                )
            })?;
            let id = before.id;
            let mut after = before.clone();
            after.geometry = SemanticGeometry::Body3d(Box::new(after_body));
            let transaction = crate::app_drawing::next_transaction_id();
            let change_set = {
                let mut staged = drawing.begin_drawing_transaction("extrude cut", transaction)?;
                staged.update_entity(after)?;
                staged.commit()?
            };
            let stored = drawing.entity(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!("EXTRUDECUT: entity {} vanished after commit", id.0))
            })?;
            (change_set, before, stored, id)
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "extrude cut".into(),
                patches: vec![drawing_patch(id, Some(before), Some(stored))],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        let inputs = profile_refs
            .iter()
            .map(|reference| reference.entity)
            .collect();
        if symmetric {
            crate::feature_history::record_symmetric(
                &mut session.feature_history,
                cad_db::FeatureOperation::BooleanSubtract,
                cad_domain::EntityId(id.0),
                inputs,
                Some(distance),
                true,
            );
        } else {
            crate::feature_history::record(
                &mut session.feature_history,
                cad_db::FeatureOperation::BooleanSubtract,
                cad_domain::EntityId(id.0),
                inputs,
                Some(distance),
            );
        }
        let message = if let Some(depth) = blind_depth {
            format!(
                "EXTRUDECUT: extruded the selected {} profile to a blind depth {depth} along {} \
                 toward the target and subtracted it in place",
                profile.description,
                if up { "+Z" } else { "-Z" }
            )
        } else if symmetric {
            format!(
                "EXTRUDECUT: extruded the selected {} profile symmetrically ({} total about \
                 the profile plane) and subtracted it in place",
                profile.description, distance
            )
        } else {
            format!(
                "EXTRUDECUT: extruded the selected {} profile through the target ({distance} \
                 along {}) and subtracted it in place",
                profile.description,
                if up { "+Z" } else { "-Z" }
            )
        };
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(id.0)),
            code: "extrudecut.applied".into(),
            message,
        });
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// Split the current selection into profile refs and the one exact body.
    fn split_extrude_cut_selection(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
    ) -> CadResult<(Vec<SelectionRef>, Vec<SelectionRef>)> {
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        let mut profile = Vec::new();
        let mut bodies: Vec<SelectionRef> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "extrudecut.selection_changed",
                    "the selected row belongs to another document",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "extrudecut.selection_changed",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            if matches!(entity.geometry, SemanticGeometry::Body3d(_)) {
                if !bodies.iter().any(|body| body.entity == reference.entity) {
                    bodies.push(reference.clone());
                }
            } else {
                profile.push(reference.clone());
            }
        }
        if profile.is_empty() {
            return Err(invalid(
                "extrudecut.profile_required",
                "EXTRUDECUT needs the closed planar profile in the selection as well as the \
                 target body",
            ));
        }
        if bodies.is_empty() {
            return Err(invalid(
                "extrudecut.target_required",
                "EXTRUDECUT needs one exact solid body in the selection as well as the profile",
            ));
        }
        if bodies.len() > 1 {
            return Err(invalid(
                "extrudecut.target_multiple",
                format!(
                    "EXTRUDECUT cuts one target body per run; {} distinct bodies are selected",
                    bodies.len()
                ),
            ));
        }
        Ok((profile, bodies))
    }
}
/// The validated profile and the word the success diagnostic uses for it.
pub(crate) struct ExtrudeProfile {
    pub(crate) curves: Vec<BrepCurve>,
    pub(crate) description: String,
}
/// Order `edges` into one closed traversal, reversing individual edges as needed.
///
/// Every endpoint must be used by exactly two edges (no branch, no open end) and
/// the walk must consume every edge. A zero-length edge, a gap or a branch is a
/// named `extrude.profile_not_closed` refusal.
pub(crate) fn close_chain(mut edges: Vec<Edge>) -> CadResult<Vec<Edge>> {
    const TOLERANCE: f64 = 1e-7;
    fn near(a: Point3, b: Point3) -> bool {
        (a.x - b.x).abs() <= TOLERANCE
            && (a.y - b.y).abs() <= TOLERANCE
            && (a.z - b.z).abs() <= TOLERANCE
    }
    if edges.is_empty() {
        return Err(invalid(
            "extrude.profile_not_closed",
            "no profile edge was selected",
        ));
    }
    if edges.iter().any(|edge| near(edge.start, edge.end)) {
        return Err(invalid(
            "extrude.profile_degenerate",
            "a zero-length profile edge cannot bound an area",
        ));
    }
    // Each endpoint must have exactly two incident edges.
    let mut endpoints: Vec<Point3> = Vec::with_capacity(edges.len() * 2);
    for edge in &edges {
        for point in [edge.start, edge.end] {
            if !endpoints.iter().any(|candidate| near(*candidate, point)) {
                endpoints.push(point);
            }
        }
    }
    for point in &endpoints {
        let degree = edges
            .iter()
            .filter(|edge| near(edge.start, *point) || near(edge.end, *point))
            .count();
        if degree != 2 {
            return Err(invalid(
                "extrude.profile_not_closed",
                format!(
                    "profile endpoint ({}, {}, {}) is used by {degree} edges; a closed profile \
                     needs exactly 2",
                    point.x, point.y, point.z
                ),
            ));
        }
    }
    // Walk the cycle from the first edge.
    let first = edges.remove(0);
    let start = first.start;
    let mut ordered = vec![first];
    let mut current = first.end;
    while !edges.is_empty() {
        let Some(index) = edges
            .iter()
            .position(|edge| near(edge.start, current) || near(edge.end, current))
        else {
            return Err(invalid(
                "extrude.profile_not_closed",
                "the selected edges do not form one closed chain",
            ));
        };
        let mut edge = edges.remove(index);
        if near(edge.end, current) {
            std::mem::swap(&mut edge.start, &mut edge.end);
        }
        current = edge.end;
        ordered.push(edge);
    }
    if !near(current, start) {
        return Err(invalid(
            "extrude.profile_not_closed",
            "the selected edges do not close back onto the first endpoint",
        ));
    }
    Ok(ordered)
}
/// The command's distance rule, mirroring the seam's bound.
pub(crate) fn validate_extrude_distance(value: f64) -> CadResult<f64> {
    if value.is_finite() && value != 0.0 && value.abs() <= MAX_EXTRUDE_DISTANCE {
        return Ok(value);
    }
    Err(invalid(
        "extrude.distance_invalid",
        format!(
            "the extrusion distance must be finite, non-zero and at most \
             {MAX_EXTRUDE_DISTANCE} in magnitude, got {value}"
        ),
    ))
}
/// The blind-cut depth rule: finite, strictly positive and within the seam bound.
pub(crate) fn validate_extrude_cut_depth(value: f64) -> CadResult<f64> {
    if value.is_finite() && value > 0.0 && value <= MAX_EXTRUDE_DISTANCE {
        return Ok(value);
    }
    Err(invalid(
        "extrudecut.depth_invalid",
        format!(
            "the blind cut depth must be finite, positive and at most \
             {MAX_EXTRUDE_DISTANCE}, got {value}"
        ),
    ))
}
/// A short locale-neutral name of a geometry family, for the refusal sentence.
pub(crate) fn geometry_name(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Line { .. } => "line",
        SemanticGeometry::Arc { .. } => "arc",
        SemanticGeometry::Ellipse { .. } => "ellipse",
        SemanticGeometry::Spline { .. } => "spline",
        SemanticGeometry::Circle { .. } => "circle",
        SemanticGeometry::Polyline { .. } => "polyline",
        SemanticGeometry::Point(_) => "point",
        SemanticGeometry::Mesh(_) => "mesh",
        SemanticGeometry::Body3d(_) => "body",
        SemanticGeometry::Insert { .. } => "insert",
        SemanticGeometry::Text { .. } => "text",
        _ => "unsupported geometry",
    }
}
/// A plan-level command refusal: `InvalidInput` carrying its stable code.
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
