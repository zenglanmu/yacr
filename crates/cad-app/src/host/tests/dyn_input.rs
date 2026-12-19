//! The dynamic-input field projection (`cad_status.dynamicInput`) at the host
//! boundary, plus the typed **direct distance** it enables.
//!
//! What must hold, and why each part is worth a contract:
//!
//! * the projection is the capture state machine's own answer — the field set of
//!   the pending step (`[x, y]` for pointer input, `[distance, angle]` for a
//!   dimensional-input free point from a base, `[distance]` for CIRCLE's radius),
//!   its `ortho_previous_point` base and a **constraint-free** cursor delta (grid
//!   snap included, polar/`ORTHO` direction not applied);
//! * a pending entity pick reports no field and no base (the same rule the polar
//!   hint documents), and an idle/measuring session reports no block at all;
//! * a typed bare number at a free-point prompt is the direct distance: the length
//!   is the typed one and the direction is the **constrained preview**, which is
//!   the same ray the rubber band shows;
//! * every other bare-number prompt is refused by name, never reinterpreted.
//!
//! The typed-value classification here is the Rust half of the paired
//! expectation table whose TS half is
//! `apps/desktop-ui/test/tool-input.test.ts` (`a bare number is a direct distance
//! only where the host projects one`).

use super::*;

fn line_capture(controller: &mut HostController) {
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
}

fn fields(hint: &crate::dyn_input::DynInputHint) -> Vec<&'static str> {
    hint.field_keys()
}

#[test]
fn an_idle_session_projects_no_field_block() {
    let controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    assert!(controller.dyn_input_hint().is_none());
}

#[test]
fn a_first_point_entry_projects_the_xy_pair_without_a_base() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    let hint = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    assert_eq!(fields(&hint), vec!["x", "y"]);
    assert_eq!(hint.base, None, "the first entry has no relative base");
    assert_eq!(hint.delta, None);
    assert!(!hint.pick_only);
}

#[test]
fn a_point_entry_with_a_base_projects_the_constraint_free_delta() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(2.0, 3.0)).unwrap();
    controller.move_tool_cursor(p(5.0, 7.0)).unwrap();
    let hint = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    assert_eq!(
        fields(&hint),
        vec!["distance", "angle"],
        "a free point from a base offers dimensional input"
    );
    assert_eq!(
        hint.base,
        Some(p(2.0, 3.0)),
        "the base is ortho_previous_point"
    );
    let delta = hint.delta.expect("a live cursor gives a real delta");
    assert!((delta.distance - 5.0).abs() < 1e-12, "{delta:?}");
    // atan2(4, 3) = 53.13010235415598 degrees.
    assert!(
        (delta.angle_degrees - 53.130_102_354_155_98).abs() < 1e-9,
        "{delta:?}"
    );
}

#[test]
fn rectang_keeps_the_xy_pair_even_from_its_first_corner() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Rectang).unwrap();
    let first = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    assert_eq!(
        fields(&first),
        vec!["x", "y"],
        "the first corner has no base"
    );
    controller.capture_tool_point(p(1.0, 2.0)).unwrap();
    let second = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    assert_eq!(
        fields(&second),
        vec!["x", "y"],
        "RECTANG's opposite corner is an X/Y pair, not distance/angle"
    );
    assert_eq!(second.base, Some(p(1.0, 2.0)));
}

#[test]
fn the_delta_is_measured_on_the_input_cursor_but_never_on_the_polar_ray() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.set_polar_tracking_enabled(true);
    // 10 right / 0.6 up is inside the 0-degree acquisition band: the committed
    // point would be projected onto the ray, but the *readout* is where the cursor
    // is (the polar vector is a separate, additive `polarTracking` block).
    controller.move_tool_cursor(p(10.0, 0.6)).unwrap();
    let hint = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    let delta = hint.delta.expect("a live cursor gives a real delta");
    assert!(
        (delta.distance - (10.0f64 * 10.0 + 0.6 * 0.6).sqrt()).abs() < 1e-12,
        "{delta:?}"
    );
    // And the constraint really is active for the commit, so this is not a
    // projection that happens to agree with a disabled switch.
    let preview = controller.session.draw_preview().unwrap().cursor;
    assert_eq!(preview, Some(p(10.0, 0.0)));
}

#[test]
fn grid_snap_is_part_of_the_input_cursor_the_delta_measures() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    // Grid snap on, spacing 10: the input cursor is the quantised point, exactly
    // what a click would commit.
    controller.set_snap_spacing(10.0).unwrap();
    controller.set_snap_grid_enabled(true);
    controller.move_tool_cursor(p(12.4, 18.6)).unwrap();
    let hint = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    let delta = hint.delta.expect("a live cursor gives a real delta");
    assert!((delta.distance - 500.0f64.sqrt()).abs() < 1e-9, "{delta:?}");
    assert!(
        (delta.angle_degrees - 63.434_948_822_923_6).abs() < 1e-9,
        "{delta:?}"
    );
}

#[test]
fn a_zero_length_delta_reports_no_angle_rather_than_inventing_one() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(4.0, 4.0)).unwrap();
    controller.move_tool_cursor(p(4.0, 4.0)).unwrap();
    let hint = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    assert_eq!(hint.base, Some(p(4.0, 4.0)));
    assert_eq!(hint.delta, None, "a zero-length offset has no direction");
}

#[test]
fn a_pending_entity_pick_projects_no_field_and_no_base() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Trim).unwrap();
    controller.move_tool_cursor(p(5.0, 5.0)).unwrap();
    let hint = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    assert!(hint.fields.is_empty(), "{:?}", hint.fields);
    assert!(hint.pick_only);
    assert_eq!(hint.base, None, "an entity pick is not a point entry");
    assert_eq!(hint.delta, None);
}

#[test]
fn circles_radius_prompt_projects_the_one_distance_field_it_accepts() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Circle).unwrap();
    controller.capture_tool_point(p(3.0, 4.0)).unwrap();
    controller.move_tool_cursor(p(6.0, 8.0)).unwrap();
    let hint = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    assert_eq!(fields(&hint), vec!["distance"]);
    assert_eq!(
        hint.base,
        Some(p(3.0, 4.0)),
        "the centre is the relative base"
    );
    // The radius prompt is a *value* prompt, not a free point: a distance delta is
    // still reported because the centre is a real base and the cursor is live.
    assert!(hint.delta.is_some());
}

#[test]
fn a_typed_number_at_a_free_point_prompt_is_the_direct_distance() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    // The cursor names the direction (3-4-5 east/north): the typed length is 10.
    controller.move_tool_cursor(p(6.0, 8.0)).unwrap();
    // The step now projects the dimensional `[distance, angle]` pair; the
    // direct-distance take gate accepts it exactly like the pointer pair.
    let hint = controller
        .dyn_input_hint()
        .expect("a live capture projects");
    assert_eq!(fields(&hint), vec!["distance", "angle"]);
    controller.apply_typed_tool_value(10.0).unwrap();
    let points = controller.session.draw_preview().unwrap().points;
    assert_eq!(points.len(), 2, "{points:?}");
    assert!((points[1].x - 6.0).abs() < 1e-9, "{points:?}");
    assert!((points[1].y - 8.0).abs() < 1e-9, "{points:?}");
}

#[test]
fn a_direct_distance_follows_the_constrained_preview_direction() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    // ORTHO: the preview direction is horizontal, so the typed length is measured
    // along the axis the rubber band shows — not along the raw cursor.
    controller.set_ortho_enabled(true);
    controller.move_tool_cursor(p(10.0, 2.0)).unwrap();
    controller.apply_typed_tool_value(25.0).unwrap();
    let points = controller.session.draw_preview().unwrap().points;
    assert!((points[1].x - 25.0).abs() < 1e-9, "{points:?}");
    assert!(points[1].y.abs() < 1e-9, "{points:?}");
}

#[test]
fn a_direct_distance_is_refused_by_name_where_it_is_not_a_length() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    // No previous point: nothing to measure from.
    controller.move_tool_cursor(p(5.0, 5.0)).unwrap();
    let error = controller
        .apply_typed_tool_value(5.0)
        .unwrap_err()
        .to_string();
    assert!(error.contains("tool.distance_no_base"), "{error}");

    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    // A zero cursor offset names no ray.
    controller.move_tool_cursor(p(0.0, 0.0)).unwrap();
    let error = controller
        .apply_typed_tool_value(5.0)
        .unwrap_err()
        .to_string();
    assert!(error.contains("tool.distance_no_direction"), "{error}");

    // A non-positive / non-finite length is not a distance.
    controller.move_tool_cursor(p(5.0, 0.0)).unwrap();
    for bad in [0.0, -2.0, f64::NAN] {
        let error = controller
            .apply_typed_tool_value(bad)
            .unwrap_err()
            .to_string();
        assert!(error.contains("tool.distance_invalid"), "{bad}: {error}");
    }

    // An entity-pick step takes no direct distance at all.
    controller.cancel_tool().unwrap();
    controller.begin_draw_tool(DrawToolKind::Trim).unwrap();
    controller.move_tool_cursor(p(5.0, 5.0)).unwrap();
    let error = controller
        .apply_typed_tool_value(5.0)
        .unwrap_err()
        .to_string();
    assert!(error.contains("tool.distance_not_point"), "{error}");
}
