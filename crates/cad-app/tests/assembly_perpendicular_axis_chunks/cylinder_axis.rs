
#[test]
fn a_cylinder_axis_perpendicular_mate_rotates_only_and_undo_restores() {
    let mut controller = controller_with(database());
    let a_before = body_placement(&controller, 100);
    let (a_anchor, a_axis) = body_axis(&controller, 100);
    let b_before = body_placement(&controller, 101);
    let (b_anchor_before, b_axis_before) = body_axis(&controller, 101);
    assert!(
        dot(b_axis_before, a_axis).abs() > 1e-6,
        "initial axes are not perpendicular: {b_axis_before:?}"
    );
    // The 90-degree target lies in the plane spanned by the two axes and
    // keeps the current second axis's side of the first axis.
    let projection = dot(b_axis_before, a_axis);
    let in_plane = unit(p(
        b_axis_before.x - projection * a_axis.x,
        b_axis_before.y - projection * a_axis.y,
        b_axis_before.z - projection * a_axis.z,
    ));
    let depth = undo_depth(&controller);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let outcome = perpendicular(&mut controller).expect("perpendicular axis mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate_row = &controller.session.assembly_mates[0];
    assert_eq!(mate_row.kind, MateKind::Perpendicular);
    assert_eq!(mate_row.value, None);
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
        "perpendicular axis only rotates: the second anchor translates nowhere"
    );
    assert_same_translation(
        &b_before,
        &body_placement(&controller, 101),
        "perpendicular axis only rotates: the second placement translation stays",
    );
    assert!(
        dot(b_axis_after, a_axis).abs() < 1e-6,
        "the axes are perpendicular: {b_axis_after:?}"
    );
    assert!(
        (dot(b_axis_after, in_plane) - 1.0).abs() < 1e-6,
        "the target is the in-plane perpendicular closest to the initial axis: {b_axis_after:?} vs {in_plane:?}"
    );
    assert_eq!(
        undo_depth(&controller),
        depth + 1,
        "one transaction / one undo"
    );

    // Re-solving the same pair is a no-op and does not duplicate the row.
    let settled = perpendicular(&mut controller).expect("settled perpendicular axis mate");
    assert!(settled.objects.is_empty(), "a settled pair writes nothing");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth + 1);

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
fn cylinder_and_cone_axes_are_perpendicular_in_either_order_and_two_cones_too() {
    for (first, second, label) in [
        (100u128, 102u128, "cylinder then cone"),
        (102, 100, "cone then cylinder"),
        (102, 104, "cone then cone"),
    ] {
        let mut controller = controller_with(database());
        let first_placement = body_placement(&controller, first);
        let (first_anchor, first_axis) = body_axis(&controller, first);
        let (second_anchor_before, second_axis_before) = body_axis(&controller, second);
        assert!(
            dot(second_axis_before, first_axis).abs() > 1e-6,
            "{label}: initial axes are not perpendicular"
        );
        select(
            &mut controller,
            &[
                (first, Some("brep:face:0/0")),
                (second, Some("brep:face:0/0")),
            ],
        );
        perpendicular(&mut controller).expect(label);
        let (second_anchor_after, second_axis_after) = body_axis(&controller, second);
        assert!(
            dot(second_axis_after, first_axis).abs() < 1e-6,
            "{label}: the axes are perpendicular: {second_axis_after:?}"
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
        assert_eq!(
            controller.session.assembly_mates[0].kind,
            MateKind::Perpendicular
        );
    }
}

#[test]
fn mateflip_reverses_a_perpendicular_axis_pair_and_undo_keeps_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    perpendicular(&mut controller).expect("perpendicular axis mate");
    let z = p(0.0, 0.0, 1.0);
    let (anchor0, dir0) = body_axis(&controller, 101);
    assert!(dot(dir0, z).abs() < 1e-6, "{dir0:?}");
    let depth = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let (anchor1, dir1) = body_axis(&controller, 101);
    assert!(
        (dot(dir1, dir0) + 1.0).abs() < 1e-9,
        "the flipped perpendicular axis is reversed: {dir1:?}"
    );
    assert!(
        dot(dir1, z).abs() < 1e-6,
        "the flipped axis is still perpendicular: {dir1:?}"
    );
    assert!(
        length(sub(anchor1, anchor0)) < 1e-9,
        "the flip rotates about the second anchor"
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth + 1);
    let message = applied_message(&outcome);
    assert!(message.contains("perpendicular"), "{message}");
    assert!(message.contains("flipped=true"), "{message}");

    let outcome = mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    let (_, dir2) = body_axis(&controller, 101);
    assert!(
        (dot(dir2, dir0) - 1.0).abs() < 1e-9,
        "the second flip returns to the first perpendicular direction: {dir2:?}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    let message = applied_message(&outcome);
    assert!(message.contains("mate 1 of 1"), "{message}");
    assert!(message.contains("flipped=false"), "{message}");

    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    assert!((dot(body_axis(&controller, 101).1, dir0) + 1.0).abs() < 1e-9);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (anchor_undo, dir_undo) = body_axis(&controller, 101);
    assert!(
        (dot(dir_undo, dir0) - 1.0).abs() < 1e-9,
        "undo restores the pre-flip geometry: {dir_undo:?}"
    );
    assert!(length(sub(anchor_undo, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps the flipped flag"
    );
}

#[test]
fn a_flipped_perpendicular_axis_mate_survives_reopen_and_keeps_the_perpendicular_target() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    perpendicular(&mut controller).expect("perpendicular axis mate");
    let z = p(0.0, 0.0, 1.0);
    let (_, dir0) = body_axis(&controller, 101);
    mateflip(&mut controller).expect("MATEFLIP");
    let (anchor_before, dir_before) = body_axis(&controller, 101);
    assert!((dot(dir_before, dir0) + 1.0).abs() < 1e-9);
    assert!(dot(dir_before, z).abs() < 1e-6);
    assert!(controller.session.assembly_mates[0].flipped);

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "perpendicular");
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert!(rows[0].get("value").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("perpendicular-axis".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Perpendicular
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor_reopened, dir_reopened) = body_axis(&reopened, 101);
    assert!(
        (dot(dir_reopened, dir0) + 1.0).abs() < 1e-9,
        "reopen keeps the flipped perpendicular direction: {dir_reopened:?}"
    );
    assert!(
        dot(dir_reopened, z).abs() < 1e-6,
        "reopen keeps the axes perpendicular: {dir_reopened:?}"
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
    let settled = perpendicular(&mut reopened).expect("settled perpendicular axis mate");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn perpendicular_refuses_axis_mixed_sphere_centre_and_mixed_face_references_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102, 103, 104, 105];
    let placements_before: Vec<_> = bodies
        .iter()
        .map(|id| body_placement(&controller, *id))
        .collect();
    let depth = undo_depth(&controller);
    let cases: [[(u128, Option<&str>); 2]; 5] = [
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/0"))],
        [(100, Some("brep:face:0/0")), (103, Some("brep:face:0/0"))],
        [(103, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
        [(103, Some("brep:face:0/0")), (105, Some("brep:face:0/0"))],
    ];
    for refs in cases {
        select(&mut controller, &refs);
        let error = perpendicular(&mut controller).expect_err("invalid perpendicular reference");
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
