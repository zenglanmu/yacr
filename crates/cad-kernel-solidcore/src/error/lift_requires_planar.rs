#![allow(unused_imports, unused_macros)]
use super::*;

/// A boundary curve (or a surface) is a family this build cannot write into a
/// kernel record — neither a `Line`, a full `Circle` nor a circular `Arc`, or an
/// `Unsupported` surface kind.
///
/// Since P2.1b part 2 a **curved surface** is no longer this code: a labelled
/// cylinder, cone, sphere or torus is written with its exact NURBS form and its
/// pcurves, so a boolean or mass-properties request on a curved body is answered.
/// What remains here is a *curve* family (a spline or ellipse boundary) or an
/// explicitly unsupported surface. Structural problems use
/// [`LIFT_UNSUPPORTED`] or [`PLACEMENT_NOT_SUPPORTED`].
pub const LIFT_REQUIRES_PLANAR: &str = "solid.lift_requires_planar";
/// A conversion refused for a structural reason.
///
/// `record → BrepData`: an unsupported surface or curve family, a void region, a
/// `wire`/`vertex` shell, a vertex loop (except the degenerate apex a full cone
/// needs), a trimmed face, a torus whose tube starts off its equator or is not a
/// ring, an arc whose endpoints do not lie on its circle or whose interval
/// disagrees with them, a face shell with embedded wire edges. `BrepData →
/// record`: more than one shell, an empty loop, coincident endpoints, a bad
/// tolerance, an arc whose geometry is not a proper sub-span of its circle, a
/// record that fails validation or its geometry/consistency checks.
///
/// Used by **both** directions: the detail says which, the code says "not a
/// kernel limitation". A multi-shell body is *accepted* by `record → BrepData`
/// (a disjoint `UNION` is legitimate) and refused by `BrepData → record`, so a
/// body can exist whose next lift is refused — mass properties therefore see
/// `Unsupported` for something a boolean successfully produced.
pub const LIFT_UNSUPPORTED: &str = "solid.lift_unsupported";
/// A curved face's boundary has no **exact** pcurve in its surface parameters,
/// so the face cannot be trimmed by the kernel.
///
/// `BrepData → record` only: the pcurves of a non-planar face come from
/// `solidcore_ops::pcurve::pcurves_within`, which has exact closed forms only and
/// fits nothing. A miss is refused by name here rather than approximated (a fitted
/// trim would report a wrong area/centroid while the volume still agreed) and it
/// is never replaced by a plane assumption.
pub const PCURVE_NOT_EXACT: &str = "solid.pcurve_not_exact";
/// A placement or plane frame cannot be baked (a mirror, a non-positive or
/// non-finite scale, a singular or sheared matrix, a degenerate frame), so the
/// request is refused instead of moving the geometry in a way the neutral model
/// cannot represent.
pub const PLACEMENT_NOT_SUPPORTED: &str = "solid.placement_not_supported";
/// The requested transform is not a similarity (non-uniform scale, shear), so it
/// cannot be folded into [`cad_domain::BrepPlacement`] and is not baked
/// approximately (ADR-0036 D4).
pub const NONUNIFORM_TRANSFORM: &str = "solid.nonuniform_transform";
/// The kernel refused the chamfer itself: a size too large for its faces, no
/// room, an edge it cannot blend, a size with no effect, or an argument it
/// rejected. Reported as `Unsupported` (never as a plausible body): this build
/// cannot build the requested chamfer exactly.
pub const CHAMFER_FAILED: &str = "solid.chamfer_failed";
/// The kernel refused the fillet itself: a radius too large for its faces, no
/// room, an edge it cannot blend, a size with no effect, or an argument it
/// rejected. Reported as `Unsupported` (never as a plausible body): this build
/// cannot build the requested round exactly.
pub const FILLET_FAILED: &str = "solid.fillet_failed";
/// No edge of the lifted body lies within the selector's resolution tolerance of
/// the point (`max(1e-9, 1e-3 · bounding-box diagonal)`), so nothing was picked.
///
/// Reported as `Unsupported` rather than chamfering the nearest edge anyway: a
/// fuzzy pick would cut geometry the caller did not name.
pub const EDGE_NOT_FOUND: &str = "solid.edge_not_found";
/// No **trimmed** face of the lifted body lies within the selector's resolution
/// tolerance of the point (`max(1e-9, 1e-3 · bounding-box diagonal)`), so
/// nothing was picked.
///
/// A point that is on a face's *surface* but outside its trim is not on that
/// face, so this is also the answer when the pick falls in a hole or beside a
/// neighbouring face.
pub const FACE_NOT_FOUND: &str = "solid.face_not_found";
/// The kernel refused the one-face move itself: no room inside the body, a
/// collapsing offset, folds or no effect. Reported as `Unsupported` (never as a
/// plausible body): this build cannot move that face by that distance exactly.
pub const OFFSET_FACE_FAILED: &str = "solid.offset_face_failed";
/// The kernel refused the requested profile extrusion: an open or self-crossing
/// profile, a loop it cannot close, a cap it cannot build. Reported as
/// `Unsupported` (never as an approximate body).
pub const EXTRUDE_PROFILE_FAILED: &str = "solid.extrude_profile_failed";
pub const REVOLVE_PROFILE_FAILED: &str = "solid.revolve_profile_failed";
/// The kernel ran but produced no usable product: a non-closed solid, a refused
/// input, a non-finite mass property. Never a success, never an empty body.
pub const KERNEL_FAILED: &str = "solid.kernel_failed";
/// A boolean produced the empty set. Reported as `Failed` with this code: an
/// empty result is a legitimate answer to a geometric question, but it is not a
/// body, and returning one would be a fake success.
pub const EMPTY_RESULT: &str = "solid.empty_result";
/// The kernel is unsure whether a region is material, and the answer depends on
/// it (mass properties). Reported as `Failed`: the call ran and could not
/// decide, which is not a missing capability.
pub const UNSURE_REGION: &str = "solid.unsure_region";
/// The session caught a panic inside the kernel during this call. Reported as
/// `Failed` with a generic message: the panic's own text is not forwarded.
pub const KERNEL_PANIC: &str = "solid.kernel_panic";
/// Why a conversion refused, kept as data so callers act on the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LiftRefusal {
    /// One of the stable codes above.
    pub code: &'static str,
    /// Human-facing detail (diagnostics only, never parsed).
    pub detail: String,
}
impl LiftRefusal {
    /// A boundary curve or surface kind this build does not write (the only
    /// [`LIFT_REQUIRES_PLANAR`] sites).
    pub(crate) fn non_planar(detail: impl Into<String>) -> Self {
        LiftRefusal {
            code: LIFT_REQUIRES_PLANAR,
            detail: detail.into(),
        }
    }

    /// A structural conversion refusal (see [`LIFT_UNSUPPORTED`]).
    pub(crate) fn unsupported(detail: impl Into<String>) -> Self {
        LiftRefusal {
            code: LIFT_UNSUPPORTED,
            detail: detail.into(),
        }
    }

    /// A placement/frame refusal (see [`PLACEMENT_NOT_SUPPORTED`]).
    pub(crate) fn placement(detail: impl Into<String>) -> Self {
        LiftRefusal {
            code: PLACEMENT_NOT_SUPPORTED,
            detail: detail.into(),
        }
    }

    /// A refusal with an explicit stable code.
    pub(crate) fn new(code: &'static str, detail: impl Into<String>) -> Self {
        LiftRefusal {
            code,
            detail: detail.into(),
        }
    }
}
/// Turn a refusal into the seam's structured `Unsupported` outcome.
pub(crate) fn unsupported(refusal: LiftRefusal, operation: SolidOperationFamily) -> SolidOutcome {
    SolidOutcome::Unsupported {
        reason: SolidUnsupportedReason {
            code: refusal.code,
            operation,
            detail: refusal.detail,
        },
    }
}
/// A `Failed` outcome carrying one diagnostic with a stable code.
pub(crate) fn failed(code: &'static str, message: impl Into<String>) -> SolidOutcome {
    SolidOutcome::Failed {
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.to_string(),
            message: message.into(),
        }],
    }
}
/// Map an upstream operation error onto the seam contract.
///
/// Returns `Err(CadError::Cancelled)` for a cancelled call (there is no
/// `aborted` outcome: a cancelled request has no product) and
/// `Ok(SolidOutcome::…)` otherwise, so the caller can keep one code path.
pub(crate) fn from_ops(error: Error, operation: SolidOperationFamily) -> CadResult<SolidOutcome> {
    match error {
        Error::Cancelled => Err(CadError::Cancelled),
        // The kernel ran and cannot build this exactly: a capability refusal.
        // `Unported` is the upstream marker for a routine that the port has not
        // carried yet, which is the same statement from the caller's side.
        Error::Unsupported(what) | Error::Unported(what) => Ok(unsupported(
            LiftRefusal {
                code: codes::SOLID_UNSUPPORTED,
                detail: format!("solidcore does not build this yet: {what}"),
            },
            operation,
        )),
        // The call ran and could not decide: a wrong *diagnosis* as Unsupported.
        Error::UnsureRegion { region } => Ok(failed(
            UNSURE_REGION,
            format!("the kernel is unsure whether region {region} is material"),
        )),
        // A boolean that produced nothing: an answer, not a body.
        Error::Empty => Ok(failed(EMPTY_RESULT, "the boolean result is empty")),
        // The session's panic guard: the payload can quote kernel internals, so
        // only the stable fact is reported.
        Error::Internal(_) => Ok(failed(
            KERNEL_PANIC,
            "the kernel panicked during this call; the session replaced it, please retry",
        )),
        other => Ok(failed(KERNEL_FAILED, other.to_string())),
    }
}
/// Map an upstream profile-extrusion error onto the seam contract.
///
/// A **geometric** refusal (a profile the kernel cannot close, an argument it
/// rejects, a degenerate or non-solid result) is `Unsupported` with
/// [`EXTRUDE_PROFILE_FAILED`]; cancellation has no product, and a kernel-panic
/// or status failure stays `Failed`.
pub(crate) fn from_extrude_profile(error: Error) -> CadResult<SolidOutcome> {
    match error {
        Error::Cancelled => Err(CadError::Cancelled),
        Error::Internal(_) => Ok(failed(
            KERNEL_PANIC,
            "the kernel panicked during this call; the session replaced it, please retry",
        )),
        Error::Unsupported(what) | Error::Unported(what) => Ok(unsupported(
            LiftRefusal {
                code: codes::SOLID_UNSUPPORTED,
                detail: format!("solidcore does not build this yet: {what}"),
            },
            SolidOperationFamily::ExtrudeProfile,
        )),
        Error::UnsureRegion { region } => Ok(failed(
            UNSURE_REGION,
            format!("the kernel is unsure whether region {region} is material"),
        )),
        // The kernel's own status is a refusal of this profile/parameter set too:
        // since upstream #18402 (the `sweep_statuses_pass_on` retirement) the
        // sweeps propagate the status they used to drop, and a profile the direct
        // linear sweep cannot close and cap arrives as `Status(1001)` instead of
        // the drafted path's `Argument`. The extrusion takes nothing but the
        // profile, direction and distance, so a status is read the same way the
        // chamfer and face-offset families read one: the request cannot be built
        // exactly, `Unsupported` with the ADR-0036 code — never a plausible body.
        error if error.is_generic_kernel_failure() => Ok(unsupported(
            LiftRefusal {
                code: EXTRUDE_PROFILE_FAILED,
                detail: format!("the profile cannot be extruded exactly: {error}"),
            },
            SolidOperationFamily::ExtrudeProfile,
        )),
        error @ (Error::Profile(_)
        | Error::Argument
        | Error::NotSolid
        | Error::NotExact
        | Error::Degenerate
        | Error::Empty) => Ok(unsupported(
            LiftRefusal {
                code: EXTRUDE_PROFILE_FAILED,
                detail: format!("the profile cannot be extruded exactly: {error}"),
            },
            SolidOperationFamily::ExtrudeProfile,
        )),
        other => Ok(failed(KERNEL_FAILED, other.to_string())),
    }
}
pub(crate) fn from_revolve_profile(error: Error) -> CadResult<SolidOutcome> {
    match error {
        Error::Cancelled => Err(CadError::Cancelled),
        Error::Internal(_) => Ok(failed(
            KERNEL_PANIC,
            "the kernel panicked during this call; the session replaced it, please retry",
        )),
        Error::Unsupported(what) | Error::Unported(what) => Ok(unsupported(
            LiftRefusal {
                code: codes::SOLID_UNSUPPORTED,
                detail: format!("solidcore does not build this yet: {what}"),
            },
            SolidOperationFamily::RevolveProfile,
        )),
        Error::UnsureRegion { region } => Ok(failed(
            UNSURE_REGION,
            format!("the kernel is unsure whether region {region} is material"),
        )),
        error if error.is_generic_kernel_failure() => Ok(unsupported(
            LiftRefusal {
                code: REVOLVE_PROFILE_FAILED,
                detail: format!("the profile cannot be revolved exactly: {error}"),
            },
            SolidOperationFamily::RevolveProfile,
        )),
        error @ (Error::Profile(_)
        | Error::Argument
        | Error::NotSolid
        | Error::NotExact
        | Error::Degenerate
        | Error::Empty) => Ok(unsupported(
            LiftRefusal {
                code: REVOLVE_PROFILE_FAILED,
                detail: format!("the profile cannot be revolved exactly: {error}"),
            },
            SolidOperationFamily::RevolveProfile,
        )),
        other => Ok(failed(KERNEL_FAILED, other.to_string())),
    }
}
/// Map an upstream one-face-offset error onto the seam contract.
///
/// Same split as [`from_chamfer`]: a **geometric** refusal (no room, walls that
/// touch, folds, no effect, a certified offset past tolerance, a degenerate
/// normal) is `Unsupported` with [`OFFSET_FACE_FAILED`], because this build
/// cannot move the face exactly; a kernel-integrity failure stays `Failed` with
/// [`KERNEL_FAILED`] and is never reported as a missing capability.
pub(crate) fn from_offset_face(error: Error) -> CadResult<SolidOutcome> {
    match error {
        Error::Cancelled => Err(CadError::Cancelled),
        Error::Internal(_) => Ok(failed(
            KERNEL_PANIC,
            "the kernel panicked during this call; the session replaced it, please retry",
        )),
        Error::Empty => Ok(failed(EMPTY_RESULT, "the face offset produced no body")),
        Error::UnsureRegion { region } => Ok(failed(
            UNSURE_REGION,
            format!("the kernel is unsure whether region {region} is material"),
        )),
        Error::Unsupported(what) | Error::Unported(what) => Ok(unsupported(
            LiftRefusal {
                code: codes::SOLID_UNSUPPORTED,
                detail: format!("solidcore does not build this yet: {what}"),
            },
            SolidOperationFamily::OffsetFace,
        )),
        // Geometric refusals of this face move.
        error @ (Error::NoRoom
        | Error::WallsTouch
        | Error::NoEffect
        | Error::WallFolds { .. }
        | Error::OffsetRefused { .. }
        | Error::OffsetPastTolerance { .. }
        | Error::NotExact
        | Error::Degenerate) => Ok(unsupported(
            LiftRefusal {
                code: OFFSET_FACE_FAILED,
                detail: error.to_string(),
            },
            SolidOperationFamily::OffsetFace,
        )),
        other => Ok(failed(KERNEL_FAILED, other.to_string())),
    }
}
/// Map an upstream chamfer error onto the seam contract.
///
/// A chamfer is an *edit*, so its refusals fall into two very different classes:
///
/// | upstream | seam | why |
/// |---|---|---|
/// | `Error::Cancelled` | `Err(CadError::Cancelled)` | no product |
/// | `Error::Internal(_)` | `Ok(Failed)` with [`KERNEL_PANIC`], generic text | caught kernel panic |
/// | `Error::Empty` | `Ok(Failed)` with [`EMPTY_RESULT`] | a chamfer that produced nothing |
/// | `Error::UnsureRegion` | `Ok(Failed)` with [`UNSURE_REGION`] | ran, could not decide |
/// | `Error::Unsupported` / `Unported` | `Ok(Unsupported)` with [`codes::SOLID_UNSUPPORTED`] | not ported/built |
/// | `NoRoom`, `TooLarge`, `NoEffect`, `Refused`, `Status`, blend refusals | `Ok(Unsupported)` with [`CHAMFER_FAILED`] | the kernel refused this geometric edit |
/// | `Record`, `NotSolid`, `NotSolidBecause`, `NotExact`, `Degenerate`, `Argument` | `Ok(Failed)` with [`KERNEL_FAILED`] | the kernel could not vouch for the body/record it ran on |
///
/// The distinction matters: `Unsupported` says "this build cannot build it",
/// while `Failed` says "the kernel ran and produced no trustworthy product" —
/// never an empty success. The non-exhaustive `Error::NotSolidBecause` variant
/// cannot be named outside `solidcore-ops`, so it lands in the `Failed`
/// catch-all along with `Exception`, `Invariant`, `Reentered` and refusals of
/// operations a chamfer never runs.
pub(crate) fn from_chamfer(error: Error) -> CadResult<SolidOutcome> {
    match error {
        Error::Cancelled => Err(CadError::Cancelled),
        Error::Internal(_) => Ok(failed(
            KERNEL_PANIC,
            "the kernel panicked during this call; the session replaced it, please retry",
        )),
        Error::Empty => Ok(failed(EMPTY_RESULT, "the chamfer result is empty")),
        Error::UnsureRegion { region } => Ok(failed(
            UNSURE_REGION,
            format!("the kernel is unsure whether region {region} is material"),
        )),
        Error::Unsupported(what) | Error::Unported(what) => Ok(unsupported(
            LiftRefusal {
                code: codes::SOLID_UNSUPPORTED,
                detail: format!("solidcore does not build this yet: {what}"),
            },
            SolidOperationFamily::Chamfer,
        )),
        // Geometric refusals of this chamfer: no room, too large, no effect, an
        // argument the kernel rejects, a status it reports as a refusal, or a
        // blend refusal (the chamfer is a blend at the kernel's level).
        error @ (Error::NoRoom
        | Error::TooLarge { .. }
        | Error::NoEffect
        | Error::Refused { .. }
        | Error::ChamferAngleTooLarge { .. }
        | Error::EdgeNotBlendable { .. }
        | Error::ContinuesInto { .. }
        | Error::RoundTooSmall { .. }
        | Error::SetbackTooShort { .. }
        | Error::SetbackTooLong { .. }
        | Error::CornerRefused { .. }
        | Error::CornerUnsupported { .. }
        | Error::RoundsCross { .. }
        | Error::BlendFailed { .. }
        | Error::BlendNotCertified { .. }) => chamfer_refusal(error),
        error if error.is_generic_kernel_failure() => chamfer_refusal(error),
        // Kernel-integrity failures: the kernel ran on a record/body it cannot
        // vouch for, or produced a result it cannot certify. These are `Failed`,
        // exactly as the boolean path reports them.
        error @ (Error::Record(_)
        | Error::NotSolid
        | Error::NotExact
        | Error::Degenerate
        | Error::Argument) => Ok(failed(
            KERNEL_FAILED,
            format!("solidcore failed the chamfer: {error}"),
        )),
        // Anything not named above is a kernel failure, never a capability
        // claim. That includes `Error::NotSolidBecause`, which is a
        // `#[non_exhaustive]` tuple variant and cannot be named from this crate,
        // plus `Exception`/`Invariant`/`Reentered` and refusals of operations a
        // chamfer never runs.
        other => Ok(failed(
            KERNEL_FAILED,
            format!("solidcore failed the chamfer: {other}"),
        )),
    }
}
/// The chamfer-specific `Unsupported`: this build cannot build the request
/// exactly, and an `Unsupported` outcome can never be mistaken for a body.
pub(crate) fn chamfer_refusal(error: Error) -> CadResult<SolidOutcome> {
    Ok(unsupported(
        LiftRefusal {
            code: CHAMFER_FAILED,
            detail: format!("solidcore refused the chamfer: {error}"),
        },
        SolidOperationFamily::Chamfer,
    ))
}
/// Map an upstream round-fillet error onto the seam contract.
///
/// Same split as [`from_chamfer`] — a fillet **is** a blend at the kernel's
/// level: a **geometric** refusal (no room, too large, no effect, a status the
/// kernel reports as a refusal, or any blend refusal) is `Unsupported` with
/// [`FILLET_FAILED`], while a kernel-integrity failure (`Record`, `NotSolid`,
/// `NotExact`, `Degenerate`, `Argument`) stays `Failed` with [`KERNEL_FAILED`].
/// A kernel failure must never be reported as a missing capability.
pub(crate) fn from_fillet(error: Error) -> CadResult<SolidOutcome> {
    match error {
        Error::Cancelled => Err(CadError::Cancelled),
        Error::Internal(_) => Ok(failed(
            KERNEL_PANIC,
            "the kernel panicked during this call; the session replaced it, please retry",
        )),
        Error::Empty => Ok(failed(EMPTY_RESULT, "the fillet result is empty")),
        Error::UnsureRegion { region } => Ok(failed(
            UNSURE_REGION,
            format!("the kernel is unsure whether region {region} is material"),
        )),
        Error::Unsupported(what) | Error::Unported(what) => Ok(unsupported(
            LiftRefusal {
                code: codes::SOLID_UNSUPPORTED,
                detail: format!("solidcore does not build this yet: {what}"),
            },
            SolidOperationFamily::Fillet,
        )),
        // Geometric refusals of this round.
        error @ (Error::NoRoom
        | Error::TooLarge { .. }
        | Error::NoEffect
        | Error::Refused { .. }
        | Error::ChamferAngleTooLarge { .. }
        | Error::EdgeNotBlendable { .. }
        | Error::ContinuesInto { .. }
        | Error::RoundTooSmall { .. }
        | Error::SetbackTooShort { .. }
        | Error::SetbackTooLong { .. }
        | Error::CornerRefused { .. }
        | Error::CornerUnsupported { .. }
        | Error::RoundsCross { .. }
        | Error::BlendFailed { .. }
        | Error::BlendNotCertified { .. }) => fillet_refusal(error),
        error if error.is_generic_kernel_failure() => fillet_refusal(error),
        // Kernel-integrity failures: the kernel ran on a record/body it cannot
        // vouch for, or produced a result it cannot certify.
        error @ (Error::Record(_)
        | Error::NotSolid
        | Error::NotExact
        | Error::Degenerate
        | Error::Argument) => Ok(failed(
            KERNEL_FAILED,
            format!("solidcore failed the fillet: {error}"),
        )),
        other => Ok(failed(
            KERNEL_FAILED,
            format!("solidcore failed the fillet: {other}"),
        )),
    }
}
/// The fillet-specific `Unsupported`: this build cannot build the request
/// exactly, and an `Unsupported` outcome can never be mistaken for a body.
pub(crate) fn fillet_refusal(error: Error) -> CadResult<SolidOutcome> {
    Ok(unsupported(
        LiftRefusal {
            code: FILLET_FAILED,
            detail: format!("solidcore refused the fillet: {error}"),
        },
        SolidOperationFamily::Fillet,
    ))
}
