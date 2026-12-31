use super::hatch_internal_point::run_point;
use super::hatch_stitch::assert_point;
use cad_domain::{
    HatchAssocPath, HatchAssociativity, HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags,
    HatchPatternType, HatchPlane, HatchStyle,
};

fn arc_geometry(
    id: u128,
    center: (f64, f64),
    radius: f64,
    start: f64,
    sweep: f64,
) -> (u128, SemanticGeometry) {
    (
        id,
        SemanticGeometry::Arc {
            center: p3(center.0, center.1, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius,
            start,
            sweep,
        },
    )
}

fn bulged_square(id: u128) -> (u128, SemanticGeometry) {
    (
        id,
        SemanticGeometry::Polyline {
            points: vec![
                p3(0.0, 0.0, 0.0),
                p3(10.0, 0.0, 0.0),
                p3(10.0, 6.0, 0.0),
                p3(0.0, 6.0, 0.0),
            ],
            bulges: vec![0.0, 0.5, 0.0, -0.25],
            closed: true,
            width: 0.0,
        },
    )
}

/// MOVE a CIRCLE boundary: the hatch follows the new centre, keeps its
/// association, and undo/redo toggle boundary and hatch together.
#[test]
fn moving_a_circle_boundary_rebuilds_the_hatch_and_redo_reapplies_both_rows() {
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    assert_eq!(before.loops().len(), 1);
    assert_eq!(before.loops()[0].points.len(), 4);
    assert!(before.assoc().is_some());
    let undo_before = undo_depth(&app);

    let outcome = move_entities(&mut app, &mut session, &[1], p3(2.0, 3.0, 0.0));

    assert_eq!(undo_depth(&app), undo_before + 1, "MOVE is one undo step");
    let after = stored_hatch(&app, hatch_id);
    assert_eq!(
        after.assoc(),
        before.assoc(),
        "the circle association is kept"
    );
    assert_point(after.loops()[0].points[0], [7.0, 3.0]);
    assert_point(after.loops()[0].points[2], [-3.0, 3.0]);
    assert_eq!(after.loops()[0].bulges, before.loops()[0].bulges);
    let expected_area = std::f64::consts::PI * 25.0;
    assert!(
        (filled_area(&after) - expected_area).abs() < 0.5,
        "the fill display follows the moved circle"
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
        "one undo restores the circle and the hatch together"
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
    assert_eq!(
        stored_hatch(&app, hatch_id),
        after,
        "REDO reapplies the rebuilt hatch"
    );
    match stored_entity(&app, 1).geometry {
        SemanticGeometry::Circle { center, .. } => assert_eq!(center, p3(2.0, 3.0, 0.0)),
        other => panic!("expected the redone circle, got {other:?}"),
    }
}

/// MOVE four quarter ARCs: the stitched loop follows the new arc positions with
/// its exact quarter-arc bulges intact.
#[test]
fn moving_four_quarter_arcs_rebuilds_the_stitched_hatch_with_exact_bulges() {
    let pi = std::f64::consts::PI;
    let (mut app, mut session) = hatch_app(vec![
        arc_geometry(10, (0.0, 0.0), 5.0, 0.0, pi / 2.0),
        arc_geometry(11, (0.0, 0.0), 5.0, pi / 2.0, pi / 2.0),
        arc_geometry(12, (0.0, 0.0), 5.0, pi, pi / 2.0),
        arc_geometry(13, (0.0, 0.0), 5.0, 3.0 * pi / 2.0, pi / 2.0),
    ]);
    let hatch_id = run(&mut app, &mut session, &[10, 11, 12, 13])
        .expect("HATCH from four arcs")
        .objects[0]
        .0;
    let before = stored_hatch(&app, hatch_id);
    assert_eq!(before.loops().len(), 1);
    assert_eq!(before.loops()[0].points.len(), 4);
    assert_eq!(
        before.assoc().expect("association").paths()[0]
            .boundaries()
            .len(),
        4
    );

    let outcome = move_entities(&mut app, &mut session, &[10, 11, 12, 13], p3(2.0, 3.0, 0.0));

    let after = stored_hatch(&app, hatch_id);
    assert_eq!(
        after.assoc(),
        before.assoc(),
        "the stitched arc association is kept"
    );
    assert_point(after.loops()[0].points[0], [7.0, 3.0]);
    assert_point(after.loops()[0].points[1], [2.0, 8.0]);
    assert_point(after.loops()[0].points[2], [-3.0, 3.0]);
    assert_point(after.loops()[0].points[3], [2.0, -2.0]);
    assert_eq!(after.loops()[0].bulges, before.loops()[0].bulges);
    let expected_area = std::f64::consts::PI * 25.0;
    assert!(
        (filled_area(&after) - expected_area).abs() < 0.5,
        "the fill display follows the moved arcs"
    );
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        5,
        "four arcs and the dependent hatch are one transaction"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_hatch(&app, hatch_id), before);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, hatch_id), after);
}

/// A two-arc disc created by HATCHPOINT stores a three-point loop (one arc was
/// split into two exact quarters). MOVE must rebuild the same three-point split
/// loop from the two moved arcs instead of degrading to an unassociated hatch.
#[test]
fn moving_a_two_arc_disc_from_pick_points_rebuilds_with_the_split_arc_loop() {
    let pi = std::f64::consts::PI;
    let (mut app, mut session) = hatch_app(vec![
        arc_geometry(1, (5.0, 0.0), 5.0, 0.0, pi),
        arc_geometry(2, (5.0, 0.0), 5.0, pi, pi),
    ]);
    let hatch_id = run_point(&mut app, &mut session, p3(5.0, 2.0, 0.0))
        .expect("HATCHPOINT on the two-arc disc")
        .objects[0]
        .0;
    let before = stored_hatch(&app, hatch_id);
    assert_eq!(before.loops().len(), 1);
    assert_eq!(
        before.loops()[0].points.len(),
        3,
        "the creation path splits one arc into two quarters"
    );
    let boundaries = before.assoc().expect("association").paths()[0]
        .boundaries()
        .to_vec();
    assert_eq!(boundaries.len(), 2);
    assert!(boundaries.contains(&EntityId(1)));
    assert!(boundaries.contains(&EntityId(2)));

    let outcome = move_entities(&mut app, &mut session, &[1, 2], p3(2.0, 3.0, 0.0));

    let after = stored_hatch(&app, hatch_id);
    assert_eq!(
        after.assoc(),
        before.assoc(),
        "the two-arc disc stays associated"
    );
    assert_eq!(
        after.loops()[0].points.len(),
        3,
        "the rebuild splits the arc exactly like creation"
    );
    let moved = &after.loops()[0].points;
    let has_point = |expected: [f64; 2]| {
        moved.iter().any(|point| {
            (point[0] - expected[0]).abs() < 1e-12 && (point[1] - expected[1]).abs() < 1e-12
        })
    };
    assert!(
        has_point([12.0, 3.0]),
        "the moved diameter endpoint (12, 3) is present: {moved:?}"
    );
    assert!(
        has_point([2.0, 3.0]),
        "the moved diameter endpoint (2, 3) is present: {moved:?}"
    );
    for point in moved {
        let radius = (point[0] - 7.0).hypot(point[1] - 3.0);
        assert!(
            (radius - 5.0).abs() < 1e-9,
            "{point:?} is off the moved circle"
        );
    }
    let mut before_bulges = before.loops()[0].bulges.clone();
    let mut after_bulges = after.loops()[0].bulges.clone();
    before_bulges.sort_by(f64::total_cmp);
    after_bulges.sort_by(f64::total_cmp);
    assert_eq!(
        after_bulges, before_bulges,
        "the same two quarter-arcs plus one half-circle remain"
    );
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        3,
        "two arcs and the dependent hatch are one transaction"
    );
}

/// MOVE a closed LWPOLYLINE boundary with stored bulges: the loop follows the
/// polyline vertices and keeps every bulge value exactly.
#[test]
fn moving_a_closed_bulged_polyline_rebuilds_the_hatch_loop_with_its_bulges() {
    let (mut app, mut session) = hatch_app(vec![bulged_square(1)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_some());
    assert_eq!(before.loops()[0].points.len(), 4);

    let outcome = move_entities(&mut app, &mut session, &[1], p3(3.0, 4.0, 0.0));

    let after = stored_hatch(&app, hatch_id);
    assert_eq!(after.assoc(), before.assoc());
    assert_eq!(after.loops()[0].points[0], [3.0, 4.0]);
    assert_eq!(after.loops()[0].points[1], [13.0, 4.0]);
    assert_eq!(after.loops()[0].points[2], [13.0, 10.0]);
    assert_eq!(after.loops()[0].points[3], [3.0, 10.0]);
    assert_eq!(
        after.loops()[0].bulges,
        vec![0.0, 0.5, 0.0, -0.25],
        "every stored bulge is preserved"
    );
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
}

/// An association record may name a source entity kind the rebuild does not
/// support (here a POINT). Moving it must never leave a stale association: the
/// record is cleared, the old hatch geometry and display are kept verbatim, and
/// the command reports `hatch.association_lost`.
#[test]
fn moving_a_source_of_an_unsupported_type_clears_the_association_and_keeps_the_old_hatch() {
    let loop_ = HatchLoop::new(
        vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
        vec![0.0; 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    );
    let hatch = HatchGeometry::new(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .expect("fixture hatch")
    .with_associativity(Some(HatchAssociativity::new(vec![HatchAssocPath::new(
        0,
        vec![EntityId(2)],
    )])))
    .expect("association record naming a point");
    let (mut app, mut session) = hatch_app(vec![
        (2, SemanticGeometry::Point(p3(1.0, 2.0, 0.0))),
        (10, SemanticGeometry::Hatch(Box::new(hatch))),
    ]);
    let before = stored_hatch(&app, 10);
    assert!(before.assoc().is_some());

    let outcome = move_entities(&mut app, &mut session, &[2], p3(1.0, 0.0, 0.0));

    let after = stored_hatch(&app, 10);
    assert!(
        after.assoc().is_none(),
        "an unsupported source kind clears the association"
    );
    assert_eq!(
        after.loops(),
        before.loops(),
        "the old hatch geometry is kept verbatim"
    );
    assert_eq!(after.plane(), before.plane());
    assert_eq!(after.display(), before.display());
    assert!(has_diagnostic(&outcome, "hatch.association_lost"));
    assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        2
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_hatch(&app, 10),
        before,
        "undo restores the association record"
    );
}
