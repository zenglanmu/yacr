
#[test]
fn a_cylinder_axis_angle_mate_rotates_only_to_the_requested_angle_and_is_idempotent() {
    let mut controller = controller_with(database());
    let a_before = body_placement(&controller, 100);
    let (a_anchor, a_axis) = body_axis(&controller, 100);
    let b_before = body_placement(&controller, 101);
    let (b_anchor_before, b_axis_before) = body_axis(&controller, 101);
    let initial = unsigned_angle(b_axis_before, a_axis);
    assert!(
        (initial - 0.6).abs() < 1e-6,
        "the initial axis angle is 0.6 radians: {initial}"
    );
    // The 30-degree target lies in the plane spanned by the two axes and keeps
    // the side the second axis is currently on.
    let projection = dot(b_axis_before, a_axis);
    let in_plane = unit(sub(b_axis_before, scale(a_axis, projection)));
    let requested = 30.0_f64.to_radians();
    let expected = add(
        scale(a_axis, requested.cos()),
        scale(in_plane, requested.sin()),
    );
    let depth = undo_depth(&controller);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let outcome = angle_mate(&mut controller, 30.0).expect("angle axis mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate_row = &controller.session.assembly_mates[0];
    assert_eq!(mate_row.kind, MateKind::Angle);
    assert_eq!(mate_row.value, Some(30.0));
    assert!(!mate_row.flipped);
    assert_eq!(
        mate_row.sub_elements,
        vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())]
    );

    let (a_anchor_after, a_axis_after) = body_axis(&controller, 100);
    assert!(length(sub(a_anchor_after, a_anchor)) < 1e-9);
    assert!(length(sub(a_axis_after, a_axis)) < 1e-9);
    assert_same_placement(
        &a_before,
        &body_placement(&controller, 100),
        "the first body is unchanged",
    );
    let (b_anchor_after, b_axis_after) = body_axis(&controller, 101);
    assert!(
        length(sub(b_anchor_after, b_anchor_before)) < 1e-9,
        "the angle axis mate only rotates: the second anchor translates nowhere"
    );
    assert_same_translation(
        &b_before,
        &body_placement(&controller, 101),
        "the angle axis mate only rotates: the second placement translation stays",
    );
    let after = unsigned_angle(b_axis_after, a_axis);
    assert!(
        (after - requested).abs() < 1e-6,
        "the axes are at the requested angle: {after}"
    );
    assert!(
        (dot(b_axis_after, expected) - 1.0).abs() < 1e-6,
        "the target is the in-plane direction on the current side: {b_axis_after:?} vs {expected:?}"
    );
    assert_eq!(
        undo_depth(&controller),
        depth + 1,
        "one transaction / one undo"
    );

    // Re-solving the same pair is a no-op and does not duplicate the row.
    let settled = angle_mate(&mut controller, 30.0).expect("settled angle axis mate");
    assert!(settled.objects.is_empty(), "a settled pair writes nothing");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth + 1);
    let (_, b_axis_settled) = body_axis(&controller, 101);
    assert!(
        (dot(b_axis_settled, expected) - 1.0).abs() < 1e-6,
        "the settled axis stays at the target: {b_axis_settled:?}"
    );

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    assert_same_placement(
        &b_before,
        &body_placement(&controller, 101),
        "undo restores the pre-mate placement",
    );
    let (b_anchor_undo, b_axis_undo) = body_axis(&controller, 101);
    assert!(length(sub(b_anchor_undo, b_anchor_before)) < 1e-9);
    assert!((dot(b_axis_undo, b_axis_before) - 1.0).abs() < 1e-9);
    assert_eq!(undo_depth(&controller), depth);
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row survives undo"
    );
}

#[test]
fn a_slanted_axis_angle_mate_rotates_to_the_requested_angle_on_its_current_side() {
    let mut controller = controller_with(database());
    let (_, first_axis) = body_axis(&controller, 100);
    let (second_anchor_before, second_before) = body_axis(&controller, 106);
    let initial = unsigned_angle(second_before, first_axis);
    assert!(
        (initial - std::f64::consts::FRAC_PI_3).abs() < 1e-6,
        "the initial axis angle is 60 degrees: {initial}"
    );
    let projection = dot(second_before, first_axis);
    let in_plane = unit(sub(second_before, scale(first_axis, projection)));
    let requested = 30.0_f64.to_radians();
    let expected = add(
        scale(first_axis, requested.cos()),
        scale(in_plane, requested.sin()),
    );
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (106, Some("brep:face:0/0"))],
    );
    angle_mate(&mut controller, 30.0).expect("angle axis mate");
    let (second_anchor_after, second_after) = body_axis(&controller, 106);
    let after = unsigned_angle(second_after, first_axis);
    assert!(
        (after - requested).abs() < 1e-6,
        "the slanted axis lands at 30 degrees: {after}"
    );
    assert!(
        (dot(second_after, expected) - 1.0).abs() < 1e-6,
        "the slanted axis rotates to the target on its current side: {second_after:?} vs {expected:?}"
    );
    assert!(
        length(sub(second_anchor_after, second_anchor_before)) < 1e-9,
        "the slanted angle axis mate only rotates about the anchor"
    );
}

#[test]
fn cylinder_and_cone_axes_take_a_forty_five_degree_angle_in_either_order_and_two_cones_too() {
    let requested = 45.0_f64.to_radians();
    for (first, second, label) in [
        (100u128, 102u128, "cylinder then cone"),
        (102, 100, "cone then cylinder"),
        (102, 104, "cone then cone"),
        (104, 102, "cone then cone reversed"),
    ] {
        let mut controller = controller_with(database());
        let first_placement = body_placement(&controller, first);
        let (first_anchor, first_axis) = body_axis(&controller, first);
        let (second_anchor_before, second_axis_before) = body_axis(&controller, second);
        let initial = unsigned_angle(second_axis_before, first_axis);
        assert!(
            (initial - requested).abs() > 1e-3,
            "{label}: the initial axes are not already at 45 degrees: {initial}"
        );
        select(
            &mut controller,
            &[
                (first, Some("brep:face:0/0")),
                (second, Some("brep:face:0/0")),
            ],
        );
        let outcome =
            angle_mate(&mut controller, 45.0).unwrap_or_else(|error| panic!("{label}: {error}"));
        assert!(has_diagnostic(&outcome, "assembly.mate.applied"), "{label}");
        let (second_anchor_after, second_axis_after) = body_axis(&controller, second);
        let after = unsigned_angle(second_axis_after, first_axis);
        assert!(
            (after - requested).abs() < 1e-6,
            "{label}: the axes are at 45 degrees: {after}"
        );
        assert!(
            length(sub(second_anchor_after, second_anchor_before)) < 1e-9,
            "{label}: only rotation, the second anchor stays put"
        );
        assert!(
            length(sub(body_axis(&controller, first).0, first_anchor)) < 1e-9,
            "{label}: the first anchor is unchanged"
        );
        assert_same_placement(&first_placement, &body_placement(&controller, first), label);
        assert_eq!(controller.session.assembly_mates[0].kind, MateKind::Angle);
        assert_eq!(
            controller.session.assembly_mates[0].value,
            Some(45.0),
            "{label}"
        );
    }
}

#[test]
fn mateflip_mirrors_an_axis_angle_pair_to_the_other_side_and_undo_keeps_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    angle_mate(&mut controller, 30.0).expect("angle axis mate");
    let z = p(0.0, 0.0, 1.0);
    let requested = 30.0_f64.to_radians();
    let (anchor0, dir0) = body_axis(&controller, 101);
    assert!(
        (unsigned_angle(dir0, z) - requested).abs() < 1e-6,
        "the initial solve lands at 30 degrees: {dir0:?}"
    );
    let depth = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let (anchor1, dir1) = body_axis(&controller, 101);
    assert!(
        (unsigned_angle(dir1, z) - requested).abs() < 1e-6,
        "the flipped axis keeps the same unsigned angle: {dir1:?}"
    );
    assert!(
        length(sub(add(dir1, dir0), scale(z, 2.0 * requested.cos()))) < 1e-6,
        "the flip mirrors the axis across the first axis at the same angle: {dir1:?} vs {dir0:?}"
    );
    assert!(
        dir0.y * dir1.y < 0.0,
        "the flipped axis is on the other side of the first axis: {dir1:?}"
    );
    assert!(
        length(sub(anchor1, anchor0)) < 1e-9,
        "the flip rotates about the second anchor"
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth + 1);
    let message = applied_message(&outcome);
    assert!(message.contains("angle"), "{message}");
    assert!(message.contains("flipped=true"), "{message}");

    let outcome = mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    let (_, dir2) = body_axis(&controller, 101);
    assert!(
        length(sub(dir2, dir0)) < 1e-9,
        "the second flip returns to the first side: {dir2:?} vs {dir0:?}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    let message = applied_message(&outcome);
    assert!(message.contains("mate 1 of 1"), "{message}");
    assert!(message.contains("flipped=false"), "{message}");

    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    let (_, dir_again) = body_axis(&controller, 101);
    assert!(
        length(sub(dir_again, dir1)) < 1e-9,
        "flipping again mirrors back to the other side: {dir_again:?} vs {dir1:?}"
    );
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (anchor_undo, dir_undo) = body_axis(&controller, 101);
    assert!(
        length(sub(dir_undo, dir0)) < 1e-9,
        "undo restores the pre-flip geometry: {dir_undo:?} vs {dir0:?}"
    );
    assert!(length(sub(anchor_undo, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps the flipped flag"
    );
}

#[test]
fn a_flipped_axis_angle_mate_survives_reopen_and_keeps_its_angle_and_side() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    angle_mate(&mut controller, 30.0).expect("angle axis mate");
    let z = p(0.0, 0.0, 1.0);
    let requested = 30.0_f64.to_radians();
    let (_, unflipped) = body_axis(&controller, 101);
    mateflip(&mut controller).expect("MATEFLIP");
    let (anchor_before, dir_before) = body_axis(&controller, 101);
    assert!(
        length(sub(
            add(dir_before, unflipped),
            scale(z, 2.0 * requested.cos())
        )) < 1e-6,
        "the stored side is the mirrored one: {dir_before:?} vs {unflipped:?}"
    );
    assert!(controller.session.assembly_mates[0].flipped);

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "angle");
    assert_eq!(rows[0]["value"], serde_json::json!(30.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("axis-angle".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Angle);
    assert_eq!(
        reopened.session.assembly_mates[0].value,
        Some(30.0),
        "reopen keeps the angle value"
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor_reopened, dir_reopened) = body_axis(&reopened, 101);
    assert!(
        length(sub(dir_reopened, dir_before)) < 1e-9,
        "reopen keeps the flipped axis direction: {dir_reopened:?} vs {dir_before:?}"
    );
    assert!(
        (unsigned_angle(dir_reopened, z) - requested).abs() < 1e-6,
        "reopen keeps the axes at 30 degrees: {dir_reopened:?}"
    );
    assert!(
        length(sub(anchor_reopened, anchor_before)) < 1e-9,
        "reopen keeps the moved anchor"
    );

    // The reopened steady state is already satisfied and writes nothing.
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let depth = undo_depth(&reopened);
    let settled = angle_mate(&mut reopened, 30.0).expect("settled angle axis mate");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
}

#[test]
fn angle_axis_refuses_invalid_values_and_mixed_references_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102, 103, 104, 105, 106];
    let placements_before: Vec<_> = bodies
        .iter()
        .map(|id| body_placement(&controller, *id))
        .collect();
    let depth = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    for value in [None, Some(-1.0), Some(180.5), Some(f64::NAN)] {
        let error = angle_mate_with_value(&mut controller, value).expect_err("invalid angle value");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.invalid_value")
            ),
            "{value:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{value:?}");
        assert_eq!(undo_depth(&controller), depth, "{value:?}");
    }

    let cases: [[(u128, Option<&str>); 2]; 5] = [
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/0"))],
        [(100, Some("brep:face:0/0")), (103, Some("brep:face:0/0"))],
        [(103, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
        [(103, Some("brep:face:0/0")), (105, Some("brep:face:0/0"))],
    ];
    for refs in cases {
        select(&mut controller, &refs);
        let error = angle_mate(&mut controller, 30.0).expect_err("invalid angle reference");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{refs:?}");
        assert_eq!(undo_depth(&controller), depth, "{refs:?}");
    }
    for (index, id) in bodies.iter().enumerate() {
        assert_same_placement(
            &placements_before[index],
            &body_placement(&controller, *id),
            &format!("body {id} is untouched"),
        );
    }
}

#[test]
fn mateflip_refuses_degenerate_axis_angle_flips_without_writing() {
    for degrees in [0.0_f64, 180.0] {
        let mut controller = controller_with(database());
        select(
            &mut controller,
            &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
        );
        angle_mate(&mut controller, degrees)
            .unwrap_or_else(|error| panic!("MATE ANGLE {degrees}: {error}"));
        let (anchor_before, before) = body_axis(&controller, 101);
        let depth_before = undo_depth(&controller);

        let error = mateflip(&mut controller).expect_err("no other side");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains(
                        "mateflip.unsupported_reference: the last angle mate has no flipped solution"
                    )
            ),
            "{degrees}: {error}"
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(undo_depth(&controller), depth_before, "zero writes");
        let (anchor_after, after) = body_axis(&controller, 101);
        assert!(
            length(sub(after, before)) < 1e-9,
            "the geometry is unchanged"
        );
        assert!(
            length(sub(anchor_after, anchor_before)) < 1e-9,
            "the anchor is unchanged"
        );
    }
}
