//! Stable reason codes, refusal values and the one place upstream errors become
//! seam outcomes.
//!
//! Mapping rules (ADR-0036 D1, [`cad_kernel_adapter::SolidModeler::execute`]):
//!
//! | upstream | seam |
//! |---|---|
//! | `Error::Unsupported` / `Unported` | `Ok(Unsupported)` with [`cad_kernel_adapter::codes::SOLID_UNSUPPORTED`] |
//! | `Error::UnsureRegion` | `Ok(Failed)` with [`UNSURE_REGION`] (a wrong *diagnosis* as `Unsupported`: the kernel ran but could not decide) |
//! | `Error::Empty` | `Ok(Failed)` with [`EMPTY_RESULT`] |
//! | `Error::Internal` (the session caught a kernel panic) | `Ok(Failed)` with [`KERNEL_PANIC`] and a **generic** message |
//! | `Error::Cancelled` | `Err(CadError::Cancelled)` |
//! | anything else (a kernel status, a refusal, …) | `Ok(Failed)` with [`KERNEL_FAILED`] |
//!
//! The `Display` wording of an upstream error is passed through as diagnostic
//! **text** only: callers act on the stable code, never on the message. The one
//! exception is `Error::Internal`, whose `Display` embeds the panic payload: a
//! panic's message is an implementation detail (and may quote internals), so it
//! is replaced by a fixed sentence and the stable [`KERNEL_PANIC`] code.
//!
//! Chamfer has its own mapping ([`from_chamfer`]) because its outcomes split by
//! cause: a **geometric** refusal (`NoRoom`, `TooLarge`, `NoEffect`, `Refused`,
//! `Status`, blend refusals) becomes `Unsupported` with [`CHAMFER_FAILED`], while
//! a **kernel-integrity** failure (`Record`, `NotSolid`, `NotExact`, `Degenerate`,
//! `Argument`, and the non-exhaustive `NotSolidBecause` through the catch-all)
//! stays `Failed` with [`KERNEL_FAILED`]. A kernel failure must never be reported
//! as a missing capability.
//!
//! # Refusal codes (conversion, before the kernel runs)
//!
//! | code | used for | sites |
//! |---|---|---|
//! | [`LIFT_REQUIRES_PLANAR`] | **only** a boundary curve that is not a `Line`, a full `Circle` or an `Arc`, or an `Unsupported` surface kind, in `BrepData → record` | `arc.rs` (`authored_segment`), `surfaces.rs` (`write`) |
//! | [`LIFT_UNSUPPORTED`] | every structural `BrepData → record` refusal (more than one shell, empty loop, coincident endpoints, a curved face without its `(u, v)` domain, a degenerate curved frame, tolerance, record validation, closed-shell/chain/agreement checks) **and** every `record → BrepData` refusal (unsupported surface/curve family, void region, wire/vertex shell, a vertex loop other than a full cone's degenerate apex, trimmed face, torus tube/radii, arc edge) | `to_record.rs`, `from_record.rs` |
//! | [`PCURVE_NOT_EXACT`] | a curved face whose boundary use has no exact pcurve in its surface parameters | `loops.rs` (`surface_loops`) |
//! | [`PLACEMENT_NOT_SUPPORTED`] | a placement or plane frame that cannot be baked (mirror, non-positive/non-finite scale, singular or sheared matrix, degenerate frame) | `record/mod.rs` (`bake`), `record/surface.rs` (`record_plane`), `to_record.rs` (degenerate frame) |
//! | [`NONUNIFORM_TRANSFORM`] | a `Transform` request that is not a similarity | `ops/transform.rs` |

#![allow(unused_imports, unused_macros)]
use cad_domain::{CadError, CadResult, Diagnostic};
use cad_kernel_adapter::{codes, SolidOperationFamily, SolidOutcome, SolidUnsupportedReason};
use solidcore_ops::Error;

#[cfg(test)]
#[allow(deprecated)] // the tests pin the deprecated `Status` variant's mapping
mod tests {
    use super::*;

    const FAMILY: SolidOperationFamily = SolidOperationFamily::Boolean;

    fn outcome(error: Error) -> SolidOutcome {
        from_ops(error, FAMILY).expect("only cancellation is an Err")
    }

    fn failed_code(outcome: &SolidOutcome) -> &str {
        match outcome {
            SolidOutcome::Failed { diagnostics } => diagnostics
                .first()
                .map_or("", |diagnostic| diagnostic.code.as_str()),
            other => panic!("expected Failed, got {other:?}"),
        }
    }

    #[test]
    fn cancellation_is_an_error_with_no_product() {
        assert_eq!(
            from_ops(Error::Cancelled, FAMILY).unwrap_err(),
            CadError::Cancelled
        );
    }

    #[test]
    fn each_upstream_error_keeps_its_own_code() {
        // A capability the port does not have: Unsupported.
        for error in [Error::Unsupported("fillet"), Error::Unported("ssi")] {
            let outcome = outcome(error);
            assert_eq!(
                outcome.unsupported().map(|reason| reason.code),
                Some(codes::SOLID_UNSUPPORTED)
            );
        }

        // The kernel ran and could not decide: Failed, not Unsupported.
        let unsure = outcome(Error::UnsureRegion { region: 7 });
        assert!(unsure.unsupported().is_none());
        assert_eq!(failed_code(&unsure), UNSURE_REGION);
        match &unsure {
            SolidOutcome::Failed { diagnostics } => {
                assert!(diagnostics[0].message.contains('7'), "{:?}", diagnostics[0]);
            }
            other => panic!("expected Failed, got {other:?}"),
        }

        // An empty boolean is an answer, not a body.
        assert_eq!(failed_code(&outcome(Error::Empty)), EMPTY_RESULT);

        // A caught kernel panic: its payload must never reach the diagnostic.
        let panic = outcome(Error::Internal(
            "panicked at src/kernel.rs:142: assertion `left == right` failed".into(),
        ));
        assert_eq!(failed_code(&panic), KERNEL_PANIC);
        match &panic {
            SolidOutcome::Failed { diagnostics } => {
                assert!(
                    !diagnostics[0].message.contains("assertion")
                        && !diagnostics[0].message.contains("kernel.rs"),
                    "panic text leaked: {}",
                    diagnostics[0].message
                );
            }
            other => panic!("expected Failed, got {other:?}"),
        }

        // Everything else is the generic kernel failure, with the upstream
        // wording kept as text only.
        for error in [
            Error::Status(1001),
            Error::Argument,
            Error::NotSolid,
            Error::NoRoom,
            Error::Degenerate,
        ] {
            assert_eq!(failed_code(&outcome(error)), KERNEL_FAILED);
        }
    }

    #[test]
    fn fillet_geometric_refusals_are_unsupported_not_plausible_bodies() {
        // A round the kernel will not build is a capability-style refusal:
        // Unsupported with its own code, never a made-up body.
        for error in [
            Error::Status(1001),
            Error::NoRoom,
            Error::NoEffect,
            Error::Refused {
                operation: "blend",
                reason: "the faces make no round",
            },
            Error::TooLarge {
                size: 0.2,
                kind: solidcore_ops::FitKind::Distance,
                at: None,
                face: None,
                why: None,
                builds: false,
                below: None,
            },
        ] {
            let outcome = from_fillet(error).expect("only cancellation is an Err");
            assert_eq!(
                outcome.unsupported().map(|reason| reason.code),
                Some(FILLET_FAILED),
                "{outcome:?}"
            );
            assert_eq!(
                outcome.unsupported().map(|reason| reason.operation),
                Some(SolidOperationFamily::Fillet)
            );
            assert!(outcome.body().is_none() && outcome.mass().is_none());
        }
        // An integrity failure is a failure, not a missing capability.
        for error in [
            Error::Record("a record the conversion cannot carry".into()),
            Error::NotSolid,
            Error::NotExact,
            Error::Degenerate,
            Error::Argument,
        ] {
            let outcome = from_fillet(error).expect("only cancellation is an Err");
            assert!(outcome.unsupported().is_none(), "{outcome:?}");
            assert_eq!(failed_code(&outcome), KERNEL_FAILED, "{outcome:?}");
        }
        assert_eq!(
            from_fillet(Error::Cancelled).unwrap_err(),
            CadError::Cancelled
        );
        let panic = from_fillet(Error::Internal("panicked at x.rs".into())).expect("not an Err");
        assert_eq!(failed_code(&panic), KERNEL_PANIC);
        for error in [Error::Unsupported("fillet"), Error::Unported("blend")] {
            let outcome = from_fillet(error).expect("not an Err");
            assert_eq!(
                outcome.unsupported().map(|reason| reason.code),
                Some(codes::SOLID_UNSUPPORTED)
            );
        }
    }

    #[test]
    fn chamfer_geometric_refusals_are_unsupported_not_plausible_bodies() {
        // A chamfer the kernel will not build for this geometry is a
        // capability-style refusal: Unsupported, never a made-up body.
        for error in [
            Error::Status(1001),
            Error::NoRoom,
            Error::NoEffect,
            Error::Refused {
                operation: "chamfer_sides",
                reason: "the faces make no wedge",
            },
            Error::TooLarge {
                size: 0.2,
                kind: solidcore_ops::FitKind::Distance,
                at: None,
                face: None,
                why: None,
                builds: false,
                below: None,
            },
        ] {
            let outcome = from_chamfer(error).expect("only cancellation is an Err");
            assert_eq!(
                outcome.unsupported().map(|reason| reason.code),
                Some(CHAMFER_FAILED),
                "{outcome:?}"
            );
            assert_eq!(
                outcome.unsupported().map(|reason| reason.operation),
                Some(SolidOperationFamily::Chamfer)
            );
            assert!(outcome.body().is_none() && outcome.mass().is_none());
        }
    }

    #[test]
    fn chamfer_integrity_failures_are_failed_not_capability_refusals() {
        // The kernel ran on a record/body it cannot vouch for (or produced a
        // result it cannot certify): that is a failure, not "this build cannot
        // do chamfers". Same class the boolean path reports as KERNEL_FAILED.
        for error in [
            Error::Record("a record the conversion cannot carry".into()),
            Error::NotSolid,
            Error::NotExact,
            Error::Degenerate,
            Error::Argument,
        ] {
            let outcome = from_chamfer(error).expect("only cancellation is an Err");
            assert!(
                outcome.unsupported().is_none(),
                "an integrity failure must not be Unsupported: {outcome:?}"
            );
            assert_eq!(failed_code(&outcome), KERNEL_FAILED, "{outcome:?}");
            assert!(outcome.body().is_none() && outcome.mass().is_none());
        }
    }

    #[test]
    fn chamfer_keeps_cancellation_and_panic_mappings() {
        assert_eq!(
            from_chamfer(Error::Cancelled).unwrap_err(),
            CadError::Cancelled
        );
        let panic = from_chamfer(Error::Internal("panicked at x.rs".into())).expect("not an Err");
        assert_eq!(failed_code(&panic), KERNEL_PANIC);
        // A capability the kernel does not have stays SOLID_UNSUPPORTED, so a
        // caller can tell "not ported" from "wrong size for this geometry".
        for error in [Error::Unsupported("chamfer"), Error::Unported("blend")] {
            let outcome = from_chamfer(error).expect("not an Err");
            assert_eq!(
                outcome.unsupported().map(|reason| reason.code),
                Some(codes::SOLID_UNSUPPORTED)
            );
        }
    }

    #[test]
    fn extrude_reads_a_kernel_status_as_the_profile_refusal() {
        // Upstream #18402 made the sweeps propagate their status instead of
        // dropping it; an open profile reaches the direct linear sweep as
        // `Status(1001)`. The family takes only the profile, direction and
        // distance, so a status is this build's profile refusal (ADR-0036's
        // stable code), not a generic kernel failure.
        for error in [Error::Status(1001), Error::Argument, Error::NotSolid] {
            let outcome = from_extrude_profile(error).expect("only cancellation is an Err");
            assert_eq!(
                outcome.unsupported().map(|reason| reason.code),
                Some(EXTRUDE_PROFILE_FAILED),
                "{outcome:?}"
            );
            assert_eq!(
                outcome.unsupported().map(|reason| reason.operation),
                Some(SolidOperationFamily::ExtrudeProfile)
            );
        }
    }
}
mod lift_requires_planar;
pub(crate) use lift_requires_planar::{
    chamfer_refusal, failed, fillet_refusal, from_chamfer, from_extrude_profile, from_fillet,
    from_offset_face, from_ops, from_revolve_profile, unsupported, LiftRefusal,
};
pub use lift_requires_planar::{
    CHAMFER_FAILED, EDGE_NOT_FOUND, EMPTY_RESULT, EXTRUDE_PROFILE_FAILED, FACE_NOT_FOUND,
    FILLET_FAILED, KERNEL_FAILED, KERNEL_PANIC, LIFT_REQUIRES_PLANAR, LIFT_UNSUPPORTED,
    NONUNIFORM_TRANSFORM, OFFSET_FACE_FAILED, PCURVE_NOT_EXACT, PLACEMENT_NOT_SUPPORTED,
    REVOLVE_PROFILE_FAILED, UNSURE_REGION,
};
