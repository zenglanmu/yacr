
#[test]
fn center_then_axis_distance_moves_the_axis_line() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let sphere_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    let (anchor, dir) = body_axis(&controller, 100);
    let center = sphere_center(&controller, 101);
    at(center, 6.0, 0.0, 2.0, "start");
    approx(line_distance(center, anchor, dir), 6.0, "start dist");
    select(&mut controller, &[(101, Some(FACE)), (100, Some(CYL))]);
    let outcome = distance(&mut controller, 4.0).expect("MATE DISTANCE 4");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(4.0));
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE.to_string()), Some(CYL.to_string())]
    );
    // The second reference is the axis: the axis component moves +2X.
    let (anchor_after, dir_after) = body_axis(&controller, 100);
    at(anchor_after, 2.0, 0.0, 0.0, "axis x=2");
    at(dir_after, 0.0, 0.0, 1.0, "axis dir");
    at(sphere_center(&controller, 101), 6.0, 0.0, 2.0, "sphere");
    let now = body_placement(&controller, 101);
    same(&sphere_before, &now, "sphere");
    let now = body_placement(&controller, 100);
    rotation(&axis_before, &now, "axis");
    approx(
        line_distance(center, anchor_after, dir_after),
        4.0,
        "dist 4",
    );
    approx(
        dot(sub(center, anchor_after), p(1.0, 0.0, 0.0)),
        4.0,
        "side +X",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);
    let settled = distance(&mut controller, 4.0).expect("settled");
    assert!(settled.objects.is_empty());
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);
    // MATEFLIP targets -4 along +X: the axis moves to x = 10.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(applied_message(&outcome).contains("flipped=true"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped, dir) = body_axis(&controller, 100);
    at(flipped, 10.0, 0.0, 0.0, "flipped x=10");
    approx(line_distance(center, flipped, dir), 4.0, "flipped dist");
    approx(
        dot(sub(center, flipped), p(1.0, 0.0, 0.0)),
        -4.0,
        "flipped side",
    );
    let settled = distance(&mut controller, 4.0).expect("settled");
    assert!(settled.objects.is_empty());
    approx(body_axis(&controller, 100).0.x, 10.0, "stays x=10");
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(applied_message(&back).contains("flipped=false"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_axis(&controller, 100).0.x, 2.0, "back x=2");
    mateflip(&mut controller).expect("third flip");
    approx(body_axis(&controller, 100).0.x, 10.0, "third flip");
    let depth = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth - 1);
    approx(body_axis(&controller, 100).0.x, 2.0, "undo");
    assert!(controller.session.assembly_mates[0].flipped);
    let now = body_placement(&controller, 101);
    same(&sphere_before, &now, "sphere");
}

#[test]
fn axis_then_center_distance_moves_the_sphere_center() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let sphere_before = body_placement(&controller, 101);
    let (anchor, dir) = body_axis(&controller, 100);
    select(&mut controller, &[(100, Some(CYL)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 4.0).expect("MATE DISTANCE 4");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].sub_elements,
        vec![Some(CYL.to_string()), Some(FACE.to_string())]
    );
    // The second reference is the sphere centre: it moves -2X to (4, 0, 2).
    at(sphere_center(&controller, 101), 4.0, 0.0, 2.0, "sphere");
    let after = body_axis(&controller, 100);
    at(after.0, anchor.x, anchor.y, anchor.z, "axis anchor");
    at(after.1, dir.x, dir.y, dir.z, "axis dir");
    let now = body_placement(&controller, 100);
    same(&axis_before, &now, "axis");
    let now = body_placement(&controller, 101);
    rotation(&sphere_before, &now, "sphere");
    let center = sphere_center(&controller, 101);
    approx(line_distance(center, anchor, dir), 4.0, "dist 4");
    let settled = distance(&mut controller, 4.0).expect("settled");
    assert!(settled.objects.is_empty());
    // MATEFLIP targets -4 along +X: the sphere centre moves to x = -4.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let center = sphere_center(&controller, 101);
    at(center, -4.0, 0.0, 2.0, "flipped");
    approx(line_distance(center, anchor, dir), 4.0, "flipped dist");
    approx(
        dot(sub(center, anchor), p(1.0, 0.0, 0.0)),
        -4.0,
        "flipped side",
    );
    let settled = distance(&mut controller, 4.0).expect("settled");
    assert!(settled.objects.is_empty());
    approx(sphere_center(&controller, 101).x, -4.0, "stays x=-4");
    let _back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    at(sphere_center(&controller, 101), 4.0, 0.0, 2.0, "back");
    let now = body_placement(&controller, 100);
    same(&axis_before, &now, "axis");
}

#[test]
fn edge_center_distance_moves_either_component() {
    // Edge first, centre second: the sphere centre moves +1Z to z = 3.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let sphere_before = body_placement(&controller, 101);
    select(&mut controller, &[(200, Some(EDGE)), (101, Some(FACE))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let (anchor, dir) = body_edge(&controller, 200);
    at(anchor, 5.0, 0.0, 0.0, "edge anchor");
    let center = sphere_center(&controller, 101);
    at(center, 6.0, 0.0, 3.0, "sphere");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 0.0, 1.0)), 3.0, "side +Z");
    let now = body_placement(&controller, 200);
    same(&edge_before, &now, "edge");
    let now = body_placement(&controller, 101);
    rotation(&sphere_before, &now, "sphere");
    // Centre first, edge second: the edge body moves -1Z to z = -1.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let sphere_before = body_placement(&controller, 101);
    select(&mut controller, &[(101, Some(FACE)), (200, Some(EDGE))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let (anchor, dir) = body_edge(&controller, 200);
    at(anchor, 5.0, 0.0, -1.0, "edge anchor");
    let center = sphere_center(&controller, 101);
    at(center, 6.0, 0.0, 2.0, "sphere");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 0.0, 1.0)), 3.0, "side +Z");
    let now = body_placement(&controller, 101);
    same(&sphere_before, &now, "sphere");
    let now = body_placement(&controller, 200);
    rotation(&edge_before, &now, "edge");
}

#[test]
fn zero_distance_puts_the_center_on_the_line_and_refuses_mateflip() {
    // Centre first, axis second: the axis moves +6X through the centre.
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 101);
    select(&mut controller, &[(101, Some(FACE)), (100, Some(CYL))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (anchor, dir) = body_axis(&controller, 100);
    at(anchor, 6.0, 0.0, 0.0, "axis x=6");
    let center = sphere_center(&controller, 101);
    approx(line_distance(center, anchor, dir), 0.0, "on axis");
    at(center, 6.0, 0.0, 2.0, "sphere");
    let now = body_placement(&controller, 101);
    same(&sphere_before, &now, "sphere");
    flip_refused(&mut controller, "zero axis");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_axis(&controller, 100).0.x, 6.0, "refused flip");
    let settled = distance(&mut controller, 0.0).expect("settled");
    assert!(settled.objects.is_empty());
    // Centre first, edge second: the edge moves +2Z through the centre.
    let mut controller = controller_with(database());
    select(&mut controller, &[(101, Some(FACE)), (200, Some(EDGE))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (anchor, dir) = body_edge(&controller, 200);
    at(anchor, 5.0, 0.0, 2.0, "edge z=2");
    let center = sphere_center(&controller, 101);
    approx(line_distance(center, anchor, dir), 0.0, "on edge");
    at(center, 6.0, 0.0, 2.0, "sphere");
    flip_refused(&mut controller, "zero edge");
}

#[test]
fn a_center_on_the_line_uses_the_deterministic_perpendicular() {
    // Sphere 102 at (0, 0, 5) lies on cylinder 100's +Z axis: +Y radial.
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    select(&mut controller, &[(100, Some(CYL)), (102, Some(FACE))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let center = sphere_center(&controller, 102);
    at(center, 0.0, 3.0, 5.0, "sphere +Y");
    let (anchor, dir) = body_axis(&controller, 100);
    at(anchor, 0.0, 0.0, 0.0, "anchor");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 1.0, 0.0)), 3.0, "side +Y");
    let now = body_placement(&controller, 100);
    same(&axis_before, &now, "axis");
    // Centre first, axis second: the axis moves -3Y.
    let mut controller = controller_with(database());
    select(&mut controller, &[(102, Some(FACE)), (100, Some(CYL))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let (anchor, dir) = body_axis(&controller, 100);
    at(anchor, 0.0, -3.0, 0.0, "axis y=-3");
    let center = sphere_center(&controller, 102);
    at(center, 0.0, 0.0, 5.0, "sphere");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 1.0, 0.0)), 3.0, "side +Y");
    // Sphere 104 at (6, 0, 0) lies on edge 200's +X line: +Z radial.
    let mut controller = controller_with(database());
    select(&mut controller, &[(200, Some(EDGE)), (104, Some(FACE))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let (anchor, dir) = body_edge(&controller, 200);
    let center = sphere_center(&controller, 104);
    at(center, 6.0, 0.0, 3.0, "sphere +Z");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 0.0, 1.0)), 3.0, "side +Z");
}

#[test]
fn a_line_center_distance_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(CYL)), (101, Some(FACE))]);
    distance(&mut controller, 4.0).expect("MATE DISTANCE 4");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let center = sphere_center(&controller, 101);
    at(center, -4.0, 0.0, 2.0, "flipped");
    let (saved_anchor, saved_dir) = body_axis(&controller, 100);
    at(saved_anchor, 0.0, 0.0, 0.0, "axis anchor");
    at(saved_dir, 0.0, 0.0, 1.0, "axis dir");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(4.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101]));
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance line centre".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(4.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    at(sphere_center(&reopened, 101), -4.0, 0.0, 2.0, "reopen");
    let (anchor, dir) = body_axis(&reopened, 100);
    at(
        anchor,
        saved_anchor.x,
        saved_anchor.y,
        saved_anchor.z,
        "anchor",
    );
    at(dir, saved_dir.x, saved_dir.y, saved_dir.z, "dir");
    let center = sphere_center(&reopened, 101);
    approx(line_distance(center, anchor, dir), 4.0, "reopen dist");
    select(&mut reopened, &[(100, Some(CYL)), (101, Some(FACE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 4.0).expect("settled reopened");
    assert!(again.objects.is_empty());
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(sphere_center(&reopened, 101).x, -4.0, "stays -4");
}

#[test]
fn line_center_keeps_the_other_distance_combinations_and_rejections() {
    // Two spherical centres are still a valid distance pair.
    let mut controller = controller_with(database());
    select(&mut controller, &[(101, Some(FACE)), (102, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("centre/centre");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Distance
    );
    assert_eq!(controller.session.assembly_mates[0].value, Some(5.0));
    // A planar face and a spherical centre are still a valid pair.
    let mut controller = controller_with(database());
    select(&mut controller, &[(103, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 4.0).expect("plane/centre");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    at(sphere_center(&controller, 101), 6.0, 0.0, 4.0, "sphere z=4");
    // A planar face and a non-parallel axis are still refused without writing.
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let plane_before = body_placement(&controller, 103);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(CYL)), (103, Some(FACE))]);
    let error = distance(&mut controller, 5.0).expect_err("non-parallel axis");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.distance_reference")
                    && message.contains(
                        "a cylindrical/conical axis or a linear edge reference and a spherical centre reference"
                    )
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    let now = body_placement(&controller, 100);
    same(&axis_before, &now, "axis");
    let now = body_placement(&controller, 103);
    same(&plane_before, &now, "plane");
    // The existing value and element rejections still hold.
    let mut controller = controller_with(database());
    let before_axis = body_placement(&controller, 100);
    let before_sphere = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(CYL)), (101, Some(FACE))]);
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
        &[(100, Some(CYL)), (101, Some(FACE)), (102, Some(FACE))],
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
    let now = body_placement(&controller, 100);
    same(&before_axis, &now, "axis");
    let now = body_placement(&controller, 101);
    same(&before_sphere, &now, "sphere");
}
