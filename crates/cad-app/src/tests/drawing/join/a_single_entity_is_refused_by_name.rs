#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_single_entity_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![line_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 10.0, 0.0),
        0,
    )]);
    select(&mut app, &mut session, &[1]);
    assert_refusal_changes_nothing(&mut app, &mut session, "join.needs_two", false);
}
#[test]
pub(crate) fn an_empty_selection_is_refused_by_name() {
    let (mut app, mut session) = three_collinear_lines();
    assert_refusal_changes_nothing(&mut app, &mut session, "join.needs_two", false);
}
#[test]
pub(crate) fn mixed_line_and_arc_picks_are_refused() {
    let (mut app, mut session) = app_with(vec![
        line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0),
        arc_entity(
            2,
            LayerId(0),
            arc_geometry(point(0.0, 0.0), 5.0, 0.0, 1.0),
            1,
        ),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    assert_refusal_changes_nothing(&mut app, &mut session, "join.mixed_kinds", false);
}
#[test]
pub(crate) fn a_parallel_but_offset_line_is_not_collinear() {
    let (mut app, mut session) = app_with(vec![
        line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0),
        line_entity(2, LayerId(0), line_geometry(10.0, 1.0, 20.0, 1.0), 1),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    assert_refusal_changes_nothing(&mut app, &mut session, "join.not_collinear", false);
}
#[test]
pub(crate) fn a_gap_between_collinear_lines_is_allowed_and_the_span_is_the_union() {
    let (mut app, mut session) = app_with(vec![
        line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 4.0, 0.0), 0),
        line_entity(2, LayerId(0), line_geometry(5.0, 0.0, 9.0, 0.0), 1),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    join(&mut app, &mut session).expect("a collinear gap is the LINE source-object allowance");
    match one_geometry(&app) {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start, point(0.0, 0.0)), "{start:?}");
            assert!(near(end, point(9.0, 0.0)), "{end:?}");
        }
        other => panic!("expected one LINE, got {other:?}"),
    }
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn a_layer_mismatch_is_refused() {
    let (mut app, mut session) = app_with(vec![
        line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 4.0, 0.0), 0),
        line_entity(2, LayerId(7), line_geometry(4.0, 0.0, 9.0, 0.0), 1),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    assert_refusal_changes_nothing(&mut app, &mut session, "join.layer_mismatch", false);
}
#[test]
pub(crate) fn a_space_mismatch_is_refused() {
    let (mut app, mut session) = app_with_paper_layout(vec![
        line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 4.0, 0.0), 0),
        part(
            2,
            line_geometry(4.0, 0.0, 9.0, 0.0),
            LayerId(0),
            SpaceId::Paper(LayoutId(1)),
            "AcDbLine",
            1,
        ),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    assert_refusal_changes_nothing(&mut app, &mut session, "join.space_mismatch", false);
}
#[test]
pub(crate) fn a_summed_sweep_beyond_one_turn_is_refused_not_wrapped() {
    let (mut app, mut session) = app_with(vec![
        arc_entity(
            1,
            LayerId(0),
            arc_geometry(point(0.0, 0.0), 5.0, 0.0, 3.5),
            0,
        ),
        arc_entity(
            2,
            LayerId(0),
            arc_geometry(point(0.0, 0.0), 5.0, 3.5, 3.5),
            1,
        ),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    assert_refusal_changes_nothing(&mut app, &mut session, "join.sweep_overflow", false);
}
#[test]
pub(crate) fn arcs_with_a_different_radius_are_not_contiguous() {
    let (mut app, mut session) = app_with(vec![
        arc_entity(
            1,
            LayerId(0),
            arc_geometry(point(0.0, 0.0), 5.0, 0.0, 1.0),
            0,
        ),
        arc_entity(
            2,
            LayerId(0),
            arc_geometry(point(0.0, 0.0), 6.0, 1.0, 1.0),
            1,
        ),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    assert_refusal_changes_nothing(&mut app, &mut session, "join.not_contiguous", false);
}
#[test]
pub(crate) fn a_kind_outside_the_join_source_model_is_unsupported() {
    let (mut app, mut session) = app_with(vec![
        part(
            1,
            SemanticGeometry::Point(point(0.0, 0.0)),
            LayerId(0),
            SpaceId::Model,
            "AcDbPoint",
            0,
        ),
        line_entity(2, LayerId(0), line_geometry(0.0, 0.0, 4.0, 0.0), 1),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    assert_refusal_changes_nothing(&mut app, &mut session, "", true);
}
#[test]
pub(crate) fn a_payload_is_refused_rather_than_ignored() {
    let (mut app, mut session) = three_collinear_lines();
    select(&mut app, &mut session, &[1, 2, 3]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Join,
        CommandPayload::Points(vec![point(0.0, 0.0), point(1.0, 0.0)]),
    )
    .expect_err("JOIN takes no payload");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(entity_count(&app), 3);
}
#[test]
pub(crate) fn a_locked_layer_is_refused_by_the_database_chokepoint() {
    // Delete + insert are the write path, so the existing `layer.locked` rule
    // refuses the whole merge: nothing is deleted and no undo entry exists.
    let (mut app, mut session) = app_with_locked_layer(vec![
        line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 4.0, 0.0), 0),
        line_entity(2, LayerId(0), line_geometry(4.0, 0.0, 9.0, 0.0), 1),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    let before_revision = revision(&app);
    let error = join(&mut app, &mut session).expect_err("a locked layer refuses the write");
    let message = format!("{error:?}");
    assert!(message.contains("layer.locked"), "{message}");
    assert_eq!(entity_count(&app), 2, "nothing was deleted");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0, "no empty undo entry");
}
#[test]
pub(crate) fn viewer_mode_refuses_join() {
    let (mut app, mut session) = three_collinear_lines();
    select(&mut app, &mut session, &[1, 2, 3]);
    session.switch_mode(AppMode::Viewer).expect("switch mode");
    let error = join(&mut app, &mut session).expect_err("Viewer refuses a write");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(entity_count(&app), 3);
}
