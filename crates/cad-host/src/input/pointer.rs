//! Pointer gesture handling (press/drag/orbit/pan/box-select) and 3D navigation.
#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::input::DRAG_THRESHOLD_LOGICAL_PX;
use cad_app::interaction::PointerPhase;

#[cfg(test)]
mod orbit_rate_tests {
    //! The rate arithmetic itself: the base rate, the user multiplier and the
    //! defensive clamp. The end-to-end camera effect is pinned by
    //! `crate::tests::settings_orbit`.

    use super::*;

    /// `100` % is the documented `0.0035` rad per logical pixel.
    #[test]
    fn the_base_rate_is_the_hundred_percent_rate() {
        assert!((orbit_radians_per_pixel(100.0) - 0.0035).abs() < 1e-15);
    }

    /// The multiplier is linear across the accepted range (`25..=200`).
    #[test]
    fn the_multiplier_is_linear_between_25_and_200() {
        assert!((orbit_radians_per_pixel(50.0) - 0.00175).abs() < 1e-15);
        assert!((orbit_radians_per_pixel(25.0) - 0.000875).abs() < 1e-15);
        assert!((orbit_radians_per_pixel(200.0) - 0.007).abs() < 1e-15);
    }

    /// A hand-edited preference outside the schema range cannot run away: the
    /// multiplier is clamped to `[0.25, 2.0]`, and a non-finite percentage falls
    /// back to the base rate.
    #[test]
    fn an_out_of_range_or_non_finite_percentage_cannot_run_away() {
        assert_eq!(
            orbit_radians_per_pixel(500.0),
            orbit_radians_per_pixel(200.0)
        );
        assert_eq!(orbit_radians_per_pixel(1.0), orbit_radians_per_pixel(25.0));
        assert_eq!(
            orbit_radians_per_pixel(f64::NAN),
            orbit_radians_per_pixel(100.0)
        );
        assert_eq!(
            orbit_radians_per_pixel(f64::INFINITY),
            orbit_radians_per_pixel(100.0)
        );
        assert_eq!(
            orbit_radians_per_pixel(-50.0),
            orbit_radians_per_pixel(100.0)
        );
    }

    /// A 100 px drag at 100 % is `0.35` rad yaw; vertical drag pitches with the
    /// opposite sign convention and the same magnitude.
    #[test]
    fn a_hundred_pixel_drag_yaws_the_base_rate() {
        let rate = orbit_radians_per_pixel(100.0);
        let (yaw, pitch) = orbit_delta([100.0, 100.0], [200.0, 100.0], rate);
        assert!((yaw + 0.35).abs() < 1e-12, "{yaw}");
        assert_eq!(pitch, 0.0);

        let (yaw, pitch) = orbit_delta([0.0, 0.0], [0.0, 100.0], rate);
        assert_eq!(yaw, 0.0);
        assert!((pitch - 0.35).abs() < 1e-12, "{pitch}");
    }

    /// A non-finite delta or rate produces no rotation rather than a NaN angle.
    #[test]
    fn a_non_finite_delta_or_rate_yields_no_rotation() {
        let rate = orbit_radians_per_pixel(100.0);
        assert_eq!(orbit_delta([0.0, 0.0], [f64::NAN, 0.0], rate), (0.0, 0.0));
        assert_eq!(orbit_delta([0.0, 0.0], [10.0, f64::NAN], rate), (0.0, 0.0));
        assert_eq!(
            orbit_delta([0.0, 0.0], [10.0, 10.0], f64::INFINITY),
            (0.0, 0.0)
        );
    }
}
mod begin_box_gesture;
mod box_dash_logical_px;
mod left_drag_pans;
mod pointer_logical;
pub(crate) use box_dash_logical_px::{
    BOX_DASH_LOGICAL_PX, BOX_GAP_LOGICAL_PX, BOX_MAX_SEGMENTS, ZOOM_WINDOW_MIN_DRAG_LOGICAL_PX,
};
pub(crate) use left_drag_pans::{
    logical_distance, orbit_delta, orbit_radians_per_pixel, ORBIT_RADIANS_PER_PIXEL,
    ORBIT_SENSITIVITY_MAX_MULTIPLIER, ORBIT_SENSITIVITY_MIN_MULTIPLIER,
};
