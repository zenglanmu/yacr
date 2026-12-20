//! The dynamic-input lock on the host interaction pipeline.
//!
//! `InteractionRequest::SetToolParameter` carries the same `dynLock*` keys the
//! wire channel admits; `MoveCursor` and `CapturePoint` are the real preview and
//! commit entrances. Both go through `HostController`'s one
//! `constrained_point`, so a locked component stays fixed while the pointer
//! moves and the click commits exactly the previewed point. No UI, GPU or
//! window is involved.
use super::*;
use cad_app::{ToolParameter, ToolValue};

fn begin_line(core: &HostCore) {
    dispatch_pointer(core, InteractionRequest::BeginDraw(DrawToolKind::Line));
    let mut controller = core.controller.borrow_mut();
    controller.set_snap_enabled(false);
    // Pin the lock itself here; polar/ortho precedence is covered in cad-app.
    controller.set_polar_tracking_enabled(false);
}

fn lock(core: &HostCore, parameter: ToolParameter, value: f64) {
    dispatch_pointer(
        core,
        InteractionRequest::SetToolParameter {
            parameter,
            value: ToolValue::Number(value),
        },
    );
}

fn preview_cursor(core: &HostCore) -> Option<Point3> {
    core.controller
        .borrow()
        .session
        .draw_preview()
        .and_then(|preview| preview.cursor)
}

#[test]
fn a_locked_x_pins_the_preview_and_the_click_commits_the_same_point() {
    let core = core();
    begin_line(&core);
    lock(&core, ToolParameter::DynLockX, 5.0);

    dispatch_pointer(
        &core,
        InteractionRequest::MoveCursor(PointInput::World(p(10.0, 7.0))),
    );
    assert_eq!(preview_cursor(&core), Some(p(5.0, 7.0)));
    dispatch_pointer(
        &core,
        InteractionRequest::MoveCursor(PointInput::World(p(20.0, -3.0))),
    );
    assert_eq!(preview_cursor(&core), Some(p(5.0, -3.0)));
    let preview = preview_cursor(&core).expect("a live preview");

    dispatch_pointer(
        &core,
        InteractionRequest::CapturePoint(PointInput::World(p(20.0, -3.0))),
    );
    assert_eq!(core.controller.borrow().last_draw_point(), Some(preview));
    // The captured point advanced the step: the lock was cleared with it.
    assert!(core
        .controller
        .borrow()
        .dyn_input_hint()
        .expect("a live capture")
        .locked
        .is_empty());
}

#[test]
fn a_locked_angle_turns_the_preview_ray_and_the_click_commits_it() {
    let core = core();
    begin_line(&core);
    dispatch_pointer(
        &core,
        InteractionRequest::CapturePoint(PointInput::World(p(0.0, 0.0))),
    );
    lock(&core, ToolParameter::DynLockAngle, 90.0);

    dispatch_pointer(
        &core,
        InteractionRequest::MoveCursor(PointInput::World(p(10.0, 2.0))),
    );
    let preview = preview_cursor(&core).expect("a live preview");
    assert!(preview.x.abs() < 1e-9, "{preview:?}");
    assert!((preview.y - 10.0f64.hypot(2.0)).abs() < 1e-9, "{preview:?}");

    dispatch_pointer(
        &core,
        InteractionRequest::CapturePoint(PointInput::World(p(10.0, 2.0))),
    );
    assert_eq!(core.controller.borrow().last_draw_point(), Some(preview));
}
