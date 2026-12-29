
fn symmetric_refs() -> [(u128, Option<&'static str>); 3] {
    [
        (100, Some("brep:face:0/0")),
        (101, Some("brep:face:0/0")),
        (102, Some("brep:face:0/1")),
    ]
}

fn symmetric_controller(refs: &[(u128, Option<&str>)]) -> HostController {
    let mut controller = controller_with(symmetric_database());
    select(&mut controller, refs);
    controller
}

fn refuse_symmetric(controller: &mut HostController, refs: &[(u128, Option<&str>)]) -> CadError {
    select(controller, refs);
    symmetric(controller).expect_err("symmetric should refuse")
}

fn assert_symmetric_reference(error: CadError, refs: &[(u128, Option<&str>)]) {
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference")),
        "{refs:?}: {error}"
    );
}

#[test]
fn a_symmetric_mate_mirrors_the_second_face_and_is_idempotent() {
    let mut controller = symmetric_controller(&symmetric_refs());
    let outcome = symmetric(&mut controller).expect("symmetric mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate = &controller.session.assembly_mates[0];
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
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/1".to_string())
        ]
    );

    let (first_anchor, first_normal) = box_plane(&controller, 100, 0);
    let (plane_anchor, plane_normal) = box_plane(&controller, 102, 1);
    let (expected_anchor, expected_normal) =
        mirror(first_anchor, first_normal, plane_anchor, plane_normal);
    assert!(
        length(sub(expected_anchor, p(0.0, 0.0, -10.0))) < 1e-9,
        "{expected_anchor:?}"
    );
    assert!(
        (expected_normal.z - 1.0).abs() < 1e-9,
        "{expected_normal:?}"
    );
    let (second_anchor, second_normal) = box_plane(&controller, 101, 0);
    assert!(
        length(sub(second_anchor, expected_anchor)) < 1e-9,
        "the second anchor mirrors: {second_anchor:?} vs {expected_anchor:?}"
    );
    assert!(
        length(sub(second_normal, expected_normal)) < 1e-9,
        "the second normal mirrors: {second_normal:?} vs {expected_normal:?}"
    );

    // Re-solving the settled pair is a no-op and de-duplicates.
    let again = symmetric(&mut controller).expect("repeat symmetric");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled symmetric mate writes nothing"
    );
}

#[test]
fn a_symmetric_mate_keeps_in_plane_motion_and_rotation_about_the_normal_free() {
    let mut controller = symmetric_controller(&symmetric_refs());
    symmetric(&mut controller).expect("symmetric mate");

    // Sliding the first face in its own plane carries the mirrored second face
    // with it: the mate leaves the pair free to slide in the plane.
    translate_body(&mut controller, 100, p(5.0, -2.0, 0.0));
    let slid = symmetric(&mut controller).expect("slide the pair");
    assert!(
        !slid.objects.is_empty(),
        "the mirrored face follows the first face's in-plane slide"
    );
    let (first_anchor, first_normal) = box_plane(&controller, 100, 0);
    let (plane_anchor, plane_normal) = box_plane(&controller, 102, 1);
    let (expected_anchor, expected_normal) =
        mirror(first_anchor, first_normal, plane_anchor, plane_normal);
    assert!(
        length(sub(expected_anchor, p(5.0, -2.0, -10.0))) < 1e-9,
        "{expected_anchor:?}"
    );
    let (second_anchor, second_normal) = box_plane(&controller, 101, 0);
    assert!(
        length(sub(second_anchor, expected_anchor)) < 1e-9,
        "{second_anchor:?} vs {expected_anchor:?}"
    );
    assert!(length(sub(second_normal, expected_normal)) < 1e-9);

    // Rotating the moved face about its own normal leaves the mirrored plane
    // and normal untouched, so the solver does not rotate it back.
    rotate_body_about_z(
        &mut controller,
        101,
        second_anchor.x,
        second_anchor.y,
        std::f64::consts::FRAC_PI_2,
    );
    let rotated = symmetric(&mut controller).expect("rotate about the normal");
    assert!(
        rotated.objects.is_empty(),
        "rotation about the mirrored normal is not constrained"
    );
    let (after_anchor, after_normal) = box_plane(&controller, 101, 0);
    assert!(
        length(sub(after_anchor, second_anchor)) < 1e-9,
        "{after_anchor:?}"
    );
    assert!(
        length(sub(after_normal, second_normal)) < 1e-9,
        "{after_normal:?}"
    );
}

#[test]
fn a_symmetric_mate_accepts_the_symmetry_plane_on_the_first_component() {
    let mut controller = symmetric_controller(&[
        (100, Some("brep:face:0/0")),
        (101, Some("brep:face:0/0")),
        (100, Some("brep:face:0/1")),
    ]);
    symmetric(&mut controller).expect("symmetric mate");
    let mate = &controller.session.assembly_mates[0];
    assert_eq!(
        mate.components,
        vec![EntityId(100), EntityId(101), EntityId(100)]
    );

    // The symmetry plane is A face 1 (z = 20, normal +Z); F1 is A face 0
    // (z = 10, normal -Z), so the mirror is z = 30 with normal +Z.
    let (first_anchor, first_normal) = box_plane(&controller, 100, 0);
    let (plane_anchor, plane_normal) = box_plane(&controller, 100, 1);
    let (expected_anchor, expected_normal) =
        mirror(first_anchor, first_normal, plane_anchor, plane_normal);
    assert!(
        length(sub(expected_anchor, p(0.0, 0.0, 30.0))) < 1e-9,
        "{expected_anchor:?}"
    );
    let (second_anchor, second_normal) = box_plane(&controller, 101, 0);
    assert!(length(sub(second_anchor, expected_anchor)) < 1e-9);
    assert!(length(sub(second_normal, expected_normal)) < 1e-9);

    // The three-component row (with the plane owner equal to the first
    // component) passes the persisted-table validation and reopens.
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101, 100]));
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric-first".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn a_symmetric_mate_survives_snapshot_reopen_and_re_solves() {
    let mut controller = symmetric_controller(&symmetric_refs());
    symmetric(&mut controller).expect("symmetric mate");
    // Move the second body off the mirrored position before saving.
    translate_body(&mut controller, 101, p(3.0, 4.0, 2.0));
    let moved = box_plane(&controller, 101, 0).0;
    assert!(length(sub(moved, p(3.0, 4.0, -8.0))) < 1e-9, "{moved:?}");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101, 102]));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0", "brep:face:0/1"])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric".into()),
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

    let (first_anchor, first_normal) = box_plane(&reopened, 100, 0);
    let (plane_anchor, plane_normal) = box_plane(&reopened, 102, 1);
    let (expected_anchor, expected_normal) =
        mirror(first_anchor, first_normal, plane_anchor, plane_normal);
    let (second_anchor, second_normal) = box_plane(&reopened, 101, 0);
    assert!(
        length(sub(second_anchor, expected_anchor)) < 1e-9,
        "the reopen re-solved the symmetric relation: {second_anchor:?}"
    );
    assert!(length(sub(second_normal, expected_normal)) < 1e-9);
}

#[test]
fn mateflip_refuses_a_symmetric_mate_by_token() {
    let mut controller = symmetric_controller(&symmetric_refs());
    symmetric(&mut controller).expect("symmetric mate");
    let before = box_plane(&controller, 101, 0);
    let error =
        execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect_err("MATEFLIP");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_kind: symmetric")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    let after = box_plane(&controller, 101, 0);
    assert!(length(sub(before.0, after.0)) < 1e-9);
    assert!(length(sub(before.1, after.1)) < 1e-9);
}

#[test]
fn symmetric_refuses_other_reference_shapes_by_name() {
    let mut controller = controller_with(symmetric_database());

    // Two face references are not enough.
    let two = [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))];
    let error = refuse_symmetric(&mut controller, &two);
    assert_symmetric_reference(error, &two);
    assert!(controller.session.assembly_mates.is_empty());

    // A whole body among the references.
    let whole_body = [
        (100, None),
        (101, Some("brep:face:0/0")),
        (102, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &whole_body);
    assert_symmetric_reference(error, &whole_body);

    // A cylindrical face contributes an axis, never a planar face.
    let axis = [
        (100, Some("brep:face:0/0")),
        (103, Some("brep:face:0/0")),
        (102, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &axis);
    assert_symmetric_reference(error, &axis);

    // A mesh edge is not a planar face.
    let edge_key = cad_domain::mesh_edge_key(p(2.0, 3.0, 0.0), p(12.0, 3.0, 0.0));
    let edge = [
        (100, Some("brep:face:0/0")),
        (101, Some(edge_key.as_str())),
        (102, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &edge);
    assert_symmetric_reference(error, &edge);

    // The symmetry plane may not belong to the moved second component.
    let plane_on_second = [
        (100, Some("brep:face:0/0")),
        (101, Some("brep:face:0/0")),
        (101, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &plane_on_second);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.symmetric_reference") && message.contains("moved second component")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    // Whole INSERT components: two, and three (the count matches but the
    // references are not faces).
    let mut components = controller_with(component_database());
    let two_components = [(30, None), (31, None)];
    let error = refuse_symmetric(&mut components, &two_components);
    assert_symmetric_reference(error, &two_components);
    let three_components = [(30, None), (31, None), (32, None)];
    let error = refuse_symmetric(&mut components, &three_components);
    assert_symmetric_reference(error, &three_components);
    assert!(components.session.assembly_mates.is_empty());

    // A mix of faces and a whole component.
    let mixed = [
        (100, Some("brep:face:0/0")),
        (101, None),
        (102, Some("brep:face:0/1")),
    ];
    let error = refuse_symmetric(&mut controller, &mixed);
    assert_symmetric_reference(error, &mixed);
    assert!(controller.session.assembly_mates.is_empty());
}

#[test]
fn symmetric_refuses_a_scalar_and_viewer_mode() {
    let mut controller = symmetric_controller(&symmetric_refs());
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

    controller
        .session
        .switch_mode(AppMode::Viewer)
        .expect("viewer");
    let error = symmetric(&mut controller).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(controller.session.assembly_mates.is_empty());
}
