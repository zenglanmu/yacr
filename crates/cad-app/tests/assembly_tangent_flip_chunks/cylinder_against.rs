
#[test]
fn cylinder_against_a_cone_reference_flips_to_the_fixed_perpendicular_plane() {
    // Cylinder face 102 first, cone face 100 second: the fixed perpendicular
    // n = perpendicular_to((0, 1, 0)) = (0, 0, -1) is the plane z = 1; the cone
    // axis rotates to (0, -0.8, -0.6), the apex moves to (0, 0, 1) and face 0's
    // origin (apex + 4 axis) lands at (0, -3.2, -1.4).
    let mut controller = controller_with(cone_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Tangent,
        components: vec![EntityId(102), EntityId(100)],
        value: None,
        sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
        flipped: false,
    }];
    let before_cone_second = cone_axis(&controller, 103);
    let before_box = box_plane(&controller, 101, 4);
    let before_cylinder = cylinder_axis(&controller, 102);
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("cylinder first has a flipped solution");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "mateflip.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    let after_cylinder = cylinder_axis(&controller, 102);
    assert!(length(sub(after_cylinder.0, before_cylinder.0)) < 1e-9);
    assert!(length(sub(after_cylinder.1, before_cylinder.1)) < 1e-9);
    let after_cone = cone_axis(&controller, 100);
    assert!(
        length(sub(after_cone.0, p(0.0, -3.2, -1.4))) < 1e-9,
        "{:?}",
        after_cone.0
    );
    assert!(
        length(sub(after_cone.1, p(0.0, -0.8, -0.6))) < 1e-9,
        "{:?}",
        after_cone.1
    );
    let normal = p(0.0, 0.0, -1.0);
    let apex = p(0.0, 0.0, 1.0);
    assert!((dot(normal, sub(apex, p(20.0, 8.0, 4.0))) - 3.0).abs() < 1e-9);
    assert!((dot(normal, after_cone.1) - 0.6).abs() < 1e-9);
    assert!(dot(normal, sub(p(20.0, 8.0, 4.0), apex)) < 0.0);
    let after_cone_second = cone_axis(&controller, 103);
    assert!(length(sub(after_cone_second.0, before_cone_second.0)) < 1e-9);
    assert!(length(sub(after_cone_second.1, before_cone_second.1)) < 1e-9);
    let after_box = box_plane(&controller, 101, 4);
    assert!(length(sub(after_box.0, before_box.0)) < 1e-9);
    assert!(length(sub(after_box.1, before_box.1)) < 1e-9);
}
