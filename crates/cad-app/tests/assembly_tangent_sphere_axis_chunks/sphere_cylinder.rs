
#[test]
fn a_sphere_then_cylinder_tangent_moves_the_cylinder_axis_to_the_radius_sum() {
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 100);
    let cylinder_before = body_placement(&controller, 101);
    let (center_before, radius_before) = sphere_face(&controller, 100);
    assert!((radius_before - 2.0).abs() < 1e-9, "{radius_before}");
    assert!((center_before.x - 10.0).abs() < 1e-9, "{center_before:?}");
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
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

    let (axis_anchor, axis_direction, cylinder_radius) = cylinder_axis(&controller, 101);
    assert!(
        (axis_anchor.x - 5.0).abs() < 1e-9
            && axis_anchor.y.abs() < 1e-9
            && axis_anchor.z.abs() < 1e-9,
        "the axis moves radially to x = 10 - 5: {axis_anchor:?}"
    );
    assert!((cylinder_radius - 3.0).abs() < 1e-9, "{cylinder_radius}");
    assert!(
        (axis_direction.z - 1.0).abs() < 1e-9,
        "the axis direction is unchanged: {axis_direction:?}"
    );
    let (center_after, radius_after) = sphere_face(&controller, 100);
    assert!((radius_after - 2.0).abs() < 1e-9, "{radius_after}");
    assert!(
        (center_after.x - 10.0).abs() < 1e-9
            && center_after.y.abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the first (sphere) centre stays put: {center_after:?}"
    );
    let distance = line_distance(center_after, axis_anchor, axis_direction);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "centre-to-axis distance = r_sphere + r_cylinder: {distance}"
    );
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        (radial.x - 1.0).abs() < 1e-9 && radial.y.abs() < 1e-9 && radial.z.abs() < 1e-9,
        "the +X radial side is kept: {radial:?}"
    );
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "the first (sphere) component stays put",
    );
    assert_same_matrix(
        &cylinder_before.0,
        &body_placement(&controller, 101).0,
        "the cylinder keeps its rotation",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // A settled re-solve writes nothing and dedupes; the axial slide stays free.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled sphere/cylinder tangent writes nothing"
    );
    translate_body(&mut controller, 101, p(0.0, 0.0, 7.0));
    let slid = tangent(&mut controller).expect("slid tangent");
    assert!(slid.objects.is_empty(), "the axial slide stays unsnapped");
    let (slid_anchor, slid_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        (slid_anchor.x - 5.0).abs() < 1e-9
            && slid_anchor.y.abs() < 1e-9
            && (slid_anchor.z - 7.0).abs() < 1e-9,
        "the axis slides along itself: {slid_anchor:?}"
    );
    assert!((slid_direction.z - 1.0).abs() < 1e-9, "{slid_direction:?}");

    // Undo restores the pre-mate geometry; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, undone_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        undone_anchor.x.abs() < 1e-9
            && undone_anchor.y.abs() < 1e-9
            && undone_anchor.z.abs() < 1e-9,
        "undo restores the pre-mate cylinder axis: {undone_anchor:?}"
    );
    assert!(
        (undone_direction.z - 1.0).abs() < 1e-9,
        "{undone_direction:?}"
    );
    let (undone_center, _) = sphere_face(&controller, 100);
    assert!(
        (undone_center.x - 10.0).abs() < 1e-9
            && undone_center.y.abs() < 1e-9
            && (undone_center.z - 5.0).abs() < 1e-9,
        "{undone_center:?}"
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn a_cylinder_then_sphere_tangent_moves_the_sphere_center_to_the_radius_sum() {
    let mut controller = controller_with(database());
    let cylinder_before = body_placement(&controller, 101);
    let sphere_before = body_placement(&controller, 100);
    let (center_before, _) = sphere_face(&controller, 100);
    assert!((center_before.x - 10.0).abs() < 1e-9, "{center_before:?}");
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (center_after, radius_after) = sphere_face(&controller, 100);
    assert!((radius_after - 2.0).abs() < 1e-9, "{radius_after}");
    assert!(
        (center_after.x - 5.0).abs() < 1e-9
            && center_after.y.abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the sphere centre moves to x = 5 at the same z: {center_after:?}"
    );
    let (axis_anchor, axis_direction, cylinder_radius) = cylinder_axis(&controller, 101);
    assert!(
        axis_anchor.x.abs() < 1e-9 && axis_anchor.y.abs() < 1e-9 && axis_anchor.z.abs() < 1e-9,
        "the first (cylinder) axis stays put: {axis_anchor:?}"
    );
    assert!((axis_direction.z - 1.0).abs() < 1e-9, "{axis_direction:?}");
    assert!((cylinder_radius - 3.0).abs() < 1e-9, "{cylinder_radius}");
    let distance = line_distance(center_after, axis_anchor, axis_direction);
    assert!((distance - 5.0).abs() < 1e-9, "{distance}");
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        (radial.x - 1.0).abs() < 1e-9 && radial.y.abs() < 1e-9 && radial.z.abs() < 1e-9,
        "the +X radial side is kept: {radial:?}"
    );
    assert_same_placement(
        &cylinder_before,
        &body_placement(&controller, 101),
        "the first (cylinder) component stays put",
    );
    assert_same_matrix(
        &sphere_before.0,
        &body_placement(&controller, 100).0,
        "the sphere keeps its rotation",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert!(
        tangent(&mut controller)
            .expect("repeat tangent")
            .objects
            .is_empty(),
        "a settled sphere/cylinder tangent writes nothing"
    );
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_center, _) = sphere_face(&controller, 100);
    assert!(
        (undone_center.x - 10.0).abs() < 1e-9
            && undone_center.y.abs() < 1e-9
            && (undone_center.z - 5.0).abs() < 1e-9,
        "undo restores the pre-mate sphere centre: {undone_center:?}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn an_axis_then_sphere_tangent_keeps_the_plus_y_radial_side() {
    let mut controller = controller_with(database());
    let cylinder_before = body_placement(&controller, 101);
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (102, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (center_after, radius_after) = sphere_face(&controller, 102);
    assert!((radius_after - 2.0).abs() < 1e-9, "{radius_after}");
    assert!(
        center_after.x.abs() < 1e-9
            && (center_after.y - 5.0).abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the sphere centre moves in +Y to y = 5 at the same z: {center_after:?}"
    );
    let (axis_anchor, axis_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        axis_anchor.x.abs() < 1e-9 && axis_anchor.y.abs() < 1e-9 && axis_anchor.z.abs() < 1e-9,
        "the first (cylinder) axis stays put: {axis_anchor:?}"
    );
    assert!((axis_direction.z - 1.0).abs() < 1e-9, "{axis_direction:?}");
    let distance = line_distance(center_after, axis_anchor, axis_direction);
    assert!((distance - 5.0).abs() < 1e-9, "{distance}");
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        radial.x.abs() < 1e-9 && (radial.y - 1.0).abs() < 1e-9 && radial.z.abs() < 1e-9,
        "the +Y radial side is kept: {radial:?}"
    );
    assert_same_placement(
        &cylinder_before,
        &body_placement(&controller, 101),
        "the first (cylinder) component stays put",
    );
    assert!(
        tangent(&mut controller)
            .expect("repeat tangent")
            .objects
            .is_empty(),
        "a settled sphere/cylinder tangent writes nothing"
    );
}

#[test]
fn a_sphere_center_on_the_axis_uses_the_deterministic_plus_y_side() {
    // Sphere first: the axis moves to -Y so the centre sits +Y of it at 5.
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(103, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (center_after, _) = sphere_face(&controller, 103);
    assert!(
        center_after.x.abs() < 1e-9
            && center_after.y.abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the first (sphere) centre stays on its axis: {center_after:?}"
    );
    let (axis_anchor, axis_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        axis_anchor.x.abs() < 1e-9
            && (axis_anchor.y + 5.0).abs() < 1e-9
            && axis_anchor.z.abs() < 1e-9,
        "perpendicular_to(+Z) = +Y puts the axis at y = -5: {axis_anchor:?}"
    );
    let distance = line_distance(center_after, axis_anchor, axis_direction);
    assert!((distance - 5.0).abs() < 1e-9, "{distance}");
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        radial.x.abs() < 1e-9 && (radial.y - 1.0).abs() < 1e-9 && radial.z.abs() < 1e-9,
        "{radial:?}"
    );
    assert!(
        tangent(&mut controller)
            .expect("repeat tangent")
            .objects
            .is_empty(),
        "a settled coaxial sphere/cylinder tangent writes nothing"
    );

    // Cylinder first: the sphere centre moves along +Y to y = 5.
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (103, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (center_after, _) = sphere_face(&controller, 103);
    assert!(
        center_after.x.abs() < 1e-9
            && (center_after.y - 5.0).abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the sphere centre moves along the deterministic +Y: {center_after:?}"
    );
    let (axis_anchor, axis_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        axis_anchor.x.abs() < 1e-9 && axis_anchor.y.abs() < 1e-9 && axis_anchor.z.abs() < 1e-9,
        "the first (cylinder) axis stays put: {axis_anchor:?}"
    );
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        radial.x.abs() < 1e-9 && (radial.y - 1.0).abs() < 1e-9 && radial.z.abs() < 1e-9,
        "{radial:?}"
    );
}

#[test]
fn mateflip_refuses_a_sphere_cylinder_tangent_without_writing() {
    let orders: [TangentRefsCase<'_>; 2] = [
        (
            [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
            "sphere-cylinder",
        ),
        (
            [(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
            "cylinder-sphere",
        ),
    ];
    for (refs, label) in orders {
        let mut controller = controller_with(database());
        select(&mut controller, &refs);
        tangent(&mut controller).expect("tangent mate");
        let bodies = [100u128, 101];
        let before: Vec<BodyPlacement> = bodies
            .iter()
            .map(|id| body_placement(&controller, *id))
            .collect();
        let depth_before = undo_depth(&controller);

        let error =
            mateflip(&mut controller).expect_err("a sphere/cylinder tangent has no other side");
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

#[test]
fn a_sphere_cylinder_tangent_survives_reopen_at_the_radius_sum() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (saved_anchor, saved_direction, saved_radius) = cylinder_axis(&controller, 101);
    let (saved_center, _) = sphere_face(&controller, 100);
    let saved_placement = body_placement(&controller, 101);
    assert!(
        (line_distance(saved_center, saved_anchor, saved_direction) - 5.0).abs() < 1e-9,
        "the fixture is settled at the radius sum"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
    assert!(
        rows[0].get("flipped").is_none(),
        "an unflipped row omits the flag"
    );
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent sphere cylinder".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(!reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_direction, reopened_radius) = cylinder_axis(&reopened, 101);
    let (reopened_center, _) = sphere_face(&reopened, 100);
    assert!((reopened_radius - saved_radius).abs() < 1e-9);
    let distance = line_distance(reopened_center, reopened_anchor, reopened_direction);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "reopen solves at the saved radius sum: {distance}"
    );
    assert!(
        length(sub(reopened_anchor, saved_anchor)) < 1e-9,
        "reopen leaves the saved axis in place"
    );
    assert!(
        length(sub(reopened_center, saved_center)) < 1e-9,
        "reopen leaves the saved centre in place"
    );
    assert_same_placement(
        &saved_placement,
        &body_placement(&reopened, 101),
        "reopen leaves the saved cylinder placement in place",
    );

    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let again = tangent(&mut reopened).expect("settled reopened tangent");
    assert!(
        again.objects.is_empty(),
        "the reopened sphere/cylinder tangent is already settled"
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn tangent_refuses_sphere_edge_without_writing() {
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
