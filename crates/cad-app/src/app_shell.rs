//! `SHELL`: hollow one selected exact **axis-aligned box** in place.
//!
//! The pinned `solidcore` seam reports `shell: false` (no generic offset-shell
//! operation), so this first slice deliberately does **not** invent one. It
//! composes the two exact operations the kernel does support:
//!
//! 1. a box primitive for the inner cavity, inset by the wall thickness on X/Y
//!    and extended through the top face; and
//! 2. an exact `Boolean::Subtract` of that cavity from the selected body.
//!
//! The result is a real exact `Body3d { Solid, Exact }` with an open top and a
//! uniform wall, replaced in place (one revision, one undo entry). It is not a
//! mesh approximation and not a shrunken display shell.
//!
//! # Scope and named refusals
//!
//! This slice supports **one axis-aligned box body** (six planar faces, two per
//! world axis, no placement). Every other exact solid — a cylinder, a rotated
//! box, a body with NURBS faces — is refused with `shell.requires_axis_aligned_box`
//! before any kernel work instead of being silently approximated. The wall is
//! 10% of the box's smallest extent; the top face is the removed face. A
//! user-typed thickness/face selection needs the PropertyManager field this
//! command does not have yet (the mechanical status strip only projects an
//! active tool's parameters), so those remain explicit limitations, not hidden
//! claims.

use super::*;
use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, PrimitiveSpec, SolidOperation, SolidOutcome, SolidProduct,
    SolidRequest,
};

/// Wall thickness as a fraction of the box's smallest extent.
pub const SHELL_WALL_RATIO: f64 = 0.1;

/// The axis-aligned box extents read from a six-plane B-rep.
#[derive(Debug, Clone, Copy, PartialEq)]
struct BoxExtents {
    min: Point3,
    max: Point3,
}

impl BoxExtents {
    fn min_component(self, axis: usize) -> f64 {
        match axis {
            0 => self.min.x,
            1 => self.min.y,
            _ => self.min.z,
        }
    }

    fn max_component(self, axis: usize) -> f64 {
        match axis {
            0 => self.max.x,
            1 => self.max.y,
            _ => self.max.z,
        }
    }
}

/// The box face the user removed, as a world axis and sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FaceAxis {
    axis: usize,
    positive: bool,
}

impl FaceAxis {
    fn label(self) -> &'static str {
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

/// The default opening when the user selects only the body: the top face.
const DEFAULT_OPENING: FaceAxis = FaceAxis {
    axis: 2,
    positive: true,
};

/// Read the box extents, or `None` when the B-rep is not one axis-aligned box.
fn axis_aligned_box(brep: &BrepData) -> Option<BoxExtents> {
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
fn axis_of(normal: Point3) -> Option<usize> {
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

fn component(point: Point3, axis: usize) -> f64 {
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

        crate::feature_history::record(
            &mut session.feature_history,
            cad_db::FeatureOperation::Shell,
            cad_domain::EntityId(id.0),
            Vec::new(),
            Some(wall),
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

/// The opening face named by a selected sub-element, if any.
///
/// A face click arrives as a `sub_element` ref. The display mesh records which
/// source face every triangle came from, so the selected face's centroid is
/// compared with the box centre: the axis with the largest normalised offset is
/// the face, and its sign is the side. Winding is deliberately not used — the
/// centroid is independent of triangle orientation. Multiple selected faces are
/// refused rather than guessing one.
fn opening_face(refs: &[SelectionRef], entity: &DbEntity) -> CadResult<Option<FaceAxis>> {
    let mut selected: Vec<cad_domain::SubElementId> = Vec::new();
    for reference in refs {
        if reference.entity != entity.id {
            continue;
        }
        if let Some(sub) = reference.sub_element.clone() {
            if !selected.contains(&sub) {
                selected.push(sub);
            }
        }
    }
    let Some(face) = selected.first().cloned() else {
        return Ok(None);
    };
    if selected.len() > 1 {
        return Err(invalid(
            "shell.opening_multiple",
            format!(
                "SHELL removes one face at a time; {} faces are selected",
                selected.len()
            ),
        ));
    }
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            "shell.opening_face_unknown",
            "the selected sub-element does not belong to a body",
        ));
    };
    let mesh = &body.display.mesh;
    let mut count = 0usize;
    let mut sum = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for (index, triangle) in mesh.triangles.iter().enumerate() {
        if mesh
            .face_sources
            .get(index)
            .and_then(|source| source.as_ref())
            != Some(&face)
        {
            continue;
        }
        let a = mesh.vertices[triangle[0] as usize];
        let b = mesh.vertices[triangle[1] as usize];
        let c = mesh.vertices[triangle[2] as usize];
        sum.x += (a.x + b.x + c.x) / 3.0;
        sum.y += (a.y + b.y + c.y) / 3.0;
        sum.z += (a.z + b.z + c.z) / 3.0;
        count += 1;
    }
    if count == 0 {
        return Err(invalid(
            "shell.opening_face_unknown",
            "the selected sub-element has no display triangles for a face",
        ));
    }
    let centroid = Point3 {
        x: sum.x / count as f64,
        y: sum.y / count as f64,
        z: sum.z / count as f64,
    };
    let extents = axis_aligned_box(
        body.exact_brep()
            .ok_or_else(|| invalid("shell.not_exact", "the selected body has no exact B-rep"))?,
    )
    .ok_or_else(|| {
        invalid(
            "shell.requires_axis_aligned_box",
            "SHELL currently supports one axis-aligned exact box",
        )
    })?;
    let centre = Point3 {
        x: (extents.min.x + extents.max.x) * 0.5,
        y: (extents.min.y + extents.max.y) * 0.5,
        z: (extents.min.z + extents.max.z) * 0.5,
    };
    let half = [
        (extents.max.x - extents.min.x) * 0.5,
        (extents.max.y - extents.min.y) * 0.5,
        (extents.max.z - extents.min.z) * 0.5,
    ];
    let offsets = [
        centroid.x - centre.x,
        centroid.y - centre.y,
        centroid.z - centre.z,
    ];
    let axis = (0..3)
        .max_by(|a, b| {
            (offsets[*a].abs() / half[*a])
                .partial_cmp(&(offsets[*b].abs() / half[*b]))
                .expect("finite box extents")
        })
        .expect("three axes");
    if offsets[axis].abs() / half[axis] < 0.5 {
        return Err(invalid(
            "shell.opening_face_unknown",
            "the selected face is not one of the box's boundary faces",
        ));
    }
    Ok(Some(FaceAxis {
        axis,
        positive: offsets[axis] >= 0.0,
    }))
}

/// Build the cavity box for one opening face.
fn cavity_box(extents: BoxExtents, wall: f64, opening: FaceAxis) -> CadResult<PrimitiveSpec> {
    let mut low = [
        extents.min.x + wall,
        extents.min.y + wall,
        extents.min.z + wall,
    ];
    let mut high = [
        extents.max.x - wall,
        extents.max.y - wall,
        extents.max.z - wall,
    ];
    let axis = opening.axis;
    let extent = if axis == 0 {
        extents.max.x - extents.min.x
    } else if axis == 1 {
        extents.max.y - extents.min.y
    } else {
        extents.max.z - extents.min.z
    };
    if extent <= 2.0 * wall {
        return Err(invalid(
            "shell.wall_too_large",
            format!("a {wall} wall does not fit an extent of {extent}"),
        ));
    }
    if opening.positive {
        high[axis] = extents.max_component(axis) + wall;
    } else {
        low[axis] = extents.min_component(axis) - wall;
    }
    Ok(PrimitiveSpec::Box {
        origin: Point3 {
            x: low[0],
            y: low[1],
            z: low[2],
        },
        length: high[0] - low[0],
        width: high[1] - low[1],
        height: high[2] - low[2],
    })
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Rebuild one shell operation over an in-memory exact body.
///
/// This is the kernel half of `feature_rebuild`: it reuses exactly the same
/// box/cavity/subtract sequence as [`Application::shell_selected_box`], with the
/// default top opening (the applied-history row does not store the picked face).
/// A non-box body is refused by name instead of approximated.
pub(crate) fn rebuild_shell_brep(
    modeler: &dyn cad_kernel_adapter::SolidModeler,
    stamp: TaskStamp,
    brep: &BrepData,
    wall: f64,
) -> CadResult<BrepData> {
    if !(wall.is_finite() && wall > 0.0) {
        return Err(invalid(
            "shell.wall_invalid",
            format!("the shell wall {wall} is not a positive finite length"),
        ));
    }
    let extents = axis_aligned_box(brep).ok_or_else(|| {
        invalid(
            "shell.requires_axis_aligned_box",
            "SHELL rebuild supports one axis-aligned exact box (six planar faces)",
        )
    })?;
    let cutter = cavity_box(extents, wall, DEFAULT_OPENING)?;
    let primitive = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Primitive { spec: cutter },
        },
        &|| false,
    )?;
    let cutter_brep = match primitive.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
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
                "shell.unexpected_mass: the modeler answered a cavity with mass properties".into(),
            ))
        }
    };
    let boolean = execute_solid(
        modeler,
        &SolidRequest {
            stamp,
            operation: SolidOperation::Boolean {
                op: BooleanOp::Subtract,
                left: brep,
                right: &cutter_brep,
            },
        },
        &|| false,
    )?;
    match boolean.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, .. }) => Ok(brep),
        SolidOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        SolidOutcome::Failed { diagnostics } => Err(CadError::Unsupported(format!(
            "solid.kernel_failed: {}",
            crate::app_drawing::solids::kernel_failure_message(&diagnostics)
        ))),
        SolidOutcome::Success(SolidProduct::Mass(_)) => Err(CadError::Invariant(
            "shell.unexpected_mass: the modeler answered the subtract with mass properties".into(),
        )),
    }
}
