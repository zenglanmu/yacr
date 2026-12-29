
#[test]
fn a_plane_sphere_tangent_moves_the_second_sphere_to_the_current_side() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 101);
    let sphere_before = body_placement(&controller, 100);
    let (center_before, radius) = sphere_face(&controller, 100);
    assert!((radius - 3.0).abs() < 1e-9, "{radius}");
    assert!((center_before.z - 10.0).abs() < 1e-9, "{center_before:?}");
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate = &controller.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Tangent);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.sub_elements,
        vec![
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );

    let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
    let (center_after, radius_after) = sphere_face(&controller, 100);
    assert!((radius_after - 3.0).abs() < 1e-9, "{radius_after}");
    let signed = signed_center_distance(center_after, plane_anchor, plane_normal);
    assert!(
        (signed - radius).abs() < 1e-9,
        "centre-to-plane distance = radius on the current side: {signed}"
    );
    assert!(
        (center_after.x - 2.0).abs() < 1e-9
            && (center_after.y - 3.0).abs() < 1e-9
            && (center_after.z - 3.0).abs() < 1e-9,
        "the sphere only moves along the plane normal: {center_after:?}"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 101),
        "the first (plane) component stays put",
    );
    assert_same_matrix(
        &sphere_before.0,
        &body_placement(&controller, 100).0,
        "the sphere keeps its rotation",
    );

    // A settled re-solve writes nothing and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled plane/sphere tangent writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // Sliding the sphere in the plane keeps the tangent.
    translate_body(&mut controller, 100, p(4.0, -2.0, 0.0));
    let slid = tangent(&mut controller).expect("slid tangent");
    assert!(
        slid.objects.is_empty(),
        "the in-plane slide stays unsnapped"
    );
    let (slid_center, _) = sphere_face(&controller, 100);
    assert!(
        (slid_center.x - 6.0).abs() < 1e-9
            && (slid_center.y - 1.0).abs() < 1e-9
            && (slid_center.z - 3.0).abs() < 1e-9,
        "{slid_center:?}"
    );

    // Undo restores the pre-mate geometry; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_center, _) = sphere_face(&controller, 100);
    assert!(
        (undone_center.x - 2.0).abs() < 1e-9
            && (undone_center.y - 3.0).abs() < 1e-9
            && (undone_center.z - 10.0).abs() < 1e-9,
        "undo restores the pre-mate sphere centre: {undone_center:?}"
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn mateflip_moves_a_plane_sphere_tangent_to_the_other_side_and_undo_keeps_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
    let (before_center, radius) = sphere_face(&controller, 100);
    let before_signed = signed_center_distance(before_center, plane_anchor, plane_normal);
    assert!((before_signed - radius).abs() < 1e-9, "{before_signed}");
    let sphere_before_flip = body_placement(&controller, 100);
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
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    let (flipped_center, flipped_radius) = sphere_face(&controller, 100);
    let flipped_signed = signed_center_distance(flipped_center, plane_anchor, plane_normal);
    assert!(
        (flipped_signed + radius).abs() < 1e-9,
        "distance = radius on the opposite side of the plane: {flipped_signed}"
    );
    assert!(
        (flipped_signed + before_signed).abs() < 1e-9,
        "the signed side reversed: {before_signed} -> {flipped_signed}"
    );
    assert!((flipped_radius - radius).abs() < 1e-9);
    assert_same_matrix(
        &sphere_before_flip.0,
        &body_placement(&controller, 100).0,
        "the sphere rotation is unchanged by the flip",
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
    let (back_center, _) = sphere_face(&controller, 100);
    let back_signed = signed_center_distance(back_center, plane_anchor, plane_normal);
    assert!(
        (back_signed - before_signed).abs() < 1e-9,
        "the second flip returns to the original side: {back_signed}"
    );

    // A further flip moves to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    let (third_center, _) = sphere_face(&controller, 100);
    let third_signed = signed_center_distance(third_center, plane_anchor, plane_normal);
    assert!((third_signed + radius).abs() < 1e-9, "{third_signed}");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_center, _) = sphere_face(&controller, 100);
    let undone_signed = signed_center_distance(undone_center, plane_anchor, plane_normal);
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
fn a_sphere_plane_tangent_moves_the_second_plane_to_the_current_side() {
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 100);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
    let (sphere_center, radius) = sphere_face(&controller, 100);
    let signed = signed_center_distance(sphere_center, plane_anchor, plane_normal);
    assert!(
        (signed - radius).abs() < 1e-9,
        "the moved plane puts the centre at distance = radius: {signed}"
    );
    assert!(
        plane_anchor.x.abs() < 1e-9
            && plane_anchor.y.abs() < 1e-9
            && (plane_anchor.z - 7.0).abs() < 1e-9,
        "the plane anchor moves to z = 10 - 3: {plane_anchor:?}"
    );
    assert!(
        (plane_normal.z - 1.0).abs() < 1e-9,
        "the plane normal is unchanged: {plane_normal:?}"
    );
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "the first (sphere) component stays put",
    );
    assert!(
        tangent(&mut controller)
            .expect("repeat tangent")
            .objects
            .is_empty(),
        "a settled sphere/plane tangent writes nothing"
    );

    // Sliding the plane in-plane stays free.
    translate_body(&mut controller, 101, p(5.0, -4.0, 0.0));
    let slid = tangent(&mut controller).expect("slid tangent");
    assert!(
        slid.objects.is_empty(),
        "the in-plane slide stays unsnapped"
    );
    let (slid_anchor, slid_normal) = plane_face(&controller, 101, 0);
    assert!(
        (slid_anchor.x - 5.0).abs() < 1e-9
            && (slid_anchor.y + 4.0).abs() < 1e-9
            && (slid_anchor.z - 7.0).abs() < 1e-9,
        "{slid_anchor:?}"
    );
    assert!((slid_normal.z - 1.0).abs() < 1e-9, "{slid_normal:?}");

    // Flip: the second (plane) component moves to the other side.
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_normal) = plane_face(&controller, 101, 0);
    let flipped_signed = signed_center_distance(sphere_center, flipped_anchor, flipped_normal);
    assert!(
        (flipped_signed + radius).abs() < 1e-9,
        "the flipped plane puts the centre on the other side at distance = radius: {flipped_signed}"
    );
    assert!(
        (flipped_anchor.z - 13.0).abs() < 1e-9,
        "the plane moves to z = 10 + 3: {flipped_anchor:?}"
    );

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, _) = plane_face(&controller, 101, 0);
    let back_signed = signed_center_distance(sphere_center, back_anchor, plane_normal);
    assert!((back_signed - radius).abs() < 1e-9, "{back_signed}");
    assert!(
        (back_anchor.z - 7.0).abs() < 1e-9,
        "the second flip returns the plane to z = 7: {back_anchor:?}"
    );
}

#[test]
fn a_flipped_sphere_plane_tangent_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_plane_anchor, saved_plane_normal) = plane_face(&controller, 101, 0);
    let (saved_center, radius) = sphere_face(&controller, 100);
    let saved_signed = signed_center_distance(saved_center, saved_plane_anchor, saved_plane_normal);
    assert!(
        (saved_signed + radius).abs() < 1e-9,
        "the fixture is flipped onto the negative side: {saved_signed}"
    );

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
            Some("tangent sphere".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_plane_anchor, reopened_plane_normal) = plane_face(&reopened, 101, 0);
    let (reopened_center, reopened_radius) = sphere_face(&reopened, 100);
    assert!((reopened_radius - radius).abs() < 1e-9);
    let reopened_signed = signed_center_distance(
        reopened_center,
        reopened_plane_anchor,
        reopened_plane_normal,
    );
    assert!(
        (reopened_signed + radius).abs() < 1e-9,
        "reopen solves on the saved flipped side: {reopened_signed}"
    );
    assert!((reopened_signed - saved_signed).abs() < 1e-9);
    assert!(
        length(sub(reopened_center, saved_center)) < 1e-9,
        "reopen leaves the saved geometry in place"
    );

    // The reopened row resolves to a sphere centre and a plane again and
    // re-solves as a no-op on that side.
    select(
        &mut reopened,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    let again = tangent(&mut reopened).expect("settled reopened tangent");
    assert!(
        again.objects.is_empty(),
        "the reopened flipped tangent is already settled"
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn tangent_refuses_sphere_pairs_without_a_plane_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102, 103, 104];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let edge_key = "mesh:edge-vertices:0:1";
    let cases: [TangentRefsCase<'_>; 1] = [(
        [(100, Some("brep:face:0/0")), (100, Some(edge_key))],
        "sphere-edge",
    )];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = tangent(&mut controller).expect_err(label);
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{label}: {error}"
        );
        assert!(
            controller.session.assembly_mates.is_empty(),
            "{label}: no mate row is recorded"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused tangent writes no undo record"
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
fn mateflip_refuses_fabricated_sphere_tangent_rows_without_writing() {
    let cases: [FabricatedRowCase; 2] = [
        (
            vec![EntityId(100), EntityId(103)],
            vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
            "sphere-cylinder",
        ),
        (
            vec![EntityId(100), EntityId(100)],
            vec![
                Some("brep:face:0/0".into()),
                Some("mesh:edge-vertices:0:1".into()),
            ],
            "sphere-edge",
        ),
    ];
    for (components, sub_elements, label) in cases {
        let mut controller = controller_with(database());
        controller.session.assembly_mates = vec![AssemblyMate {
            kind: MateKind::Tangent,
            components,
            value: None,
            sub_elements,
            flipped: false,
        }];
        let bodies = [100u128, 101, 102, 103, 104];
        let before: Vec<BodyPlacement> = bodies
            .iter()
            .map(|id| body_placement(&controller, *id))
            .collect();
        let depth_before = undo_depth(&controller);

        let error = mateflip(&mut controller).expect_err("no flipped solution");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
            "{label}: {error}"
        );
        assert_eq!(controller.session.assembly_mates.len(), 1, "{label}");
        assert!(
            !controller.session.assembly_mates[0].flipped,
            "{label}: the flag stays false"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused flip writes no undo record"
        );
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &body_placement(&controller, *id),
                &format!("{label}: body {id} is untouched"),
            );
        }
    }
}
