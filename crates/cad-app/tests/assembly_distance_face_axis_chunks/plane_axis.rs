
#[test]
fn a_plane_axis_distance_moves_the_second_axis_and_flips_and_undos() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let axis_before = body_placement(&controller, 101);
    let depth = undo_depth(&controller);
    let (axis_anchor, axis_dir) = body_axis(&controller, 101);
    approx_point(axis_anchor, p(0.0, 0.0, 8.0), "anchor");
    approx_point(axis_dir, p(1.0, 0.0, 0.0), "dir");
    approx(
        signed_axis_plane_distance(axis_anchor, plane_face(&controller, 100, 0)),
        8.0,
        "d",
    );

    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert!(!row.flipped);
    assert_eq!(row.components, vec![EntityId(100), EntityId(101)]);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE.to_string()), Some(FACE.to_string())]
    );

    let (axis_anchor, axis_dir_after) = body_axis(&controller, 101);
    approx_point(axis_anchor, p(0.0, 0.0, 5.0), "z=5");
    approx_point(axis_dir_after, axis_dir, "dir");
    approx(
        dot(axis_dir_after, plane_face(&controller, 100, 0).1).abs(),
        0.0,
        "parallel",
    );
    assert_axis_plane_distance(&controller, 101, 5.0, "d=5");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_translated_only(
        &axis_before,
        &body_placement(&controller, 101),
        p(0.0, 0.0, -3.0),
        "axis",
    );
    assert_eq!(undo_depth(&controller), depth + 1, "undo");

    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");
    assert_eq!(undo_depth(&controller), depth + 1, "undo");

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(body_axis(&controller, 101).0, p(0.0, 0.0, -5.0), "z=-5");
    approx_point(body_axis(&controller, 101).1, axis_dir, "dir");
    assert_axis_plane_distance(&controller, 101, -5.0, "d=-5");

    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");
    approx(body_axis(&controller, 101).0.z, -5.0, "z=-5");

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_axis(&controller, 101).0.z, 5.0, "z=5");

    mateflip(&mut controller).expect("third MATEFLIP");
    approx(body_axis(&controller, 101).0.z, -5.0, "z=-5");
    let depth_before_undo = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before_undo - 1);
    approx(body_axis(&controller, 101).0.z, 5.0, "z=5");
    assert!(controller.session.assembly_mates[0].flipped, "flag");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
}

#[test]
fn an_axis_plane_distance_moves_the_second_plane_and_flips() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 101);
    let plane_before = body_placement(&controller, 100);
    let depth = undo_depth(&controller);

    select(&mut controller, &[(101, Some(FACE)), (100, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert_eq!(row.components, vec![EntityId(101), EntityId(100)]);

    approx_point(plane_face(&controller, 100, 0).0, p(0.0, 0.0, 3.0), "z=3");
    approx_point(
        plane_face(&controller, 100, 0).1,
        p(0.0, 0.0, 1.0),
        "normal",
    );
    assert_axis_plane_distance(&controller, 101, 5.0, "d=5");
    assert_same_placement(&axis_before, &body_placement(&controller, 101), "axis");
    assert_translated_only(
        &plane_before,
        &body_placement(&controller, 100),
        p(0.0, 0.0, 3.0),
        "plane",
    );
    assert_eq!(undo_depth(&controller), depth + 1, "undo");

    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(plane_face(&controller, 100, 0).0, p(0.0, 0.0, 13.0), "z=13");
    assert_axis_plane_distance(&controller, 101, -5.0, "d=-5");
    assert_same_placement(&axis_before, &body_placement(&controller, 101), "axis");
    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");
    approx(plane_face(&controller, 100, 0).0.z, 13.0, "z=13");

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(plane_face(&controller, 100, 0).0.z, 3.0, "z=3");
    assert_axis_plane_distance(&controller, 101, 5.0, "d=5");
}

#[test]
fn a_plane_axis_distance_on_the_negative_side_keeps_that_side_and_flips() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let axis_before = body_placement(&controller, 102);
    assert_axis_plane_distance(&controller, 102, -4.0, "d=-4");

    select(&mut controller, &[(100, Some(FACE)), (102, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    approx_point(body_axis(&controller, 102).0, p(0.0, 0.0, -5.0), "z=-5");
    assert_axis_plane_distance(&controller, 102, -5.0, "d=-5");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_translated_only(
        &axis_before,
        &body_placement(&controller, 102),
        p(0.0, 0.0, -1.0),
        "axis",
    );

    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(body_axis(&controller, 102).0, p(0.0, 0.0, 5.0), "z=5");
    assert_axis_plane_distance(&controller, 102, 5.0, "d=5");

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_axis(&controller, 102).0.z, -5.0, "z=-5");
}

#[test]
fn a_cone_axis_distance_works_in_both_orders_and_flips() {
    #[allow(clippy::type_complexity)]
    let cases: [(&[(u128, Option<&str>)], u128, u128, [f64; 3]); 2] = [
        (
            &[(100, Some(FACE)), (103, Some(FACE))],
            100,
            103,
            [0.0, 0.0, -1.0],
        ),
        (
            &[(103, Some(FACE)), (100, Some(FACE))],
            103,
            100,
            [0.0, 0.0, 1.0],
        ),
    ];
    for (refs, fixed_id, moved_id, moved_offset) in cases {
        let mut controller = controller_with(database());
        let fixed_before = body_placement(&controller, fixed_id);
        let moved_before = body_placement(&controller, moved_id);
        let (_, cone_dir) = body_axis(&controller, 103);
        let depth = undo_depth(&controller);
        select(&mut controller, refs);
        let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
        assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
        let row = &controller.session.assembly_mates[0];
        assert_eq!(row.kind, MateKind::Distance);
        assert_eq!(row.value, Some(5.0));
        assert_eq!(
            row.components,
            vec![EntityId(refs[0].0), EntityId(refs[1].0)]
        );

        assert_axis_plane_distance(&controller, 103, 5.0, "d=5");
        approx_point(body_axis(&controller, 103).1, cone_dir, "dir");
        approx(
            dot(
                body_axis(&controller, 103).1,
                plane_face(&controller, 100, 0).1,
            )
            .abs(),
            0.0,
            "parallel",
        );
        assert_same_placement(
            &fixed_before,
            &body_placement(&controller, fixed_id),
            "fixed",
        );
        assert_translated_only(
            &moved_before,
            &body_placement(&controller, moved_id),
            p(moved_offset[0], moved_offset[1], moved_offset[2]),
            "moved",
        );
        assert_eq!(undo_depth(&controller), depth + 1, "undo");

        mateflip(&mut controller).expect("MATEFLIP");
        assert!(controller.session.assembly_mates[0].flipped);
        assert_axis_plane_distance(&controller, 103, -5.0, "d=-5");
        approx_point(body_axis(&controller, 103).1, cone_dir, "dir");
        assert_same_placement(
            &fixed_before,
            &body_placement(&controller, fixed_id),
            "fixed",
        );

        mateflip(&mut controller).expect("MATEFLIP back");
        assert_axis_plane_distance(&controller, 103, 5.0, "d=5");
    }
}

#[test]
fn a_zero_plane_axis_distance_puts_the_axis_on_the_plane_and_refuses_mateflip() {
    for (refs, plane_z, axis_z) in [
        ([(100u128, Some(FACE)), (101, Some(FACE))], 0.0, 0.0),
        ([(101, Some(FACE)), (100, Some(FACE))], 8.0, 8.0),
    ] {
        let mut controller = controller_with(database());
        select(&mut controller, &refs);
        let outcome = distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
        assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
        assert_eq!(controller.session.assembly_mates[0].value, Some(0.0));
        approx(plane_face(&controller, 100, 0).0.z, plane_z, "plane");
        approx(body_axis(&controller, 101).0.z, axis_z, "axis");
        assert_axis_plane_distance(&controller, 101, 0.0, "d=0");
        let depth = undo_depth(&controller);
        let plane_before = body_placement(&controller, 100);
        let axis_before = body_placement(&controller, 101);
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
        assert_same_placement(&axis_before, &body_placement(&controller, 101), "axis");
        let settled = distance(&mut controller, 0.0).expect("settled");
        assert!(settled.objects.is_empty(), "no-op");
    }
}

#[test]
fn distance_refuses_a_non_parallel_axis_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 104, 105];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth = undo_depth(&controller);
    let cases: [DistanceRefsCase<'_>; 2] = [
        ([(100, Some(FACE)), (104, Some(FACE))], "plane+axis"),
        ([(104, Some(FACE)), (100, Some(FACE))], "axis+plane"),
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
                &format!("{label}: body {id}"),
            );
        }
    }

    // A planar face with a spherical centre still moves that sphere: the
    // centre at z = 8 becomes z = 5 (a pure translation of (0, 0, -3)).
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let sphere_before = body_placement(&controller, 105);
    select(&mut controller, &[(100, Some(FACE)), (105, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("plane/sphere");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Distance
    );
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_translated_only(
        &sphere_before,
        &body_placement(&controller, 105),
        p(0.0, 0.0, -3.0),
        "sphere",
    );

    // Two spherical centres still translate the second centre along the
    // current centre line (105 at (4, 0, 8), 106 at (-2, 3, 1)).
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 105);
    let second_before = body_placement(&controller, 106);
    select(&mut controller, &[(105, Some(FACE)), (106, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("centre/centre");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Distance
    );
    assert_same_placement(&first_before, &body_placement(&controller, 105), "first");
    let separation = p(-6.0, 3.0, -7.0);
    let shift = 5.0 - length(separation);
    let delta = scale(unit(separation), shift);
    let second_after = body_placement(&controller, 106);
    assert_translated_only(&second_before, &second_after, delta, "second");
    let moved_center = add(p(-2.0, 3.0, 1.0), delta);
    approx(length(sub(moved_center, p(4.0, 0.0, 8.0))), 5.0, "centres");
}

#[test]
fn a_face_axis_distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let axis_before = body_placement(&controller, 101);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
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
        &[(100, Some(FACE)), (101, Some(FACE)), (103, Some(FACE))],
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
    assert_same_placement(&axis_before, &body_placement(&controller, 101), "axis");
}

#[test]
fn a_flipped_plane_axis_distance_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_axis_anchor, saved_axis_dir) = body_axis(&controller, 101);
    approx_point(saved_axis_anchor, p(0.0, 0.0, -5.0), "z=-5");
    approx_point(saved_axis_dir, p(1.0, 0.0, 0.0), "dir");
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
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance face axis".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_dir) = body_axis(&reopened, 101);
    approx_point(reopened_anchor, saved_axis_anchor, "anchor");
    approx_point(reopened_dir, saved_axis_dir, "dir");
    let (reopened_plane_anchor, reopened_plane_normal) = plane_face(&reopened, 100, 0);
    approx_point(reopened_plane_anchor, saved_plane_anchor, "plane");
    approx_point(reopened_plane_normal, saved_plane_normal, "normal");
    assert_axis_plane_distance(&reopened, 101, -5.0, "d=-5");

    select(&mut reopened, &[(100, Some(FACE)), (101, Some(FACE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled");
    assert!(again.objects.is_empty(), "no-op");
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(body_axis(&reopened, 101).0.z, -5.0, "z=-5");
}
