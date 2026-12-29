
#[test]
fn axis_first_edge_second_parallel_moves_the_edge_and_flips() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 200);
    approx_point(edge_anchor_before, p(5.0, 4.0, 8.0), "initial edge anchor");
    approx(edge_dir_before.x, 1.0, "initial edge direction");
    let z = p(0.0, 0.0, 1.0);
    let depth = undo_depth(&controller);

    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let outcome = parallel(&mut controller).expect("parallel axis-edge mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Parallel);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.into()), Some(EDGE.into())]
    );
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "the axis body is unchanged",
    );
    assert!(length(sub(body_axis(&controller, 100).0, axis_anchor_before)) < 1e-9);
    assert!(length(sub(body_axis(&controller, 100).1, axis_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(
        (dot(edge_dir, z) - 1.0).abs() < 1e-9,
        "the edge direction becomes parallel to +Z: {edge_dir:?}"
    );
    assert!(length(cross(edge_dir, z)) < 1e-9);
    assert!(
        length(sub(edge_anchor, edge_anchor_before)) < 1e-9,
        "the mate only rotates about the edge anchor"
    );
    assert_eq!(
        undo_depth(&controller),
        depth + 1,
        "one transaction / one undo"
    );

    let settled = parallel(&mut controller).expect("settled parallel axis-edge mate");
    assert!(settled.objects.is_empty(), "a settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth + 1);
    assert_eq!(controller.session.assembly_mates.len(), 1);

    let flipped = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flipped, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_edge(&controller, 200);
    assert!(
        (dot(flipped_dir, z) + 1.0).abs() < 1e-9,
        "the flipped edge is anti-parallel to the axis: {flipped_dir:?}"
    );
    assert!(length(sub(flipped_anchor, edge_anchor_before)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 2);

    let settled_flipped = parallel(&mut controller).expect("settled flipped parallel mate");
    assert!(settled_flipped.objects.is_empty());
    assert_eq!(undo_depth(&controller), depth + 2);

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, back_dir) = body_edge(&controller, 200);
    assert!((dot(back_dir, z) - 1.0).abs() < 1e-9);
    assert!(length(sub(back_anchor, edge_anchor_before)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 3);

    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    assert!((dot(body_edge(&controller, 200).1, z) + 1.0).abs() < 1e-9);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_edge(&controller, 200);
    assert!(
        (dot(undo_dir, z) - 1.0).abs() < 1e-9,
        "undo restores the pre-flip geometry: {undo_dir:?}"
    );
    assert!(length(sub(undo_anchor, edge_anchor_before)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps the flipped flag"
    );
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "the axis body stays unchanged through the flips",
    );
}

#[test]
fn edge_first_axis_second_parallel_moves_the_axis_and_flips() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 200);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    assert!(
        dot(edge_dir_before, axis_dir_before).abs() < 1.0 - 1e-6,
        "initial edge and axis are not parallel"
    );
    let x = p(1.0, 0.0, 0.0);
    let depth = undo_depth(&controller);

    select(&mut controller, &[(200, Some(EDGE)), (100, Some(FACE0))]);
    let outcome = parallel(&mut controller).expect("parallel edge-axis mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Parallel);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.into()), Some(FACE0.into())]
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge body is unchanged",
    );
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!(length(sub(edge_dir, edge_dir_before)) < 1e-9);
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(
        (dot(axis_dir, x) - 1.0).abs() < 1e-9,
        "the axis direction becomes parallel to +X: {axis_dir:?}"
    );
    assert!(length(cross(axis_dir, x)) < 1e-9);
    assert!(
        length(sub(axis_anchor, axis_anchor_before)) < 1e-9,
        "the mate only rotates about the axis anchor"
    );
    assert_eq!(
        undo_depth(&controller),
        depth + 1,
        "one transaction / one undo"
    );

    let settled = parallel(&mut controller).expect("settled parallel edge-axis mate");
    assert!(settled.objects.is_empty(), "a settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth + 1);

    let flipped = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flipped, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_axis(&controller, 100);
    assert!(
        (dot(flipped_dir, x) + 1.0).abs() < 1e-9,
        "the flipped axis is anti-parallel to the edge: {flipped_dir:?}"
    );
    assert!(length(sub(flipped_anchor, axis_anchor_before)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 2);

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_axis(&controller, 100);
    assert!(
        (dot(undo_dir, x) - 1.0).abs() < 1e-9,
        "undo restores +X: {undo_dir:?}"
    );
    assert!(length(sub(undo_anchor, axis_anchor_before)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps the flipped flag"
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge body stays unchanged through the flips",
    );
}

#[test]
fn cone_axis_and_edge_parallel_succeeds_in_both_orders() {
    let x = p(1.0, 0.0, 0.0);
    let z = p(0.0, 0.0, 1.0);

    // Cone first, edge second.
    let mut controller = controller_with(database());
    let cone_before = body_placement(&controller, 103);
    let (cone_anchor_before, cone_dir_before) = body_axis(&controller, 103);
    let (edge_anchor_before, _) = body_edge(&controller, 200);
    select(&mut controller, &[(103, Some(FACE0)), (200, Some(EDGE))]);
    parallel(&mut controller).expect("cone-edge parallel");
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 103),
        "the cone body is unchanged",
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    assert!(length(sub(cone_anchor, cone_anchor_before)) < 1e-9);
    assert!(length(sub(cone_dir, cone_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(
        (dot(edge_dir, z) - 1.0).abs() < 1e-9,
        "the edge becomes parallel to the cone axis: {edge_dir:?}"
    );
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);

    // Edge first, cone second.
    let mut controller = controller_with(database());
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 200);
    let (cone_anchor_before, _) = body_axis(&controller, 103);
    select(&mut controller, &[(200, Some(EDGE)), (103, Some(FACE0))]);
    parallel(&mut controller).expect("edge-cone parallel");
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    assert!(
        (dot(cone_dir, x) - 1.0).abs() < 1e-9,
        "the cone axis becomes parallel to the edge: {cone_dir:?}"
    );
    assert!(length(sub(cone_anchor, cone_anchor_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!(length(sub(edge_dir, edge_dir_before)) < 1e-9);

    mateflip(&mut controller).expect("MATEFLIP");
    let (flipped_anchor, flipped_dir) = body_axis(&controller, 103);
    assert!(
        (dot(flipped_dir, x) + 1.0).abs() < 1e-9,
        "the flipped cone axis is anti-parallel to the edge: {flipped_dir:?}"
    );
    assert!(length(sub(flipped_anchor, cone_anchor_before)) < 1e-9);
}

#[test]
fn already_parallel_axis_edge_pair_writes_nothing() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let edge_before = body_placement(&controller, 202);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    let outcome = parallel(&mut controller).expect("parallel axis/edge");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "an already parallel pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "the axis is untouched",
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 202),
        "the edge is untouched",
    );
}

#[test]
fn parallel_axis_edge_row_and_flip_survive_reopen() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    parallel(&mut controller).expect("parallel axis/edge");
    mateflip(&mut controller).expect("MATEFLIP");
    let z = p(0.0, 0.0, 1.0);
    let (_, dir_before) = body_edge(&controller, 200);
    assert!((dot(dir_before, z) + 1.0).abs() < 1e-9);
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "parallel");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    assert!(rows[0].get("value").is_none());
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("parallel-axis-edge".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Parallel);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor, dir) = body_edge(&reopened, 200);
    assert!(
        (dot(dir, z) + 1.0).abs() < 1e-9,
        "reopen keeps the anti-parallel edge: {dir:?}"
    );
    approx_point(anchor, p(5.0, 4.0, 8.0), "reopened edge anchor");
    let (_, axis_dir) = body_axis(&reopened, 100);
    assert!(
        (dot(axis_dir, z) - 1.0).abs() < 1e-9,
        "reopened axis stays +Z"
    );

    select(&mut reopened, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let settled = parallel(&mut reopened).expect("re-solve flipped parallel mate");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn parallel_refuses_planes_centres_and_face_mixed_pairs_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 103, 104, 107, 200, 201, 202, 204];
    let placements_before: Vec<_> = bodies
        .iter()
        .map(|id| (*id, body_placement(&controller, *id)))
        .collect();
    let depth = undo_depth(&controller);
    let cases = [
        ([(204, Some(FACE0)), (100, Some(FACE0))], "plane and axis"),
        ([(100, Some(FACE0)), (204, Some(FACE0))], "axis and plane"),
        ([(204, Some(FACE0)), (200, Some(EDGE))], "plane and edge"),
        ([(200, Some(EDGE)), (204, Some(FACE0))], "edge and plane"),
        (
            [(104, Some(FACE0)), (107, Some(FACE0))],
            "sphere and sphere",
        ),
        ([(104, Some(FACE0)), (100, Some(FACE0))], "sphere and axis"),
        ([(100, Some(FACE0)), (104, Some(FACE0))], "axis and sphere"),
        ([(200, Some(EDGE)), (104, Some(FACE0))], "edge and sphere"),
        ([(104, Some(FACE0)), (200, Some(EDGE))], "sphere and edge"),
        (
            [(100, Some("brep:face:0/1")), (200, Some(EDGE))],
            "plane face and edge",
        ),
        (
            [(100, Some(FACE0)), (101, Some("brep:face:0/1"))],
            "axis and plane face",
        ),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = parallel(&mut controller).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.parallel_reference")
                        && message.contains("two planar face references")
            ),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(undo_depth(&controller), depth, "{label}: zero writes");
        for (id, before) in &placements_before {
            assert_same_placement(
                before,
                &body_placement(&controller, *id),
                &format!("{label}: body {id} untouched"),
            );
        }
    }
}

#[test]
fn parallel_face_edge_axis_regressions_still_align() {
    // Face/face: the second planar face normal aligns to the first.
    let mut controller = controller_with(database());
    let first_normal = plane_normal(&controller, 100, 1);
    let second_before = plane_normal(&controller, 101, 1);
    assert!(
        dot(first_normal, second_before).abs() < 1.0 - 1e-6,
        "initial face normals are not parallel"
    );
    let first_before = body_placement(&controller, 100);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/1")), (101, Some("brep:face:0/1"))],
    );
    parallel(&mut controller).expect("parallel face mate");
    let second_after = plane_normal(&controller, 101, 1);
    assert!(
        (dot(second_after, first_normal) - 1.0).abs() < 1e-9,
        "the face normals align: {second_after:?}"
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first face body is untouched",
    );
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );

    // Edge/edge: the second edge direction aligns to the first.
    let mut controller = controller_with(database());
    let (first_edge_anchor, first_edge_dir) = body_edge(&controller, 200);
    let (second_edge_anchor_before, second_edge_dir_before) = body_edge(&controller, 201);
    assert!(
        dot(first_edge_dir, second_edge_dir_before).abs() < 1.0 - 1e-6,
        "initial edge directions are not parallel"
    );
    let first_edge_body_before = body_placement(&controller, 200);
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    parallel(&mut controller).expect("parallel edge mate");
    let (second_edge_anchor, second_edge_dir) = body_edge(&controller, 201);
    assert!(
        (dot(second_edge_dir, first_edge_dir) - 1.0).abs() < 1e-9,
        "the edge directions align: {second_edge_dir:?}"
    );
    assert!(length(sub(second_edge_anchor, second_edge_anchor_before)) < 1e-9);
    assert_same_placement(
        &first_edge_body_before,
        &body_placement(&controller, 200),
        "the first edge body is untouched",
    );
    assert!(length(sub(body_edge(&controller, 200).0, first_edge_anchor)) < 1e-9);
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );

    // Axis/axis: the second axis direction aligns to the first.
    let mut controller = controller_with(database());
    let (first_axis_anchor, first_axis_dir) = body_axis(&controller, 100);
    let (second_axis_anchor_before, second_axis_dir_before) = body_axis(&controller, 101);
    assert!(
        dot(first_axis_dir, second_axis_dir_before).abs() < 1.0 - 1e-6,
        "initial axis directions are not parallel"
    );
    let first_axis_body_before = body_placement(&controller, 100);
    select(&mut controller, &[(100, Some(FACE0)), (101, Some(FACE0))]);
    parallel(&mut controller).expect("parallel axis mate");
    let (second_axis_anchor, second_axis_dir) = body_axis(&controller, 101);
    assert!(
        (dot(second_axis_dir, first_axis_dir) - 1.0).abs() < 1e-9,
        "the axis directions align: {second_axis_dir:?}"
    );
    assert!(length(sub(second_axis_anchor, second_axis_anchor_before)) < 1e-9);
    assert_same_placement(
        &first_axis_body_before,
        &body_placement(&controller, 100),
        "the first axis body is untouched",
    );
    assert!(length(sub(body_axis(&controller, 100).0, first_axis_anchor)) < 1e-9);
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );
}
