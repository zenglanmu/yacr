//! The host-side dynamic-input lock (`cad_status.dynamicInput.locked`).
//!
//! What must hold:
//!
//! * a locked field constrains both the **preview** and the **commit** through the
//!   one `constrained_point` helper: after `Tab` locks X, distance or angle,
//!   moving the pointer never changes that component, and clicking commits
//!   exactly the point the rubber band showed;
//! * the lock rides the existing typed tool-parameter channel (`dynLockX`,
//!   `dynLockY`, `dynLockDistance`, `dynLockAngle`, and `dynLockClear {flag:true}`)
//!   without entering the retained parameter store;
//! * a lock is refused by name where the step projects no such field (a pick
//!   step, a fieldless step, a pointer-only step for a distance lock with no base,
//!   or a mixed coordinate family), and a step/tool transition clears it.
//!
//! The paired TS half is `apps/desktop-ui/test/dyn-field.test.ts`.

use super::*;
use crate::{ToolParameter, ToolValue};

fn line_capture(controller: &mut HostController) {
    controller.set_snap_enabled(false);
    // The lock tests pin the lock itself; the drafting constraints have their own
    // precedence test below (the default AUTOSNAP has polar tracking on).
    controller.set_polar_tracking_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
}

fn lock(controller: &mut HostController, parameter: ToolParameter, value: f64) {
    controller
        .session
        .set_tool_parameter(parameter, ToolValue::Number(value))
        .unwrap_or_else(|error| panic!("{parameter:?}={value} refused: {error}"));
}

fn clear(controller: &mut HostController) {
    controller
        .session
        .set_tool_parameter(ToolParameter::DynLockClear, ToolValue::Flag(true))
        .unwrap();
}

fn preview_cursor(controller: &HostController) -> Option<Point3> {
    controller
        .session
        .draw_preview()
        .and_then(|preview| preview.cursor)
}

#[test]
fn locking_x_pins_the_first_point_and_the_commit_matches_the_preview() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    lock(&mut controller, ToolParameter::DynLockX, 5.0);

    controller.move_tool_cursor(p(10.0, 7.0)).unwrap();
    assert_eq!(preview_cursor(&controller), Some(p(5.0, 7.0)));
    // Moving the pointer horizontally never changes the locked X.
    controller.move_tool_cursor(p(20.0, -3.0)).unwrap();
    assert_eq!(preview_cursor(&controller), Some(p(5.0, -3.0)));

    let preview = preview_cursor(&controller).expect("a live preview");
    controller.capture_tool_point(p(20.0, -3.0)).unwrap();
    assert_eq!(
        controller.last_draw_point(),
        Some(preview),
        "the commit is the previewed point, not the raw click"
    );
    // The captured point advanced the step, so the lock is gone and the new
    // step projects its own (unlocked) dimensional pair.
    let hint = controller.dyn_input_hint().expect("a live capture");
    assert_eq!(hint.field_keys(), vec!["distance", "angle"]);
    assert!(hint.locked.is_empty(), "{:?}", hint.locked);
}

#[test]
fn locking_angle_keeps_the_direction_fixed_while_the_pointer_moves() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(2.0, 3.0)).unwrap();
    lock(&mut controller, ToolParameter::DynLockAngle, 90.0);

    controller.move_tool_cursor(p(10.0, 7.0)).unwrap();
    let first = preview_cursor(&controller).expect("a live preview");
    let radius = (8.0f64 * 8.0 + 4.0 * 4.0).sqrt();
    assert!((first.x - 2.0).abs() < 1e-9, "{first:?}");
    assert!((first.y - (3.0 + radius)).abs() < 1e-9, "{first:?}");

    // The pointer now points almost straight up: the angle stays 90° and only
    // the radius follows the cursor.
    controller.move_tool_cursor(p(5.0, 100.0)).unwrap();
    let second = preview_cursor(&controller).expect("a live preview");
    let radius = (3.0f64 * 3.0 + 97.0 * 97.0).sqrt();
    assert!((second.x - 2.0).abs() < 1e-9, "{second:?}");
    assert!((second.y - (3.0 + radius)).abs() < 1e-9, "{second:?}");
    assert_ne!(
        first.y, second.y,
        "the unlocked radius still follows the pointer"
    );

    controller.capture_tool_point(p(5.0, 100.0)).unwrap();
    assert_eq!(controller.last_draw_point(), Some(second));
    let hint = controller.dyn_input_hint().expect("a live capture");
    assert!(hint.locked.is_empty(), "the new step starts unlocked");
}

#[test]
fn locking_distance_keeps_the_length_fixed_while_the_direction_follows() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(2.0, 3.0)).unwrap();
    lock(&mut controller, ToolParameter::DynLockDistance, 5.0);

    controller.move_tool_cursor(p(10.0, 7.0)).unwrap();
    let first = preview_cursor(&controller).expect("a live preview");
    let dx = first.x - 2.0;
    let dy = first.y - 3.0;
    assert!((dx.hypot(dy) - 5.0).abs() < 1e-9, "{first:?}");
    // The direction is the cursor's (8, 4) direction, scaled to the locked 5.
    let cursor_len = 8.0f64.hypot(4.0);
    assert!((dx - 5.0 * 8.0 / cursor_len).abs() < 1e-9, "{first:?}");
    assert!((dy - 5.0 * 4.0 / cursor_len).abs() < 1e-9, "{first:?}");

    controller.move_tool_cursor(p(100.0, 103.0)).unwrap();
    let second = preview_cursor(&controller).expect("a live preview");
    let dx = second.x - 2.0;
    let dy = second.y - 3.0;
    assert!((dx.hypot(dy) - 5.0).abs() < 1e-9, "{second:?}");
    let cursor_dx = 98.0f64;
    let cursor_dy = 100.0f64;
    let cursor_len = cursor_dx.hypot(cursor_dy);
    assert!(
        (dx - 5.0 * cursor_dx / cursor_len).abs() < 1e-9,
        "{second:?}"
    );
    assert!(
        (dy - 5.0 * cursor_dy / cursor_len).abs() < 1e-9,
        "{second:?}"
    );

    controller.capture_tool_point(p(100.0, 103.0)).unwrap();
    assert_eq!(controller.last_draw_point(), Some(second));
}

#[test]
fn two_polar_locks_pin_a_rectang_corner_with_the_relative_xy_fields_it_projects() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Rectang).unwrap();
    controller.capture_tool_point(p(2.0, 3.0)).unwrap();
    // RECTANG's second corner projects `[x, y]` with a base; the field machine's
    // `<` switch turns that into `distance<angle`, whose lock keys the host
    // accepts on the same base.
    let hint = controller.dyn_input_hint().expect("a live capture");
    assert_eq!(hint.field_keys(), vec!["x", "y"]);
    assert_eq!(hint.base, Some(p(2.0, 3.0)));
    lock(&mut controller, ToolParameter::DynLockDistance, 5.0);
    lock(&mut controller, ToolParameter::DynLockAngle, 90.0);

    controller.move_tool_cursor(p(10.0, 9.0)).unwrap();
    let preview = preview_cursor(&controller).expect("a live preview");
    assert!((preview.x - 2.0).abs() < 1e-9, "{preview:?}");
    assert!((preview.y - 8.0).abs() < 1e-9, "{preview:?}");

    controller.capture_tool_point(p(10.0, 9.0)).unwrap();
    assert_eq!(controller.last_draw_point(), Some(preview));
}

#[test]
fn locking_x_on_a_rectang_corner_is_a_relative_offset_from_the_first_corner() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Rectang).unwrap();
    controller.capture_tool_point(p(2.0, 3.0)).unwrap();
    lock(&mut controller, ToolParameter::DynLockX, 4.0);

    controller.move_tool_cursor(p(10.0, 9.0)).unwrap();
    assert_eq!(
        preview_cursor(&controller),
        Some(p(6.0, 9.0)),
        "X is base.x + 4; the unlocked Y stays the cursor's own ordinate"
    );
    controller.capture_tool_point(p(10.0, 9.0)).unwrap();
    assert_eq!(controller.last_draw_point(), Some(p(6.0, 9.0)));
}

#[test]
fn circles_radius_prompt_locks_the_distance_and_falls_back_to_plus_x_on_the_centre() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Circle).unwrap();
    controller.capture_tool_point(p(3.0, 4.0)).unwrap();
    lock(&mut controller, ToolParameter::DynLockDistance, 10.0);

    controller.move_tool_cursor(p(6.0, 8.0)).unwrap();
    let preview = preview_cursor(&controller).expect("a live preview");
    assert!((preview.x - 9.0).abs() < 1e-9, "{preview:?}");
    assert!((preview.y - 12.0).abs() < 1e-9, "{preview:?}");

    // A cursor still on the centre has no direction: the lone distance prompt
    // falls back to +X exactly like the typed radius (a circle has no direction).
    controller.move_tool_cursor(p(3.0, 4.0)).unwrap();
    assert_eq!(preview_cursor(&controller), Some(p(13.0, 4.0)));

    controller.capture_tool_point(p(6.0, 8.0)).unwrap();
    assert_eq!(controller.last_draw_point(), Some(preview));
}

#[test]
fn a_lock_is_read_by_preview_and_commit_through_polar_and_ortho_first() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    // ORTHO constrains the cursor to the horizontal axis first; the angle lock
    // then turns the ray to 90° while keeping that radius. The lock is applied
    // on top of the drafting constraint, never instead of it.
    controller.set_ortho_enabled(true);
    lock(&mut controller, ToolParameter::DynLockAngle, 90.0);
    controller.move_tool_cursor(p(10.0, 2.0)).unwrap();
    let preview = preview_cursor(&controller).expect("a live preview");
    assert!(preview.x.abs() < 1e-9, "{preview:?}");
    assert!((preview.y - 10.0).abs() < 1e-9, "{preview:?}");
    controller.capture_tool_point(p(10.0, 2.0)).unwrap();
    assert_eq!(controller.last_draw_point(), Some(preview));
}

#[test]
fn clear_and_step_transitions_drop_the_host_lock() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    lock(&mut controller, ToolParameter::DynLockDistance, 5.0);
    controller.move_tool_cursor(p(10.0, 0.0)).unwrap();
    assert_eq!(preview_cursor(&controller), Some(p(5.0, 0.0)));

    clear(&mut controller);
    controller.move_tool_cursor(p(10.0, 0.0)).unwrap();
    assert_eq!(
        preview_cursor(&controller),
        Some(p(10.0, 0.0)),
        "dynLockClear with flag true unlocks every field"
    );
    assert!(controller.dyn_input_hint().unwrap().locked.is_empty());

    // Undo changes the step's base/fields: the lock of the undone or replayed
    // step must not survive it.
    controller.capture_tool_point(p(3.0, 4.0)).unwrap();
    lock(&mut controller, ToolParameter::DynLockDistance, 5.0);
    controller.undo_draw_point().unwrap();
    controller.move_tool_cursor(p(10.0, 0.0)).unwrap();
    assert_eq!(preview_cursor(&controller), Some(p(10.0, 0.0)));

    // Cancel and a fresh capture start unlocked.
    lock(&mut controller, ToolParameter::DynLockAngle, 45.0);
    controller.cancel_tool().unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.move_tool_cursor(p(10.0, 0.0)).unwrap();
    assert_eq!(preview_cursor(&controller), Some(p(10.0, 0.0)));
}

#[test]
fn a_lock_is_refused_by_name_where_the_step_offers_no_such_field() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let error = controller
        .session
        .set_tool_parameter(ToolParameter::DynLockX, ToolValue::Number(1.0))
        .unwrap_err()
        .to_string();
    assert!(error.contains("dynlock.no_capture"), "{error}");

    // The first point projects `[x, y]` with no base: a distance/angle lock has
    // nothing to measure from.
    line_capture(&mut controller);
    for parameter in [ToolParameter::DynLockDistance, ToolParameter::DynLockAngle] {
        let error = controller
            .session
            .set_tool_parameter(parameter, ToolValue::Number(5.0))
            .unwrap_err()
            .to_string();
        assert!(error.contains("dynlock.no_base"), "{parameter:?}: {error}");
    }

    // After the base exists the dimensional pair is offered; X/Y are not.
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    let error = controller
        .session
        .set_tool_parameter(ToolParameter::DynLockX, ToolValue::Number(1.0))
        .unwrap_err()
        .to_string();
    assert!(error.contains("dynlock.field_not_projected"), "{error}");

    // A lone distance prompt (CIRCLE radius) takes no angle lock.
    controller.cancel_tool().unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Circle).unwrap();
    controller.capture_tool_point(p(3.0, 4.0)).unwrap();
    let error = controller
        .session
        .set_tool_parameter(ToolParameter::DynLockAngle, ToolValue::Number(45.0))
        .unwrap_err()
        .to_string();
    assert!(error.contains("dynlock.field_not_projected"), "{error}");

    // An entity-pick step offers no field at all.
    controller.cancel_tool().unwrap();
    controller.begin_draw_tool(DrawToolKind::Trim).unwrap();
    let error = controller
        .session
        .set_tool_parameter(ToolParameter::DynLockX, ToolValue::Number(1.0))
        .unwrap_err()
        .to_string();
    assert!(error.contains("dynlock.no_field"), "{error}");

    // Value rules: a distance must be finite and strictly positive; every field
    // must be finite.
    controller.cancel_tool().unwrap();
    line_capture(&mut controller);
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    for bad in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        let error = controller
            .session
            .set_tool_parameter(ToolParameter::DynLockDistance, ToolValue::Number(bad))
            .unwrap_err()
            .to_string();
        assert!(error.contains("dynlock.invalid_value"), "{bad}: {error}");
    }
    let error = controller
        .session
        .set_tool_parameter(ToolParameter::DynLockX, ToolValue::Number(1.0))
        .unwrap_err()
        .to_string();
    assert!(error.contains("dynlock.field_not_projected"), "{error}");
    let error = controller
        .session
        .set_tool_parameter(ToolParameter::DynLockAngle, ToolValue::Flag(true))
        .unwrap_err()
        .to_string();
    assert!(error.contains("dynlock.value_kind"), "{error}");
    let error = controller
        .session
        .set_tool_parameter(ToolParameter::DynLockClear, ToolValue::Flag(false))
        .unwrap_err()
        .to_string();
    assert!(error.contains("dynlock.clear_invalid"), "{error}");
}

#[test]
fn a_pointer_lock_and_a_polar_lock_cannot_be_mixed() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Rectang).unwrap();
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    lock(&mut controller, ToolParameter::DynLockX, 2.0);
    let error = controller
        .session
        .set_tool_parameter(ToolParameter::DynLockDistance, ToolValue::Number(5.0))
        .unwrap_err()
        .to_string();
    assert!(error.contains("dynlock.conflict"), "{error}");
    // The refused write left the existing lock untouched.
    assert_eq!(
        controller.dyn_input_hint().unwrap().locked,
        vec![crate::dyn_input::DynLockEntry {
            field: crate::dyn_input::DynFieldKind::X,
            value: 2.0,
        }]
    );

    clear(&mut controller);
    lock(&mut controller, ToolParameter::DynLockDistance, 5.0);
    let error = controller
        .session
        .set_tool_parameter(ToolParameter::DynLockY, ToolValue::Number(1.0))
        .unwrap_err()
        .to_string();
    assert!(error.contains("dynlock.conflict"), "{error}");
}

#[test]
fn lock_keys_are_transient_and_never_enter_the_retained_parameter_store() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    line_capture(&mut controller);
    lock(&mut controller, ToolParameter::DynLockX, 7.0);
    for parameter in [
        ToolParameter::DynLockX,
        ToolParameter::DynLockY,
        ToolParameter::DynLockDistance,
        ToolParameter::DynLockAngle,
        ToolParameter::DynLockClear,
    ] {
        assert_eq!(
            controller.session.tool_parameter(parameter),
            parameter.default_value(),
            "{} must keep its never-written default",
            parameter.key()
        );
    }
}

#[test]
fn dynpicoords_absolute_makes_locked_xy_absolute() {
    // RECTANG's second corner projects the pointer pair `[x, y]` from a base, so
    // the X/Y lock is admitted there. With `DYNPICOORDS 1` the locked values are
    // absolute coordinates; with the default `0` they stay offsets from the base.
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.set_polar_tracking_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Rectang).unwrap();
    controller.capture_tool_point(p(2.0, 3.0)).unwrap();
    assert_eq!(
        controller
            .session
            .dyn_input_setting(crate::DynInputSetting::PiCoords),
        0,
        "relative coordinates are the documented default"
    );
    lock(&mut controller, ToolParameter::DynLockX, 10.0);
    lock(&mut controller, ToolParameter::DynLockY, 20.0);

    controller.move_tool_cursor(p(50.0, 60.0)).unwrap();
    assert_eq!(
        preview_cursor(&controller),
        Some(p(12.0, 23.0)),
        "relative (default): the locked X/Y are offsets from the base"
    );

    controller
        .session
        .set_dyn_input_setting(crate::DynInputSetting::PiCoords, 1)
        .unwrap();
    controller.move_tool_cursor(p(50.0, 60.0)).unwrap();
    assert_eq!(
        preview_cursor(&controller),
        Some(p(10.0, 20.0)),
        "absolute: the locked X/Y are the coordinates themselves, not offsets"
    );

    // The commit follows the same helper, so preview and commit agree.
    let preview = preview_cursor(&controller).expect("a live preview");
    controller.capture_tool_point(p(50.0, 60.0)).unwrap();
    assert_eq!(controller.last_draw_point(), Some(preview));
}
