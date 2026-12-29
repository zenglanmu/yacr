
#[test]
fn skew_edges_distance_moves_along_the_common_perpendicular_only() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 200);
    let second_before = body_placement(&controller, 203);
    let depth_before = undo_depth(&controller);
    let (first_anchor, first_direction) = body_edge(&controller, 200);
    let (second_anchor_before, second_direction) = body_edge(&controller, 203);
    let n = unit(cross(first_direction, second_direction));
    approx_point(n, p(0.0, -1.0, 0.0), "the common perpendicular is -Y");
    approx(
        dot(sub(second_anchor_before, first_anchor), n),
        -4.0,
        "initial signed offset",
    );
    assert!(
        length(cross(first_direction, second_direction)) > 1e-6,
        "edges are skew"
    );

    select(&mut controller, &[(200, Some(EDGE)), (203, Some(EDGE))]);
    let outcome = distance(&mut controller, 2.0).expect("MATE DISTANCE 2");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(controller.session.assembly_mates[0].value, Some(2.0));

    let (second_anchor, second_direction_after) = body_edge(&controller, 203);
    approx(
        dot(sub(second_anchor, first_anchor), n),
        -2.0,
        "the signed distance along -Y is -2",
    );
    approx_point(
        second_anchor,
        p(0.0, 2.0, 5.0),
        "only the Y coordinate of the second anchor changes",
    );
    approx_point(
        second_direction_after,
        second_direction,
        "the second edge keeps its direction",
    );
    // Shortest distance via |(a2-a1)·(d1×d2)| / |d1×d2|.
    let cross_len = length(cross(first_direction, second_direction_after));
    let shortest = dot(
        sub(second_anchor, first_anchor),
        cross(first_direction, second_direction_after),
    )
    .abs()
        / cross_len;
    assert!(cross_len > 1e-6, "the edges stay skew");
    approx(shortest, 2.0, "the shortest supporting-line distance is 2");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first component stays put",
    );
    let second_after = body_placement(&controller, 203);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "a skew edge distance only translates",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(0.0, -2.0, 0.0),
        "the placement moves by (0, -2, 0)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // MATEFLIP moves the second edge to y=-2 (signed +2 along the same -Y).
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_direction) = body_edge(&controller, 203);
    approx(
        dot(sub(flipped_anchor, first_anchor), n),
        2.0,
        "the flipped side is +2 along -Y",
    );
    let flipped_shortest = dot(
        sub(flipped_anchor, first_anchor),
        cross(first_direction, flipped_direction),
    )
    .abs()
        / length(cross(first_direction, flipped_direction));
    approx(
        flipped_shortest,
        2.0,
        "the flipped shortest distance is still 2",
    );

    // A settled solve keeps the flipped side.
    let settled = distance(&mut controller, 2.0).expect("settled flipped distance");
    assert!(settled.objects.is_empty());
    approx(
        body_edge(&controller, 203).0.y,
        -2.0,
        "the steady solve keeps y=-2",
    );
    assert!(controller.session.assembly_mates[0].flipped);

    // Flipping back returns to y=2 and undo restores the pre-flip geometry.
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        body_edge(&controller, 203).0.y,
        2.0,
        "second flip back to y=2",
    );
    mateflip(&mut controller).expect("third MATEFLIP");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    approx(
        body_edge(&controller, 203).0.y,
        2.0,
        "undo restores the pre-flip side",
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first component stays put",
    );
}

#[test]
fn zero_edge_distance_coincides_or_intersects_and_refuses_mateflip() {
    // Parallel edges at separation 8 -> 0: the supporting lines coincide.
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 200);
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (first_anchor, _) = body_edge(&controller, 200);
    let (second_anchor, _) = body_edge(&controller, 201);
    approx(
        second_anchor.y,
        first_anchor.y,
        "the parallel supporting lines coincide at y=0",
    );
    assert_edge_distance(&controller, 200, 201, 0.0, "coincident lines");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first component is unchanged",
    );
    let depth_before = undo_depth(&controller);
    let second_after = body_placement(&controller, 201);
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
        &body_placement(&controller, 201),
        "the second component is unchanged by the refused flip",
    );

    // Skew edges at distance 4 -> 0: the supporting lines intersect.
    let mut controller = controller_with(database());
    select(&mut controller, &[(200, Some(EDGE)), (203, Some(EDGE))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (first_anchor, first_direction) = body_edge(&controller, 200);
    let (second_anchor, second_direction) = body_edge(&controller, 203);
    assert_edge_distance(&controller, 200, 203, 0.0, "intersecting lines");
    let n = unit(cross(first_direction, second_direction));
    approx(
        dot(sub(second_anchor, first_anchor), n),
        0.0,
        "the second anchor lies on the first line at the common perpendicular",
    );
}

#[test]
fn distance_refuses_degenerate_edges_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [200u128, 201, 203, 204, 205];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let cases: [DistanceRefsCase<'_>; 4] = [
        ([(200, Some(EDGE)), (204, Some(EDGE))], "collinear edges"),
        ([(204, Some(EDGE)), (200, Some(EDGE))], "collinear reversed"),
        ([(200, Some(EDGE)), (205, Some(EDGE))], "coincident edges"),
        (
            [(205, Some(EDGE)), (200, Some(EDGE))],
            "coincident reversed",
        ),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = distance(&mut controller, 5.0).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.distance_reference")
            ),
            "{label}: {error}"
        );
        assert!(
            controller.session.assembly_mates.is_empty(),
            "{label}: no mate row is recorded"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused distance writes no undo record"
        );
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} is untouched"),
            );
        }
    }
}

#[test]
fn edge_distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let before_a = body_placement(&controller, 200);
    let before_b = body_placement(&controller, 201);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    for (value, label) in [
        (None, "missing value"),
        (Some(-5.0), "negative value"),
        (Some(f64::NAN), "NaN value"),
        (Some(f64::INFINITY), "infinite value"),
    ] {
        let error = mate(&mut controller, MateKind::Distance, value).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.invalid_value")
            ),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(undo_depth(&controller), depth_before, "{label}");
    }
    select(
        &mut controller,
        &[(200, Some(EDGE)), (201, Some(EDGE)), (203, Some(EDGE))],
    );
    let error = distance(&mut controller, 5.0).expect_err("three elements");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.needs_two_components")
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    assert_same_placement(
        &before_a,
        &body_placement(&controller, 200),
        "body 200 untouched",
    );
    assert_same_placement(
        &before_b,
        &body_placement(&controller, 201),
        "body 201 untouched",
    );
}

#[test]
fn a_flipped_edge_distance_mate_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (first_anchor, _) = body_edge(&controller, 200);
    let (saved_anchor, saved_direction) = body_edge(&controller, 201);
    approx_point(
        saved_anchor,
        p(25.0, -5.0, 0.0),
        "flipped onto the negative Y side",
    );
    approx_point(
        saved_direction,
        p(1.0, 0.0, 0.0),
        "the saved edge direction",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(5.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["mesh:edge-vertices:0:1", "mesh:edge-vertices:0:1"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([200, 201]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance edge".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_first, _) = body_edge(&reopened, 200);
    let (reopened_anchor, reopened_direction) = body_edge(&reopened, 201);
    approx_point(
        reopened_anchor,
        p(25.0, -5.0, 0.0),
        "reopen solves on the saved flipped side",
    );
    approx_point(reopened_anchor, saved_anchor, "reopen keeps the anchor");
    approx_point(
        reopened_first,
        first_anchor,
        "reopen keeps the first anchor",
    );
    approx_point(
        reopened_direction,
        saved_direction,
        "reopen keeps the edge direction",
    );
    assert_edge_distance(&reopened, 200, 201, 5.0, "reopened edges at 5");

    // The reopened row resolves to two edges again and re-solves as a no-op on
    // the saved side.
    select(&mut reopened, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(
        body_edge(&reopened, 201).0.y,
        -5.0,
        "the settled solve keeps the flipped side",
    );
}
