
#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    fn absolute(increment: f64) -> PolarSettings {
        PolarSettings::absolute(increment)
    }

    #[test]
    fn normalize_and_angular_distance_wrap_both_ways() {
        assert_eq!(normalize_degrees(0.0), 0.0);
        assert_eq!(normalize_degrees(360.0), 0.0);
        assert_eq!(normalize_degrees(-90.0), 270.0);
        assert_eq!(normalize_degrees(450.0), 90.0);
        assert!((angular_distance(10.0, 350.0) - 20.0).abs() < 1e-12);
        assert!((angular_distance(0.0, 180.0) - 180.0).abs() < 1e-12);
        assert!((angular_distance(90.0, 91.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn a_direction_needs_a_real_delta() {
        assert_eq!(direction_degrees(p(1.0, 1.0), p(1.0, 1.0)), None);
        assert!((direction_degrees(p(0.0, 0.0), p(1.0, 0.0)).unwrap()).abs() < 1e-12);
        assert!((direction_degrees(p(0.0, 0.0), p(0.0, 1.0)).unwrap() - 90.0).abs() < 1e-12);
        assert!((direction_degrees(p(0.0, 0.0), p(-1.0, 0.0)).unwrap() - 180.0).abs() < 1e-12);
        assert!((direction_degrees(p(0.0, 0.0), p(0.0, -1.0)).unwrap() - 270.0).abs() < 1e-12);
        let nan = Point3 {
            x: f64::NAN,
            y: 0.0,
            z: 0.0,
        };
        assert_eq!(direction_degrees(p(0.0, 0.0), nan), None);
    }

    #[test]
    fn an_increment_multiple_is_acquired_and_the_point_slides_along_the_ray() {
        // 90° increment, cursor 10 right / 0.8 up (4.6°, inside the band): near
        // 0°, so it acquires 0° and keeps only the X distance (the projection
        // onto the 0° ray).
        let snap = polar_constrain(p(0.0, 0.0), p(10.0, 0.8), absolute(90.0), &[]);
        let hint = snap.tracking.expect("a direction within the band acquires");
        assert!((hint.angle_degrees - 0.0).abs() < 1e-12);
        assert!((hint.distance - 10.0).abs() < 1e-12);
        assert!((snap.point.x - 10.0).abs() < 1e-12);
        assert!((snap.point.y - 0.0).abs() < 1e-12);
        // A direction far from any multiple stays raw and reports nothing.
        let raw = p(10.0, 10.0);
        let snap = polar_constrain(p(0.0, 0.0), raw, absolute(90.0), &[]);
        assert_eq!(snap.point, raw);
        assert_eq!(snap.tracking, None);
    }

    #[test]
    fn a_45_degree_increment_tracks_diagonals() {
        let settings = absolute(45.0);
        let snap = polar_constrain(p(0.0, 0.0), p(10.0, 9.0), settings, &[]);
        let hint = snap.tracking.unwrap();
        assert!((hint.angle_degrees - 45.0).abs() < 1e-9, "{hint:?}");
        // The projected distance is the length along the 45° ray.
        let expected = (10.0 + 9.0) / std::f64::consts::SQRT_2;
        assert!((hint.distance - expected).abs() < 1e-9);
        assert!((snap.point.x - snap.point.y).abs() < 1e-12);
    }

    #[test]
    fn the_acquisition_band_is_the_declared_threshold() {
        let settings = PolarSettings {
            increment_degrees: 90.0,
            base_degrees: 0.0,
            acquisition_degrees: 5.0,
            distance_spacing: None,
        };
        // 5° off exactly acquires; 5.5° does not.
        let inside = p(
            10.0 * 5.0_f64.to_radians().cos(),
            10.0 * 5.0_f64.to_radians().sin(),
        );
        assert!(polar_constrain(p(0.0, 0.0), inside, settings, &[])
            .tracking
            .is_some());
        let outside = p(
            10.0 * 5.5_f64.to_radians().cos(),
            10.0 * 5.5_f64.to_radians().sin(),
        );
        assert_eq!(
            polar_constrain(p(0.0, 0.0), outside, settings, &[]).tracking,
            None
        );
    }

    #[test]
    fn a_relative_base_rotates_the_tracked_family() {
        let settings = PolarSettings {
            increment_degrees: 90.0,
            base_degrees: 30.0,
            acquisition_degrees: DEFAULT_POLAR_ACQUISITION_DEGREES,
            distance_spacing: None,
        };
        // The family is 30°, 120°, 210°, 300°.
        let snap = polar_constrain(p(0.0, 0.0), p(10.0, 6.0), settings, &[]);
        let hint = snap.tracking.unwrap();
        assert!((hint.angle_degrees - 30.0).abs() < 1e-9, "{hint:?}");
        // 0° is no longer a tracked angle at this base.
        assert_eq!(
            polar_constrain(p(0.0, 0.0), p(10.0, 0.5), settings, &[]).tracking,
            None
        );
    }

    #[test]
    fn additional_angles_track_without_multiplying_and_are_optional() {
        let settings = absolute(90.0);
        // 17° is not a multiple of 90; it tracks only when supplied.
        let raw = p(
            10.0 * 17.0_f64.to_radians().cos(),
            10.0 * 17.0_f64.to_radians().sin(),
        );
        assert_eq!(
            polar_constrain(p(0.0, 0.0), raw, settings, &[]).tracking,
            None
        );
        let snap = polar_constrain(p(0.0, 0.0), raw, settings, &[17.0]);
        let hint = snap.tracking.unwrap();
        assert!((hint.angle_degrees - 17.0).abs() < 1e-9);
        // The additional angle is a single ray: 34° is not tracked.
        let twice = p(
            10.0 * 34.0_f64.to_radians().cos(),
            10.0 * 34.0_f64.to_radians().sin(),
        );
        assert_eq!(
            polar_constrain(p(0.0, 0.0), twice, settings, &[17.0]).tracking,
            None
        );
    }

    #[test]
    fn the_nearest_candidate_wins_and_ties_choose_the_smaller_angle() {
        // 10° increment and direction 12.5°: 10° and 15° are equidistant, and the
        // tie resolves to the smaller angle.
        let settings = absolute(10.0);
        let raw = p(
            10.0 * 12.5_f64.to_radians().cos(),
            10.0 * 12.5_f64.to_radians().sin(),
        );
        let hint = polar_constrain(p(0.0, 0.0), raw, settings, &[])
            .tracking
            .unwrap();
        assert!((hint.angle_degrees - 10.0).abs() < 1e-9, "{hint:?}");
        // An additional angle at the exact direction wins over the multiple.
        let snap = polar_constrain(p(0.0, 0.0), raw, settings, &[12.5]);
        assert!((snap.tracking.unwrap().angle_degrees - 12.5).abs() < 1e-9);
        // ...and one closer than the multiple wins as well.
        let snap = polar_constrain(p(0.0, 0.0), raw, settings, &[13.0]);
        assert!((snap.tracking.unwrap().angle_degrees - 13.0).abs() < 1e-9);
    }

    #[test]
    fn a_zero_length_input_has_no_ray_and_no_hint() {
        let previous = p(3.0, 4.0);
        let snap = polar_constrain(previous, previous, absolute(90.0), &[]);
        assert_eq!(snap.point, previous);
        assert_eq!(snap.tracking, None);
    }

    #[test]
    fn z_is_always_the_raw_input_z() {
        let previous = Point3 {
            x: 0.0,
            y: 0.0,
            z: 2.0,
        };
        let raw = Point3 {
            x: 10.0,
            y: 0.5,
            z: 7.5,
        };
        let snap = polar_constrain(previous, raw, absolute(90.0), &[]);
        assert_eq!(snap.point.z, 7.5);
    }

    #[test]
    fn polar_snap_quantises_the_distance_along_the_ray() {
        let settings = PolarSettings {
            increment_degrees: 90.0,
            base_degrees: 0.0,
            acquisition_degrees: DEFAULT_POLAR_ACQUISITION_DEGREES,
            distance_spacing: Some(5.0),
        };
        // 12.4 along 0° quantises to 10.
        let snap = polar_constrain(p(0.0, 0.0), p(12.4, 0.4), settings, &[]);
        let hint = snap.tracking.unwrap();
        assert!((hint.distance - 10.0).abs() < 1e-9, "{hint:?}");
        assert!((snap.point.x - 10.0).abs() < 1e-9);
        // Without a spacing the same input keeps the projected distance.
        let snap = polar_constrain(p(0.0, 0.0), p(12.4, 0.4), absolute(90.0), &[]);
        assert!((snap.tracking.unwrap().distance - 12.4).abs() < 1e-9);
    }

    #[test]
    fn polar_distance_snap_rounds_half_away_from_zero_and_ignores_bad_spacing() {
        assert_eq!(polar_distance_snap(12.4, 5.0), 10.0);
        assert_eq!(polar_distance_snap(12.5, 5.0), 15.0);
        assert_eq!(polar_distance_snap(0.0, 5.0), 0.0);
        assert_eq!(polar_distance_snap(-1.0, 5.0), -1.0);
        for spacing in [-2.0, f64::NAN, f64::INFINITY] {
            assert!(!polar_distance_is_valid(spacing), "{spacing:?}");
            assert_eq!(polar_distance_snap(12.4, spacing), 12.4, "{spacing:?}");
        }
        // A zero polar distance is valid ("use SNAPUNIT") but is not a spacing, so
        // the pure helper leaves the distance alone.
        assert!(polar_distance_is_valid(0.0));
        assert_eq!(polar_distance_snap(12.4, 0.0), 12.4);
    }

    #[test]
    fn an_invalid_increment_never_guesses_but_additional_angles_still_track() {
        for increment in [0.0, -90.0, 360.0, 400.0, f64::NAN, f64::INFINITY] {
            assert!(!polar_increment_is_valid(increment), "{increment:?}");
            // No increment family, so 0° does not track...
            assert_eq!(
                polar_constrain(p(0.0, 0.0), p(10.0, 0.1), absolute(increment), &[]).tracking,
                None,
                "{increment:?}"
            );
            // ...but an additional angle still does.
            let snap = polar_constrain(p(0.0, 0.0), p(10.0, 0.1), absolute(increment), &[0.0]);
            assert!(snap.tracking.is_some(), "{increment:?}");
        }
    }

    #[test]
    fn only_valid_additional_angles_are_used() {
        for angle in [-1.0, 360.0, f64::NAN] {
            assert!(!additional_angle_is_valid(angle), "{angle:?}");
        }
        for angle in [0.0, 17.0, 359.9] {
            assert!(additional_angle_is_valid(angle), "{angle:?}");
        }
        assert!(additional_angle_is_valid(0.0));
        assert!(!additional_angle_is_valid(f64::NEG_INFINITY));
    }

    #[test]
    fn a_tracking_hint_matches_the_constrained_point_it_describes() {
        let previous = p(1.0, 2.0);
        let raw = p(8.0, 2.6);
        let settings = absolute(90.0);
        let hint = polar_tracking_hint(previous, raw, settings, &[]).unwrap();
        let snap = polar_constrain(previous, raw, settings, &[]);
        assert_eq!(snap.tracking, Some(hint));
        let dx = snap.point.x - previous.x;
        let dy = snap.point.y - previous.y;
        assert!((dx.hypot(dy) - hint.distance).abs() < 1e-9);
    }
}
