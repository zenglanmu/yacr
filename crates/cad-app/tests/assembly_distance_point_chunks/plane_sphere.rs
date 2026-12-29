
#[test]
fn a_plane_sphere_distance_moves_the_second_sphere_and_flips_and_undos() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let sphere_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    let (anchor_before, normal_before) = plane_face(&controller, 100, 0);
    let (center_before, _) = sphere_face(&controller, 101);
    approx_point(center_before, p(2.0, 3.0, 8.0), "initial centre");
    approx_point(anchor_before, p(0.0, 0.0, 0.0), "initial plane anchor");
    approx_point(normal_before, p(0.0, 0.0, 1.0), "initial plane normal");
    approx(
        signed_center_distance(center_before, anchor_before, normal_before),
        8.0,
        "initial signed distance",
    );

    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert!(!row.flipped);
    assert_eq!(row.components, vec![EntityId(100), EntityId(101)]);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE.to_string()), Some(FACE.to_string())]
    );

    let (center_after, _) = sphere_face(&controller, 101);
    approx_point(
        center_after,
        p(2.0, 3.0, 5.0),
        "the sphere centre moves to z = 5",
    );
    assert_center_distance(&controller, 101, 100, 5.0, "centre-to-plane = 5");
    let (anchor_after, normal_after) = plane_face(&controller, 100, 0);
    approx_point(anchor_after, anchor_before, "the plane anchor stays put");
    approx_point(normal_after, normal_before, "the plane normal stays put");
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 100),
        "the first component stays put",
    );
    let sphere_after = body_placement(&controller, 101);
    assert_same_matrix(
        &sphere_before.0,
        &sphere_after.0,
        "a point distance only translates the sphere",
    );
    approx_point(
        sub(sphere_after.1, sphere_before.1),
        p(0.0, 0.0, -3.0),
        "the sphere placement moves by (0, 0, -3)",
    );
    approx(sphere_after.2, sphere_before.2, "the scale is unchanged");
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // Re-solving the settled pair writes nothing.
    let settled = distance(&mut controller, 5.0).expect("settled distance");
    assert!(
        settled.objects.is_empty(),
        "a settled face/centre distance is a no-op"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // MATEFLIP moves the sphere to the other side of the plane: z = -5.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(applied_message(&outcome).contains("flipped=true"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        sphere_face(&controller, 101).0,
        p(2.0, 3.0, -5.0),
        "the flipped side is z = -5",
    );
    assert_center_distance(&controller, 101, 100, -5.0, "flipped at -5");

    // A settled solve keeps the flipped side.
    let settled = distance(&mut controller, 5.0).expect("settled flipped distance");
    assert!(
        settled.objects.is_empty(),
        "a settled flipped distance is a no-op"
    );
    approx(
        sphere_face(&controller, 101).0.z,
        -5.0,
        "the steady solve keeps z = -5",
    );

    // The next flip returns to the original side.
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(applied_message(&back).contains("flipped=false"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        sphere_face(&controller, 101).0.z,
        5.0,
        "the second flip returns to z = 5",
    );

    // A further flip moves to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    approx(sphere_face(&controller, 101).0.z, -5.0, "third flip");
    let depth_before_undo = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before_undo - 1);
    approx(
        sphere_face(&controller, 101).0.z,
        5.0,
        "undo restores the pre-flip side",
    );
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 100),
        "the plane is unchanged through the flips",
    );
}

#[test]
fn a_sphere_plane_distance_moves_the_second_plane_and_flips() {
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 101);
    let plane_before = body_placement(&controller, 100);
    let depth_before = undo_depth(&controller);
    let (center_before, _) = sphere_face(&controller, 101);
    approx_point(center_before, p(2.0, 3.0, 8.0), "initial centre");

    select(&mut controller, &[(101, Some(FACE)), (100, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert_eq!(row.components, vec![EntityId(101), EntityId(100)]);

    // The plane moves along its normal from z = 0 to z = 3 so the centre at
    // z = 8 is 5 away; the sphere stays put.
    let (anchor_after, normal_after) = plane_face(&controller, 100, 0);
    approx_point(anchor_after, p(0.0, 0.0, 3.0), "the plane anchor at z = 3");
    approx_point(normal_after, p(0.0, 0.0, 1.0), "the plane normal");
    assert_center_distance(&controller, 101, 100, 5.0, "centre-to-plane = 5");
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 101),
        "the first (sphere) component stays put",
    );
    let plane_after = body_placement(&controller, 100);
    assert_same_matrix(
        &plane_before.0,
        &plane_after.0,
        "a point distance only translates the plane",
    );
    approx_point(
        sub(plane_after.1, plane_before.1),
        p(0.0, 0.0, 3.0),
        "the plane placement moves by (0, 0, 3)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let settled = distance(&mut controller, 5.0).expect("settled distance");
    assert!(settled.objects.is_empty(), "settled plane/centre distance");

    // Flip: the plane moves to z = 13 so the centre is at signed -5.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, _) = plane_face(&controller, 100, 0);
    approx_point(
        flipped_anchor,
        p(0.0, 0.0, 13.0),
        "the flipped plane anchor at z = 13",
    );
    assert_center_distance(&controller, 101, 100, -5.0, "flipped at -5");
    approx_point(
        sphere_face(&controller, 101).0,
        center_before,
        "the sphere is unchanged through the flips",
    );
    let settled = distance(&mut controller, 5.0).expect("settled flipped distance");
    assert!(settled.objects.is_empty());
    approx(
        plane_face(&controller, 100, 0).0.z,
        13.0,
        "the steady solve keeps z = 13",
    );

    // The next flip returns the plane to z = 3.
    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        plane_face(&controller, 100, 0).0.z,
        3.0,
        "the second flip returns the plane to z = 3",
    );
    assert_center_distance(&controller, 101, 100, 5.0, "back at +5");
}

#[test]
fn a_plane_sphere_distance_on_the_negative_side_keeps_that_side_and_flips() {
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 102);
    let plane_before = body_placement(&controller, 100);
    let (center, _) = sphere_face(&controller, 102);
    approx_point(center, p(0.0, 0.0, -4.0), "initial negative-side centre");
    let (anchor, normal) = plane_face(&controller, 100, 0);
    approx(
        signed_center_distance(center, anchor, normal),
        -4.0,
        "initial signed distance",
    );

    select(&mut controller, &[(100, Some(FACE)), (102, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    approx_point(
        sphere_face(&controller, 102).0,
        p(0.0, 0.0, -5.0),
        "the negative side is kept at z = -5",
    );
    assert_center_distance(&controller, 102, 100, -5.0, "negative side -5");
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 100),
        "the plane stays put",
    );
    let sphere_after = body_placement(&controller, 102);
    assert_same_matrix(
        &sphere_before.0,
        &sphere_after.0,
        "only the sphere translates",
    );
    approx_point(
        sub(sphere_after.1, sphere_before.1),
        p(0.0, 0.0, -1.0),
        "the sphere placement moves by (0, 0, -1)",
    );

    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        sphere_face(&controller, 102).0,
        p(0.0, 0.0, 5.0),
        "the flipped side is z = +5",
    );
    assert_center_distance(&controller, 102, 100, 5.0, "flipped to +5");

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        sphere_face(&controller, 102).0.z,
        -5.0,
        "the second flip returns to the negative side",
    );
}

#[test]
fn a_zero_plane_sphere_distance_puts_the_centre_on_the_plane_and_refuses_mateflip() {
    for sphere in [101u128, 102] {
        let mut controller = controller_with(database());
        let plane_before = body_placement(&controller, 100);
        select(&mut controller, &[(100, Some(FACE)), (sphere, Some(FACE))]);
        let outcome = distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
        assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(controller.session.assembly_mates[0].value, Some(0.0));
        approx_point(
            sphere_face(&controller, sphere).0,
            p(
                if sphere == 102 { 0.0 } else { 2.0 },
                if sphere == 102 { 0.0 } else { 3.0 },
                0.0,
            ),
            "the centre lands on the plane",
        );
        assert_center_distance(&controller, sphere, 100, 0.0, "zero distance");
        assert_same_placement(
            &plane_before,
            &body_placement(&controller, 100),
            "the plane stays put",
        );
        let depth_before = undo_depth(&controller);
        let sphere_after = body_placement(&controller, sphere);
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
            &sphere_after,
            &body_placement(&controller, sphere),
            "the sphere is unchanged by the refused flip",
        );
        let settled = distance(&mut controller, 0.0).expect("settled zero distance");
        assert!(
            settled.objects.is_empty(),
            "the centre already on the plane is a no-op"
        );
    }
}

#[test]
fn distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let before_a = body_placement(&controller, 100);
    let before_b = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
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
        &[(100, Some(FACE)), (101, Some(FACE)), (102, Some(FACE))],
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
        &body_placement(&controller, 100),
        "body 100 untouched",
    );
    assert_same_placement(
        &before_b,
        &body_placement(&controller, 101),
        "body 101 untouched",
    );
}

#[test]
fn a_flipped_plane_sphere_distance_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_center, _) = sphere_face(&controller, 101);
    approx_point(
        saved_center,
        p(2.0, 3.0, -5.0),
        "flipped onto the negative side",
    );
    let (saved_anchor, saved_normal) = plane_face(&controller, 100, 0);
    approx_point(saved_anchor, p(0.0, 0.0, 0.0), "the saved plane anchor");
    approx_point(saved_normal, p(0.0, 0.0, 1.0), "the saved plane normal");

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
            Some("distance point".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_center, _) = sphere_face(&reopened, 101);
    approx_point(
        reopened_center,
        saved_center,
        "reopen solves on the saved flipped side",
    );
    let (reopened_anchor, reopened_normal) = plane_face(&reopened, 100, 0);
    approx_point(reopened_anchor, saved_anchor, "reopen keeps the anchor");
    approx_point(reopened_normal, saved_normal, "reopen keeps the normal");
    assert_center_distance(&reopened, 101, 100, -5.0, "reopened at -5");

    // The reopened row resolves to a face and a sphere centre again and
    // re-solves as a no-op on the saved side.
    select(&mut reopened, &[(100, Some(FACE)), (101, Some(FACE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(
        sphere_face(&reopened, 101).0.z,
        -5.0,
        "the settled solve keeps the flipped side",
    );
}
