
#[test]
fn constraint_radius_rebuilds_the_circle_hatch_and_undo_restores_both() {
    let (mut app, mut session) = hatch::hatch_app(vec![hatch::circle(1, 0.0, 0.0, 0.0, 5.0)]);
    let hatch_id = make_hatch(&mut app, &mut session, &[1]);
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_some());
    let rev_before = revision(&app);
    let depth = undo_depth(&app);

    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Radius, 7.0),
    )
    .expect("DIMCONSTRAINT RADIUS 7");
    match param::geometry(&app, 1) {
        SemanticGeometry::Circle { radius, .. } => assert_eq!(radius, 7.0),
        other => panic!("expected a circle, got {other:?}"),
    }
    let after = stored_hatch(&app, hatch_id);
    assert_eq!(
        after.assoc(),
        before.assoc(),
        "the closed circle keeps association"
    );
    assert_loop_radius(&after, 7.0);
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(revision(&app), Revision(rev_before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");
    assert_eq!(
        update_ids(&outcome),
        vec![1, hatch_id],
        "the circle and its hatch are one transaction, once each"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(param::radius(&app, 1), 5.0, "undo restores the circle");
    assert_eq!(
        stored_hatch(&app, hatch_id),
        before,
        "one undo restores the boundary and the hatch together"
    );
}

#[test]
fn constraint_length_with_a_coincident_ring_rebuilds_the_rectangle_hatch_and_undo_restores_it() {
    let (mut app, mut session, hatch_id) = rectangle_hatch_app();
    let before = stored_hatch(&app, hatch_id);
    assert!(
        before.assoc().is_some(),
        "the stitched rectangle is associated"
    );
    coincident_ring(&mut app, &mut session).expect("the ring stays closed");
    // The coincident relations solve to a zero residual, so the geometry (and
    // therefore the hatch) is unchanged by adding them.
    assert_eq!(stored_hatch(&app, hatch_id), before);
    let hatch_before_length = stored_hatch(&app, hatch_id);

    select(&mut session, &[10]);
    let rev_before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Length, 12.0),
    )
    .expect("DIMCONSTRAINT LENGTH 12");
    let after = stored_hatch(&app, hatch_id);
    assert_eq!(
        after.assoc(),
        before.assoc(),
        "the closed loop keeps association"
    );
    assert_ne!(
        after.loops(),
        hatch_before_length.loops(),
        "the driven line moves the stitched loop"
    );
    assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(revision(&app), Revision(rev_before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");
    let ids = update_ids(&outcome);
    assert_eq!(
        ids.iter().filter(|id| **id == hatch_id).count(),
        1,
        "the hatch is written exactly once, no duplicate/recursive update: {ids:?}"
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
        hatch_before_length,
        "one undo restores the rectangle boundary and the hatch together"
    );
}

#[test]
fn a_constraint_that_opens_the_rectangle_degrades_the_hatch_and_undo_restores_both() {
    let (mut app, mut session, hatch_id) = rectangle_hatch_app();
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_some());

    // Only one edge is in the solve set: driving its length moves its endpoints
    // without moving the neighbouring edges, so the stitched chain no longer
    // closes.
    select(&mut session, &[10]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Length, 12.0),
    )
    .expect("the single-edge dimension solves");
    let after = stored_hatch(&app, hatch_id);
    assert!(
        after.assoc().is_none(),
        "the open chain clears the boundary association"
    );
    assert_eq!(
        after.loops(),
        before.loops(),
        "the old hatch geometry is kept verbatim (no partial loop write)"
    );
    assert_eq!(after.plane(), before.plane());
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
        "one undo restores the rule edges and the hatch association"
    );
    let (start, end) = match stored_entity(&app, 10).geometry {
        SemanticGeometry::Line { start, end } => (start, end),
        other => panic!("expected a line, got {other:?}"),
    };
    assert_eq!((start, end), (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)));
}

#[test]
fn constraint_skips_a_hatch_on_a_locked_or_frozen_layer() {
    for (locked, frozen) in [(true, false), (false, true)] {
        let (mut app, mut session) = two_layer_circle_app(5.0, None);
        session.active_layer = LayerId(1);
        let hatch_id = make_hatch(&mut app, &mut session, &[1]);
        assert_eq!(stored_entity(&app, hatch_id).layer, LayerId(1));
        let before = stored_hatch(&app, hatch_id);
        assert!(before.assoc().is_some());
        set_layer_flags(&mut app, LayerId(1), false, frozen, locked);

        select(&mut session, &[1]);
        let depth = undo_depth(&app);
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(SketchDimensionKind::Radius, 7.0),
        )
        .expect("the circle on layer 0 is writable");
        assert_eq!(param::radius(&app, 1), 7.0, "the circle still updates");
        assert_eq!(
            stored_hatch(&app, hatch_id),
            before,
            "the locked/frozen hatch layer skips the rebuild and keeps its association"
        );
        assert_eq!(
            undo_depth(&app),
            depth + 1,
            "the constraint is one undo step"
        );
        assert_eq!(
            update_ids(&outcome),
            vec![1],
            "the skipped hatch is not part of the ChangeSet"
        );
        assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
        assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    }
}

#[test]
fn a_non_associative_hatch_is_not_touched_by_a_constraint() {
    let (mut app, mut session) = hatch::hatch_app(vec![hatch::circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session.set_hatch_assoc(false);
    let hatch_id = make_hatch(&mut app, &mut session, &[1]);
    let before = stored_hatch(&app, hatch_id);
    assert!(before.assoc().is_none());

    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Radius, 7.0),
    )
    .expect("DIMCONSTRAINT RADIUS 7");
    assert_eq!(
        stored_hatch(&app, hatch_id),
        before,
        "a non-associative hatch is never rebuilt or degraded"
    );
    assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
    assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
    assert_eq!(update_ids(&outcome), vec![1]);
}

#[test]
fn a_refused_constraint_on_a_locked_boundary_writes_neither_row() {
    let (mut app, mut session) = two_layer_circle_app(5.0, None);
    session.active_layer = LayerId(1);
    let hatch_id = make_hatch(&mut app, &mut session, &[1]);
    let hatch_before = stored_hatch(&app, hatch_id);
    assert!(hatch_before.assoc().is_some());
    set_layer_flags(&mut app, LayerId(0), false, false, true);

    select(&mut session, &[1]);
    let rev_before = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Radius, 7.0),
    )
    .expect_err("a locked circle boundary refuses the solved write");
    assert!(
        format!("{error:?}").contains("layer.locked"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), rev_before, "nothing is written");
    assert_eq!(undo_depth(&app), depth, "no undo entry");
    assert_eq!(param::radius(&app, 1), 5.0, "the boundary is unchanged");
    assert_eq!(
        stored_hatch(&app, hatch_id),
        hatch_before,
        "no partial hatch update on a refused constraint"
    );
}
