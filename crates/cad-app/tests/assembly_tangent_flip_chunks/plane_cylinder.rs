
#[test]
fn a_plane_cylinder_tangent_flip_switches_sides_keeps_undo_geometry_and_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = box_plane(&controller, 101, 4);
    let (before_anchor, before_direction, radius) = cylinder_axis(&controller, 100);
    let before_signed = dot(sub(before_anchor, plane_anchor), plane_normal);
    assert!((before_signed + radius).abs() < 1e-9, "{before_signed}");
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied"
                && diagnostic.message.contains("tangent")
                && diagnostic.message.contains("flipped=true")
        }),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_direction, flipped_radius) = cylinder_axis(&controller, 100);
    assert!((flipped_radius - radius).abs() < 1e-9);
    let flipped_signed = dot(sub(flipped_anchor, plane_anchor), plane_normal);
    assert!(
        (flipped_signed - radius).abs() < 1e-9,
        "distance = radius on the opposite side: {flipped_signed}"
    );
    assert!(
        dot(flipped_direction, plane_normal).abs() < 1e-9,
        "the axis stays parallel to the plane: {flipped_direction:?}"
    );
    assert!(
        (flipped_direction.z - 1.0).abs() < 1e-9,
        "the axis direction is unchanged: {flipped_direction:?}"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(
        back.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied"
                && diagnostic.message.contains("tangent")
                && diagnostic.message.contains("flipped=false")
        }),
        "{:?}",
        back.diagnostics
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, _, _) = cylinder_axis(&controller, 100);
    let back_signed = dot(sub(back_anchor, plane_anchor), plane_normal);
    assert!(
        (back_signed - before_signed).abs() < 1e-9,
        "the second flip returns to the original side: {back_signed}"
    );
    let (_, back_direction, _) = cylinder_axis(&controller, 100);
    assert!(
        length(sub(back_direction, before_direction)) < 1e-9,
        "the second flip keeps the original axis direction"
    );

    // A further flip moves back to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    let (third_anchor, _, _) = cylinder_axis(&controller, 100);
    let third_signed = dot(sub(third_anchor, plane_anchor), plane_normal);
    assert!((third_signed - radius).abs() < 1e-9, "{third_signed}");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, _, _) = cylinder_axis(&controller, 100);
    let undone_signed = dot(sub(undone_anchor, plane_anchor), plane_normal);
    assert!(
        (undone_signed - before_signed).abs() < 1e-9,
        "undo restores the pre-flip side: {undone_signed}"
    );
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn a_plane_cylinder_tangent_flip_switches_sides_in_either_order() {
    let orders: [[(u128, Option<&str>); 2]; 2] = [
        // plane first, cylinder second
        [(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))],
        // cylinder first, plane second
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/3"))],
    ];
    for refs in orders {
        let mut controller = controller_with(database());
        select(&mut controller, &refs);
        tangent(&mut controller).expect("tangent mate");
        let face = if refs[0].0 == 101 { 4 } else { 3 };
        let (plane_anchor, plane_normal) = box_plane(&controller, 101, face);
        let (axis_anchor, axis_direction, radius) = cylinder_axis(&controller, 100);
        let before_signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
        assert!(
            (before_signed.abs() - radius).abs() < 1e-9,
            "{refs:?}: distance = radius on the current side: {before_signed}"
        );
        assert!(dot(axis_direction, plane_normal).abs() < 1e-9, "{refs:?}");

        mateflip(&mut controller).unwrap_or_else(|error| panic!("{refs:?}: {error}"));
        assert!(controller.session.assembly_mates[0].flipped, "{refs:?}");
        let (plane_anchor, plane_normal) = box_plane(&controller, 101, face);
        let (axis_anchor, axis_direction, flipped_radius) = cylinder_axis(&controller, 100);
        let flipped_signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
        assert!(
            (flipped_radius - radius).abs() < 1e-9,
            "{refs:?}: scaled radius changed"
        );
        assert!(
            (flipped_signed.abs() - radius).abs() < 1e-9,
            "{refs:?}: the flipped side distance = radius: {flipped_signed}"
        );
        assert!(
            (flipped_signed + before_signed).abs() < 1e-9,
            "{refs:?}: the side reversed"
        );
        assert!(
            dot(axis_direction, plane_normal).abs() < 1e-9,
            "{refs:?}: the axis stays parallel to the plane"
        );

        mateflip(&mut controller).unwrap_or_else(|error| panic!("{refs:?}: {error}"));
        let (plane_anchor, plane_normal) = box_plane(&controller, 101, face);
        let (axis_anchor, _, _) = cylinder_axis(&controller, 100);
        let back_signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
        assert!(
            (back_signed - before_signed).abs() < 1e-9,
            "{refs:?}: the second flip returns: {back_signed}"
        );
    }
}

#[test]
fn two_cylinders_flip_between_external_and_internal_and_reopen_keeps_internal() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (110, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (first_anchor, first_direction, first_radius) = cylinder_axis(&controller, 100);
    let (second_anchor, second_direction, second_radius) = cylinder_axis(&controller, 110);
    assert!((first_radius - 3.0).abs() < 1e-9, "{first_radius}");
    assert!((second_radius - 1.0).abs() < 1e-9, "{second_radius}");
    let external = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(external) - (first_radius + second_radius)).abs() < 1e-9,
        "initial external distance = r1 + r2: {}",
        length(external)
    );
    let radial = unit(external);
    let along_before = dot(sub(second_anchor, first_anchor), first_direction);
    assert!((dot(second_direction, first_direction) - 1.0).abs() < 1e-9);
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied"
                && diagnostic.message.contains("tangent")
                && diagnostic.message.contains("flipped=true")
        }),
        "{:?}",
        outcome.diagnostics
    );
    assert!(controller.session.assembly_mates[0].flipped);
    let (second_anchor, second_direction, _) = cylinder_axis(&controller, 110);
    assert!((dot(second_direction, first_direction) - 1.0).abs() < 1e-9);
    let internal = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(internal) - (first_radius - second_radius).abs()).abs() < 1e-9,
        "internal distance = |r1 - r2|: {}",
        length(internal)
    );
    assert!(
        (dot(unit(internal), radial) - 1.0).abs() < 1e-9,
        "the radial side is kept: {:?} vs {radial:?}",
        unit(internal)
    );
    assert!(
        (dot(sub(second_anchor, first_anchor), first_direction) - along_before).abs() < 1e-9,
        "the axial slide is kept"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // Save/reopen while the row is flipped: the flipped row persists and
    // re-solves to the internal radius difference on the same radial side.
    let (first_anchor_saved, first_direction_saved, _) = cylinder_axis(&controller, 100);
    let (second_anchor_saved, _, _) = cylinder_axis(&controller, 110);
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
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
            Some("tangent flip".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_first_anchor, reopened_first_direction, _) = cylinder_axis(&reopened, 100);
    let (reopened_second_anchor, reopened_second_direction, _) = cylinder_axis(&reopened, 110);
    assert!(length(sub(reopened_first_anchor, first_anchor_saved)) < 1e-9);
    assert!(length(sub(reopened_first_direction, first_direction_saved)) < 1e-9);
    assert!(length(sub(reopened_second_anchor, second_anchor_saved)) < 1e-9);
    assert!((dot(reopened_second_direction, reopened_first_direction) - 1.0).abs() < 1e-9);
    let separation = axis_separation(
        reopened_first_anchor,
        reopened_first_direction,
        reopened_second_anchor,
    );
    assert!(
        (length(separation) - (first_radius - second_radius).abs()).abs() < 1e-9,
        "reopen keeps the internal tangency: {}",
        length(separation)
    );
    assert!((dot(unit(separation), radial) - 1.0).abs() < 1e-9);

    // Moving off the internal offset and reopening re-solves back to it.
    translate_body(&mut reopened, 110, scale(radial, 3.0));
    let (moved_anchor, _, _) = cylinder_axis(&reopened, 110);
    let moved = axis_separation(
        reopened_first_anchor,
        reopened_first_direction,
        moved_anchor,
    );
    assert!(
        (length(moved) - (first_radius - second_radius).abs()).abs() > 1e-6,
        "the moved cylinder is off internal tangency: {}",
        length(moved)
    );
    let snapshot = reopened.snapshot_document().expect("snapshot");
    let mut reopened_again = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened_again
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent flip moved".into()),
        )
        .expect("install");
    let (again_first_anchor, again_first_direction, _) = cylinder_axis(&reopened_again, 100);
    let (again_second_anchor, _, _) = cylinder_axis(&reopened_again, 110);
    let resolved = axis_separation(
        again_first_anchor,
        again_first_direction,
        again_second_anchor,
    );
    assert!(
        (length(resolved) - (first_radius - second_radius).abs()).abs() < 1e-9,
        "reopen re-solves to internal tangency: {}",
        length(resolved)
    );
    assert!((dot(unit(resolved), radial) - 1.0).abs() < 1e-9);

    // Back in the original controller: flip back to external, then flip once
    // more and undo: geometry returns to external while the toggled flag stays
    // in the session mate table.
    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (second_anchor, _, _) = cylinder_axis(&controller, 110);
    let external_again = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(external_again) - (first_radius + second_radius)).abs() < 1e-9,
        "the second flip returns to external: {}",
        length(external_again)
    );
    assert!((dot(unit(external_again), radial) - 1.0).abs() < 1e-9);

    mateflip(&mut controller).expect("third MATEFLIP");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (second_anchor, _, _) = cylinder_axis(&controller, 110);
    let undone = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(undone) - (first_radius + second_radius)).abs() < 1e-9,
        "undo restores the pre-flip external geometry: {}",
        length(undone)
    );
    assert!(controller.session.assembly_mates[0].flipped);
}

#[test]
fn the_cylinder_flip_uses_the_radius_difference_in_the_reverse_order() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(110, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (first_anchor, first_direction, first_radius) = cylinder_axis(&controller, 110);
    let (second_anchor, _, second_radius) = cylinder_axis(&controller, 100);
    let external = axis_separation(first_anchor, first_direction, second_anchor);
    assert!((first_radius - 1.0).abs() < 1e-9);
    assert!((second_radius - 3.0).abs() < 1e-9);
    assert!(
        (length(external) - 4.0).abs() < 1e-9,
        "{}",
        length(external)
    );
    let radial = unit(external);

    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (second_anchor, _, _) = cylinder_axis(&controller, 100);
    let internal = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(internal) - 2.0).abs() < 1e-9,
        "reverse order internal distance = |r1 - r2|: {}",
        length(internal)
    );
    assert!((dot(unit(internal), radial) - 1.0).abs() < 1e-9);

    mateflip(&mut controller).expect("MATEFLIP back");
    let (second_anchor, _, _) = cylinder_axis(&controller, 100);
    let external_again = axis_separation(first_anchor, first_direction, second_anchor);
    assert!((length(external_again) - 4.0).abs() < 1e-9);
}

#[test]
fn equal_radius_cylinders_refuse_the_internal_flip_without_writing() {
    let mut controller = controller_with(equal_radius_database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (110, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let before_first = cylinder_axis(&controller, 100);
    let before_second = cylinder_axis(&controller, 110);
    let depth_before = undo_depth(&controller);

    let error = mateflip(&mut controller).expect_err("equal radii have no internal tangency");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before);
    let after_first = cylinder_axis(&controller, 100);
    let after_second = cylinder_axis(&controller, 110);
    assert!(length(sub(after_first.0, before_first.0)) < 1e-9);
    assert!(length(sub(after_first.1, before_first.1)) < 1e-9);
    assert!(length(sub(after_second.0, before_second.0)) < 1e-9);
    assert!(length(sub(after_second.1, before_second.1)) < 1e-9);
}

#[test]
fn cone_against_a_cone_reference_flips_to_the_other_tangent_plane_family() {
    let mut controller = controller_with(cone_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Tangent,
        components: vec![EntityId(100), EntityId(103)],
        value: None,
        sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
        flipped: false,
    }];
    let before_first = cone_axis(&controller, 100);
    let before_second = cone_axis(&controller, 103);
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("the second cone moves to the flipped family");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "mateflip.applied"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // The first cone stays fixed. Both cones have half angle atan2(0.6, 0.8)
    // (sin 0.6, cos 0.8) and apexes (0, 0, -4) and (5, 0, -4). The flipped
    // family (s = -1) has n = (0, 0.8, -0.6), contact ruling
    // r = (0, 0.6, 0.8), target axis d2' = -s sin(theta2) n + cos(theta2) r
    // = (0, 0.96, 0.28), and the projection t = (A2 - A1) . r = 0 falls back
    // to t = 1, so A2' = A1 + r = (0, 0.6, -3.2). Face 0's reference-section
    // origin is apex + 4 * axis = (5, 0, 0), landing at A2' + 4 d2'
    // = (0, 4.44, -2.08).
    let after_first = cone_axis(&controller, 100);
    assert!(length(sub(after_first.0, before_first.0)) < 1e-9);
    assert!(length(sub(after_first.1, before_first.1)) < 1e-9);
    let after_second = cone_axis(&controller, 103);
    assert!(
        length(sub(after_second.0, p(0.0, 4.44, -2.08))) < 1e-9,
        "{:?}",
        after_second.0
    );
    assert!(
        length(sub(after_second.1, p(0.0, 0.96, 0.28))) < 1e-9,
        "{:?}",
        after_second.1
    );
    assert!(
        length(sub(after_second.0, before_second.0)) > 1e-6,
        "the second cone moved onto the common ruling"
    );
    assert!(
        length(sub(after_second.1, before_second.1)) > 1e-6,
        "the second cone axis rotated onto P's other side"
    );
}

#[test]
fn cone_against_a_cylinder_reference_refuses_the_flip_without_writing() {
    let mut controller = controller_with(cone_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Tangent,
        components: vec![EntityId(100), EntityId(102)],
        value: None,
        sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
        flipped: false,
    }];
    let before_cone = cone_axis(&controller, 100);
    let before_cone_second = cone_axis(&controller, 103);
    let before_box = box_plane(&controller, 101, 4);
    let before_cylinder = cylinder_axis(&controller, 102);
    let depth_before = undo_depth(&controller);

    let error = mateflip(&mut controller).expect_err("cone first has no flipped solution");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before);
    let after_cone = cone_axis(&controller, 100);
    let after_cone_second = cone_axis(&controller, 103);
    let after_box = box_plane(&controller, 101, 4);
    let after_cylinder = cylinder_axis(&controller, 102);
    assert!(length(sub(after_cone.0, before_cone.0)) < 1e-9);
    assert!(length(sub(after_cone.1, before_cone.1)) < 1e-9);
    assert!(length(sub(after_cone_second.0, before_cone_second.0)) < 1e-9);
    assert!(length(sub(after_cone_second.1, before_cone_second.1)) < 1e-9);
    assert!(length(sub(after_box.0, before_box.0)) < 1e-9);
    assert!(length(sub(after_box.1, before_box.1)) < 1e-9);
    assert!(length(sub(after_cylinder.0, before_cylinder.0)) < 1e-9);
    assert!(length(sub(after_cylinder.1, before_cylinder.1)) < 1e-9);
}
