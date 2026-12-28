//! Unit tests for the conical-face/conical-face tangent delta
//! (`mate_tangent_cone_pair.rs`) and the pairing rules it must not disturb.
//!
//! The two tangent-plane families are fixed by `flipped`: the unflipped family
//! uses `s = +1` and the flipped family `s = -1` in
//! `n = s sin(theta1) d1 + cos(theta1) w1`. Each test recomputes the expected
//! plane normal and contact ruling from the first cone, checks the second
//! cone's target axis and apex, checks the two cones sit on opposite sides of
//! the plane and share the positive ruling direction, then re-solves the
//! settled pair (the identity) and repeats the solve (a bitwise-identical
//! matrix).

use super::mate_tangent::{tangent_delta, tangent_is_plane_cylinder, tangent_pair_supported};
use super::mate_tangent_cone::{tangent_delta_cone, tangent_pair_supported_cone};
use super::MateRef;
use cad_domain::{Point3, Transform3};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn deg(degrees: f64) -> f64 {
    degrees.to_radians()
}

fn sub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn length(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

fn unit(v: Point3) -> Point3 {
    let len = length(v);
    p(v.x / len, v.y / len, v.z / len)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn near_point(a: Point3, b: Point3) -> bool {
    near(a.x, b.x) && near(a.y, b.y) && near(a.z, b.z)
}

fn apply_point(transform: &Transform3, point: Point3) -> Point3 {
    let m = &transform.matrix;
    p(
        m[0][0] * point.x + m[0][1] * point.y + m[0][2] * point.z + m[0][3],
        m[1][0] * point.x + m[1][1] * point.y + m[1][2] * point.z + m[1][3],
        m[2][0] * point.x + m[2][1] * point.y + m[2][2] * point.z + m[2][3],
    )
}

fn apply_direction(transform: &Transform3, direction: Point3) -> Point3 {
    let m = &transform.matrix;
    p(
        m[0][0] * direction.x + m[0][1] * direction.y + m[0][2] * direction.z,
        m[1][0] * direction.x + m[1][1] * direction.y + m[1][2] * direction.z,
        m[2][0] * direction.x + m[2][1] * direction.y + m[2][2] * direction.z,
    )
}

fn is_identity(transform: &Transform3) -> bool {
    let identity = Transform3::identity().matrix;
    (0..3).all(|row| {
        (0..4).all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
    })
}

fn is_pure_translation(transform: &Transform3) -> bool {
    let identity = Transform3::identity().matrix;
    (0..3).all(|row| {
        (0..3).all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
    })
}

fn cone(apex: Point3, direction: Point3, half_angle: f64) -> MateRef {
    MateRef::Axis {
        anchor: apex,
        direction,
        radius: None,
        half_angle: Some(half_angle),
        apex: Some(apex),
    }
}

/// The expected target axis of the second cone for the family `side`
/// (`+1` unflipped, `-1` flipped): `-side sin(theta2) n + cos(theta2) r1`.
fn expected_axis(second: MateRef, normal: Point3, ruling: Point3, side: f64) -> Point3 {
    let MateRef::Axis {
        half_angle: Some(angle),
        ..
    } = second
    else {
        panic!("the second reference is a cone");
    };
    let (sin, cos) = angle.sin_cos();
    unit(p(
        -side * sin * normal.x + cos * ruling.x,
        -side * sin * normal.y + cos * ruling.y,
        -side * sin * normal.z + cos * ruling.z,
    ))
}

#[test]
fn cone_first_cone_second_unflipped_uses_the_common_ruling_tangent_plane() {
    let first = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), deg(30.0));
    let second = cone(p(5.0, 2.0, 3.0), p(1.0, 0.0, 0.0), deg(20.0));

    let delta = tangent_delta_cone(first, second, false)
        .expect("the cone/cone pair is handled")
        .expect("the cone/cone delta");
    assert!(!is_identity(&delta), "{:?}", delta.matrix);
    assert!(
        !is_pure_translation(&delta),
        "the second cone rotates as well as moves: {:?}",
        delta.matrix
    );

    // d1 = (0, 0, 1) -> w1 = perpendicular_to(d1) = (0, 1, 0); with s = +1:
    // n = 0.5 (0, 0, 1) + sqrt(3)/2 (0, 1, 0), r1 = (0, -0.5, sqrt(3)/2).
    let normal = unit(p(0.0, 3.0f64.sqrt() / 2.0, 0.5));
    let ruling = unit(p(0.0, -0.5, 3.0f64.sqrt() / 2.0));
    assert!(near(length(normal), 1.0));
    assert!(near(dot(normal, p(0.0, 0.0, 1.0)), 0.5));
    assert!(near(dot(normal, ruling), 0.0));
    assert!(near(dot(ruling, p(0.0, 0.0, 1.0)), 3.0f64.sqrt() / 2.0));

    let current_apex = p(5.0, 2.0, 3.0);
    let t = dot(sub(current_apex, p(0.0, 0.0, 0.0)), ruling);
    assert!(t > 1e-9, "the projection is positive: {t}");
    let target_apex = p(t * ruling.x, t * ruling.y, t * ruling.z);
    let target_axis = expected_axis(second, normal, ruling, 1.0);

    let moved_apex = apply_point(&delta, current_apex);
    let moved_axis = apply_direction(&delta, p(1.0, 0.0, 0.0));
    assert!(
        near_point(moved_apex, target_apex),
        "{moved_apex:?} vs {target_apex:?}"
    );
    assert!(
        near_point(moved_axis, target_axis),
        "{moved_axis:?} vs {target_axis:?}"
    );
    assert!(near(length(moved_axis), 1.0));
    let (sin_two, _) = deg(20.0).sin_cos();
    assert!(near(dot(normal, moved_axis), -sin_two));
    assert!(
        dot(normal, p(0.0, 0.0, 1.0)) > 0.0 && dot(normal, moved_axis) < 0.0,
        "the two cones sit on opposite sides of P"
    );
    let offset = sub(moved_apex, p(0.0, 0.0, 0.0));
    assert!(near(dot(normal, offset), 0.0), "the apex sits in P");
    assert!(near(offset.x, t * ruling.x) && near(offset.y, t * ruling.y));
    assert!(near(offset.z, t * ruling.z));
    assert!(
        dot(ruling, moved_axis) > 0.0,
        "both cones share the positive ruling direction"
    );

    // Re-solving the settled pair is the identity; a repeated solve is
    // bitwise identical.
    let settled = cone(moved_apex, moved_axis, deg(20.0));
    let again = tangent_delta_cone(first, settled, false)
        .expect("the settled cone/cone pair is handled")
        .expect("the settled delta");
    assert!(is_identity(&again), "{:?}", again.matrix);
    let repeat = tangent_delta_cone(first, second, false)
        .expect("the cone/cone pair is handled")
        .expect("the repeated delta");
    assert_eq!(repeat.matrix, delta.matrix);
}

#[test]
fn flipped_cone_pair_selects_the_mirror_tangent_plane_family() {
    let first = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), deg(30.0));
    let second = cone(p(5.0, 2.0, 3.0), p(1.0, 0.0, 0.0), deg(20.0));
    let unflipped = tangent_delta_cone(first, second, false)
        .expect("the cone/cone pair is handled")
        .expect("the unflipped delta");
    let flipped = tangent_delta_cone(first, second, true)
        .expect("the flipped cone/cone pair is handled")
        .expect("the flipped delta");
    assert_ne!(
        unflipped.matrix, flipped.matrix,
        "the two families are different placements"
    );

    // flipped: s = -1 -> n = -0.5 (0, 0, 1) + sqrt(3)/2 (0, 1, 0),
    // r1 = (0, 0.5, sqrt(3)/2).
    let normal = unit(p(0.0, 3.0f64.sqrt() / 2.0, -0.5));
    let ruling = unit(p(0.0, 0.5, 3.0f64.sqrt() / 2.0));
    assert!(near(dot(normal, p(0.0, 0.0, 1.0)), -0.5));
    assert!(near(dot(normal, ruling), 0.0));
    assert!(near(dot(ruling, p(0.0, 0.0, 1.0)), 3.0f64.sqrt() / 2.0));

    let current_apex = p(5.0, 2.0, 3.0);
    let t = dot(sub(current_apex, p(0.0, 0.0, 0.0)), ruling);
    assert!(t > 1e-9, "the flipped projection is positive: {t}");
    let target_apex = p(t * ruling.x, t * ruling.y, t * ruling.z);
    let target_axis = expected_axis(second, normal, ruling, -1.0);

    let moved_apex = apply_point(&flipped, current_apex);
    let moved_axis = apply_direction(&flipped, p(1.0, 0.0, 0.0));
    assert!(near_point(moved_apex, target_apex), "{moved_apex:?}");
    assert!(near_point(moved_axis, target_axis), "{moved_axis:?}");
    let (sin_two, _) = deg(20.0).sin_cos();
    assert!(
        near(dot(normal, moved_axis), sin_two),
        "cone 2 lands on the positive side for s = -1"
    );
    assert!(near(dot(normal, sub(moved_apex, p(0.0, 0.0, 0.0))), 0.0));
    assert!(dot(ruling, moved_axis) > 0.0);
    let unflipped_apex = apply_point(&unflipped, current_apex);
    assert!(
        length(sub(moved_apex, unflipped_apex)) > 1e-6,
        "the unflipped family puts the apex elsewhere"
    );

    let settled = cone(moved_apex, moved_axis, deg(20.0));
    let again = tangent_delta_cone(first, settled, true)
        .expect("the settled flipped pair is handled")
        .expect("the settled flipped delta");
    assert!(is_identity(&again), "{:?}", again.matrix);
    let repeat = tangent_delta_cone(first, second, true)
        .expect("the flipped pair is handled")
        .expect("the repeated flipped delta");
    assert_eq!(repeat.matrix, flipped.matrix);
}

#[test]
fn reverse_selection_order_moves_the_other_cone_on_the_same_terms() {
    // C2 is the fixed first cone, C1 the moved second cone.
    let first = cone(p(5.0, 2.0, 3.0), p(1.0, 0.0, 0.0), deg(20.0));
    let second = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), deg(30.0));

    let delta = tangent_delta_cone(first, second, false)
        .expect("the reverse cone/cone pair is handled")
        .expect("the reverse delta");
    assert!(!is_identity(&delta), "{:?}", delta.matrix);
    assert!(!is_pure_translation(&delta), "{:?}", delta.matrix);

    // Fixed axis d2 = (1, 0, 0) -> w2 = perpendicular_to(d2) = (0, 0, 1);
    // with s = +1: n = (sin 20, 0, cos 20), r2 = (cos 20, 0, -sin 20).
    let (sin_twenty, cos_twenty) = deg(20.0).sin_cos();
    let normal = p(sin_twenty, 0.0, cos_twenty);
    let ruling = p(cos_twenty, 0.0, -sin_twenty);
    assert!(near(length(normal), 1.0));
    assert!(near(dot(normal, p(1.0, 0.0, 0.0)), sin_twenty));
    assert!(near(dot(normal, ruling), 0.0));

    let fixed_apex = p(5.0, 2.0, 3.0);
    let current_apex = p(0.0, 0.0, 0.0);
    let t = dot(sub(current_apex, fixed_apex), ruling);
    assert!(t < 1e-9, "the projection falls behind the fixed apex: {t}");
    let target_apex = p(
        fixed_apex.x + ruling.x,
        fixed_apex.y + ruling.y,
        fixed_apex.z + ruling.z,
    );
    let target_axis = expected_axis(second, normal, ruling, 1.0);

    let moved_apex = apply_point(&delta, current_apex);
    let moved_axis = apply_direction(&delta, p(0.0, 0.0, 1.0));
    assert!(near_point(moved_apex, target_apex), "{moved_apex:?}");
    assert!(near_point(moved_axis, target_axis), "{moved_axis:?}");
    let (sin_thirty, _) = deg(30.0).sin_cos();
    assert!(near(dot(normal, moved_axis), -sin_thirty));
    let offset = sub(moved_apex, fixed_apex);
    assert!(near(dot(normal, offset), 0.0), "the moved apex sits in P");
    assert!(near_point(offset, ruling), "the fallback t = 1: {offset:?}");
    assert!(near(dot(ruling, moved_axis), deg(30.0).cos()));

    let settled = cone(moved_apex, moved_axis, deg(30.0));
    let again = tangent_delta_cone(first, settled, false)
        .expect("the settled reverse pair is handled")
        .expect("the settled reverse delta");
    assert!(is_identity(&again), "{:?}", again.matrix);
    let repeat = tangent_delta_cone(first, second, false)
        .expect("the reverse pair is handled")
        .expect("the repeated reverse delta");
    assert_eq!(repeat.matrix, delta.matrix);
}

#[test]
fn positive_projection_is_kept_and_zero_or_negative_projects_to_one_unit() {
    let first = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), deg(30.0));
    let normal = unit(p(0.0, 3.0f64.sqrt() / 2.0, 0.5));
    let ruling = unit(p(0.0, -0.5, 3.0f64.sqrt() / 2.0));
    let (sin_two, _) = deg(20.0).sin_cos();

    // Positive projection t = 2: the apex already lies on the ruling, so the
    // delta is a pure rotation about it and the axial station is kept.
    let apex = p(2.0 * ruling.x, 2.0 * ruling.y, 2.0 * ruling.z);
    let touching = cone(apex, p(1.0, 0.0, 0.0), deg(20.0));
    let delta = tangent_delta_cone(first, touching, false)
        .expect("the touching pair is handled")
        .expect("the touching delta");
    assert!(!is_identity(&delta));
    assert!(!is_pure_translation(&delta));
    let moved_apex = apply_point(&delta, apex);
    assert!(
        near_point(moved_apex, apex),
        "the positive projection is kept: {moved_apex:?}"
    );
    let moved_axis = apply_direction(&delta, p(1.0, 0.0, 0.0));
    let target_axis = expected_axis(touching, normal, ruling, 1.0);
    assert!(near_point(moved_axis, target_axis), "{moved_axis:?}");
    assert!(near(dot(normal, moved_axis), -sin_two));
    let settled = cone(moved_apex, moved_axis, deg(20.0));
    let again = tangent_delta_cone(first, settled, false)
        .expect("the settled touching pair is handled")
        .expect("the settled touching delta");
    assert!(is_identity(&again), "{:?}", again.matrix);

    // Zero and negative projections both fall back to t = 1.0.
    for apex in [
        p(0.0, 0.0, 0.0),
        p(-2.0 * ruling.x, -2.0 * ruling.y, -2.0 * ruling.z),
    ] {
        let second = cone(apex, p(1.0, 0.0, 0.0), deg(20.0));
        let delta = tangent_delta_cone(first, second, false)
            .expect("the fallback pair is handled")
            .expect("the fallback delta");
        let moved_apex = apply_point(&delta, apex);
        assert!(
            near_point(moved_apex, ruling),
            "the fallback lands one unit down the ruling: {moved_apex:?}"
        );
        assert!(near(dot(sub(moved_apex, p(0.0, 0.0, 0.0)), ruling), 1.0));
        let moved_axis = apply_direction(&delta, p(1.0, 0.0, 0.0));
        let target_axis = expected_axis(second, normal, ruling, 1.0);
        assert!(near_point(moved_axis, target_axis), "{moved_axis:?}");
        assert!(near(dot(normal, moved_axis), -sin_two));
        let settled = cone(moved_apex, moved_axis, deg(20.0));
        let again = tangent_delta_cone(first, settled, false)
            .expect("the settled fallback pair is handled")
            .expect("the settled fallback delta");
        assert!(is_identity(&again), "{:?}", again.matrix);
    }
}

#[test]
fn invalid_conical_references_are_refused() {
    let good = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), deg(30.0));
    let other_apex = p(5.0, 2.0, 3.0);

    // Half-angle boundaries: only (0, 90 degrees) with cos > 1e-12 is valid
    // for cone/cone; the right-angle cone is refused here.
    for angle in [0.0, std::f64::consts::FRAC_PI_2, 2.0, f64::NAN, -0.25, -0.1] {
        let bad = cone(other_apex, p(1.0, 0.0, 0.0), angle);
        for flipped in [false, true] {
            assert!(
                tangent_delta_cone(good, bad, flipped)
                    .expect("the cone/cone pair is handled")
                    .is_none(),
                "angle {angle}, flipped {flipped}"
            );
            assert!(
                tangent_delta_cone(bad, good, flipped)
                    .expect("the cone/cone pair is handled")
                    .is_none(),
                "reverse angle {angle}, flipped {flipped}"
            );
        }
        assert!(!tangent_pair_supported_cone(Some(good), Some(bad)));
        assert!(!tangent_pair_supported_cone(Some(bad), Some(good)));
        assert!(!tangent_pair_supported(Some(good), Some(bad)));
        assert!(!tangent_pair_supported(Some(bad), Some(good)));
    }

    // Missing apex.
    let no_apex = MateRef::Axis {
        anchor: other_apex,
        direction: p(1.0, 0.0, 0.0),
        radius: None,
        half_angle: Some(deg(20.0)),
        apex: None,
    };
    assert!(tangent_delta_cone(good, no_apex, false)
        .expect("the cone/cone-shaped pair is handled")
        .is_none());
    assert!(tangent_delta_cone(no_apex, good, false)
        .expect("the cone/cone-shaped pair is handled")
        .is_none());
    assert!(!tangent_pair_supported_cone(Some(good), Some(no_apex)));
    assert!(!tangent_pair_supported_cone(Some(no_apex), Some(good)));
    assert!(!tangent_pair_supported(Some(good), Some(no_apex)));
    assert!(!tangent_pair_supported(Some(no_apex), Some(good)));

    // A radius-bearing axis is not a cone.
    let with_radius = MateRef::Axis {
        anchor: other_apex,
        direction: p(1.0, 0.0, 0.0),
        radius: Some(2.0),
        half_angle: Some(deg(20.0)),
        apex: Some(other_apex),
    };
    assert!(tangent_delta_cone(good, with_radius, false)
        .expect("the cone/cone-shaped pair is handled")
        .is_none());
    assert!(tangent_delta_cone(with_radius, good, false)
        .expect("the cone/cone-shaped pair is handled")
        .is_none());
    assert!(!tangent_pair_supported_cone(Some(good), Some(with_radius)));
    assert!(!tangent_pair_supported_cone(Some(with_radius), Some(good)));
    assert!(!tangent_pair_supported(Some(good), Some(with_radius)));
    assert!(!tangent_pair_supported(Some(with_radius), Some(good)));

    // Zero/NaN direction and non-finite apex.
    for direction in [p(0.0, 0.0, 0.0), p(f64::NAN, 0.0, 0.0)] {
        let bad = MateRef::Axis {
            anchor: other_apex,
            direction,
            radius: None,
            half_angle: Some(deg(20.0)),
            apex: Some(other_apex),
        };
        assert!(tangent_delta_cone(good, bad, false)
            .expect("the cone/cone-shaped pair is handled")
            .is_none());
        assert!(tangent_delta_cone(bad, good, false)
            .expect("the cone/cone-shaped pair is handled")
            .is_none());
        assert!(!tangent_pair_supported(Some(good), Some(bad)));
        assert!(!tangent_pair_supported(Some(bad), Some(good)));
    }
    for apex in [p(f64::NAN, 0.0, 0.0), p(0.0, f64::INFINITY, 0.0)] {
        let bad = MateRef::Axis {
            anchor: other_apex,
            direction: p(1.0, 0.0, 0.0),
            radius: None,
            half_angle: Some(deg(20.0)),
            apex: Some(apex),
        };
        assert!(tangent_delta_cone(good, bad, false)
            .expect("the cone/cone-shaped pair is handled")
            .is_none());
        assert!(tangent_delta_cone(bad, good, false)
            .expect("the cone/cone-shaped pair is handled")
            .is_none());
        assert!(!tangent_pair_supported(Some(good), Some(bad)));
        assert!(!tangent_pair_supported(Some(bad), Some(good)));
    }

    // An axis with no known half angle is not a cone pair at all (the old
    // unknown-axis behavior): not handled (`None`), never supported.
    let unknown = MateRef::Axis {
        anchor: other_apex,
        direction: p(1.0, 0.0, 0.0),
        radius: None,
        half_angle: None,
        apex: Some(other_apex),
    };
    assert!(tangent_delta_cone(good, unknown, false).is_none());
    assert!(tangent_delta_cone(unknown, good, false).is_none());
    assert!(!tangent_pair_supported_cone(Some(good), Some(unknown)));
    assert!(!tangent_pair_supported_cone(Some(unknown), Some(good)));
    assert!(!tangent_pair_supported(Some(good), Some(unknown)));
}

#[test]
fn old_plane_cone_sphere_cone_and_cone_cylinder_rules_are_unchanged() {
    // Plane/cone: the old example still tilts the axis to dot(n, d) = 0.5 and
    // its flipped family mirrors it.
    let plane = MateRef::Face {
        anchor: p(0.0, 0.0, 0.0),
        normal: p(0.0, 0.0, 1.0),
    };
    let apex = p(2.0, 3.0, 4.0);
    let cone_ref = cone(apex, p(0.0, 0.0, 1.0), deg(30.0));
    let plane_cone = tangent_delta(plane, cone_ref, false).expect("plane/cone delta");
    let direction = apply_direction(&plane_cone, p(0.0, 0.0, 1.0));
    assert!(near(dot(p(0.0, 0.0, 1.0), direction), 0.5), "{direction:?}");
    assert!(near(apply_point(&plane_cone, apex).z, 0.0));
    let flipped = tangent_delta(plane, cone_ref, true).expect("flipped plane/cone delta");
    let flipped_direction = apply_direction(&flipped, p(0.0, 0.0, 1.0));
    assert!(near(dot(p(0.0, 0.0, 1.0), flipped_direction), -0.5));

    // The old plane/cone and cone/plane rules still accept a right-angle cone
    // (theta = 90 degrees); only the new cone/cone pair refuses it.
    let right_angle = cone(apex, p(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_2);
    assert!(tangent_delta_cone(plane, right_angle, false)
        .expect("plane/cone is handled")
        .is_some());
    assert!(tangent_delta_cone(right_angle, plane, false)
        .expect("cone/plane is handled")
        .is_some());
    assert!(tangent_delta_cone(right_angle, plane, true)
        .expect("cone/plane is handled")
        .is_some());

    // Sphere/cone: external and inside families both remain solved.
    let sphere = MateRef::Center {
        anchor: p(10.0, 0.0, 4.0),
        radius: 2.0,
    };
    let cone_at_origin = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), deg(30.0));
    assert!(tangent_delta(cone_at_origin, sphere, false).is_some());
    assert!(tangent_delta(cone_at_origin, sphere, true).is_some());
    assert!(tangent_delta(sphere, cone_at_origin, false).is_some());
    assert!(tangent_delta_cone(cone_at_origin, sphere, true)
        .expect("cone/sphere is handled")
        .is_some());

    // Cone/cylinder: both orders solved unflipped; cylinder first (cylinder,
    // cone) is solved flipped (the fixed perpendicular plane family), while
    // cone first (cone, cylinder) refuses the flip.
    let cylinder = MateRef::Axis {
        anchor: p(0.0, 0.0, 5.0),
        direction: p(1.0, 0.0, 0.0),
        radius: Some(1.0),
        half_angle: None,
        apex: None,
    };
    assert!(tangent_delta_cone(cone_at_origin, cylinder, false)
        .expect("cone/cylinder is handled")
        .is_some());
    assert!(tangent_delta_cone(cylinder, cone_at_origin, false)
        .expect("cylinder/cone is handled")
        .is_some());
    assert!(tangent_delta_cone(cone_at_origin, cylinder, true)
        .expect("cone/cylinder is handled")
        .is_none());
    assert!(tangent_delta_cone(cylinder, cone_at_origin, true)
        .expect("cylinder/cone is handled")
        .is_some());
    assert!(tangent_delta(cone_at_origin, cylinder, true).is_none());
    assert!(tangent_delta(cylinder, cone_at_origin, true).is_some());

    // Sphere/cylinder: the old external radial side is unchanged; flipped is
    // still refused.
    let sphere_cylinder = tangent_delta(cylinder, sphere, false).expect("sphere/cylinder delta");
    assert!(is_pure_translation(&sphere_cylinder));
    assert!(tangent_delta(cylinder, sphere, true).is_none());
}

#[test]
fn supported_and_flags_cover_cone_cone_pairs() {
    let first = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), deg(30.0));
    let second = cone(p(5.0, 2.0, 3.0), p(1.0, 0.0, 0.0), deg(20.0));

    assert!(tangent_pair_supported_cone(Some(first), Some(second)));
    assert!(tangent_pair_supported_cone(Some(second), Some(first)));
    assert!(tangent_pair_supported(Some(first), Some(second)));
    assert!(tangent_pair_supported(Some(second), Some(first)));

    assert!(tangent_delta(first, second, false).is_some());
    assert!(tangent_delta(second, first, false).is_some());
    assert!(tangent_delta(first, second, true).is_some());
    assert!(tangent_delta(second, first, true).is_some());
    assert!(tangent_delta_cone(first, second, true)
        .expect("the flipped cone/cone pair is handled")
        .is_some());
    assert!(tangent_delta_cone(second, first, true)
        .expect("the reverse flipped cone/cone pair is handled")
        .is_some());

    // The one-shot flip predicate is unchanged: cone/cone is a steady-state
    // family choice like two cylinders, not a plane/axis one-shot pair.
    assert!(!tangent_is_plane_cylinder(first, second));
    assert!(!tangent_is_plane_cylinder(second, first));
    let plane = MateRef::Face {
        anchor: p(0.0, 0.0, 0.0),
        normal: p(0.0, 0.0, 1.0),
    };
    assert!(tangent_is_plane_cylinder(plane, first));
    let cylinder = MateRef::Axis {
        anchor: p(0.0, 0.0, 5.0),
        direction: p(1.0, 0.0, 0.0),
        radius: Some(1.0),
        half_angle: None,
        apex: None,
    };
    assert!(!tangent_is_plane_cylinder(first, cylinder));
}
