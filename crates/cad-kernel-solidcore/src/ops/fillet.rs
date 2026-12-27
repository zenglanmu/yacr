//! Fillet: one edge rounded with a constant-radius circular blend.
//!
//! P2.1c-2 is the smallest honest round, mirroring the straight chamfer: a
//! **constant radius** on a **straight** edge. The pinned kernel builds the
//! blend and records it as an exact `Surface::Cylinder` plus a rational
//! `Face.nurbs` net (ADR-0036 §13, `tests/fillet.rs`), so the result lifts,
//! measures and booleans through the NURBS-bearing path (its cylinder face is
//! carried with its exact form and pcurves).
//!
//! The seam carries no kernel edge id, so [`SolidEdgeSelector::NearestToPoint`]
//! resolves against the lifted record with the **shared** chamfer pick rule
//! (`ops::chamfer::nearest_edge`): only a shared `Line` edge is pickable, a seam
//! is skipped, and the distance floor is `max(1e-9, 1e-3 · bbox diagonal)`.
//! Anything farther is `solid.edge_not_found`. Ties break on record index, so a
//! repeated request on the same body always picks the same edge.
//!
//! # Refusals
//!
//! A round the kernel cannot build (too large for its faces, a blend it refuses,
//! a size with no effect) is `Unsupported` with [`crate::FILLET_FAILED`]: this
//! build cannot build the requested fillet exactly, and an `Unsupported` outcome
//! can never be mistaken for a body. Kernel-integrity failures stay `Failed`,
//! and cancellation is [`cad_domain::CadError::Cancelled`] with no product.
//!
//! A **planar** body is the measured range; a curved body's straight edge is
//! carried by the same lift when the modeler declares `nurbs` (the pinned kernel
//! writes both). A curved *rim* is still `solid.edge_not_found`, because the
//! reconstructed seam is not pickable and a curved edge has no exact distance in
//! this selector — never a guessed edge.

use cad_domain::{BrepData, CadError, CadResult};
use cad_kernel_adapter::{SolidEdgeSelector, SolidOperationFamily, SolidOutcome};
use solidcore_ops::{blend_ordered, Blend, BlendOptions, Body, Corners};

use super::chamfer::nearest_edge;
use super::{
    bbox_diagonal, body_outcome, keep_record, lift, unlift, watched, PICK_FLOOR, PICK_RELATIVE,
};
use crate::error::{self, LiftRefusal};
use crate::{EDGE_NOT_FOUND, EMPTY_RESULT, LIFT_UNSUPPORTED};

const FAMILY: SolidOperationFamily = SolidOperationFamily::Fillet;

/// Round the selected edge of `brep` by `radius`.
pub(crate) fn fillet(
    brep: &BrepData,
    selector: SolidEdgeSelector,
    radius: f64,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> CadResult<SolidOutcome> {
    let record = match lift(brep) {
        Ok(record) => record,
        Err(refusal) => return Ok(error::unsupported(refusal, FAMILY)),
    };
    let (body, order) = match Body::from_record(&record, false) {
        Ok(body) => body,
        Err(error) => return error::from_ops(error, FAMILY),
    };

    let at = selector.point();
    let tolerance = (PICK_RELATIVE * bbox_diagonal(&record)).max(PICK_FLOOR);
    let Some((edge, found)) = nearest_edge(&record, at) else {
        return Ok(not_found(
            "the lifted body has no pickable straight edge near that point (a seam, which only \
             closes the record, and a non-Line edge are not pickable)",
        ));
    };
    if !found.is_finite() || found > tolerance {
        return Ok(not_found(format!(
            "no edge lies within {tolerance} of the selector point ({}, {}, {}); \
             the nearest is {found} away",
            at.x, at.y, at.z
        )));
    }

    // Last chance to drop the work before the kernel starts.
    if cancelled() {
        return Err(CadError::Cancelled);
    }
    let result = watched(cancelled, || {
        blend_ordered(
            &body,
            &order,
            Blend::Round,
            &[edge],
            &[radius],
            &[],
            Corners::Filled,
            BlendOptions::default(),
        )
    });

    // A result that arrived after cancellation is dropped: it is not a product.
    if cancelled() {
        return Err(CadError::Cancelled);
    }
    match result {
        Ok(_) => finish(&body),
        Err(error) => error::from_fillet(error),
    }
}

/// Read the rounded body back into the neutral model, refusing anything a later
/// lift could not consume.
fn finish(body: &Body) -> CadResult<SolidOutcome> {
    // A `to_record` failure is a kernel-integrity failure, so it takes the
    // generic `from_ops` mapping (`Failed`/`solid.kernel_failed`), not the
    // fillet-specific geometric refusal.
    let record = match body.to_record() {
        Ok((record, _order)) => record,
        Err(error) => return error::from_ops(error, FAMILY),
    };
    let mut brep = match unlift(&record) {
        Ok(brep) => brep,
        Err(refusal) => return Ok(error::unsupported(refusal, FAMILY)),
    };
    keep_record(&mut brep, &record);
    if brep.face_count() == 0 {
        return Ok(error::failed(EMPTY_RESULT, "the fillet produced no face"));
    }
    if brep.shells.len() != 1 {
        return Ok(error::unsupported(
            LiftRefusal::new(
                LIFT_UNSUPPORTED,
                format!(
                    "the fillet produced {} shells; this seam hands out exactly one closed \
                     shell, and a second one would only be refused by its next lift",
                    brep.shells.len()
                ),
            ),
            FAMILY,
        ));
    }
    Ok(body_outcome(brep))
}

/// An `Unsupported` outcome with the stable "no edge picked" code.
fn not_found(detail: impl Into<String>) -> SolidOutcome {
    error::unsupported(LiftRefusal::new(EDGE_NOT_FOUND, detail), FAMILY)
}
