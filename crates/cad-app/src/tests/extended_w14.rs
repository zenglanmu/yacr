//! Wave 14 command contracts.
//!
//! ADR-0036 phase C1 graduated the seven primitive families
//! (`BOX`/`WEDGE`/`PYRAMID`/`CYLINDER`/`SPHERE`/`CONE`/`TORUS`) from named
//! refusals to real body creators, so they are no longer in this list: they are
//! Work-only drawing writes (their create contracts live in
//! `tests/drawing/solids.rs`) and a carrier without a modeler refuses them with
//! `unsupported-runtime: solid-modeler`.
//!
//! Phase C2 graduated `UNION`/`SUBTRACT`/`INTERSECT` the same way: each starts a
//! background boolean job (contracts in `tests/drawing/solids_bool.rs` and
//! `host::tests::solids`) and is a Work-only drawing write.
//!
//! PRESSPULL (2026-11-25) graduated to a one-pick face edit and EXTRUDE to a
//! zero-point profile extrusion over the selected closed loop; both are Work-only
//! drawing writes, not refusals.
//!
//! PRESSPULL graduated in 2026-11-25 to a one-pick face edit over a selected
//! exact solid (`tests/drawing/press_pull.rs`): it is a Work-only drawing write,
//! not a refusal.
//!
//! FILLETEDGE graduated with ADR-0036 P2.1c-2: it is a one-pick round whose
//! contracts live in `tests/drawing/fillet_edge.rs`.
//!
//! MIRROR3D and ROTATE3D graduated later: they are real Work-only world-axis
//! transforms (`tests/drawing/mirror3d.rs` / `rotate3d.rs`), not refusals.
//!
//! Round 58 graduated SLICE (three-point plane split, `interfere_slice.rs`) and
//! INTERFERE (pairwise report/create) to real Work-only solid commands.
//!
//! Every **remaining** name is admitted by the vocabulary and refused with
//! `CadError::Unsupported` carrying a stable reason; nothing is written, no
//! revision is bumped and no history entry appears. All are Viewer-legal.

use super::*;

const REFUSALS: [(ExtendedCommandId, &str); 4] = [
    (
        ExtendedCommandId::PolySolid,
        "polysolid.unsupported: 3D solid primitives are not implemented",
    ),
    (
        ExtendedCommandId::Imprint,
        "imprint.unsupported: no 3D imprint model",
    ),
    (
        ExtendedCommandId::OffsetEdge,
        "offsetedge.unsupported: no 3D face/edge offset model",
    ),
    (
        ExtendedCommandId::Edge,
        "edge.unsupported: no 3D face-edge visibility model",
    ),
];

/// The three booleans that became background jobs in phase C2.
const BOOLEANS: [ExtendedCommandId; 3] = [
    ExtendedCommandId::Union,
    ExtendedCommandId::Subtract,
    ExtendedCommandId::Intersect,
];

/// The seven primitives that became real body creators in phase C1.
const PRIMITIVES: [ExtendedCommandId; 7] = [
    ExtendedCommandId::Box,
    ExtendedCommandId::Wedge,
    ExtendedCommandId::Pyramid,
    ExtendedCommandId::Cylinder,
    ExtendedCommandId::Sphere,
    ExtendedCommandId::Cone,
    ExtendedCommandId::Torus,
];

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

#[test]
fn every_wave14_refusal_answers_with_its_exact_stable_reason() {
    for (ext, expected) in REFUSALS {
        let (mut app, mut session) = application_with_document();
        let before = revision(&app);
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect_err("a refusal never succeeds");
        match error {
            CadError::Unsupported(reason) => assert_eq!(reason, expected),
            other => panic!("{ext:?} must be Unsupported, got {other:?}"),
        }
        assert_eq!(revision(&app), before);
        assert!(!app.can_undo(&DocumentId(1)));
        assert!(!ext.requires_work_mode(), "{ext:?} stays Viewer-legal");
    }
}

#[test]
fn every_wave14_refusal_stays_viewer_legal() {
    for (ext, _) in REFUSALS {
        let (mut app, mut session) = application_with_document();
        session
            .switch_mode(AppMode::Viewer)
            .expect("Viewer is legal");
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect_err("the feature is still missing");
        assert!(matches!(error, CadError::Unsupported(_)));
    }
}

#[test]
fn the_seven_primitives_are_drawing_writes_not_viewer_refusals() {
    for ext in PRIMITIVES {
        assert!(
            ext.requires_work_mode(),
            "{ext:?} creates a body, so it is Work-only"
        );
    }
}

#[test]
fn the_three_booleans_are_drawing_writes_not_viewer_refusals() {
    for ext in BOOLEANS {
        assert!(
            ext.requires_work_mode(),
            "{ext:?} replaces the operands, so it is Work-only"
        );
    }
}

#[test]
fn slice_and_interfere_are_drawing_writes_not_viewer_refusals() {
    assert!(ExtendedCommandId::Slice.requires_work_mode());
    assert!(ExtendedCommandId::Interfere.requires_work_mode());
    for ext in [ExtendedCommandId::Slice, ExtendedCommandId::Interfere] {
        let (mut app, mut session) = application_with_document();
        session
            .switch_mode(AppMode::Viewer)
            .expect("Viewer is legal");
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect_err("Viewer is read-only");
        assert_eq!(error, CadError::PermissionDenied, "{ext:?}");
    }
}

#[test]
fn chamfer_edge_is_a_drawing_write_not_a_viewer_refusal() {
    // ADR-0036 P2.0 graduated CHAMFEREDGE out of the refusal list: it rewrites
    // the selected body in place, so it is Work-only like the primitives and the
    // booleans. Without an injected modeler it refuses by name (tested in
    // `tests::drawing::chamfer_edge`), never as "not implemented".
    assert!(ExtendedCommandId::ChamferEdge.requires_work_mode());
}

#[test]
fn a_viewer_cannot_chamfer_an_edge() {
    let (mut app, mut session) = application_with_document();
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::ChamferEdge),
                CommandPayload::None,
            ),
        )
        .expect_err("Viewer is read-only");
    assert_eq!(error, CadError::PermissionDenied);
}

#[test]
fn a_viewer_cannot_run_a_boolean() {
    for ext in BOOLEANS {
        let (mut app, mut session) = application_with_document();
        session
            .switch_mode(AppMode::Viewer)
            .expect("Viewer is legal");
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect_err("Viewer is read-only");
        assert_eq!(error, CadError::PermissionDenied, "{ext:?}");
    }
}

#[test]
fn booleans_without_a_modeler_refuse_by_name_and_start_nothing() {
    for ext in BOOLEANS {
        let (mut app, mut session) = application_with_document();
        let before = revision(&app);
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect_err("no modeler, no boolean");
        assert_eq!(
            error,
            CadError::Unsupported("unsupported-runtime: solid-modeler".into()),
            "{ext:?}"
        );
        assert_eq!(revision(&app), before, "{ext:?} writes nothing");
        assert!(!app.can_undo(&DocumentId(1)), "{ext:?} records no undo");
    }
}

#[test]
fn a_viewer_cannot_create_a_primitive() {
    for ext in PRIMITIVES {
        let (mut app, mut session) = application_with_document();
        session
            .switch_mode(AppMode::Viewer)
            .expect("Viewer is legal");
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect_err("Viewer is read-only");
        assert_eq!(error, CadError::PermissionDenied, "{ext:?}");
    }
}

#[test]
fn primitives_without_a_modeler_refuse_by_name_and_write_nothing() {
    let at = |x: f64, y: f64, z: f64| Point3 { x, y, z };
    for ext in PRIMITIVES {
        let (mut app, mut session) = application_with_document();
        let before = revision(&app);
        // Well-formed payloads, so the refusal under test is the missing modeler
        // and not an input rule.
        let payload = if matches!(ext, ExtendedCommandId::Box | ExtendedCommandId::Sphere) {
            CommandPayload::Points(vec![at(0.0, 0.0, 0.0), at(1.0, 1.0, 1.0)])
        } else {
            CommandPayload::Points(vec![
                at(0.0, 0.0, 0.0),
                at(2.0, 2.0, 0.0),
                at(1.0, 1.0, 2.0),
            ])
        };
        let error = app
            .execute(&mut session, command(CommandId::Extended(ext), payload))
            .expect_err("no modeler, no body");
        assert_eq!(
            error,
            CadError::Unsupported("unsupported-runtime: solid-modeler".into()),
            "{ext:?}"
        );
        assert_eq!(revision(&app), before, "{ext:?} writes nothing");
        assert!(!app.can_undo(&DocumentId(1)), "{ext:?} records no undo");
    }
}
