/// A crossing window around one vertex of the closed polyline boundary stretches
/// only that vertex (the hatch itself is move-only under STRETCH and stays put).
/// The boundary stays a simple closed loop, so the shared write hook rebuilds the
/// hatch in the same transaction; one undo restores both rows and redo reapplies
/// both.
#[test]
fn stretching_one_vertex_of_a_closed_polyline_boundary_rebuilds_the_hatch_in_one_undo_step() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);
    let undo_before = undo_depth(&app);

    let outcome = super::stretch::stretch(
        &mut app,
        &mut session,
        super::stretch::window(p3(-1.0, -1.0, 0.0), p3(1.0, 1.0, 0.0)),
        p3(0.0, 0.0, 0.0),
        p3(5.0, -5.0, 0.0),
    )
    .expect("STRETCH moves only the in-window vertex");

    assert_eq!(
        undo_depth(&app),
        undo_before + 1,
        "STRETCH is one undo step"
    );
    match stored_entity(&app, 1).geometry {
        SemanticGeometry::Polyline { points, .. } => {
            assert_eq!(points[0], p3(5.0, -5.0, 0.0));
            assert_eq!(points[1], p3(10.0, 0.0, 0.0), "other vertices stay");
        }
        other => panic!("expected the stretched square, got {other:?}"),
    }
    let after = stored_hatch(&app, hatch_id);
    assert_eq!(
        after.assoc(),
        before.assoc(),
        "the closed polyline association is kept"
    );
    assert_eq!(after.loops()[0].points[0], [5.0, -5.0]);
    assert_eq!(after.loops()[0].points[1], [10.0, 0.0]);
    assert_eq!(after.loops()[0].points[2], [10.0, 10.0]);
    assert_eq!(after.loops()[0].points[3], [0.0, 10.0]);
    assert_ne!(
        after.display(),
        before.display(),
        "the derived display was rebuilt with the moved vertex"
    );
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        2,
        "the stretched boundary and the dependent hatch are one transaction"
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
        "one undo restores the stretched boundary and the hatch together"
    );
    match stored_entity(&app, 1).geometry {
        SemanticGeometry::Polyline { points, .. } => {
            assert_eq!(points[0], p3(0.0, 0.0, 0.0));
        }
        other => panic!("expected the restored square, got {other:?}"),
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
        SemanticGeometry::Polyline { points, .. } => {
            assert_eq!(points[0], p3(5.0, -5.0, 0.0));
        }
        other => panic!("expected the redone square, got {other:?}"),
    }
}

/// A crossing window around one vertex stretches only that vertex past the
/// opposite edge. The boundary is now self-intersecting, so the rebuild is
/// impossible: only the association is cleared, the old hatch geometry/display
/// are kept verbatim, and `hatch.association_lost` reports the state.
#[test]
fn a_stretch_that_makes_a_closed_polyline_boundary_self_intersect_clears_the_association() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1]).expect("HATCH").objects[0].0;
    let before = stored_hatch(&app, hatch_id);

    let outcome = super::stretch::stretch(
        &mut app,
        &mut session,
        super::stretch::window(p3(-1.0, -1.0, 0.0), p3(1.0, 1.0, 0.0)),
        p3(0.0, 0.0, 0.0),
        p3(15.0, 5.0, 0.0),
    )
    .expect("STRETCH moves only the in-window vertex");

    match stored_entity(&app, 1).geometry {
        SemanticGeometry::Polyline { points, .. } => {
            assert_eq!(
                points[0],
                p3(15.0, 5.0, 0.0),
                "the in-window vertex took the displacement"
            );
        }
        other => panic!("expected the stretched square, got {other:?}"),
    }
    let after = stored_hatch(&app, hatch_id);
    assert!(
        after.assoc().is_none(),
        "a self-intersecting rebuild clears the association"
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
    assert_eq!(stored_hatch(&app, hatch_id), before);
}
