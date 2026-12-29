
#[test]
fn mateflip_moves_a_face_distance_mate_to_the_other_side_and_undo_keeps_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    mate(&mut controller, MateKind::Distance, Some(5.0)).expect("MATE DISTANCE 5");
    let first = plane_face(&controller, 100, 0);
    let (before_anchor, _) = plane_face(&controller, 101, 0);
    let before_signed = signed_separation(first, before_anchor);
    assert!((before_signed - 5.0).abs() < 1e-9, "{before_signed}");
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied"
                && diagnostic.message.contains("distance")
                && diagnostic.message.contains("flipped=true")
        }),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    let (flipped_anchor, flipped_normal) = plane_face(&controller, 101, 0);
    let flipped_signed = signed_separation(first, flipped_anchor);
    assert!(
        (flipped_signed + 5.0).abs() < 1e-9,
        "the flipped side is -5: {flipped_signed}"
    );
    assert!(
        (flipped_signed + before_signed).abs() < 1e-9,
        "the signed side reversed: {before_signed} -> {flipped_signed}"
    );
    assert!(
        (flipped_normal.z + 1.0).abs() < 1e-9,
        "the flipped face stays opposite the first: {flipped_normal:?}"
    );

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(
        back.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied" && diagnostic.message.contains("flipped=false")
        }),
        "{:?}",
        back.diagnostics
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, _) = plane_face(&controller, 101, 0);
    let back_signed = signed_separation(first, back_anchor);
    assert!(
        (back_signed - before_signed).abs() < 1e-9,
        "the second flip returns to the original side: {back_signed}"
    );

    // A further flip moves to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    let (third_anchor, _) = plane_face(&controller, 101, 0);
    let third_signed = signed_separation(first, third_anchor);
    assert!((third_signed + 5.0).abs() < 1e-9, "{third_signed}");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, undone_normal) = plane_face(&controller, 101, 0);
    let undone_signed = signed_separation(first, undone_anchor);
    assert!(
        (undone_signed - before_signed).abs() < 1e-9,
        "undo restores the pre-flip side: {undone_signed}"
    );
    assert!((undone_normal.z + 1.0).abs() < 1e-9, "{undone_normal:?}");
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn a_zero_face_distance_mate_rejects_mateflip_without_writing() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    mate(&mut controller, MateKind::Distance, Some(0.0)).expect("MATE DISTANCE 0");
    let first = plane_face(&controller, 100, 0);
    let (zero_anchor, zero_normal) = plane_face(&controller, 101, 0);
    let signed = signed_separation(first, zero_anchor);
    assert!(signed.abs() < 1e-9, "the faces are coplanar: {signed}");
    assert!(
        (zero_normal.z + 1.0).abs() < 1e-9,
        "the faces are anti-parallel: {zero_normal:?}"
    );
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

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
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before, "zero writes");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component is unchanged",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "the second component is unchanged",
    );
}

#[test]
fn distance_refuses_axis_face_sub_elements_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let face = "brep:face:0/0";
    let cases: [DistanceRefsCase<'_>; 2] = [
        ([(102, Some(face)), (101, Some(face))], "axis-face"),
        ([(100, Some(face)), (102, Some(face))], "face-axis"),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = mate(&mut controller, MateKind::Distance, Some(5.0)).expect_err(label);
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
fn distance_keeps_the_three_element_and_value_rejections() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102];
    let before: Vec<BodyPlacement> = bodies
        .iter()
        .map(|id| body_placement(&controller, *id))
        .collect();
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[
            (100, Some("brep:face:0/0")),
            (101, Some("brep:face:0/0")),
            (102, Some("brep:face:0/1")),
        ],
    );
    let error = mate(&mut controller, MateKind::Distance, Some(5.0)).expect_err("three elements");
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

    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let error = mate(&mut controller, MateKind::Distance, Some(-5.0)).expect_err("negative value");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.invalid_value")
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    let after: Vec<BodyPlacement> = bodies
        .iter()
        .map(|id| body_placement(&controller, *id))
        .collect();
    for (index, id) in bodies.iter().enumerate() {
        assert_same_placement(
            &before[index],
            &after[index],
            &format!("body {id} is untouched"),
        );
    }
}

#[test]
fn a_flipped_face_distance_mate_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    mate(&mut controller, MateKind::Distance, Some(5.0)).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let saved_first = plane_face(&controller, 100, 0);
    let (saved_anchor, saved_normal) = plane_face(&controller, 101, 0);
    let saved_signed = signed_separation(saved_first, saved_anchor);
    assert!(
        (saved_signed + 5.0).abs() < 1e-9,
        "the fixture is flipped onto the negative side: {saved_signed}"
    );
    assert!((saved_normal.z + 1.0).abs() < 1e-9, "{saved_normal:?}");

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
            Some("distance face".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let reopened_first = plane_face(&reopened, 100, 0);
    let (reopened_anchor, reopened_normal) = plane_face(&reopened, 101, 0);
    let reopened_signed = signed_separation(reopened_first, reopened_anchor);
    assert!(
        (reopened_signed + 5.0).abs() < 1e-9,
        "reopen solves on the saved flipped side: {reopened_signed}"
    );
    assert!((reopened_signed - saved_signed).abs() < 1e-9);
    assert!(
        (reopened_normal.z + 1.0).abs() < 1e-9,
        "{reopened_normal:?}"
    );
    assert!(
        length(sub(reopened_anchor, saved_anchor)) < 1e-9,
        "reopen leaves the saved geometry in place"
    );

    // The reopened row resolves to two planar faces again and re-solves as a
    // no-op on the saved side.
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let again =
        mate(&mut reopened, MateKind::Distance, Some(5.0)).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened flipped face distance is already settled"
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let (again_anchor, _) = plane_face(&reopened, 101, 0);
    let again_signed = signed_separation(reopened_first, again_anchor);
    assert!(
        (again_signed + 5.0).abs() < 1e-9,
        "the settled solve keeps the flipped side: {again_signed}"
    );
}
