//! Polar tracking (F10) contracts at the host boundary.
//!
//! The rule itself is a pure function in [`crate::polar`]; these tests prove the
//! parts that must *apply* it agree: the capture path
//! ([`HostController::capture_tool_point`]), the preview projection the rubber band
//! is drawn from, the live tracking hint the chrome paints, and the `ORTHO`
//! exclusion both setters own.

use super::*;
use crate::MeasurementToolKind;
use cad_domain::Point3;

/// Start a free-point draw capture with object snapping off, so the assertions are
/// about polar tracking and not about a snap target that happens to be nearby.
fn line_capture(controller: &mut HostController) {
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
}

#[test]
fn polar_tracking_off_stores_the_raw_second_point() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.capture_tool_point(p(10.0, 3.0)).unwrap();
    assert_eq!(
        controller.session.draw_preview().unwrap().points,
        vec![p(0.0, 0.0), p(10.0, 3.0)],
        "with polar tracking off nothing constrains the point"
    );
}

#[test]
fn polar_tracking_on_constrains_an_acquisition_and_the_preview_agrees() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();

    controller.set_polar_tracking_enabled(true);
    // 10 right / 0.6 up (3.4°) is inside the acquisition band of the 90°
    // increment's 0° ray: the preview must show the projected point, not the raw
    // cursor.
    controller.move_tool_cursor(p(10.0, 0.6)).unwrap();
    let preview = controller.session.draw_preview().unwrap();
    assert_eq!(preview.cursor, Some(p(10.0, 0.0)));

    controller.capture_tool_point(p(10.0, 0.6)).unwrap();
    assert_eq!(
        controller.session.draw_preview().unwrap().points,
        vec![p(0.0, 0.0), p(10.0, 0.0)],
        "the committed point is the tracked point the preview showed"
    );
}

#[test]
fn a_direction_outside_the_band_keeps_the_raw_point() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.set_polar_tracking_enabled(true);
    // 45° is 45° away from both 0° and 90°: no acquisition, no constraint.
    controller.capture_tool_point(p(10.0, 10.0)).unwrap();
    assert_eq!(
        controller.session.draw_preview().unwrap().points,
        vec![p(0.0, 0.0), p(10.0, 10.0)]
    );
}

#[test]
fn the_increment_token_rotates_the_tracked_family() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.set_polar_tracking_enabled(true);
    controller.set_polar_increment(45.0).unwrap();
    // 45° is now a tracked angle: 10 right / 9 up projects onto the diagonal.
    controller.capture_tool_point(p(10.0, 9.0)).unwrap();
    let points = controller.session.draw_preview().unwrap().points;
    assert_eq!(points.len(), 2);
    assert!((points[1].x - points[1].y).abs() < 1e-9, "{points:?}");
    assert!(points[1].x > 9.0, "{points:?}");
}

#[test]
fn the_additional_angles_only_track_when_polarmode_bit_four_is_set() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.set_polar_tracking_enabled(true);
    controller.set_polar_additional(vec![17.0]).unwrap();
    // The stored angle does nothing while bit 4 is clear.
    controller.capture_tool_point(p(10.0, 3.05)).unwrap();
    assert_eq!(
        controller.session.draw_preview().unwrap().points,
        vec![p(0.0, 0.0), p(10.0, 3.05)]
    );

    // With bit 4 on, the same direction acquires 17°.
    controller.undo_draw_point().unwrap();
    controller
        .set_polar_mode(crate::polar::POLARMODE_ADDITIONAL_ANGLES)
        .unwrap();
    controller.capture_tool_point(p(10.0, 3.055)).unwrap();
    let points = controller.session.draw_preview().unwrap().points;
    let expected = 10.0 * 17.0_f64.to_radians().cos() + 3.055 * 17.0_f64.to_radians().sin();
    assert!(
        (points[1].x - expected * 17.0_f64.to_radians().cos()).abs() < 1e-9,
        "{points:?}"
    );
}

#[test]
fn the_live_hint_reports_the_angle_and_distance_of_the_preview() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    assert!(
        controller.polar_tracking_hint().is_none(),
        "no session tool"
    );
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.set_polar_tracking_enabled(true);
    controller.move_tool_cursor(p(10.0, 0.6)).unwrap();
    let hint = controller
        .polar_tracking_hint()
        .expect("the cursor is on a tracked ray");
    assert!((hint.angle_degrees - 0.0).abs() < 1e-9);
    assert!((hint.distance - 10.0).abs() < 1e-9);
    assert_eq!(
        controller.session.draw_preview().unwrap().cursor,
        Some(p(10.0, 0.0))
    );

    // Off the band: the hint disappears rather than reporting a stale vector.
    controller.move_tool_cursor(p(10.0, 10.0)).unwrap();
    assert!(controller.polar_tracking_hint().is_none());
}

#[test]
fn enabling_polar_tracking_clears_ortho_and_the_other_way_round() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_ortho_enabled(true);
    assert!(controller.ortho_enabled());
    controller.set_polar_tracking_enabled(true);
    assert!(controller.polar_tracking_enabled());
    assert!(!controller.ortho_enabled(), "polar tracking cleared ORTHO");

    controller.set_ortho_enabled(true);
    assert!(controller.ortho_enabled());
    assert!(
        !controller.polar_tracking_enabled(),
        "enabling ORTHO cleared the polar bit"
    );
}

#[test]
fn the_autosnap_token_toggles_the_polar_bit_and_keeps_the_other_bits() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    assert_eq!(controller.autosnap(), crate::polar::DEFAULT_AUTOSNAP);
    // Turning the polar bit off leaves the marker/tooltip/magnet and OTRACK bits.
    controller.set_autosnap(55).unwrap();
    assert!(!controller.polar_tracking_enabled());
    assert_eq!(controller.autosnap(), 55);
    // ...and turning it back on is the same write.
    controller.set_autosnap(63).unwrap();
    assert!(controller.polar_tracking_enabled());
    // A value outside the six-bit mask is refused, never clamped.
    assert!(controller.set_autosnap(64).is_err());
}

#[test]
fn a_relative_measurement_tracks_from_the_last_segment() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    // First segment at 45°, so the relative base becomes 45°.
    controller.capture_tool_point(p(10.0, 10.0)).unwrap();
    controller.set_polar_tracking_enabled(true);
    controller
        .set_polar_mode(crate::polar::POLARMODE_RELATIVE_TO_LAST_SEGMENT)
        .unwrap();
    controller.set_polar_increment(90.0).unwrap();
    // 10 right / 10.4 up is 46.1° — inside the band of the 45° base ray.
    controller.capture_tool_point(p(20.0, 20.4)).unwrap();
    let points = controller.session.draw_preview().unwrap().points;
    assert_eq!(points.len(), 3);
    // 0° is not tracked any more; the 45° base is.
    let dx = points[2].x - points[1].x;
    let dy = points[2].y - points[1].y;
    assert!((dx - dy).abs() < 1e-9, "{points:?}");
}

#[test]
fn polar_snap_quantises_the_distance_along_the_ray() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.set_polar_tracking_enabled(true);
    // `POLARDIST 0` follows `SNAPUNIT`, so set both explicitly.
    controller.set_snap_grid_enabled(true);
    controller.set_snap_spacing(5.0).unwrap();
    controller
        .set_snap_type(crate::polar::SNAP_TYPE_POLAR)
        .unwrap();
    controller.capture_tool_point(p(12.4, 0.4)).unwrap();
    let points = controller.session.draw_preview().unwrap().points;
    assert!((points[1].x - 10.0).abs() < 1e-9, "{points:?}");
    assert!((points[1].y - 0.0).abs() < 1e-9, "{points:?}");
}

#[test]
fn grid_snap_still_applies_before_the_polar_ray() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.set_polar_tracking_enabled(true);
    controller.set_snap_grid_enabled(true);
    controller.set_snap_spacing(5.0).unwrap();
    // `SNAPTYPE 0`: the point is quantised to the grid, then projected onto 0°.
    controller.capture_tool_point(p(12.4, 0.4)).unwrap();
    let points = controller.session.draw_preview().unwrap().points;
    assert!((points[1].x - 10.0).abs() < 1e-9, "{points:?}");
    assert!((points[1].y - 0.0).abs() < 1e-9, "{points:?}");
    // The raw point (12.4, 0.4) is *not* what got stored.
    assert!((points[1].x - 12.4).abs() > 1.0);
}

#[test]
fn a_measurement_capture_tracks_the_same_way() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller
        .session
        .begin_measurement(MeasurementToolKind::PolylineLength)
        .unwrap();
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.set_polar_tracking_enabled(true);
    controller.capture_tool_point(p(10.0, 0.6)).unwrap();
    let preview = controller.session.draw_preview();
    assert!(preview.is_none(), "a measurement is not a draw capture");
    let points = controller.session.measurement_preview().unwrap().points;
    assert_eq!(points[0], p(0.0, 0.0));
    assert!((points[1].y - 0.0).abs() < 1e-9, "{points:?}");
}

#[test]
fn polar_tracking_leaves_z_on_the_raw_input() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller
        .capture_tool_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        })
        .unwrap();
    controller.set_polar_tracking_enabled(true);
    controller
        .capture_tool_point(Point3 {
            x: 10.0,
            y: 0.5,
            z: 7.0,
        })
        .unwrap();
    let points = controller.session.draw_preview().unwrap().points;
    assert_eq!(points[1].z, 7.0);
}

#[test]
fn a_pending_entity_pick_is_not_a_point_entry() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_polar_tracking_enabled(true);
    // No capture at all: nothing to constrain, and no hint to report.
    assert!(controller.polar_tracking_hint().is_none());
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    assert!(
        controller.polar_tracking_hint().is_none(),
        "the first point of a tool has no previous point to track from"
    );
}
