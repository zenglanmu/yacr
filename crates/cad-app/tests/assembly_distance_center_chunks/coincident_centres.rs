
#[test]
fn coincident_centres_separate_along_plus_x_and_zero_distance_is_a_no_op() {
    // Coincident centres have no direction yet: the deterministic +X offset
    // separates the second centre to the requested distance.
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        1.0,
        [0.0, 0.0, 0.0],
        1.0,
    ));
    let second_before = body_placement(&controller, 101);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 0.0),
        "B separates along +X to x = 3",
    );
    approx_point(
        sphere_face(&controller, 100).0,
        p(0.0, 0.0, 0.0),
        "A stays at the origin",
    );
    approx(
        centre_distance(&controller, 100, 101),
        3.0,
        "centre distance = 3",
    );
    assert_same_matrix(
        &second_before.0,
        &body_placement(&controller, 101).0,
        "only translation, no rotation",
    );
    approx_point(
        sub(body_placement(&controller, 101).1, second_before.1),
        p(3.0, 0.0, 0.0),
        "the second placement moves by (3, 0, 0)",
    );
    let settled = distance(&mut controller, 3.0).expect("settled distance");
    assert!(
        settled.objects.is_empty(),
        "the settled pair writes nothing"
    );

    // A zero distance between coincident centres is already satisfied: the
    // row is recorded but the identity delta writes no geometry or undo step.
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        1.0,
        [0.0, 0.0, 0.0],
        1.0,
    ));
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "an identity delta writes no object"
    );
    assert_eq!(undo_depth(&controller), depth_before, "no undo record");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(controller.session.assembly_mates[0].value, Some(0.0));
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "A is unchanged",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "B is unchanged",
    );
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
}

#[test]
fn a_centre_distance_survives_reopen_and_is_a_no_op() {
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [0.0, 0.0, 8.0],
        2.0,
    ));
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    let saved_a = sphere_face(&controller, 100).0;
    let saved_b = sphere_face(&controller, 101).0;
    approx_point(saved_b, p(0.0, 0.0, 5.0), "B at z = 5");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(5.0));
    // An unflipped row omits `flipped` (the table writes it only when true).
    let saved_flipped = rows[0]
        .get("flipped")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    assert!(!saved_flipped);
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
            Some("distance center".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(!reopened.session.assembly_mates[0].flipped);
    approx_point(
        sphere_face(&reopened, 100).0,
        saved_a,
        "reopen keeps the first centre",
    );
    approx_point(
        sphere_face(&reopened, 101).0,
        saved_b,
        "reopen solves on the saved side",
    );
    approx(centre_distance(&reopened, 100, 101), 5.0, "reopened at 5");

    // The reopened row resolves to two spherical centres again and re-solves
    // as a no-op at the saved distance.
    select(&mut reopened, &[(100, Some(FACE)), (101, Some(FACE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "a settled reopened centre distance is a no-op"
    );
    assert_eq!(undo_depth(&reopened), depth);
    approx(centre_distance(&reopened, 100, 101), 5.0, "still 5");
}

#[test]
fn distance_refuses_bad_values_without_writing() {
    // Two valid spherical centres with a bad value still use the existing
    // invalid-value refusal and write nothing.
    let mut controller = controller_with(sphere_pair_database(
        [0.0, 0.0, 0.0],
        3.0,
        [0.0, 0.0, 8.0],
        2.0,
    ));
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
        assert_same_placement(
            &before_a,
            &body_placement(&controller, 100),
            &format!("{label}: body 100 untouched"),
        );
        assert_same_placement(
            &before_b,
            &body_placement(&controller, 101),
            &format!("{label}: body 101 untouched"),
        );
    }
}
