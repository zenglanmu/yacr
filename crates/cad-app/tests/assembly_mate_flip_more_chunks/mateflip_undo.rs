
#[test]
fn mateflip_undo_restores_an_angle_flip_geometry_but_keeps_the_flag() {
    let mut controller = controller_with(body_database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/3")), (101, Some("brep:face:0/3"))],
    );
    mate_spec(&mut controller, MateKind::Angle, Some(60.0)).expect("MATE ANGLE 60");
    mateflip(&mut controller).expect("MATEFLIP");
    let (_, flipped) = box_plane(&controller, 101, 3);
    assert!(flipped.z < -0.8, "{flipped:?}");

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (_, restored) = box_plane(&controller, 101, 3);
    assert_normal(restored, q60(), "undo restores the pre-flip geometry");
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn flipping_a_face_perpendicular_mate_takes_the_other_ninety_degree_side() {
    let mut controller = controller_with(body_database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/3")), (101, Some("brep:face:0/3"))],
    );
    mate_spec(&mut controller, MateKind::Perpendicular, None).expect("MATE PERPENDICULAR");
    let (_, first_normal) = box_plane(&controller, 100, 3);
    let (anchor, normal) = box_plane(&controller, 101, 3);
    assert_normal(normal, p(0.0, 0.0, 1.0), "the initial perpendicular solve");
    assert!(
        dot(first_normal, normal).abs() < 1e-9,
        "still perpendicular"
    );

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let (_, flipped) = box_plane(&controller, 101, 3);
    assert_normal(flipped, p(0.0, 0.0, -1.0), "the perpendicular flips sides");
    assert!(
        dot(first_normal, flipped).abs() < 1e-9,
        "the flipped normal is still strictly perpendicular"
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert!(applied_angle_diagnostic(&outcome, "perpendicular"));
    let (anchor_flipped, _) = box_plane(&controller, 101, 3);
    assert_point(anchor_flipped, anchor, "the face anchor stays fixed");

    mateflip(&mut controller).expect("MATEFLIP back");
    let (_, back) = box_plane(&controller, 101, 3);
    assert_normal(back, p(0.0, 0.0, 1.0), "the second perpendicular flip");
    assert!(!controller.session.assembly_mates[0].flipped);

    mateflip(&mut controller).expect("MATEFLIP third");
    let (_, third) = box_plane(&controller, 101, 3);
    assert_normal(third, p(0.0, 0.0, -1.0), "flipped once more");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (_, after_undo) = box_plane(&controller, 101, 3);
    assert_normal(after_undo, p(0.0, 0.0, 1.0), "undo restores the pre-flip");
    assert!(controller.session.assembly_mates[0].flipped);
}

#[test]
fn flipping_an_origin_angle_mate_mirrors_the_local_x_axis() {
    let mut controller = controller_with(insert_database());
    select_components(&mut controller, &[30, 31]);
    mate_spec(&mut controller, MateKind::Angle, Some(45.0)).expect("MATE ANGLE 45");
    let expected = 45.0_f64.to_radians();
    let axis = x_axis(&controller, 31);
    assert_point(
        axis,
        p(expected.cos(), expected.sin(), 0.0),
        "the initial origin angle solve",
    );
    let at_before = insertion(&controller, 31);
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let axis = x_axis(&controller, 31);
    assert_point(
        axis,
        p(expected.cos(), -expected.sin(), 0.0),
        "the flip mirrors local X to the other side at the same angle",
    );
    assert_point(
        insertion(&controller, 31),
        at_before,
        "the flip rotates about the insertion point",
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);
    assert!(applied_angle_diagnostic(&outcome, "angle"));

    mateflip(&mut controller).expect("MATEFLIP back");
    let axis = x_axis(&controller, 31);
    assert_point(
        axis,
        p(expected.cos(), expected.sin(), 0.0),
        "the second flip mirrors back",
    );
    assert!(!controller.session.assembly_mates[0].flipped);
}

#[test]
fn flipping_an_origin_perpendicular_mate_mirrors_the_local_x_axis() {
    let mut controller = controller_with(insert_database());
    select_components(&mut controller, &[30, 31]);
    mate_spec(&mut controller, MateKind::Perpendicular, None).expect("MATE PERPENDICULAR");
    let axis = x_axis(&controller, 31);
    assert_point(
        axis,
        p(0.0, 1.0, 0.0),
        "the initial origin perpendicular solve",
    );
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let axis = x_axis(&controller, 31);
    assert_point(axis, p(0.0, -1.0, 0.0), "the other perpendicular side");
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);
    assert!(applied_angle_diagnostic(&outcome, "perpendicular"));

    mateflip(&mut controller).expect("MATEFLIP back");
    let axis = x_axis(&controller, 31);
    assert_point(axis, p(0.0, 1.0, 0.0), "the second flip mirrors back");
    assert!(!controller.session.assembly_mates[0].flipped);

    mateflip(&mut controller).expect("MATEFLIP third");
    let axis = x_axis(&controller, 31);
    assert_point(axis, p(0.0, -1.0, 0.0), "flipped once more");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let axis = x_axis(&controller, 31);
    assert_point(axis, p(0.0, 1.0, 0.0), "undo restores the pre-flip");
    assert!(controller.session.assembly_mates[0].flipped);
}

#[test]
fn flipping_an_origin_distance_mate_moves_the_component_to_the_opposite_side() {
    let mut controller = controller_with(insert_database());
    select_components(&mut controller, &[30, 31]);
    mate_spec(&mut controller, MateKind::Distance, Some(5.0)).expect("MATE DISTANCE 5");
    let sqrt29 = 29.0_f64.sqrt();
    let expected = p(25.0 / sqrt29, 10.0 / sqrt29, 0.0);
    assert_point(
        insertion(&controller, 31),
        expected,
        "the initial distance solve keeps the A->B direction at 5 units",
    );
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let at = insertion(&controller, 31);
    assert_point(
        at,
        p(-expected.x, -expected.y, 0.0),
        "the flip puts B on the opposite side of A at the same separation",
    );
    assert!((at.x.hypot(at.y) - 5.0).abs() < 1e-9, "{at:?}");
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied"
                && diagnostic.message.contains("distance")
                && diagnostic.message.contains("flipped=true")
        }),
        "the diagnostic names the distance kind and flipped=true"
    );

    mateflip(&mut controller).expect("MATEFLIP back");
    assert_point(
        insertion(&controller, 31),
        expected,
        "the second flip returns to the original side",
    );
    assert!(!controller.session.assembly_mates[0].flipped);

    mateflip(&mut controller).expect("MATEFLIP third");
    assert_point(
        insertion(&controller, 31),
        p(-expected.x, -expected.y, 0.0),
        "flipped once more",
    );
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_point(
        insertion(&controller, 31),
        expected,
        "undo restores the pre-flip geometry",
    );
    assert!(controller.session.assembly_mates[0].flipped);
}

#[test]
fn mateflip_refuses_degenerate_face_angle_flips_without_writing() {
    for degrees in [0.0_f64, 180.0] {
        let mut controller = controller_with(body_database());
        select(
            &mut controller,
            &[(100, Some("brep:face:0/3")), (101, Some("brep:face:0/3"))],
        );
        mate_spec(&mut controller, MateKind::Angle, Some(degrees))
            .unwrap_or_else(|error| panic!("MATE ANGLE {degrees}: {error}"));
        let (anchor_before, before) = box_plane(&controller, 101, 3);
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
        let (anchor_after, after) = box_plane(&controller, 101, 3);
        assert_normal(after, before, "the geometry is unchanged");
        assert_point(anchor_after, anchor_before, "the anchor is unchanged");
    }
}

#[test]
fn mateflip_refuses_degenerate_origin_angles_and_zero_distance_without_writing() {
    for (kind, value, token) in [
        (MateKind::Angle, Some(0.0), "angle"),
        (MateKind::Angle, Some(180.0), "angle"),
        (MateKind::Distance, Some(0.0), "distance"),
    ] {
        let mut controller = controller_with(insert_database());
        select_components(&mut controller, &[30, 31]);
        mate_spec(&mut controller, kind, value)
            .unwrap_or_else(|error| panic!("MATE {kind:?} {value:?}: {error}"));
        let at_before = insertion(&controller, 31);
        let axis_before = x_axis(&controller, 31);
        let depth_before = undo_depth(&controller);

        let error = mateflip(&mut controller).expect_err("no other side");
        let marker = format!(
            "mateflip.unsupported_reference: the last {token} mate has no flipped solution"
        );
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains(&marker)),
            "{kind:?} {value:?}: {error}"
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(undo_depth(&controller), depth_before, "zero writes");
        assert_point(
            insertion(&controller, 31),
            at_before,
            "the insertion is unchanged",
        );
        assert_point(
            x_axis(&controller, 31),
            axis_before,
            "the axis is unchanged",
        );
    }
}

#[test]
fn mateflip_refuses_unresolvable_angle_and_sub_element_distance_references() {
    // A face key that does not resolve on the second body.
    let mut controller = controller_with(body_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Angle,
        components: vec![EntityId(100), EntityId(101)],
        value: Some(60.0),
        sub_elements: vec![Some("brep:face:0/3".into()), Some("brep:face:0/9".into())],
        flipped: false,
    }];
    let (anchor_before, normal_before) = box_plane(&controller, 101, 3);
    let depth_before = undo_depth(&controller);
    let error = mateflip(&mut controller).expect_err("the face reference does not resolve");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains(
                    "mateflip.unsupported_reference: the last angle mate has no flipped solution"
                )
        ),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before);
    let (anchor_after, normal_after) = box_plane(&controller, 101, 3);
    assert_normal(normal_after, normal_before, "unchanged");
    assert_point(anchor_after, anchor_before, "unchanged");

    // A sub-element distance row whose face keys do not resolve on the
    // INSERT components has no flipped solution.
    let mut controller = controller_with(insert_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Distance,
        components: vec![EntityId(30), EntityId(31)],
        value: Some(5.0),
        sub_elements: vec![Some("brep:face:0/3".into()), Some("brep:face:0/3".into())],
        flipped: false,
    }];
    let at_before = insertion(&controller, 31);
    let depth_before = undo_depth(&controller);
    let error = mateflip(&mut controller).expect_err("the face keys do not resolve");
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
    assert_eq!(undo_depth(&controller), depth_before);
    assert_point(insertion(&controller, 31), at_before, "unchanged");
}

#[test]
fn lock_lock_rotation_origin_coincident_and_symmetric_still_refuse_a_flip_by_kind() {
    for (kind, value) in [
        (MateKind::Lock, None),
        (MateKind::LockRotation, None),
        (MateKind::Coincident, None),
    ] {
        let mut controller = controller_with(insert_database());
        select_components(&mut controller, &[30, 31]);
        mate_spec(&mut controller, kind, value)
            .unwrap_or_else(|error| panic!("MATE {kind:?}: {error}"));
        let depth_before = undo_depth(&controller);
        let error = mateflip(&mut controller).expect_err("no flip alignment");
        let marker = format!("mateflip.unsupported_kind: {}", kind.token());
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains(&marker)),
            "{kind:?}: {error}"
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        assert_eq!(undo_depth(&controller), depth_before, "zero writes");
    }

    let mut controller = controller_with(body_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Symmetric,
        components: vec![EntityId(100), EntityId(101), EntityId(102)],
        value: None,
        sub_elements: vec![
            Some("brep:face:0/3".into()),
            Some("brep:face:0/3".into()),
            Some("brep:face:0/3".into()),
        ],
        flipped: false,
    }];
    let error = mateflip(&mut controller).expect_err("symmetric has no flip");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("mateflip.unsupported_kind: symmetric")
        ),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
}
