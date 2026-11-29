#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn leaving_an_exact_top_view_never_flips_the_screen() {
    let start = top_down_3d();
    let original_up = screen_up(&start);
    for pitch in [-0.1_f64, 0.1] {
        let mut camera = start;
        camera.orbit(0.0, pitch).unwrap();
        let up = screen_up(&camera);
        assert!(
            dot3(up, original_up) > 0.99,
            "pitch {pitch} turned the screen upside down: up={up:?}"
        );
        assert_orthonormal(&camera);
    }
}
#[test]
pub(crate) fn clamp_stops_at_the_pole_without_crossing_or_snapping() {
    let mut camera = top_down_3d();
    let forward = camera.view_basis().unwrap().forward;
    // Pushing further past the pole is a wall, not a rotation.
    camera
        .orbit_with_mode(0.0, -1.0, OrbitPoleMode::Clamp, MIN_3D_DISTANCE)
        .unwrap();
    assert!(
        dot3(camera.view_basis().unwrap().forward, forward) > 1.0 - 1e-9,
        "a clamped orbit must not move the view past the pole"
    );
    // Coming back is legal and keeps the distance.
    let distance = camera.distance();
    camera
        .orbit_with_mode(0.2, 0.2, OrbitPoleMode::Clamp, MIN_3D_DISTANCE)
        .unwrap();
    assert!((camera.distance() - distance).abs() < 1e-9);
    assert_orthonormal(&camera);
}
#[test]
pub(crate) fn free_mode_crosses_the_pole_and_keeps_the_rotation_continuous() {
    let mut camera = top_down_3d();
    let before = camera.view_basis().unwrap();
    camera
        .orbit_with_mode(
            0.0,
            -std::f64::consts::PI,
            OrbitPoleMode::Free,
            MIN_3D_DISTANCE,
        )
        .unwrap();
    let after = camera.view_basis().unwrap();
    // Exactly over the pole: the view direction reverses, the up hint rides the
    // same rotation (so the screen is upside down rather than flipped by a
    // re-derived world axis).
    assert!(
        (after.forward.z - 1.0).abs() < 1e-9,
        "forward={:?}",
        after.forward
    );
    assert!(
        dot3(after.up, before.up) < -0.99,
        "up must follow the rotation: before={:?} after={:?}",
        before.up,
        after.up
    );
    assert_orthonormal(&camera);
}
#[test]
pub(crate) fn roll_mode_near_the_pole_rolls_without_changing_the_view_direction() {
    // Five degrees off the vertical: inside the roll band, still upright.
    let tilt = 5.0_f64.to_radians();
    let forward = p(tilt.sin(), 0.0, -tilt.cos());
    let camera = Camera {
        eye: scale3(forward, -1000.0),
        target: p(0.0, 0.0, 0.0),
        up: p(0.0, 0.0, 1.0),
        projection: Projection::perspective(std::f64::consts::FRAC_PI_4).unwrap(),
    };
    let before = camera.view_basis().unwrap();
    let mut rolled = camera;
    rolled
        .orbit_with_mode(0.4, 0.0, OrbitPoleMode::Roll, MIN_3D_DISTANCE)
        .unwrap();
    let after = rolled.view_basis().unwrap();
    assert!(
        dot3(before.forward, after.forward) > 1.0 - 1e-12,
        "a near-pole roll must not change the view direction"
    );
    assert!(
        dot3(before.up, after.up) < 1.0 - 1e-3,
        "the screen up must rotate by the yaw"
    );
    // The same drag in clamp mode is an azimuth change, not a pure roll.
    let mut clamped = camera;
    clamped
        .orbit_with_mode(0.4, 0.0, OrbitPoleMode::Clamp, MIN_3D_DISTANCE)
        .unwrap();
    assert!(
        dot3(before.forward, clamped.view_basis().unwrap().forward) < 1.0 - 1e-9,
        "clamp mode yaws the view direction outside the roll band"
    );
    assert_orthonormal(&rolled);
}
#[test]
pub(crate) fn quaternion_basis_round_trips_every_standard_view() {
    for view in StandardView::ALL {
        let camera = Camera {
            eye: scale3(view.eye_offset(), 1000.0),
            target: p(0.0, 0.0, 0.0),
            up: view.up_hint(),
            projection: Projection::perspective(std::f64::consts::FRAC_PI_4).unwrap(),
        };
        let basis = camera.view_basis().unwrap();
        let quat = super::super::orientation::Quat::from_basis(basis);
        assert!(
            length3(sub(quat.forward(), basis.forward)) < 1e-12,
            "{view:?}"
        );
        assert!(length3(sub(quat.up(), basis.up)) < 1e-12, "{view:?}");
        assert!(length3(sub(quat.right(), basis.right)) < 1e-12, "{view:?}");
    }
}
#[test]
pub(crate) fn orbit_pole_mode_tokens_round_trip() {
    assert_eq!(OrbitPoleMode::default(), OrbitPoleMode::Clamp);
    for mode in OrbitPoleMode::ALL {
        assert_eq!(OrbitPoleMode::parse(mode.token()), Some(mode));
    }
    assert_eq!(OrbitPoleMode::parse("nope"), None);
    assert_eq!(OrbitPoleMode::parse("Clamp"), None);
}
