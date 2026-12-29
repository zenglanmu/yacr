
#[test]
fn coaxial_cylinders_use_the_deterministic_perpendicular_fallback() {
    let mut controller = tangent_controller(
        collinear_database(),
        &[(100, Some("brep:face:0/0")), (110, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (second_anchor, second_direction, _) = cylinder_axis(&controller, 110);
    assert!(
        (dot(second_direction, p(0.0, 0.0, 1.0)) - 1.0).abs() < 1e-9,
        "{second_direction:?}"
    );
    assert!(
        second_anchor.x.abs() < 1e-9
            && (second_anchor.y - 8.0).abs() < 1e-9
            && (second_anchor.z - 5.0).abs() < 1e-9,
        "the fallback offsets by r1 + r2 along +Y and keeps the axial slide: {second_anchor:?}"
    );
    let again = tangent(&mut controller).expect("repeat tangent");
    assert!(
        again.objects.is_empty(),
        "the fallback settles in one solve"
    );
}

#[test]
fn a_cylinder_tangent_mate_survives_snapshot_reopen_and_re_solves() {
    let mut controller = tangent_controller(
        cylinder_database(),
        &[(100, Some("brep:face:0/0")), (110, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");

    // Move the second cylinder off the tangent offset but keep its axis parallel.
    translate_body(&mut controller, 110, p(0.0, 3.0, 0.0));
    let (first_anchor, first_direction, first_radius) = cylinder_axis(&controller, 100);
    let (moved_anchor, _, second_radius) = cylinder_axis(&controller, 110);
    let moved_separation = axis_separation(first_anchor, first_direction, moved_anchor);
    assert!(
        (length(moved_separation) - (first_radius + second_radius)).abs() > 1e-6,
        "the moved cylinder is off tangent: {}",
        length(moved_separation)
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent cylinders".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let mate = &reopened.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Tangent);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(mate.sub_elements.len(), 2);

    let (first_anchor, first_direction, first_radius) = cylinder_axis(&reopened, 100);
    let (second_anchor, second_direction, second_radius) = cylinder_axis(&reopened, 110);
    assert!((dot(second_direction, first_direction) - 1.0).abs() < 1e-9);
    let separation = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(separation) - (first_radius + second_radius)).abs() < 1e-9,
        "the reopen re-solved the tangent relation: {}",
        length(separation)
    );
}

#[test]
fn mateflip_switches_two_cylinders_between_external_and_internal_tangency() {
    let mut controller = tangent_controller(
        cylinder_database(),
        &[(100, Some("brep:face:0/0")), (110, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (first_anchor, first_direction, first_radius) = cylinder_axis(&controller, 100);
    let (second_anchor, _, second_radius) = cylinder_axis(&controller, 110);
    let external_separation = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(external_separation) - (first_radius + second_radius)).abs() < 1e-9,
        "{}",
        length(external_separation)
    );
    let radial = unit(external_separation);

    let outcome =
        execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "mateflip.applied"
            && diagnostic.message.contains("tangent")
            && diagnostic.message.contains("flipped=true")
    }));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(controller.session.assembly_mates[0].flipped);
    let (second_anchor, second_direction, _) = cylinder_axis(&controller, 110);
    assert!(
        (dot(second_direction, first_direction) - 1.0).abs() < 1e-9,
        "{second_direction:?}"
    );
    let internal_separation = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(internal_separation) - (first_radius - second_radius).abs()).abs() < 1e-9,
        "axis distance = |r1 - r2|: {}",
        length(internal_separation)
    );
    assert!(
        (dot(unit(internal_separation), radial) - 1.0).abs() < 1e-9,
        "the radial side is kept"
    );

    execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (second_anchor, _, _) = cylinder_axis(&controller, 110);
    let separation = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(separation) - (first_radius + second_radius)).abs() < 1e-9,
        "{}",
        length(separation)
    );
    assert!((dot(unit(separation), radial) - 1.0).abs() < 1e-9);
}

#[test]
fn cylinder_tangent_refuses_other_reference_shapes_by_name() {
    // Whole components.
    let mut components = controller_with(component_database());
    let error = refuse_tangent(&mut components, &[(30, None), (31, None)]);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
        "{error}"
    );
    assert!(components.session.assembly_mates.is_empty());

    // Whole bodies.
    let mut controller = controller_with(cylinder_database());
    let error = refuse_tangent(&mut controller, &[(100, None), (110, None)]);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    let o = p(0.0, 20.0, 0.0);
    let ax = unit(p(1.0, 1.0, 0.0));
    let cylinder_edge = cad_domain::mesh_edge_key(o, add(o, scale(ax, 10.0)));

    let cases: [[(u128, Option<&str>); 2]; 4] = [
        // axis/edge
        [
            (100, Some("brep:face:0/0")),
            (110, Some(cylinder_edge.as_str())),
        ],
        // planar/planar (face 1 of both cylinders is a plane)
        [(100, Some("brep:face:0/1")), (110, Some("brep:face:0/1"))],
        // face/edge
        [
            (100, Some("brep:face:0/1")),
            (110, Some(cylinder_edge.as_str())),
        ],
        // mixed cylinder face/whole body
        [(100, Some("brep:face:0/0")), (110, None)],
    ];
    for refs in cases {
        let error = refuse_tangent(&mut controller, &refs);
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{refs:?}");
    }
}

#[test]
fn cylinder_tangent_refuses_a_scalar_and_viewer_mode() {
    let mut controller = tangent_controller(
        cylinder_database(),
        &[(100, Some("brep:face:0/0")), (110, Some("brep:face:0/0"))],
    );
    let error = execute(
        &mut controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Tangent,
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
    let error = tangent(&mut controller).expect_err("viewer mode");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(controller.session.assembly_mates.is_empty());
}
