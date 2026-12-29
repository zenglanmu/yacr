
#[test]
fn skew_axis_edge_distance_moves_the_second_edge_and_flips() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 200);
    let depth_before = undo_depth(&controller);
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        4.0,
        "initial line distance",
    );

    select(&mut controller, &[(100, Some(CYL)), (200, Some(EDGE))]);
    let outcome = distance(&mut controller, 2.0).expect("MATE DISTANCE 2");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(2.0));
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(CYL.to_string()), Some(EDGE.to_string())]
    );
    approx_point(
        body_edge(&controller, 200).0,
        p(5.0, 2.0, 8.0),
        "second anchor at y=2",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        2.0,
        "supporting-line distance is 2",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the axis component stays put",
    );
    let second_after = body_placement(&controller, 200);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "an axis/edge distance only translates the second component",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(0.0, -2.0, 0.0),
        "the placement moves by (0, -2, 0)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let settled = distance(&mut controller, 2.0).expect("settled distance");
    assert!(settled.objects.is_empty(), "a settled distance is a no-op");
    assert_eq!(undo_depth(&controller), depth_before + 1);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(applied_message(&outcome).contains("flipped=true"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_edge(&controller, 200).0,
        p(5.0, -2.0, 8.0),
        "the flipped side is y=-2",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        2.0,
        "flipped distance is still 2",
    );
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(applied_message(&back).contains("flipped=false"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_edge(&controller, 200).0.y, 2.0, "back to y=2");

    mateflip(&mut controller).expect("third MATEFLIP");
    approx(body_edge(&controller, 200).0.y, -2.0, "third flip");
    let depth_before_undo = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before_undo - 1);
    approx(
        body_edge(&controller, 200).0.y,
        2.0,
        "undo restores the pre-flip side",
    );
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn reverse_order_axis_edge_distance_moves_the_axis_component() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let axis_before = body_placement(&controller, 100);
    let depth_before = undo_depth(&controller);

    select(&mut controller, &[(200, Some(EDGE)), (100, Some(CYL))]);
    let outcome = distance(&mut controller, 2.0).expect("MATE DISTANCE 2");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].components,
        vec![EntityId(200), EntityId(100)]
    );
    assert_eq!(
        controller.session.assembly_mates[0].sub_elements,
        vec![Some(EDGE.to_string()), Some(CYL.to_string())]
    );
    approx_point(
        body_axis(&controller, 100).0,
        p(0.0, 2.0, 0.0),
        "axis anchor at y=2",
    );
    approx(
        line_distance(body_edge(&controller, 200), body_axis(&controller, 100)),
        2.0,
        "supporting-line distance is 2",
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge component stays put",
    );
    let axis_now = body_placement(&controller, 100);
    assert_same_matrix(
        &axis_before.0,
        &axis_now.0,
        "an axis/edge distance only translates the second component",
    );
    approx_point(
        sub(axis_now.1, axis_before.1),
        p(0.0, 2.0, 0.0),
        "the axis placement moves by (0, 2, 0)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_axis(&controller, 100).0,
        p(0.0, 6.0, 0.0),
        "the flipped axis is y=6",
    );
    approx(
        line_distance(body_edge(&controller, 200), body_axis(&controller, 100)),
        2.0,
        "flipped distance is still 2",
    );
    let _back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx_point(
        body_axis(&controller, 100).0,
        p(0.0, 2.0, 0.0),
        "the second flip returns to y=2",
    );
}

#[test]
fn parallel_axis_edge_distance_moves_along_the_separation() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 201);
    let depth_before = undo_depth(&controller);
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 201)),
        5.0,
        "initial parallel separation",
    );

    select(&mut controller, &[(100, Some(CYL)), (201, Some(EDGE))]);
    let outcome = distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    approx_point(
        body_edge(&controller, 201).0,
        p(3.0, 0.0, 5.0),
        "second anchor at x=3",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 201)),
        3.0,
        "parallel separation is 3",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component stays put",
    );
    let second_after = body_placement(&controller, 201);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "a parallel axis/edge distance only translates",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(-2.0, 0.0, 0.0),
        "the placement moves by (-2, 0, 0)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    let settled = distance(&mut controller, 3.0).expect("settled distance");
    assert!(settled.objects.is_empty());

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_edge(&controller, 201).0,
        p(-3.0, 0.0, 5.0),
        "the flipped side is x=-3",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 201)),
        3.0,
        "flipped parallel separation is 3",
    );
    let _back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx_point(
        body_edge(&controller, 201).0,
        p(3.0, 0.0, 5.0),
        "the second flip returns to x=3",
    );
    approx_point(
        body_placement(&controller, 100).1,
        first_before.1,
        "the first component is unchanged",
    );
}

#[test]
fn zero_axis_edge_distance_intersects_and_refuses_mateflip() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(CYL)), (200, Some(EDGE))]);
    let outcome = distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates[0].value, Some(0.0));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx_point(
        body_edge(&controller, 200).0,
        p(5.0, 0.0, 8.0),
        "the edge lands on the axis' y=0 plane through the common perpendicular",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        0.0,
        "the supporting lines intersect at distance 0",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the axis component is unchanged",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    let settled = distance(&mut controller, 0.0).expect("settled zero distance");
    assert!(settled.objects.is_empty(), "a zero distance stays settled");

    let depth_before = undo_depth(&controller);
    let second_after = body_placement(&controller, 200);
    let error = mateflip(&mut controller).expect_err("zero distance has no other side");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains(
                    "mateflip.unsupported_reference: the last distance mate has no flipped solution"
                )
        ),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before, "zero writes");
    assert_same_placement(
        &second_after,
        &body_placement(&controller, 200),
        "the second component is unchanged by the refused flip",
    );
}

#[test]
fn cone_axis_edge_distance_works_in_both_orders() {
    // The fixture's body 103 is a cone, so its axis resolves with radius None.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let cone_before = body_placement(&controller, 103);

    select(&mut controller, &[(200, Some(EDGE)), (103, Some(CYL))]);
    let outcome = distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    approx_point(
        body_axis(&controller, 103).0,
        p(8.0, 1.0, 0.0),
        "the cone axis anchor is y=1",
    );
    approx(
        line_distance(body_edge(&controller, 200), body_axis(&controller, 103)),
        3.0,
        "cone-axis/edge distance is 3",
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge component stays put",
    );
    let cone_now = body_placement(&controller, 103);
    assert_same_matrix(
        &cone_before.0,
        &cone_now.0,
        "a cone-axis/edge distance only translates",
    );
    approx_point(
        sub(cone_now.1, cone_before.1),
        p(0.0, 1.0, 0.0),
        "the cone placement moves by (0, 1, 0)",
    );
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_axis(&controller, 103).0,
        p(8.0, 7.0, 0.0),
        "the flipped cone axis anchor is y=7",
    );
    approx(
        line_distance(body_edge(&controller, 200), body_axis(&controller, 103)),
        3.0,
        "flipped cone-axis/edge distance is 3",
    );

    // Cone axis first, edge second: the edge component translates.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    select(&mut controller, &[(103, Some(CYL)), (200, Some(EDGE))]);
    let outcome = distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    approx_point(
        body_edge(&controller, 200).0,
        p(5.0, 3.0, 8.0),
        "the edge anchor is y=3",
    );
    let edge_now = body_placement(&controller, 200);
    assert_same_matrix(
        &edge_before.0,
        &edge_now.0,
        "a cone-axis/edge distance only translates",
    );
    approx_point(
        sub(edge_now.1, edge_before.1),
        p(0.0, -1.0, 0.0),
        "the edge placement moves by (0, -1, 0)",
    );
    approx(
        line_distance(body_axis(&controller, 103), body_edge(&controller, 200)),
        3.0,
        "cone-axis/edge distance is 3",
    );
}

#[test]
fn axis_edge_distance_survives_reopen_and_is_a_no_op() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(CYL)), (200, Some(EDGE))]);
    distance(&mut controller, 2.0).expect("MATE DISTANCE 2");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_anchor, _) = body_edge(&controller, 200);
    approx_point(
        saved_anchor,
        p(5.0, -2.0, 8.0),
        "flipped onto the negative Y side",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(2.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([100, 200]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance axis edge".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(2.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    assert_eq!(
        reopened.session.assembly_mates[0].sub_elements,
        vec![Some(CYL.to_string()), Some(EDGE.to_string())]
    );
    let (reopened_anchor, _) = body_edge(&reopened, 200);
    approx_point(reopened_anchor, saved_anchor, "reopen keeps the anchor");
    approx(
        line_distance(body_axis(&reopened, 100), body_edge(&reopened, 200)),
        2.0,
        "reopened axis/edge distance is 2",
    );

    select(&mut reopened, &[(100, Some(CYL)), (200, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 2.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(
        body_edge(&reopened, 200).0.y,
        -2.0,
        "keeps the flipped side",
    );
}
