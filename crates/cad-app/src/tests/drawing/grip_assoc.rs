use crate::grips::{GripId, GripKind};
use crate::GripStretchCommand;

fn handle(entity: u128, kind: GripKind, index: u8) -> GripId {
    GripId {
        entity: EntityId(entity),
        kind,
        index,
    }
}

fn grip_payload(id: GripId, to: Point3, others: Vec<GripId>) -> CommandPayload {
    CommandPayload::GripStretch(Box::new(GripStretchCommand { id, to, others }))
}

/// GRIPSTRETCH is on the same `publish_candidate` / shared-write path as MOVE:
/// translating the CIRCLE boundary through its centre grip rebuilds the hatch in
/// the same transaction, one undo restores both rows, and redo reapplies both.
#[test]
fn grip_center_translation_of_a_circle_boundary_rebuilds_the_hatch_in_one_undo_step() {
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        grip_payload(
            handle(1, GripKind::Center, 0),
            p3(2.0, 3.0, 0.0),
            Vec::new(),
        ),
    )
    .expect("GRIPSTRETCH translates the circle");

    assert_eq!(
        undo_depth(&app),
        undo_before + 1,
        "a grip drag is one undo step"
    );
    let after = stored_hatch(&app, hatch_id);
    assert_eq!(after.assoc(), before.assoc());
    assert_point(after.loops()[0].points[0], [7.0, 3.0]);
    assert_point(after.loops()[0].points[2], [-3.0, 3.0]);
    assert_eq!(after.loops()[0].bulges, before.loops()[0].bulges);
    let expected_area = std::f64::consts::PI * 25.0;
    assert!(
        (filled_area(&after) - expected_area).abs() < 0.5,
        "the fill display follows the grip-translated circle"
    );
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        2,
        "the circle and the dependent hatch are one transaction"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_hatch(&app, hatch_id),
        before,
        "one undo restores the grip-moved circle and the hatch together"
    );
    match stored_entity(&app, 1).geometry {
        SemanticGeometry::Circle { center, .. } => assert_eq!(center, p3(0.0, 0.0, 0.0)),
        other => panic!("expected the restored circle, got {other:?}"),
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, hatch_id), after);
    match stored_entity(&app, 1).geometry {
        SemanticGeometry::Circle { center, .. } => assert_eq!(center, p3(2.0, 3.0, 0.0)),
        other => panic!("expected the redone circle, got {other:?}"),
    }
}

/// A multi-hot grip drag over every endpoint of a stitched four-line loop
/// translates the loop rigidly: the boundary rows and the rebuilt hatch commit in
/// one transaction and one undo step.
#[test]
fn multi_hot_grip_translation_of_a_line_boundary_loop_rebuilds_the_hatch_together() {
    let (mut app, mut session) = hatch_app(vec![
        (10, line_geometry(0.0, 0.0, 10.0, 0.0)),
        (11, line_geometry(10.0, 0.0, 10.0, 10.0)),
        (12, line_geometry(10.0, 10.0, 0.0, 10.0)),
        (13, line_geometry(0.0, 10.0, 0.0, 0.0)),
    ]);
    let hatch_id = run(&mut app, &mut session, &[10, 11, 12, 13])
        .expect("HATCH from stitched lines")
        .objects[0]
        .0;
    let before = stored_hatch(&app, hatch_id);
    let undo_before = undo_depth(&app);
    let mut others = Vec::new();
    for id in [10u128, 11, 12, 13] {
        for index in [0u8, 1] {
            if (id, index) != (10, 0) {
                others.push(handle(id, GripKind::Endpoint, index));
            }
        }
    }

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        grip_payload(handle(10, GripKind::Endpoint, 0), p3(5.0, 0.0, 0.0), others),
    )
    .expect("multi-hot GRIPSTRETCH translates the line loop");

    assert_eq!(
        undo_depth(&app),
        undo_before + 1,
        "a grip drag is one undo step"
    );
    let after = stored_hatch(&app, hatch_id);
    assert_eq!(after.assoc(), before.assoc());
    assert_eq!(after.loops()[0].points[0], [5.0, 0.0]);
    assert_eq!(after.loops()[0].points[2], [15.0, 10.0]);
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        5,
        "four moved lines and the dependent hatch are one transaction"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_hatch(&app, hatch_id),
        before,
        "one undo restores the whole translated loop and the hatch"
    );
    match stored_entity(&app, 10).geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(start, p3(0.0, 0.0, 0.0));
            assert_eq!(end, p3(10.0, 0.0, 0.0));
        }
        other => panic!("expected the restored bottom line, got {other:?}"),
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, hatch_id), after);
}

/// A vertex grip drag on a closed polyline keeps the loop closed: the hatch
/// follows the new vertex and keeps the association.
#[test]
fn grip_vertex_drag_on_a_closed_polyline_boundary_rebuilds_the_hatch() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        grip_payload(
            handle(1, GripKind::Vertex, 0),
            p3(5.0, -5.0, 0.0),
            Vec::new(),
        ),
    )
    .expect("vertex grip drag");

    let after = stored_hatch(&app, hatch_id);
    assert_eq!(after.assoc(), before.assoc());
    assert_eq!(after.loops()[0].points[0], [5.0, -5.0]);
    assert_eq!(after.loops()[0].points[1], [10.0, 0.0]);
    assert_eq!(after.loops()[0].points[3], [0.0, 10.0]);
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_hatch(&app, hatch_id), before);
}

/// Moving one LINE endpoint by a grip opens the stitched chain: the hatch drops
/// only its association, keeps its old loops/display verbatim and reports the
/// named diagnostic.
#[test]
fn gripping_one_line_endpoint_out_of_the_chain_drops_the_association_without_touching_the_old_hatch(
) {
    let (mut app, mut session) = hatch_app(vec![
        (10, line_geometry(0.0, 0.0, 10.0, 0.0)),
        (11, line_geometry(10.0, 0.0, 10.0, 10.0)),
        (12, line_geometry(10.0, 10.0, 0.0, 10.0)),
        (13, line_geometry(0.0, 10.0, 0.0, 0.0)),
    ]);
    let hatch_id = run(&mut app, &mut session, &[10, 11, 12, 13])
        .expect("HATCH from stitched lines")
        .objects[0]
        .0;
    let before = stored_hatch(&app, hatch_id);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        grip_payload(
            handle(10, GripKind::Endpoint, 0),
            p3(0.0, -5.0, 0.0),
            Vec::new(),
        ),
    )
    .expect("endpoint grip drag");

    let after = stored_hatch(&app, hatch_id);
    assert!(
        after.assoc().is_none(),
        "the stitched chain is open after one endpoint moved"
    );
    assert_eq!(
        after.loops(),
        before.loops(),
        "the old hatch geometry is kept verbatim"
    );
    assert_eq!(after.display(), before.display());
    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
    assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_hatch(&app, hatch_id),
        before,
        "undo restores the association and the old geometry"
    );
}

/// A grip drag that turns the closed polyline into a self-intersecting loop
/// makes the rebuild impossible: the association is cleared, the old geometry
/// and display survive verbatim, and `hatch.association_lost` names the state.
#[test]
fn a_grip_vertex_drag_that_makes_the_boundary_self_intersect_drops_the_association() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        grip_payload(
            handle(1, GripKind::Vertex, 0),
            p3(15.0, 5.0, 0.0),
            Vec::new(),
        ),
    )
    .expect("vertex grip drag");

    match stored_entity(&app, 1).geometry {
        SemanticGeometry::Polyline { points, .. } => {
            assert_eq!(points[0], p3(15.0, 5.0, 0.0), "the boundary itself moved");
        }
        other => panic!("expected the dragged polyline, got {other:?}"),
    }
    let after = stored_hatch(&app, hatch_id);
    assert!(
        after.assoc().is_none(),
        "a self-intersecting rebuild clears the association"
    );
    assert_eq!(after.loops(), before.loops());
    assert_eq!(after.display(), before.display());
    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
    assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_hatch(&app, hatch_id), before);
}
