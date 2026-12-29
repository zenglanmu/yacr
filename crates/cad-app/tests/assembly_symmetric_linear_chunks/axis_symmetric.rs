
#[test]
fn axis_axis_symmetric_mirrors_the_second_axis_and_is_idempotent() {
    let mut controller = controller_with(database());
    let first_before = body_axis(&controller, 100);
    let plane_before = body_plane(&controller, 102);
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some(CYL)), (101, Some(CYL)), (102, Some(PLANE))],
    );
    let outcome = symmetric(&mut controller).expect("symmetric mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Symmetric);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.components,
        vec![EntityId(100), EntityId(101), EntityId(102)]
    );
    assert_eq!(
        row.sub_elements,
        vec![
            Some(CYL.to_string()),
            Some(CYL.to_string()),
            Some(PLANE.to_string())
        ]
    );

    let (plane_anchor, plane_normal) = body_plane(&controller, 102);
    let expected = mirror_line(body_axis(&controller, 100), plane_anchor, plane_normal);
    let moved = body_axis(&controller, 101);
    assert_collinear(moved, expected, "the second axis mirrors across z = 0");
    // The initial direction +X is already parallel to the mirror of +X, so the
    // second axis only translates: z = -6 and it is still parallel to +X.
    approx_point(
        moved.0,
        p(3.0, 0.0, -6.0),
        "the second axis anchor lands on the mirrored line",
    );
    approx(dot(moved.1, p(1.0, 0.0, 0.0)), 1.0, "direction stays +X");
    assert_line_same(
        first_before,
        body_axis(&controller, 100),
        "the first axis component stays put",
    );
    assert_line_same(
        plane_before,
        body_plane(&controller, 102),
        "the symmetry plane component stays put",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // A second cycle with a tilted second axis (Y) must rotate as well as
    // translate it onto the same mirrored line.
    let first_settled = body_axis(&controller, 101);
    select(
        &mut controller,
        &[(100, Some(CYL)), (103, Some(CYL)), (102, Some(PLANE))],
    );
    let rotated_outcome = symmetric(&mut controller).expect("rotating symmetric mate");
    assert_eq!(
        rotated_outcome.objects.len(),
        1,
        "only the second body moves"
    );
    assert_eq!(controller.session.assembly_mates.len(), 2);
    let rotated = body_axis(&controller, 103);
    assert_collinear(rotated, expected, "the tilted second axis mirrors too");
    approx_point(rotated.0, p(3.0, 0.0, -6.0), "rotated anchor lands on it");
    approx(
        dot(rotated.1, p(1.0, 0.0, 0.0)),
        1.0,
        "the Y direction rotates onto the mirrored +X",
    );
    assert_eq!(
        undo_depth(&controller),
        depth_before + 2,
        "the second solve is one more undo step"
    );
    assert_line_same(
        first_settled,
        body_axis(&controller, 101),
        "the first symmetric pair stays put",
    );

    // Re-solving settled pairs writes nothing and de-duplicates.
    let depth_settled = undo_depth(&controller);
    let again = symmetric(&mut controller).expect("repeat symmetric");
    assert!(
        again.objects.is_empty(),
        "a settled symmetric mate writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 2);
    assert_eq!(undo_depth(&controller), depth_settled);

    // `MATEFLIP` refuses a symmetric row without writing.
    let before_flip = body_axis(&controller, 103);
    let error = mateflip(&mut controller).expect_err("MATEFLIP");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_kind: symmetric")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 2);
    assert!(!controller.session.assembly_mates[1].flipped);
    assert_line_same(
        before_flip,
        body_axis(&controller, 103),
        "a refused flip writes nothing",
    );
    assert_eq!(undo_depth(&controller), depth_settled);
}

#[test]
fn edge_edge_symmetric_rotates_and_translates_the_second_edge() {
    let mut controller = controller_with(database());
    let first_before = body_edge(&controller, 200);
    let plane_before = body_plane(&controller, 102);
    let depth_before = undo_depth(&controller);
    approx_point(
        body_edge(&controller, 201).0,
        p(3.0, 5.0, 10.0),
        "the initial second edge anchor",
    );

    select(
        &mut controller,
        &[(200, Some(EDGE)), (201, Some(EDGE)), (102, Some(PLANE))],
    );
    let outcome = symmetric(&mut controller).expect("edge symmetric mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Symmetric);
    assert_eq!(row.value, None);
    assert_eq!(
        row.components,
        vec![EntityId(200), EntityId(201), EntityId(102)]
    );
    assert_eq!(
        row.sub_elements,
        vec![
            Some(EDGE.to_string()),
            Some(EDGE.to_string()),
            Some(PLANE.to_string())
        ]
    );

    let (plane_anchor, plane_normal) = body_plane(&controller, 102);
    let expected = mirror_line(body_edge(&controller, 200), plane_anchor, plane_normal);
    let moved = body_edge(&controller, 201);
    assert_collinear(moved, expected, "the second edge mirrors across z = 0");
    approx_point(
        moved.0,
        p(3.0, 0.0, -6.0),
        "the rotated and translated anchor lands on the mirrored line",
    );
    approx(
        dot(moved.1, p(1.0, 0.0, 0.0)),
        1.0,
        "the -Y edge direction rotates onto the mirrored +X",
    );
    assert_line_same(
        first_before,
        body_edge(&controller, 200),
        "the first edge component keeps its placement",
    );
    assert_line_same(
        plane_before,
        body_plane(&controller, 102),
        "the symmetry plane component keeps its placement",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let again = symmetric(&mut controller).expect("repeat edge symmetric");
    assert!(
        again.objects.is_empty(),
        "a settled edge mate writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    let before_flip = body_edge(&controller, 201);
    let error = mateflip(&mut controller).expect_err("MATEFLIP");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_kind: symmetric")),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_line_same(
        before_flip,
        body_edge(&controller, 201),
        "a refused flip leaves the edge where the mate put it",
    );
}

#[test]
fn edge_axis_and_axis_edge_symmetric_pairs_both_work() {
    let mut controller = controller_with(database());
    let depth_before = undo_depth(&controller);

    // Edge first, axis second.
    select(
        &mut controller,
        &[(200, Some(EDGE)), (101, Some(CYL)), (102, Some(PLANE))],
    );
    symmetric(&mut controller).expect("edge/axis symmetric");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(
        row.components,
        vec![EntityId(200), EntityId(101), EntityId(102)]
    );
    assert_eq!(
        row.sub_elements,
        vec![
            Some(EDGE.to_string()),
            Some(CYL.to_string()),
            Some(PLANE.to_string())
        ]
    );
    let (plane_anchor, plane_normal) = body_plane(&controller, 102);
    let expected_edge_first = mirror_line(body_edge(&controller, 200), plane_anchor, plane_normal);
    assert_collinear(
        body_axis(&controller, 101),
        expected_edge_first,
        "the second axis mirrors the first edge's line",
    );
    approx(
        dot(body_axis(&controller, 101).1, expected_edge_first.1),
        1.0,
        "the axis direction stays +X",
    );

    // Axis first, edge second (the tilted edge needs a rotation).
    let axis_settled = body_axis(&controller, 101);
    select(
        &mut controller,
        &[(100, Some(CYL)), (201, Some(EDGE)), (102, Some(PLANE))],
    );
    let outcome = symmetric(&mut controller).expect("axis/edge symmetric");
    assert_eq!(outcome.objects.len(), 1, "only the second edge body moves");
    assert_eq!(controller.session.assembly_mates.len(), 2);
    let row = &controller.session.assembly_mates[1];
    assert_eq!(
        row.components,
        vec![EntityId(100), EntityId(201), EntityId(102)]
    );
    assert_eq!(
        row.sub_elements,
        vec![
            Some(CYL.to_string()),
            Some(EDGE.to_string()),
            Some(PLANE.to_string())
        ]
    );
    let expected_axis_first = mirror_line(body_axis(&controller, 100), plane_anchor, plane_normal);
    let moved_edge = body_edge(&controller, 201);
    assert_collinear(
        moved_edge,
        expected_axis_first,
        "the second edge mirrors the first axis's line",
    );
    approx_point(
        moved_edge.0,
        p(3.0, 0.0, -6.0),
        "the rotated edge anchor lands on the mirrored axis line",
    );
    assert_line_same(
        axis_settled,
        body_axis(&controller, 101),
        "the first symmetric pair stays put when the second mate solves",
    );
    assert_eq!(
        undo_depth(&controller),
        depth_before + 2,
        "each applied mate is one undo step"
    );

    let depth_settled = undo_depth(&controller);
    let again = symmetric(&mut controller).expect("repeat mixed symmetric");
    assert!(
        again.objects.is_empty(),
        "settled mixed pairs write nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 2);
    assert_eq!(undo_depth(&controller), depth_settled);
}

#[test]
fn oblique_symmetry_plane_mirrors_linear_references() {
    // Axis/axis across x + z = 0: the first axis (X through (0,0,6)) mirrors
    // to the Z direction through (-6, 0, 0).
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some(CYL)), (101, Some(CYL)), (104, Some(PLANE))],
    );
    symmetric(&mut controller).expect("oblique axis symmetric");
    let (plane_anchor, plane_normal) = body_plane(&controller, 104);
    let expected = mirror_line(body_axis(&controller, 100), plane_anchor, plane_normal);
    let moved = body_axis(&controller, 101);
    assert_collinear(moved, expected, "the axis mirrors across x + z = 0");
    approx(
        dot(moved.1, p(0.0, 0.0, -1.0)).abs(),
        1.0,
        "the X direction mirrors to the Z direction",
    );

    // Edge/edge across the same oblique plane: the first edge anchor (5, 0, 6)
    // is 11/sqrt2 from x + z = 0, so reflecting twice along the normal
    // (1, 0, 1)/sqrt2 subtracts 11 from x and z: the anchor becomes (-6, 0, -5).
    let mut edges = controller_with(database());
    select(
        &mut edges,
        &[(200, Some(EDGE)), (202, Some(EDGE)), (104, Some(PLANE))],
    );
    symmetric(&mut edges).expect("oblique edge symmetric");
    let (plane_anchor, plane_normal) = body_plane(&edges, 104);
    let expected = mirror_line(body_edge(&edges, 200), plane_anchor, plane_normal);
    let moved = body_edge(&edges, 202);
    assert_collinear(moved, expected, "the edge mirrors across x + z = 0");
    approx_point(
        expected.0,
        p(-6.0, 0.0, -5.0),
        "the mirror anchor of (5, 0, 6)",
    );
    approx_point(expected.1, p(0.0, 0.0, -1.0), "the mirror direction of +X");
    // Re-solving the settled oblique pair writes nothing and keeps the edge.
    assert_eq!(edges.session.assembly_mates.len(), 1);
    let before = body_edge(&edges, 202);
    let again = symmetric(&mut edges).expect("repeat oblique edge symmetric");
    assert!(
        again.objects.is_empty(),
        "a settled oblique pair writes nothing"
    );
    assert_line_same(
        before,
        body_edge(&edges, 202),
        "a settled oblique pair keeps the second edge",
    );
}

#[test]
fn symmetric_linear_refuses_mixed_and_non_face_references_without_writing() {
    let mut controller = controller_with(database());
    let depth_before = undo_depth(&controller);
    let placements: Vec<(u128, Line)> = [100u128, 101, 102, 104, 105, 106, 200, 201, 202]
        .into_iter()
        .map(|id| (id, body_line(&controller, id)))
        .collect();

    // Mixed face/linear pairs, a non-face third reference, spherical centres,
    // wrong reference counts and whole components all refuse by name.
    let cases: &[&[(u128, Option<&str>)]] = &[
        &[(105, Some(PLANE)), (202, Some(EDGE)), (102, Some(PLANE))],
        &[(200, Some(EDGE)), (106, Some(PLANE)), (102, Some(PLANE))],
        &[(100, Some(CYL)), (106, Some(PLANE)), (102, Some(PLANE))],
        &[(100, Some(CYL)), (101, Some(CYL)), (200, Some(EDGE))],
        &[(200, Some(EDGE)), (201, Some(EDGE)), (100, Some(CYL))],
        &[(100, Some(CYL)), (101, Some(CYL)), (203, Some(CENTER))],
        &[(203, Some(CENTER)), (200, Some(EDGE)), (102, Some(PLANE))],
        &[(200, Some(EDGE)), (203, Some(CENTER)), (102, Some(PLANE))],
        &[(200, Some(EDGE)), (201, Some(EDGE))],
        &[
            (100, Some(CYL)),
            (101, Some(CYL)),
            (102, Some(PLANE)),
            (104, Some(PLANE)),
        ],
        &[(200, Some(EDGE)), (102, None), (100, Some(CYL))],
        &[(105, None), (106, None), (102, None)],
    ];
    for refs in cases {
        let error = refuse_symmetric(&mut controller, refs);
        assert_symmetric_reference(error, refs);
    }

    // The symmetry plane may not belong to the moved second component.
    let plane_on_second = [
        (200, Some(EDGE)),
        (101, Some(CYL)),
        (101, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &plane_on_second);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference") && message.contains("moved second component")),
        "{error}"
    );

    // Nothing was recorded or moved by any refusal.
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    for (id, before) in placements {
        assert_line_same(
            before,
            body_line(&controller, id),
            &format!("body {id} was not moved by a refused symmetric mate"),
        );
    }
}

#[test]
fn symmetric_linear_mate_survives_snapshot_reopen_and_re_solves() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(200, Some(EDGE)), (201, Some(EDGE)), (102, Some(PLANE))],
    );
    symmetric(&mut controller).expect("symmetric mate");
    // Move the second edge body off the mirrored line before saving.
    translate_body(&mut controller, 201, p(3.0, 4.0, 2.0));
    let moved_anchor = body_edge(&controller, 201).0;
    assert!(
        length(sub(moved_anchor, p(6.0, 4.0, -4.0))) < 1e-9,
        "{moved_anchor:?}"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["components"], serde_json::json!([200, 201, 102]));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!([
            "mesh:edge-vertices:0:1",
            "mesh:edge-vertices:0:1",
            "brep:face:0/0"
        ])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric-linear".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let mate = &reopened.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Symmetric);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.components,
        vec![EntityId(200), EntityId(201), EntityId(102)]
    );
    assert_eq!(
        mate.sub_elements,
        vec![
            Some(EDGE.to_string()),
            Some(EDGE.to_string()),
            Some(PLANE.to_string())
        ]
    );

    // The reopen re-solved the relation: the second edge is back on the mirror
    // of the first edge across z = 0.
    let (plane_anchor, plane_normal) = body_plane(&reopened, 102);
    let expected = mirror_line(body_edge(&reopened, 200), plane_anchor, plane_normal);
    assert_collinear(
        body_edge(&reopened, 201),
        expected,
        "the reopen re-solved the symmetric linear relation",
    );
    approx_point(
        body_edge(&reopened, 201).0,
        p(6.0, 0.0, -6.0),
        "the re-solved second edge is on the mirrored line",
    );

    // Re-solving the reopened pair is a no-op and keeps the row.
    select(
        &mut reopened,
        &[(200, Some(EDGE)), (201, Some(EDGE)), (102, Some(PLANE))],
    );
    let depth = undo_depth(&reopened);
    let again = symmetric(&mut reopened).expect("settled reopened symmetric");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}
