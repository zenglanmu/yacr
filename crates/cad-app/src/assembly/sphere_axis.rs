
#[test]
fn sphere_axis_tangent_moves_to_the_radius_sum_on_the_current_side() {
    let sphere = center(p(10.0, 0.0, 5.0), 2.0);
    let cylinder = axis_with_radius(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 3.0);

    // Sphere first: the cylinder axis moves to x = 5 (distance 5, +X side).
    let moved_axis = tangent_delta(sphere, cylinder, false).expect("sphere/axis delta");
    assert!(is_pure_translation(&moved_axis));
    let moved = apply_point(&moved_axis, p(0.0, 0.0, 0.0));
    assert!(
        (moved.x - 5.0).abs() < 1e-9 && moved.y.abs() < 1e-9 && moved.z.abs() < 1e-9,
        "{moved:?}"
    );
    // Re-solving is a no-op and the axial slide stays free.
    let settled = axis_with_radius(moved, p(0.0, 0.0, 1.0), 3.0);
    assert!(is_identity(
        &tangent_delta(sphere, settled, false).expect("settled delta")
    ));
    let slid = axis_with_radius(p(5.0, 0.0, 12.0), p(0.0, 0.0, 1.0), 3.0);
    assert!(is_identity(
        &tangent_delta(sphere, slid, false).expect("slide delta")
    ));

    // Axis first: the sphere centre moves to x = 5 at the same z.
    let moved_center = tangent_delta(cylinder, sphere, false).expect("axis/sphere delta");
    assert!(is_pure_translation(&moved_center));
    let moved = apply_point(&moved_center, p(10.0, 0.0, 5.0));
    assert!(
        (moved.x - 5.0).abs() < 1e-9 && moved.y.abs() < 1e-9 && (moved.z - 5.0).abs() < 1e-9,
        "{moved:?}"
    );

    // A centre on the axis uses perpendicular_to(+Z) = +Y deterministically.
    let on_axis = center(p(0.0, 0.0, 5.0), 2.0);
    let moved_axis = tangent_delta(on_axis, cylinder, false).expect("degenerate delta");
    let moved = apply_point(&moved_axis, p(0.0, 0.0, 0.0));
    assert!(
        moved.x.abs() < 1e-9 && (moved.y + 5.0).abs() < 1e-9 && moved.z.abs() < 1e-9,
        "{moved:?}"
    );
    let moved_center = tangent_delta(cylinder, on_axis, false).expect("degenerate reverse delta");
    let moved = apply_point(&moved_center, p(0.0, 0.0, 5.0));
    assert!(
        moved.x.abs() < 1e-9 && (moved.y - 5.0).abs() < 1e-9 && (moved.z - 5.0).abs() < 1e-9,
        "{moved:?}"
    );
}
