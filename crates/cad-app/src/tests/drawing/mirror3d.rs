//! `MIRROR3D X|Y|Z` contract tests: a real world-plane reflection with copy
//! semantics, one undo step and the empty-selection refusal.

use super::draw2_batch::{build, ent, entity, p3, revision, select, undo_depth};
use super::*;
use cad_domain::WorldAxis;

fn line_app() -> (Application, SessionState) {
    let (app, mut session) = build(vec![ent(
        1,
        SemanticGeometry::Line {
            start: p3(1.0, 2.0, 3.0),
            end: p3(4.0, 5.0, 6.0),
        },
        0,
    )]);
    select(&mut session, &[1]);
    (app, session)
}

fn exec_mirror3d(
    app: &mut Application,
    session: &mut SessionState,
    axis: WorldAxis,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::Mirror3D),
            CommandPayload::Mirror3D(crate::Mirror3DInput { plane: axis }),
        ),
    )
}

#[test]
fn mirror3d_across_y_keeps_the_source_and_adds_one_copy() {
    let (mut app, mut session) = line_app();
    let source_before = entity(&app, 1);
    let outcome = exec_mirror3d(&mut app, &mut session, WorldAxis::Y).unwrap();
    assert_eq!(outcome.objects.len(), 1, "one mirrored copy");
    let copy_id = outcome.objects[0].0;
    match entity(&app, copy_id).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                (start.x - 1.0).abs() < 1e-12 && (start.y + 2.0).abs() < 1e-12,
                "{start:?}"
            );
            assert!((start.z - 3.0).abs() < 1e-12, "{start:?}");
            assert!(
                (end.x - 4.0).abs() < 1e-12 && (end.y + 5.0).abs() < 1e-12,
                "{end:?}"
            );
            assert!((end.z - 6.0).abs() < 1e-12, "{end:?}");
        }
        other => panic!("expected a reflected LINE, got {other:?}"),
    }
    assert_eq!(entity(&app, 1), source_before, "the source is untouched");
    assert_eq!(undo_depth(&app), 1);
    // One undo removes the copy and leaves the source.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(copy_id))
        .is_none());
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .is_some());
}

#[test]
fn mirror3d_across_z_negates_only_z() {
    let (mut app, mut session) = line_app();
    let outcome = exec_mirror3d(&mut app, &mut session, WorldAxis::Z).unwrap();
    let copy_id = outcome.objects[0].0;
    match entity(&app, copy_id).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                (start.x - 1.0).abs() < 1e-12 && (start.y - 2.0).abs() < 1e-12,
                "{start:?}"
            );
            assert!((start.z + 3.0).abs() < 1e-12, "{start:?}");
            assert!(
                (end.x - 4.0).abs() < 1e-12 && (end.y - 5.0).abs() < 1e-12,
                "{end:?}"
            );
            assert!((end.z + 6.0).abs() < 1e-12, "{end:?}");
        }
        other => panic!("expected a reflected LINE, got {other:?}"),
    }
}

#[test]
fn mirror3d_with_an_empty_selection_is_refused_without_change() {
    let (mut app, mut session) = build(Vec::new());
    let before = revision(&app);
    let error = exec_mirror3d(&mut app, &mut session, WorldAxis::X).unwrap_err();
    assert!(error.to_string().contains("mirror3d.selection"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
