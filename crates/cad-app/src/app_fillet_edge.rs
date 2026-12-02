//! ADR-0036 P2.1c-2: `FILLETEDGE` — one constant-radius edge round on the
//! selected body.
//!
//! The kernel capability already existed (the pinned kernel records a round as
//! an exact cylinder plus a rational net, and `cad-kernel-solidcore/tests/fillet.rs`
//! measures it), so this module makes it reachable through the host's ordinary
//! one-pick capture **without** inventing an edge identity and without a second
//! tolerance. It is the round's mirror of [`crate::app_chamfer_edge`]:
//!
//! * the target is the **current selection**: exactly one directly addressable
//!   exact `AcDb3dSolid` body in model space. A face sub-element ref collapses to
//!   its owning body; a block-instance path is refused;
//! * the pick is a **seed point** — the `PickHit.point` the host resolved through
//!   the one pick funnel — and travels to the modeler as
//!   `SolidEdgeSelector::NearestToPoint`. The kernel owns edge selection (its own
//!   `max(1e-9, 1e-3 · bbox diagonal)` rule), so `cad-app` adds no tolerance;
//! * the radius is the session typed channel
//!   ([`ToolParameter::FilletRadius`]) read **at execute time**: a `0` (the 2D
//!   `FILLET` default, a sharp corner) is refused by name rather than rounded;
//! * a blend the kernel cannot build is `solid.fillet_failed`; a body whose lift
//!   needs surfaces this build cannot carry passes the kernel's reason through
//!   unchanged.
//!
//! The result replaces the selected row **in place**: same entity id, same
//! `AcDb3dSolid` type key, exactly one revision bump, exactly one undo entry, and
//! every refusal happens before the transaction (no revision, no history). This
//! is the same in-place edit shape as `CHAMFEREDGE`.
//!
//! # Evidence boundary
//!
//! `cad-app` links no kernel: the contracts here use a fake modeler, and the real
//! `solidcore` round is exercised by `cad-kernel-solidcore/tests/fillet.rs`.
//! Nothing here is GPU, pixel, carrier or performance evidence.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, SolidEdgeSelector, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
    MAX_FILLET_RADIUS,
};

impl Application {
    /// `FILLETEDGE`: round one edge of the selected exact solid in place.
    ///
    /// Everything that can refuse happens before the transaction, so a failed
    /// run bumps no revision and records no undo entry. The kernel is asked with
    /// the seed point and the radius; its answers (`solid.lift_requires_planar`,
    /// `solid.edge_not_found`, `solid.fillet_failed`, `solid.kernel_failed`)
    /// pass through unchanged.
    pub(crate) fn fillet_solid_edge(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (body, seed) = match &command.payload {
            CommandPayload::SolidEdgeSeed { body, seed } => (body.clone(), *seed),
            _ => {
                return Err(crate::app_chamfer_edge::invalid(
                    "filletedge.requires_payload",
                    "FILLETEDGE takes the host-built SolidEdgeSeed { body, seed } payload; \
                     it is started by its one-pick capture, never by a typed line",
                ))
            }
        };
        if !seed.x.is_finite() || !seed.y.is_finite() || !seed.z.is_finite() {
            return Err(crate::app_chamfer_edge::invalid(
                "filletedge.pick_missed",
                "the captured edge seed point must be finite",
            ));
        }

        // The selection/text payload is re-resolved here: the entity may have
        // been erased or replaced between the pick and Enter.
        let target = crate::app_chamfer_edge::fillet_edge_target(self, command.document, &[body])?;

        let radius = validate_fillet_radius(
            session
                .tool_parameter(ToolParameter::FilletRadius)
                .number()
                .unwrap_or(0.0),
        )?;

        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "filletedge.kernel_busy: a solid boolean is running; wait for it to settle \
                 before rounding an edge"
                    .into(),
            ));
        }

        let request = SolidRequest {
            stamp: TaskStamp::new(command.document, session.generation),
            operation: SolidOperation::Fillet {
                brep: &target.brep,
                selector: SolidEdgeSelector::NearestToPoint(seed),
                radius,
            },
        };
        let result = execute_solid(modeler.as_ref(), &request, &|| false)?;

        let (brep, kernel_diagnostics) = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => (brep, diagnostics),
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "filletedge.unexpected_mass: the modeler answered an edge fillet with mass \
                     properties"
                        .into(),
                ))
            }
            // The kernel owns every capability and selection answer; re-prefixing
            // it here would hide which refusal actually fired.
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
            crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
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
                crate::app_chamfer_edge::invalid(
                    "filletedge.selection_changed",
                    format!(
                        "entity {} vanished before the fillet could be committed",
                        target.entity.id.0
                    ),
                )
            })?;
            let id = before.id;
            let mut after = before.clone();
            // The id, object metadata (including the `AcDb3dSolid` type key),
            // layer, space and draw order stay exactly what they were; only the
            // geometry is replaced.
            after.geometry = SemanticGeometry::Body3d(Box::new(after_body));
            let transaction = crate::app_drawing::next_transaction_id();
            let change_set = {
                let mut staged = drawing.begin_drawing_transaction("fillet edge", transaction)?;
                staged.update_entity(after)?;
                staged.commit()?
            };
            let stored = drawing.entity(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!("FILLETEDGE: entity {} vanished after commit", id.0))
            })?;
            (change_set, before, stored, id)
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "fillet edge".into(),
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

        let mut diagnostics = kernel_diagnostics;
        // Names the radius and the seed, never *which* edge was rounded: the
        // seam returns only the product body.
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(id.0)),
            code: "filletedge.applied".into(),
            message: format!(
                "FILLETEDGE: rounded the edge nearest the seed ({}, {}, {}) with radius {radius}",
                seed.x, seed.y, seed.z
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

/// The seam's own valid radius rule, reused as the command's refusal.
///
/// `SolidRequest::validate` applies the same `(0, MAX_FILLET_RADIUS]` bound;
/// checking it here turns a malformed radius into the typed
/// `filletedge.radius_invalid` code instead of a generic seam error.
pub(crate) fn validate_fillet_radius(value: f64) -> CadResult<f64> {
    if value.is_finite() && value > 0.0 && value <= MAX_FILLET_RADIUS {
        return Ok(value);
    }
    Err(crate::app_chamfer_edge::invalid(
        "filletedge.radius_invalid",
        format!("the fillet radius must be finite and in (0, {MAX_FILLET_RADIUS}], got {value}"),
    ))
}
