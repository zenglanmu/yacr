//! The grip square size (`GRIPSIZE`, `view.grip.size`): one persisted
//! logical-pixel value that sizes **both** the drawn handle marker and the press
//! hit region, plus its settings surface.
//!
//! Synthetic `HostCore` contracts (no window, no GPU): they drive the same
//! request sequence the session emits and read the real armed drag, the real
//! published `OverlayInputs` and the real settings snapshot afterwards. They are
//! not render/visual acceptance evidence.
//!
//! What is pinned here:
//!
//! * the default is `5`, the accepted range is `1..=255`, and `0` is not a size;
//! * a press grabs a handle within the square the marker is drawn with — the two
//!   radii come from `cad_app::grips::grip_half_extent_world`, and the host feeds
//!   the marker the very same size and scale;
//! * enlarging the setting enlarges the grab region on the next press (and
//!   shrinking it shrinks the region), with no reopen and no session seeding;
//! * a write is persisted under `view.grip.size` and reported by `cad_settings`.
use super::*;

fn revision_now(core: &HostCore) -> u64 {
    core.request_context()
        .metrics_revision
        .expect("the host always reports a metrics revision")
}

fn primary(core: &HostCore, phase: cad_app::interaction::PointerPhase, position: [f64; 2]) {
    dispatch_pointer(core, mouse(1, phase, position, revision_now(core)));
}

/// The active view's world units per logical pixel (the scale both the marker
/// and the press radius derive from).
fn world_per_px(core: &HostCore) -> f64 {
    let c = core.controller.borrow();
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    viewport.world_per_px()
}

fn grip_size(core: &HostCore, pixels: u32) {
    core.apply_setting(CadSettingKey::GripSize, CadSettingValue::Number(pixels))
        .expect("a size inside 1..=255 is applied");
}

/// The world-space half-extent the marker is drawn with, for the host's current
/// size and view scale — from the same public derivation the overlay uses.
fn drawn_half_extent(core: &HostCore) -> f64 {
    cad_app::grips::grip_half_extent_world(core.grip_size(), world_per_px(core))
}

/// The world-space press radius, from the same public derivation the host's
/// `grip_at` uses.
fn press_radius(core: &HostCore) -> f64 {
    cad_app::grips::grip_hit_half_extent_world(core.grip_size(), world_per_px(core))
}

/// A world point displaced `dx` to the right of `from`.
fn offset_x(from: Point3, dx: f64) -> Point3 {
    Point3 {
        x: from.x + dx,
        y: from.y,
        z: from.z,
    }
}

#[test]
fn the_grip_size_defaults_to_five_and_is_reported_by_the_settings_snapshot() {
    let core = core();
    assert_eq!(core.grip_size(), 5);
    assert_eq!(core.settings().grip_size, 5);
    // The closed key table carries it under the documented wire key.
    assert_eq!(
        CadSettingKey::parse("gripSize"),
        Some(CadSettingKey::GripSize)
    );
    assert_eq!(CadSettingKey::GripSize.key(), "gripSize");
    assert!(
        crate::HOST_ALLOWED_PATHS_JSON.contains("\"view.grip.size\""),
        "the leaf is user-writable, listed individually"
    );
}

#[test]
fn a_size_write_is_persisted_and_survives_a_reload_of_the_snapshot() {
    let config = Rc::new(RecordingConfig::default());
    let core = core_with_config(config.clone());
    grip_size(&core, 18);
    assert_eq!(core.grip_size(), 18);
    assert_eq!(
        core.settings().grip_size,
        18,
        "the settings snapshot reports the effective value"
    );
    let persisted = config.persisted.borrow();
    assert!(
        persisted.iter().any(|text| text.contains(r#""size":18"#)),
        "the durable preference carries the leaf under the grip block: {persisted:?}"
    );
}

#[test]
fn a_size_outside_one_to_two_hundred_and_fifty_five_is_refused_and_changes_nothing() {
    let core = core();
    for value in [
        CadSettingValue::Number(0),
        CadSettingValue::Number(256),
        CadSettingValue::Real(5.5),
        CadSettingValue::Text("5".into()),
    ] {
        let refusal = core
            .apply_setting(CadSettingKey::GripSize, value.clone())
            .expect_err("a value outside 1..=255 is refused");
        assert!(
            format!("{refusal:?}").contains(crate::SETTINGS_INVALID_VALUE),
            "{value:?} must name the stable invalid-value code: {refusal:?}"
        );
        assert_eq!(core.grip_size(), 5, "a refusal never clamps or applies");
    }
    // Both ends of the range are real writes.
    for value in [1, 255] {
        grip_size(&core, value);
        assert_eq!(core.grip_size(), value);
    }
}

#[test]
fn a_press_grabs_the_square_the_marker_is_drawn_with() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    let (start, _end) = line_endpoints(&core, line);
    // Publish the overlay inputs for this view before reading them back (the
    // fit above changed the camera, and `fit` alone does not republish).
    core.sync_render().expect("the overlay inputs publish");

    // The host hands the marker exactly the size and scale it presses with.
    let overlays = core.render.overlays();
    assert_eq!(
        overlays.grip_size.pixels(),
        core.grip_size(),
        "the marker is drawn with the persisted GRIPSIZE"
    );
    assert_eq!(
        overlays.grip_world_per_px,
        Some(world_per_px(&core)),
        "the marker is scaled by the same world-per-pixel the press uses"
    );
    // And the two numbers are one derivation: the drawn half-extent the overlay
    // computes from its own inputs equals the press radius the host computes.
    let drawn = cad_app::grips::grip_half_extent_world(
        overlays.grip_size.pixels(),
        overlays
            .grip_world_per_px
            .expect("a 2D view publishes the scale"),
    );
    assert_eq!(drawn, drawn_half_extent(&core));
    assert!(
        press_radius(&core) >= drawn,
        "the press radius covers the drawn square"
    );
    // At the default 5 DIP the floor is not in play: the hit region *is* the
    // drawn square.
    assert_eq!(press_radius(&core), drawn);

    // Just inside the square: the press arms a drag.
    let inside = screen_of(&core, offset_x(start, drawn * 0.9));
    primary(&core, cad_app::interaction::PointerPhase::Down, inside);
    assert!(
        core.grip_drag_active(),
        "a press inside the drawn square must grab the handle"
    );
    primary(&core, cad_app::interaction::PointerPhase::Up, inside);
    core.reset_grip_gesture();

    // Just outside it: nothing is armed (the pickbox is no longer the rule).
    let outside = screen_of(&core, offset_x(start, drawn * 1.5));
    primary(&core, cad_app::interaction::PointerPhase::Down, outside);
    assert!(
        !core.grip_drag_active(),
        "a press outside the drawn square must not grab the handle"
    );
    primary(&core, cad_app::interaction::PointerPhase::Up, outside);
}

#[test]
fn a_larger_size_enlarges_the_grab_region_on_the_next_press() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    let (start, _end) = line_endpoints(&core, line);
    let default_radius = press_radius(&core);
    // A point 1.5x the default radius away misses at 5 DIP.
    let probe = screen_of(&core, offset_x(start, default_radius * 1.5));
    primary(&core, cad_app::interaction::PointerPhase::Down, probe);
    assert!(!core.grip_drag_active(), "outside the default square");
    primary(&core, cad_app::interaction::PointerPhase::Up, probe);
    core.reset_grip_gesture();

    // The same point is inside the square once the size grows, because the
    // radius follows the persisted value (no reopen, no session seeding).
    grip_size(&core, 30);
    let enlarged = press_radius(&core);
    assert!(
        enlarged > default_radius * 1.5,
        "30 DIP must reach further than 1.5x the 5 DIP radius: {enlarged} vs {default_radius}"
    );
    core.sync_render().expect("the overlay inputs publish");
    let overlays = core.render.overlays();
    assert_eq!(overlays.grip_size.pixels(), 30);
    assert_eq!(
        cad_app::grips::grip_half_extent_world(
            overlays.grip_size.pixels(),
            overlays.grip_world_per_px.expect("2D scale")
        ),
        drawn_half_extent(&core),
        "the marker follows the new size as well"
    );

    primary(&core, cad_app::interaction::PointerPhase::Down, probe);
    assert!(
        core.grip_drag_active(),
        "the enlarged square must grab the same press"
    );
    primary(&core, cad_app::interaction::PointerPhase::Up, probe);
    core.reset_grip_gesture();

    // Shrinking it back below the probe misses again.
    grip_size(&core, 1);
    assert!(press_radius(&core) < default_radius * 1.5);
    primary(&core, cad_app::interaction::PointerPhase::Down, probe);
    assert!(
        !core.grip_drag_active(),
        "a 1 DIP square does not reach the probe"
    );
    primary(&core, cad_app::interaction::PointerPhase::Up, probe);
}

#[test]
fn the_smallest_square_still_has_a_clickable_floor() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    grip_size(&core, 1);
    let scale = world_per_px(&core);
    // The drawn square is a 0.5-pixel half-side, but the press floor is one
    // logical pixel: a press at 0.9 px still grabs the handle.
    assert_eq!(drawn_half_extent(&core), 0.5 * scale);
    assert_eq!(press_radius(&core), scale);
    let (start, _end) = line_endpoints(&core, line);
    let press = screen_of(&core, offset_x(start, scale * 0.9));
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    assert!(
        core.grip_drag_active(),
        "the one-pixel floor keeps the smallest square clickable"
    );
    primary(&core, cad_app::interaction::PointerPhase::Up, press);
}
