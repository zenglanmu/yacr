
#[test]
fn a_plane_edge_distance_on_the_negative_side_keeps_that_side_and_flips() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let edge_before = body_placement(&controller, 102);
    assert_edge_plane_distance(&controller, 102, -4.0, "d=-4");

    select(&mut controller, &[(100, Some(FACE)), (102, Some(EDGE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    approx_point(body_edge(&controller, 102).0, p(5.0, 0.0, -5.0), "z=-5");
    assert_edge_plane_distance(&controller, 102, -5.0, "d=-5");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_translated_only(
        &edge_before,
        &body_placement(&controller, 102),
        p(0.0, 0.0, -1.0),
        "edge",
    );

    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(body_edge(&controller, 102).0, p(5.0, 0.0, 5.0), "z=5");
    assert_edge_plane_distance(&controller, 102, 5.0, "d=5");

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_edge(&controller, 102).0.z, -5.0, "z=-5");
}

#[test]
fn a_zero_plane_edge_distance_puts_the_edge_on_the_plane_and_refuses_mateflip() {
    for (refs, plane_z, edge_z) in [
        ([(100u128, Some(FACE)), (101, Some(EDGE))], 0.0, 0.0),
        ([(101, Some(EDGE)), (100, Some(FACE))], 8.0, 8.0),
    ] {
        let mut controller = controller_with(database());
        select(&mut controller, &refs);
        let outcome = distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
        assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
        assert_eq!(controller.session.assembly_mates[0].value, Some(0.0));
        approx(plane_face(&controller, 100, 0).0.z, plane_z, "plane");
        approx(body_edge(&controller, 101).0.z, edge_z, "edge");
        assert_edge_plane_distance(&controller, 101, 0.0, "d=0");
        let depth = undo_depth(&controller);
        let plane_before = body_placement(&controller, 100);
        let edge_before = body_placement(&controller, 101);
        let error = mateflip(&mut controller).expect_err("no other side");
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
        assert_eq!(undo_depth(&controller), depth, "zero writes");
        assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
        assert_same_placement(&edge_before, &body_placement(&controller, 101), "edge");
        let settled = distance(&mut controller, 0.0).expect("settled");
        assert!(settled.objects.is_empty(), "no-op");
    }
}

#[test]
fn distance_refuses_a_non_parallel_edge_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102, 103];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth = undo_depth(&controller);
    let cases: [DistanceRefsCase<'_>; 2] = [
        (
            [(100, Some(FACE)), (103, Some(EDGE))],
            "plane+non-parallel-edge",
        ),
        (
            [(103, Some(EDGE)), (100, Some(FACE))],
            "non-parallel-edge+plane",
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
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(undo_depth(&controller), depth, "{label}");
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} is untouched"),
            );
        }
    }

    // A parallel edge against the same plane is still accepted.
    select(&mut controller, &[(100, Some(FACE)), (101, Some(EDGE))]);
    let outcome = distance(&mut controller, 5.0).expect("plane+parallel-edge");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_edge_plane_distance(&controller, 101, 5.0, "d=5");
}

#[test]
fn a_plane_edge_distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let edge_before = body_placement(&controller, 101);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(EDGE))]);
    for (value, label) in [
        (None, "missing"),
        (Some(-5.0), "negative"),
        (Some(f64::NAN), "NaN"),
        (Some(f64::INFINITY), "infinite"),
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
        assert_eq!(undo_depth(&controller), depth, "{label}");
    }
    select(
        &mut controller,
        &[(100, Some(FACE)), (101, Some(EDGE)), (102, Some(EDGE))],
    );
    let error = distance(&mut controller, 5.0).expect_err("three");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.needs_two_components")
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth);
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_same_placement(&edge_before, &body_placement(&controller, 101), "edge");
}

#[test]
fn a_flipped_plane_edge_distance_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE)), (101, Some(EDGE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_edge_anchor, saved_edge_dir) = body_edge(&controller, 101);
    approx_point(saved_edge_anchor, p(5.0, 0.0, -5.0), "z=-5");
    approx_point(saved_edge_dir, p(1.0, 0.0, 0.0), "dir");
    let (saved_plane_anchor, saved_plane_normal) = plane_face(&controller, 100, 0);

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
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance face edge".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_edge_anchor, reopened_edge_dir) = body_edge(&reopened, 101);
    approx_point(reopened_edge_anchor, saved_edge_anchor, "anchor");
    approx_point(reopened_edge_dir, saved_edge_dir, "dir");
    let (reopened_plane_anchor, reopened_plane_normal) = plane_face(&reopened, 100, 0);
    approx_point(reopened_plane_anchor, saved_plane_anchor, "plane");
    approx_point(reopened_plane_normal, saved_plane_normal, "normal");
    assert_edge_plane_distance(&reopened, 101, -5.0, "d=-5");

    select(&mut reopened, &[(100, Some(FACE)), (101, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled");
    assert!(again.objects.is_empty(), "no-op");
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(body_edge(&reopened, 101).0.z, -5.0, "z=-5");
}
