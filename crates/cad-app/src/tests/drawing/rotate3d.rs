//! `ROTATE3D X|Y|Z <deg>` contract tests: an in-place world-axis rotation, one
//! undo step and the angle/selection refusals.

use super::draw2_batch::{build, ent, entity, p3, revision, select, undo_depth};
use super::*;
use cad_domain::WorldAxis;

fn z_line_app() -> (Application, SessionState) {
    let (app, mut session) = build(vec![ent(
        1,
        SemanticGeometry::Line {
            start: p3(1.0, 0.0, 0.0),
            end: p3(2.0, 0.0, 0.0),
        },
        0,
    )]);
    select(&mut session, &[1]);
    (app, session)
}

fn exec_rotate3d(
    app: &mut Application,
    session: &mut SessionState,
    input: crate::Rotate3DInput,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::Rotate3D),
            CommandPayload::Rotate3D(input),
        ),
    )
}

#[test]
fn rotate3d_about_z_turns_the_selection_in_place_and_undoes() {
    let (mut app, mut session) = z_line_app();
    let before = entity(&app, 1);
    let outcome = exec_rotate3d(
        &mut app,
        &mut session,
        crate::Rotate3DInput {
            axis: WorldAxis::Z,
            degrees: 90.0,
            base: None,
        },
    )
    .unwrap();
    assert!(
        outcome.objects.is_empty(),
        "ROTATE3D rotates in place, it does not insert copies"
    );
    match entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                start.x.abs() < 1e-12 && (start.y - 1.0).abs() < 1e-12,
                "{start:?}"
            );
            assert!(
                end.x.abs() < 1e-12 && (end.y - 2.0).abs() < 1e-12,
                "{end:?}"
            );
        }
        other => panic!("expected the rotated LINE, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 1);
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(entity(&app, 1), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn rotate3d_uses_an_optional_explicit_base_point() {
    let (mut app, mut session) = z_line_app();
    // Rotate 180° about the point (10, 0, 0): (1,0)->(11,0) and (2,0)->(10,0).
    exec_rotate3d(
        &mut app,
        &mut session,
        crate::Rotate3DInput {
            axis: WorldAxis::Z,
            degrees: 180.0,
            base: Some(p3(10.0, 0.0, 0.0)),
        },
    )
    .unwrap();
    match entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                (start.x - 19.0).abs() < 1e-9 && start.y.abs() < 1e-9,
                "{start:?}"
            );
            assert!((end.x - 18.0).abs() < 1e-9 && end.y.abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected the rotated LINE, got {other:?}"),
    }
}

#[test]
fn rotate3d_refusals_leave_the_document_and_undo_unchanged() {
    let (mut app, mut session) = z_line_app();
    let before = revision(&app);
    let error = exec_rotate3d(
        &mut app,
        &mut session,
        crate::Rotate3DInput {
            axis: WorldAxis::X,
            degrees: f64::NAN,
            base: None,
        },
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("rotate3d.invalid_angle"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    let (mut app, mut session) = build(Vec::new());
    let before = revision(&app);
    let error = exec_rotate3d(
        &mut app,
        &mut session,
        crate::Rotate3DInput {
            axis: WorldAxis::Y,
            degrees: 45.0,
            base: None,
        },
    )
    .unwrap_err();
    assert!(error.to_string().contains("rotate3d.selection"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
