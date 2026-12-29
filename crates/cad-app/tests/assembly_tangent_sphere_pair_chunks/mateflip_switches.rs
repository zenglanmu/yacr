
#[test]
fn mateflip_switches_two_spheres_between_external_and_internal_tangency() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [10.0, 0.0, 0.0],
        2.0,
    ));
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    assert!((centre_distance(&controller, 100, 101) - 5.0).abs() < 1e-9);
    let first_before_flip = body_placement(&controller, 100);
    let second_before_flip = body_placement(&controller, 101);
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
    let (flipped_center, _) = sphere_face(&controller, 101);
    assert!(
        (flipped_center.x - 1.0).abs() < 1e-9
            && flipped_center.y.abs() < 1e-9
            && flipped_center.z.abs() < 1e-9,
        "internal tangency puts the second centre at |r1 - r2| on the same line: {flipped_center:?}"
    );
    assert!((centre_distance(&controller, 100, 101) - 1.0).abs() < 1e-9);
    assert_same_placement(
        &first_before_flip,
        &body_placement(&controller, 100),
        "the first sphere is untouched by the flip",
    );
    assert_same_matrix(
        &second_before_flip.0,
        &body_placement(&controller, 101).0,
        "the second sphere keeps its rotation through the flip",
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
    assert!((centre_distance(&controller, 100, 101) - 5.0).abs() < 1e-9);

    // A further flip moves back to internal tangency; undo restores the
    // external geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    assert!((centre_distance(&controller, 100, 101) - 1.0).abs() < 1e-9);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert!((centre_distance(&controller, 100, 101) - 5.0).abs() < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn equal_radius_spheres_refuse_the_internal_flip_without_writing() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [10.0, 0.0, 0.0],
        3.0,
    ));
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    assert!((centre_distance(&controller, 100, 101) - 6.0).abs() < 1e-9);
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    let error = mateflip(&mut controller).expect_err("equal radii have no internal tangency");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before);
    assert!((centre_distance(&controller, 100, 101) - 6.0).abs() < 1e-9);
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first sphere is untouched by the refused flip",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "the second sphere is untouched by the refused flip",
    );
}

#[test]
fn coincident_spheres_use_the_deterministic_plus_x_direction() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [0.0, 0.0, 0.0],
        2.0,
    ));
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (first_center, _) = sphere_face(&controller, 100);
    let (second_center, _) = sphere_face(&controller, 101);
    assert!(
        first_center.x.abs() < 1e-9 && first_center.y.abs() < 1e-9 && first_center.z.abs() < 1e-9,
        "the first sphere stays put: {first_center:?}"
    );
    assert!(
        (second_center.x - 5.0).abs() < 1e-9
            && second_center.y.abs() < 1e-9
            && second_center.z.abs() < 1e-9,
        "coincident centres fall back to +X and reach r1 + r2: {second_center:?}"
    );
    assert!((centre_distance(&controller, 100, 101) - 5.0).abs() < 1e-9);
    // The settled direction is now +X, so re-solving is a no-op.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert!(again.objects.is_empty(), "the coincident solve settles");
}

#[test]
fn a_flipped_internal_sphere_tangent_survives_reopen() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [10.0, 0.0, 0.0],
        2.0,
    ));
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    assert!((centre_distance(&controller, 100, 101) - 1.0).abs() < 1e-9);
    let (saved_first, saved_first_radius) = sphere_face(&controller, 100);
    let (saved_second, saved_second_radius) = sphere_face(&controller, 101);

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
            Some("tangent sphere pair".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_first, reopened_first_radius) = sphere_face(&reopened, 100);
    let (reopened_second, reopened_second_radius) = sphere_face(&reopened, 101);
    assert!((reopened_first_radius - saved_first_radius).abs() < 1e-9);
    assert!((reopened_second_radius - saved_second_radius).abs() < 1e-9);
    assert!(
        length(sub(reopened_first, saved_first)) < 1e-9,
        "reopen leaves the first sphere in place"
    );
    assert!(
        length(sub(reopened_second, saved_second)) < 1e-9,
        "reopen leaves the second sphere in place"
    );
    assert!(
        (centre_distance(&reopened, 100, 101) - 1.0).abs() < 1e-9,
        "reopen solves on the saved internal side: {}",
        centre_distance(&reopened, 100, 101)
    );

    // The reopened row resolves to two sphere centres and re-solves as a no-op.
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let again = tangent(&mut reopened).expect("settled reopened tangent");
    assert!(
        again.objects.is_empty(),
        "the reopened flipped sphere tangent is already settled"
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn tangent_refuses_sphere_pairs_without_a_second_sphere_without_writing() {
    let mut controller = controller_with(refusal_database());
    let bodies = [100u128, 103, 104];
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
