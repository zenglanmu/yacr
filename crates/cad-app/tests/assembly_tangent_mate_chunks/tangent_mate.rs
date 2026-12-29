
fn translate_body(controller: &mut HostController, id: u128, offset: Point3) {
    let document = controller.document_id;
    let state = controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document");
    let mut candidate = state.drawing.as_ref().clone();
    let entity = candidate.entity(EntityId(id)).expect("body").clone();
    let mut after = entity.clone();
    after.geometry = cad_db::transform_geometry(&entity.geometry, &Transform3::translation(offset))
        .expect("transform");
    let mut staged = candidate
        .begin_drawing_transaction("test move", cad_domain::TransactionId(u128::MAX))
        .expect("transaction");
    staged.update_entity(after).expect("update");
    staged.commit().expect("commit");
    state.drawing = Arc::new(candidate);
}

#[test]
fn a_tangent_mate_with_a_plane_first_aligns_the_cylinder_side_and_keeps_slides() {
    let mut controller =
        tangent_controller(&[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))]);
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
            Some("brep:face:0/4".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );

    let (plane_anchor, plane_normal) = box_plane(&controller, 101, 4);
    assert!((dot(plane_normal, p(0.0, 1.0, 0.0)) - 1.0).abs() < 1e-9);
    let (axis_anchor, axis_direction, radius) = cylinder_axis(&controller, 100);
    assert!(
        dot(axis_direction, plane_normal).abs() < 1e-9,
        "the axis is parallel to the plane: {axis_direction:?}"
    );
    assert!((radius - 3.0).abs() < 1e-9, "{radius}");
    let signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
    assert!(
        (signed + radius).abs() < 1e-9,
        "distance = radius on the current side: {signed}"
    );
    assert!((axis_direction.z - 1.0).abs() < 1e-9, "{axis_direction:?}");
    assert!(
        (axis_anchor.x - 20.0).abs() < 1e-9
            && (axis_anchor.y - 7.0).abs() < 1e-9
            && axis_anchor.z.abs() < 1e-9,
        "{axis_anchor:?}"
    );

    // Again is a no-op and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled tangent mate writes nothing"
    );

    // Sliding in the plane (+X) and along the axis (+Z) is preserved.
    translate_body(&mut controller, 100, p(5.0, 0.0, 2.0));
    let slid = tangent(&mut controller).expect("slide tangent");
    assert!(slid.objects.is_empty(), "the slide stays unsnapped");
    let (slid_anchor, slid_direction, _) = cylinder_axis(&controller, 100);
    assert!(
        (slid_anchor.x - 25.0).abs() < 1e-9
            && (slid_anchor.y - 7.0).abs() < 1e-9
            && (slid_anchor.z - 2.0).abs() < 1e-9,
        "{slid_anchor:?}"
    );
    assert!((slid_direction.z - 1.0).abs() < 1e-9, "{slid_direction:?}");
}

#[test]
fn a_tangent_mate_with_the_axis_first_aligns_the_plane_side_and_keeps_slides() {
    let mut controller =
        tangent_controller(&[(102, Some("brep:face:0/0")), (101, Some("brep:face:0/3"))]);
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));

    // The first (cylinder) component is not moved.
    let (cylinder_anchor, cylinder_axis_dir, radius) = cylinder_axis(&controller, 102);
    assert!(
        (cylinder_anchor.x).abs() < 1e-9
            && (cylinder_anchor.y - 20.0).abs() < 1e-9
            && cylinder_anchor.z.abs() < 1e-9,
        "{cylinder_anchor:?}"
    );
    assert!(
        (cylinder_axis_dir.x - unit(p(1.0, 1.0, 0.0)).x).abs() < 1e-9
            && (cylinder_axis_dir.y - unit(p(1.0, 1.0, 0.0)).y).abs() < 1e-9,
        "{cylinder_axis_dir:?}"
    );

    let (plane_anchor, plane_normal) = box_plane(&controller, 101, 3);
    assert!(
        dot(plane_normal, cylinder_axis_dir).abs() < 1e-9,
        "the plane normal is perpendicular to the axis: {plane_normal:?}"
    );
    assert!(
        (dot(plane_normal, p(1.0, 0.0, 0.0)) - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-9,
        "the plane rotated: {plane_normal:?}"
    );
    assert!((radius - 3.0).abs() < 1e-9);
    let signed = dot(sub(cylinder_anchor, plane_anchor), plane_normal);
    assert!(
        (signed + radius).abs() < 1e-9,
        "distance = radius on the current side: {signed}"
    );

    // Again is a no-op and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled tangent mate writes nothing"
    );

    // Sliding the plane along the axis and one in-plane direction is preserved.
    let before = box_plane(&controller, 101, 3);
    let offset = add(scale(cylinder_axis_dir, 2.0), p(0.0, 0.0, 3.0));
    translate_body(&mut controller, 101, offset);
    let slid = tangent(&mut controller).expect("slide tangent");
    assert!(slid.objects.is_empty(), "the slide stays unsnapped");
    let (slid_anchor, slid_normal) = box_plane(&controller, 101, 3);
    assert!(
        (dot(slid_normal, before.1) - 1.0).abs() < 1e-9,
        "{slid_normal:?}"
    );
    let expected = add(before.0, offset);
    assert!(
        length(sub(slid_anchor, expected)) < 1e-9,
        "{slid_anchor:?} vs {expected:?}"
    );
}

#[test]
fn a_tangent_mate_survives_snapshot_reopen_and_re_solves() {
    let mut controller =
        tangent_controller(&[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))]);
    tangent(&mut controller).expect("tangent mate");
    // Move the cylinder off the tangent position but keep it on the same side.
    translate_body(&mut controller, 100, p(0.0, 2.0, 0.0));
    let moved = cylinder_axis(&controller, 100).0;
    assert!((moved.y - 9.0).abs() < 1e-9, "{moved:?}");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/4", "brep:face:0/0"])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let mate = &reopened.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Tangent);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);

    let (plane_anchor, plane_normal) = box_plane(&reopened, 101, 4);
    let (axis_anchor, axis_direction, radius) = cylinder_axis(&reopened, 100);
    assert!(dot(axis_direction, plane_normal).abs() < 1e-9);
    let signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
    assert!((signed + radius).abs() < 1e-9, "{signed}");
    assert!(
        (axis_anchor.y - 7.0).abs() < 1e-9,
        "the reopen re-solved the tangent relation: {axis_anchor:?}"
    );
}

#[test]
fn tangent_uses_the_placement_scaled_cylinder_radius() {
    let mut controller = controller_with(scaled_database());
    select(
        &mut controller,
        &[(201, Some("brep:face:0/4")), (200, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = box_plane(&controller, 201, 4);
    let (axis_anchor, axis_direction, radius) = cylinder_axis(&controller, 200);
    assert!(
        (radius - 6.0).abs() < 1e-9,
        "the placement scale doubles the radius: {radius}"
    );
    assert!(dot(axis_direction, plane_normal).abs() < 1e-9);
    let signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
    assert!((signed + radius).abs() < 1e-9, "{signed}");
}

#[test]
fn mateflip_moves_a_plane_cylinder_tangent_to_the_other_side_and_back() {
    let mut controller =
        tangent_controller(&[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))]);
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = box_plane(&controller, 101, 4);
    let (before_anchor, before_direction, radius) = cylinder_axis(&controller, 100);
    let before_signed = dot(sub(before_anchor, plane_anchor), plane_normal);
    assert!((before_signed + radius).abs() < 1e-9, "{before_signed}");

    let outcome =
        execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP");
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
        "the flipped tangent sits on the opposite side at distance = radius: {flipped_signed}"
    );
    assert!(
        (flipped_signed + before_signed).abs() < 1e-9,
        "the signed side reversed: {before_signed} -> {flipped_signed}"
    );
    assert!(length(sub(flipped_direction, before_direction)) < 1e-9);

    execute(&mut controller, CommandId::MateFlip, CommandPayload::None).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, _, _) = cylinder_axis(&controller, 100);
    let back_signed = dot(sub(back_anchor, plane_anchor), plane_normal);
    assert!((back_signed - before_signed).abs() < 1e-9, "{back_signed}");
}

#[test]
fn tangent_refuses_other_reference_shapes_by_name() {
    // Whole components.
    let mut components = controller_with(component_database());
    let error = refuse_tangent(&mut components, &[(30, None), (31, None)]);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
        "{error}"
    );
    assert!(components.session.assembly_mates.is_empty());

    // Whole bodies.
    let mut controller = controller_with(tangent_database());
    let error = refuse_tangent(&mut controller, &[(100, None), (101, None)]);
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());

    let o = p(20.0, 0.0, 0.0);
    let ax = unit(p(0.0, 1.0, 1.0));
    let cylinder_edge = cad_domain::mesh_edge_key(o, add(o, scale(ax, 10.0)));
    let box_edge = cad_domain::mesh_edge_key(p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0));

    let cases: [[(u128, Option<&str>); 2]; 4] = [
        // planar/planar
        [(100, Some("brep:face:0/1")), (101, Some("brep:face:0/4"))],
        // edge/edge
        [
            (100, Some(cylinder_edge.as_str())),
            (101, Some(box_edge.as_str())),
        ],
        // face/edge
        [
            (101, Some("brep:face:0/4")),
            (100, Some(cylinder_edge.as_str())),
        ],
        // mixed face/whole body
        [(101, Some("brep:face:0/4")), (100, None)],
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
fn tangent_refuses_a_scalar_and_viewer_mode() {
    let mut controller =
        tangent_controller(&[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))]);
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
