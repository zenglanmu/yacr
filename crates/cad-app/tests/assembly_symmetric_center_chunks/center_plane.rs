
#[test]
fn center_center_plane_mirrors_the_second_center_and_is_idempotent() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [3.0, 0.0, 10.0]);
    let first_before = body_placement(&controller, 100);
    let plane_before = body_placement(&controller, 102);
    let second_before = body_placement(&controller, 101);
    approx_point(
        sphere_face(&controller, 100).0,
        p(0.0, 0.0, 6.0),
        "initial A",
    );
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 10.0),
        "initial B",
    );
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
    let outcome = symmetric(&mut controller).expect("symmetric mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Symmetric);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.components,
        vec![EntityId(100), EntityId(101), EntityId(102)]
    );
    assert_eq!(
        row.sub_elements,
        vec![
            Some(CENTER.to_string()),
            Some(CENTER.to_string()),
            Some(PLANE.to_string())
        ]
    );

    let (plane_anchor, plane_normal) = plane_face(&controller, 102, 0);
    let expected = mirror_point(sphere_face(&controller, 100).0, plane_anchor, plane_normal);
    approx_point(expected, p(0.0, 0.0, -6.0), "the mirror of A's centre");
    approx_point(
        sphere_face(&controller, 101).0,
        expected,
        "B's centre lands on the mirror of A's centre",
    );
    approx(
        centre_distance(&controller, 100, 101),
        12.0,
        "the mirrored centres are 12 apart",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first sphere component stays put",
    );
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 102),
        "the symmetry plane component stays put",
    );
    let second_after = body_placement(&controller, 101);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "a centre mirror only translates the second component",
    );
    approx(second_after.2, second_before.2, "the scale is unchanged");
    approx_point(
        sub(second_after.1, second_before.1),
        p(-3.0, 0.0, -16.0),
        "the second placement moves by (-3, 0, -16)",
    );
    approx(
        sphere_face(&controller, 101).1,
        2.0,
        "the second sphere radius is unchanged",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // Re-solving the settled pair writes nothing.
    let settled = symmetric(&mut controller).expect("settled symmetric");
    assert!(
        settled.objects.is_empty(),
        "a settled centre pair writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // `MATEFLIP` refuses a symmetric row without writing.
    let before_flip = body_placement(&controller, 101);
    let error = mateflip(&mut controller).expect_err("MATEFLIP");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_kind: symmetric")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_same_placement(
        &before_flip,
        &body_placement(&controller, 101),
        "a refused flip writes nothing",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // Undo restores the geometry; the session mate row is not part of the undo
    // record (matching MATE/DELMATE).
    undo(&mut controller).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before);
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 10.0),
        "undo restores B to (3, 0, 10)",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "undo restores the second placement",
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn oblique_symmetry_plane_mirrors_spherical_centres() {
    let mut controller = controller_with([5.0, 0.0, 6.0], [0.0, 0.0, 0.0]);
    let first_before = body_placement(&controller, 100);
    let plane_before = body_placement(&controller, 104);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (104, Some(PLANE))],
    );
    symmetric(&mut controller).expect("oblique symmetric");
    assert_eq!(controller.session.assembly_mates.len(), 1);

    let (plane_anchor, plane_normal) = plane_face(&controller, 104, 0);
    let expected = mirror_point(sphere_face(&controller, 100).0, plane_anchor, plane_normal);
    // The mirror of (5, 0, 6) across x + z = 0 is (-6, 0, -5).
    approx_point(
        expected,
        p(-6.0, 0.0, -5.0),
        "the mirror of (5, 0, 6) across x + z = 0",
    );
    approx_point(
        sphere_face(&controller, 101).0,
        expected,
        "B's centre lands on the oblique mirror of A's centre",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first sphere component stays put",
    );
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 104),
        "the oblique symmetry plane component stays put",
    );
    let second_after = body_placement(&controller, 101);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "the oblique mirror only translates the second component",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(-6.0, 0.0, -5.0),
        "the second placement moves by (-6, 0, -5)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let again = symmetric(&mut controller).expect("settled oblique symmetric");
    assert!(
        again.objects.is_empty(),
        "a settled oblique centre pair writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);
}

#[test]
fn centres_already_mirrored_write_nothing() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [0.0, 0.0, -6.0]);
    let before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
    let outcome = symmetric(&mut controller).expect("symmetric mate");
    assert!(
        outcome.objects.is_empty(),
        "an already-mirrored centre pair writes nothing"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before);
    assert_same_placement(
        &before,
        &body_placement(&controller, 101),
        "B stays on the mirror of A",
    );

    // Repeating the same selection is still a no-op and de-duplicates.
    let again = symmetric(&mut controller).expect("repeat settled symmetric");
    assert!(again.objects.is_empty());
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before);
}

#[test]
fn symmetric_center_mate_survives_snapshot_reopen_and_re_solves() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [3.0, 0.0, 10.0]);
    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
    symmetric(&mut controller).expect("symmetric mate");
    // Move the second sphere off the mirrored point before saving.
    translate_body(&mut controller, 101, p(3.0, 4.0, 2.0));
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 4.0, -4.0),
        "B moved off the mirror before saving",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101, 102]));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0", "brep:face:0/0"])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric-center".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let mate = &reopened.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Symmetric);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.components,
        vec![EntityId(100), EntityId(101), EntityId(102)]
    );
    assert_eq!(
        mate.sub_elements,
        vec![
            Some(CENTER.to_string()),
            Some(CENTER.to_string()),
            Some(PLANE.to_string())
        ]
    );

    // The reopen re-solved the relation: the second centre is back on the
    // mirror of the first centre across z = 0.
    let (plane_anchor, plane_normal) = plane_face(&reopened, 102, 0);
    let expected = mirror_point(sphere_face(&reopened, 100).0, plane_anchor, plane_normal);
    approx_point(
        sphere_face(&reopened, 101).0,
        expected,
        "the reopen re-solved the centre relation",
    );
    approx_point(
        sphere_face(&reopened, 101).0,
        p(0.0, 0.0, -6.0),
        "B is back at the mirror of A",
    );

    // Re-solving the reopened pair is a no-op and keeps the row.
    select(
        &mut reopened,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
    let depth = undo_depth(&reopened);
    let again = symmetric(&mut reopened).expect("settled reopened symmetric");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn symmetric_center_refuses_mixed_and_non_face_references_without_writing() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [3.0, 0.0, 10.0]);
    let depth_before = undo_depth(&controller);
    let placements: Vec<(u128, BodyPlacement)> = [100u128, 101, 102, 103, 104, 105, 200]
        .into_iter()
        .map(|id| (id, body_placement(&controller, id)))
        .collect();

    // Mixed centre/linear/face pairs, non-face third references, wrong
    // reference counts and whole components all refuse by name.
    let cases: &[&[(u128, Option<&str>)]] = &[
        &[(100, Some(CENTER)), (103, Some(CYL)), (102, Some(PLANE))],
        &[(100, Some(CENTER)), (200, Some(EDGE)), (102, Some(PLANE))],
        &[(103, Some(CYL)), (100, Some(CENTER)), (102, Some(PLANE))],
        &[(200, Some(EDGE)), (100, Some(CENTER)), (102, Some(PLANE))],
        &[(100, Some(CENTER)), (105, Some(PLANE)), (102, Some(PLANE))],
        &[(105, Some(PLANE)), (100, Some(CENTER)), (102, Some(PLANE))],
        &[(100, Some(CENTER)), (101, Some(CENTER)), (200, Some(EDGE))],
        &[(100, Some(CENTER)), (101, Some(CENTER)), (103, Some(CYL))],
        &[(100, Some(CENTER)), (101, Some(CENTER))],
        &[
            (100, Some(CENTER)),
            (101, Some(CENTER)),
            (102, Some(PLANE)),
            (104, Some(PLANE)),
        ],
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, None)],
    ];
    for refs in cases {
        let error = refuse_symmetric(&mut controller, refs);
        assert_symmetric_reference(error, refs);
    }

    // The symmetry plane may not belong to the moved second component.
    let plane_on_second = [
        (100, Some(CENTER)),
        (101, Some(CENTER)),
        (101, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &plane_on_second);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference") && message.contains("moved second component")),
        "{error}"
    );

    // Nothing was recorded or moved by any refusal.
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    for (id, before) in placements {
        assert_same_placement(
            &before,
            &body_placement(&controller, id),
            &format!("body {id} was not moved by a refused symmetric mate"),
        );
    }
}

#[test]
fn symmetric_center_refuses_a_scalar_and_viewer_mode() {
    let mut controller = controller_with([0.0, 0.0, 6.0], [3.0, 0.0, 10.0]);
    select(
        &mut controller,
        &[(100, Some(CENTER)), (101, Some(CENTER)), (102, Some(PLANE))],
    );
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Symmetric,
            value: Some(5.0),
        }),
    )
    .expect_err("a scalar");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.value")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 10.0),
        "a refused scalar writes nothing",
    );

    controller
        .session
        .switch_mode(AppMode::Viewer)
        .expect("viewer");
    let error = symmetric(&mut controller).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(controller.session.assembly_mates.is_empty());
    approx_point(
        sphere_face(&controller, 101).0,
        p(3.0, 0.0, 10.0),
        "viewer mode writes nothing",
    );
}
