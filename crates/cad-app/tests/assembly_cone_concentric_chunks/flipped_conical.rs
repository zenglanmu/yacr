
#[test]
fn a_flipped_conical_concentric_mate_reverses_the_axis_and_survives_reopen() {
    let mut controller = cone_controller();
    concentric(&mut controller).expect("concentric mate");
    let (a_anchor, a_axis) = face_axis(&controller, 100);
    let (_, aligned_axis) = face_axis(&controller, 101);
    assert!((dot(aligned_axis, a_axis) - 1.0).abs() < 1e-9);

    let outcome =
        execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "mateflip.applied" && diagnostic.message.contains("flipped=true")
    }));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_axis) = face_axis(&controller, 101);
    assert!(
        (dot(flipped_axis, a_axis) + 1.0).abs() < 1e-9,
        "the flipped cone axis points the other way: {flipped_axis:?}"
    );
    assert!(line_distance(flipped_anchor, a_anchor, a_axis) < 1e-9);
    assert!(
        (dot(sub(flipped_anchor, a_anchor), a_axis) - 7.0).abs() < 1e-9,
        "flipping keeps the axial slide: {flipped_anchor:?}"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "concentric");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert!(rows[0].get("value").is_none());
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("cone-concentric".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Concentric
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_axis) = face_axis(&reopened, 101);
    assert!((dot(reopened_axis, a_axis) + 1.0).abs() < 1e-9);
    assert!(line_distance(reopened_anchor, a_anchor, a_axis) < 1e-9);

    // Moving off the axis and re-solving pulls the cone back while keeping
    // the (flipped) direction and the axial slide.
    translate_body(&mut reopened, 101, p(4.0, -3.0, 2.0));
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    concentric(&mut reopened).expect("re-solve concentric");
    let (moved_anchor, moved_axis) = face_axis(&reopened, 101);
    assert!(line_distance(moved_anchor, a_anchor, a_axis) < 1e-9);
    assert!((dot(moved_axis, a_axis) + 1.0).abs() < 1e-9);
    assert!(
        (dot(sub(moved_anchor, a_anchor), a_axis) - 9.0).abs() < 1e-9,
        "the +2 axial move is preserved: {moved_anchor:?}"
    );
}

#[test]
fn a_conical_face_and_a_cylindrical_face_are_concentric_in_either_order() {
    // (first, second, slide of the second anchor along the first axis).
    let cases = [
        (100u128, 102u128, 4.0f64, "cone then cylinder"),
        (102u128, 100u128, -8.0f64, "cylinder then cone"),
    ];
    for (first, second, expected_slide, label) in cases {
        let mut controller = blank_with(database());
        select(
            &mut controller,
            &[
                (first, Some("brep:face:0/0")),
                (second, Some("brep:face:0/0")),
            ],
        );
        concentric(&mut controller).unwrap_or_else(|error| panic!("{label}: {error}"));
        let (a_anchor, a_axis) = face_axis(&controller, first);
        let (b_anchor, b_axis) = face_axis(&controller, second);
        assert!(
            dot(b_axis, a_axis) > 1.0 - 1e-9,
            "{label}: the second axis points the same way: {b_axis:?}"
        );
        assert!(
            line_distance(b_anchor, a_anchor, a_axis) < 1e-9,
            "{label}: the second axis lies on the first: {b_anchor:?}"
        );
        assert!(
            (dot(sub(b_anchor, a_anchor), a_axis) - expected_slide).abs() < 1e-9,
            "{label}: the axial slide is preserved: {b_anchor:?}"
        );
    }
}

#[test]
fn a_concentric_cone_mate_is_one_undo_record() {
    let mut controller = cone_controller();
    let document = controller.document_id;
    let (before_anchor, before_axis) = face_axis(&controller, 101);
    assert!(
        length(sub(before_anchor, p(10.0, 5.0, 7.0))) < 1e-9,
        "{before_anchor:?}"
    );
    let before_undo = controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let outcome = concentric(&mut controller).expect("concentric mate");
    assert!(!outcome.objects.is_empty(), "the second cone is moved");
    assert_eq!(
        controller
            .application
            .history
            .get(&document)
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        before_undo + 1,
        "one mate is one transaction / one undo entry"
    );
    let (after_anchor, _) = face_axis(&controller, 101);
    assert!(length(sub(after_anchor, before_anchor)) > 1.0);

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, undone_axis) = face_axis(&controller, 101);
    assert!(
        length(sub(undone_anchor, before_anchor)) < 1e-9,
        "undo restores the pre-mate cone anchor: {undone_anchor:?}"
    );
    assert!(
        length(sub(undone_axis, before_axis)) < 1e-9,
        "undo restores the pre-mate cone axis: {undone_axis:?}"
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn tangent_solves_cone_pairs_without_an_explicit_plane() {
    let cases: [[(u128, Option<&str>); 2]; 3] = [
        // cone + cone
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
        // cylinder + cone, cone + cylinder
        [(102, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
        [(100, Some("brep:face:0/0")), (102, Some("brep:face:0/0"))],
    ];
    for refs in cases {
        let mut controller = blank_with(database());
        select(&mut controller, &refs);
        let outcome = mate(&mut controller, MateKind::Tangent).expect("cone tangent is supported");
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|d| d.code == "assembly.mate.applied"),
            "{refs:?}: {outcome:?}"
        );
        assert_eq!(controller.session.assembly_mates.len(), 1, "{refs:?}");
    }
}

#[test]
fn concentric_refuses_non_axis_references_and_cone_faces_need_concentric_or_tangent() {
    // Whole component INSERTs: no sub-element references.
    let mut components = blank_with(component_database());
    select(&mut components, &[(30, None), (31, None)]);
    let error = concentric(&mut components).expect_err("whole components");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(components.session.assembly_mates.is_empty());

    // Whole bodies without a sub-element are refused the same way.
    let mut controller = cone_controller();
    select(&mut controller, &[(100, None), (101, None)]);
    let error = concentric(&mut controller).expect_err("whole bodies");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Planar/planar, cone/plane, edge/edge and cone/edge.
    let a_edge = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(0.0, 0.0, 10.0));
    let b_edge = cad_domain::mesh_edge_key(p(10.0, 5.0, 7.0), p(20.0, 5.0, 7.0));
    let cases: [[(u128, Option<&str>); 2]; 4] = [
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/1"))],
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/1"))],
        [(100, Some(a_edge.as_str())), (101, Some(b_edge.as_str()))],
        [(100, Some("brep:face:0/0")), (101, Some(b_edge.as_str()))],
    ];
    for refs in cases {
        select(&mut controller, &refs);
        let error = concentric(&mut controller).expect_err("non-axis references");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.concentric_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{refs:?}");
    }

    // A conical face cannot stand in for a planar symmetric reference either.
    select(
        &mut controller,
        &[
            (100, Some("brep:face:0/0")),
            (100, Some("brep:face:0/1")),
            (101, Some("brep:face:0/1")),
        ],
    );
    let error = mate(&mut controller, MateKind::Symmetric).expect_err("cone symmetric");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Viewer mode still refuses before any geometry is written.
    let mut viewer = cone_controller();
    viewer.session.switch_mode(AppMode::Viewer).expect("viewer");
    let error = concentric(&mut viewer).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(viewer.session.assembly_mates.is_empty());
}
