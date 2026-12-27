#![allow(unused_imports, unused_macros)]
use super::*;

/// Wall thickness as a fraction of the box's smallest extent.
pub const SHELL_WALL_RATIO: f64 = 0.1;
/// The axis-aligned box extents read from a six-plane B-rep.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BoxExtents {
    pub(crate) min: Point3,
    pub(crate) max: Point3,
}
impl BoxExtents {
    pub(crate) fn min_component(self, axis: usize) -> f64 {
        match axis {
            0 => self.min.x,
            1 => self.min.y,
            _ => self.min.z,
        }
    }

    pub(crate) fn max_component(self, axis: usize) -> f64 {
        match axis {
            0 => self.max.x,
            1 => self.max.y,
            _ => self.max.z,
        }
    }
}
/// The box face the user removed, as a world axis and sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FaceAxis {
    pub(crate) axis: usize,
    pub(crate) positive: bool,
}
impl FaceAxis {
    pub(crate) fn label(self) -> &'static str {
        match (self.axis, self.positive) {
            (0, true) => "+X",
            (0, false) => "-X",
            (1, true) => "+Y",
            (1, false) => "-Y",
            (2, true) => "+Z",
            _ => "-Z",
        }
    }
}
/// Parse one canonical opening-face label (`+X`, `-X`, `+Y`, `-Y`, `+Z`, `-Z`).
///
/// The labels are the persisted `opening` values of a shell history row; the
/// default `+Z` opening is still accepted here (the writer simply omits the key
/// for it) so an archive that spells the default out rebuilds the same face.
pub(crate) fn parse_opening_label(label: &str) -> Option<FaceAxis> {
    match label {
        "+X" => Some(FaceAxis {
            axis: 0,
            positive: true,
        }),
        "-X" => Some(FaceAxis {
            axis: 0,
            positive: false,
        }),
        "+Y" => Some(FaceAxis {
            axis: 1,
            positive: true,
        }),
        "-Y" => Some(FaceAxis {
            axis: 1,
            positive: false,
        }),
        "+Z" => Some(FaceAxis {
            axis: 2,
            positive: true,
        }),
        "-Z" => Some(FaceAxis {
            axis: 2,
            positive: false,
        }),
        _ => None,
    }
}
/// The default opening when the user selects only the body: the top face.
pub(crate) const DEFAULT_OPENING: FaceAxis = FaceAxis {
    axis: 2,
    positive: true,
};
/// Read the box extents, or `None` when the B-rep is not one axis-aligned box.
pub(crate) fn axis_aligned_box(brep: &BrepData) -> Option<BoxExtents> {
    if brep.shells.len() != 1 || brep.face_count() != 6 || brep.placement.is_some() {
        return None;
    }
    let mut lows = [f64::INFINITY; 3];
    let mut highs = [f64::NEG_INFINITY; 3];
    let mut counts = [0usize; 3];
    for face in &brep.shells[0].faces {
        let BrepSurface::Plane { origin, normal, .. } = &face.surface else {
            return None;
        };
        let axis = axis_of(*normal)?;
        let value = component(*origin, axis);
        if !value.is_finite() {
            return None;
        }
        lows[axis] = lows[axis].min(value);
        highs[axis] = highs[axis].max(value);
        counts[axis] += 1;
    }
    if counts != [2, 2, 2] {
        return None;
    }
    let min = Point3 {
        x: lows[0],
        y: lows[1],
        z: lows[2],
    };
    let max = Point3 {
        x: highs[0],
        y: highs[1],
        z: highs[2],
    };
    if !(max.x > min.x && max.y > min.y && max.z > min.z) {
        return None;
    }
    Some(BoxExtents { min, max })
}
/// The world axis a unit plane normal names, or `None` when it is not axial.
pub(crate) fn axis_of(normal: Point3) -> Option<usize> {
    let values = [normal.x, normal.y, normal.z];
    if !values.iter().all(|value| value.is_finite()) {
        return None;
    }
    let axis = values
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).expect("finite"))?
        .0;
    let others = values
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != axis)
        .all(|(_, value)| value.abs() <= 1e-9);
    (others && (values[axis].abs() - 1.0).abs() <= 1e-9).then_some(axis)
}
pub(crate) fn component(point: Point3, axis: usize) -> f64 {
    match axis {
        0 => point.x,
        1 => point.y,
        _ => point.z,
    }
}
impl Application {
    /// `SHELL`: hollow the selected exact axis-aligned box.
    pub(crate) fn shell_selected_box(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        crate::app_utility::require_none_payload(command, "SHELL")?;
        let refs = session.selection.refs().to_vec();
        let target = crate::app_chamfer_edge::shell_target(self, command.document, &refs)?;
        let extents = axis_aligned_box(&target.brep).ok_or_else(|| {
            invalid(
                "shell.requires_axis_aligned_box",
                "SHELL currently supports one axis-aligned exact box (six planar faces); \
                 other exact solids are refused rather than approximated",
            )
        })?;
        let smallest = (extents.max.x - extents.min.x)
            .min(extents.max.y - extents.min.y)
            .min(extents.max.z - extents.min.z);
        let wall = smallest * SHELL_WALL_RATIO;
        if !(wall.is_finite() && wall > 0.0) {
            return Err(invalid(
                "shell.wall_invalid",
                format!("the computed wall {wall} is not a positive finite length"),
            ));
        }

        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "shell.kernel_busy: a solid boolean is running; wait for it to settle before \
                 shelling a body"
                    .into(),
            ));
        }

        // The opening face is the selected planar face, or the top face when a
        // whole-body selection is used. The cavity is inset by the wall on every
        // other axis and extends through the opening face, so that face is the
        // one left open while the remaining walls/bottom keep their thickness.
        let opening = opening_face(&refs, &target.entity)?.unwrap_or(DEFAULT_OPENING);
        let cutter = cavity_box(extents, wall, opening)?;
        let primitive = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::Primitive { spec: cutter },
            },
            &|| false,
        )?;
        let (cutter_brep, mut diagnostics) = match primitive.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => (brep, diagnostics),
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
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "shell.unexpected_mass: the modeler answered a box primitive with mass \
                     properties"
                        .into(),
                ))
            }
        };

        let boolean = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Subtract,
                    left: &target.brep,
                    right: &cutter_brep,
                },
            },
            &|| false,
        )?;
        let result = match boolean.outcome {
            SolidOutcome::Success(SolidProduct::Body {
                brep,
                diagnostics: extra,
            }) => {
                diagnostics.extend(extra);
                brep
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
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "shell.unexpected_mass: the modeler answered the subtract with mass \
                     properties"
                        .into(),
                ))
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
                    "shell.selection_changed",
                    format!(
                        "entity {} vanished before the shell could be committed",
                        target.entity.id.0
                    ),
                )
            })?;
            let id = before.id;
            let mut after = before.clone();
            after.geometry = SemanticGeometry::Body3d(Box::new(after_body));
            let transaction = crate::app_drawing::next_transaction_id();
            let change_set = {
                let mut staged = drawing.begin_drawing_transaction("shell", transaction)?;
                staged.update_entity(after)?;
                staged.commit()?
            };
            let stored = drawing.entity(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!("SHELL: entity {} vanished after commit", id.0))
            })?;
            (change_set, before, stored, id)
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "shell".into(),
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

        let opening_label = (opening != DEFAULT_OPENING).then_some(opening.label());
        crate::feature_history::record_shell(
            &mut session.feature_history,
            cad_domain::EntityId(id.0),
            wall,
            opening_label,
        );
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(id.0)),
            code: "shell.applied".into(),
            message: format!(
                "SHELL: hollowed the selected box with a {wall} wall (10% of the smallest \
                 extent) and removed its {} face",
                opening.label()
            ),
        });
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
