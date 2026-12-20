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

/// The drawing revision of the open document.
fn drawing_revision(core: &HostCore) -> cad_domain::Revision {
    core.controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision()
}

/// The open document's history depth.
fn undo_depth(core: &HostCore) -> usize {
    let controller = core.controller.borrow();
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

/// The world point a canvas-local pixel resolves to through the same seam the
/// host uses (`Viewport::screen_to_world`).
fn world_of(core: &HostCore, pixel: [f64; 2]) -> Point3 {
    let c = core.controller.borrow();
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    viewport
        .screen_to_world(pixel, viewport.logical_size)
        .expect("the pixel resolves onto the work plane")
}

/// Create a model-space LINE and return its entity id.
fn create_line_at(core: &HostCore, start: Point3, end: Point3) -> cad_domain::EntityId {
    let mut controller = core.controller.borrow_mut();
    let outcome = controller
        .create_line(start, end)
        .expect("the LINE is created");
    cad_domain::EntityId(outcome.objects[0].0)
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

#[test]
fn a_large_pickbox_does_not_widen_the_grip_hit_region() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    // The pickbox (`PICKBOX`) is the pick/hover radius and is deliberately not
    // the grip hit region. Drive it to its maximum so the old `pick_tolerance`
    // rule would have grabbed a press far outside the drawn handle.
    core.apply_setting(CadSettingKey::PickboxSize, CadSettingValue::Number(50))
        .expect("50 is a legal PICKBOX");
    assert_eq!(core.settings().pickbox_size, 50);
    let scale = world_per_px(&core);
    let (start, _end) = line_endpoints(&core, line);
    // 10 logical pixels from the handle: four times the 5-DIP square's 2.5-pixel
    // half-extent, but well inside the 50-pixel pickbox radius.
    let offset = 10.0 * scale;
    assert!(
        offset > press_radius(&core) * 3.0,
        "the probe is outside the drawn grip square"
    );
    let pick_radius = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        cad_app::picking::pick_tolerance(
            &core.tolerance_policy(),
            &viewport.camera,
            viewport.logical_size,
        )
        .expect("the fixture view has a pick tolerance")
    };
    assert!(
        pick_radius > offset,
        "the pickbox radius really covers the probe: {pick_radius} vs {offset}"
    );
    let probe = screen_of(&core, offset_x(start, offset));
    primary(&core, cad_app::interaction::PointerPhase::Down, probe);
    assert!(
        !core.grip_drag_active(),
        "GRIPSIZE, not PICKBOX, decides the grip hit region"
    );
    primary(&core, cad_app::interaction::PointerPhase::Up, probe);
}

#[test]
fn a_drag_armed_through_an_enlarged_square_still_commits_and_undoes_once() {
    let core = core();
    // A long line whose start/midpoint/end grips are separated by hundreds of
    // logical pixels in the fitted view. `add_two_lines` is a 1-unit line inside
    // the 4000x3000 demo room: at that fit its three grips collapse onto one
    // pixel, so a press to the right of `start` would grab the *end* handle.
    let line = create_line_at(
        &core,
        Point3 {
            x: 100.0,
            y: 100.0,
            z: 0.0,
        },
        Point3 {
            x: 1100.0,
            y: 100.0,
            z: 0.0,
        },
    );
    let other = create_line_at(
        &core,
        Point3 {
            x: 100.0,
            y: 900.0,
            z: 0.0,
        },
        Point3 {
            x: 1100.0,
            y: 900.0,
            z: 0.0,
        },
    );
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    // Isolate the grip-drag + undo path from the drafting constraints: polar
    // tracking, OSNAP, grid snap and ORTHO are off, so the committed target is
    // exactly the released pixel.
    {
        let mut controller = core.controller.borrow_mut();
        controller.set_snap_enabled(false);
        controller.set_polar_tracking_enabled(false);
        controller.set_snap_grid_enabled(false);
        controller.set_ortho_enabled(false);
    }
    let (start, end) = line_endpoints(&core, line);
    let (other_start, other_end) = line_endpoints(&core, other);
    // 30 DIP: the hit half-extent is 15 logical pixels, so a press 10 pixels from
    // the handle is inside the square (the same press misses at the 5 DIP
    // default — see `a_larger_size_enlarges_the_grab_region_on_the_next_press`).
    grip_size(&core, 30);
    let scale = world_per_px(&core);
    let press = screen_of(&core, offset_x(start, 10.0 * scale));
    // Pin that the press really names the start handle, not one of its
    // neighbours: its midpoint is far outside the enlarged square.
    assert!(
        cad_app::grips::grip_hit_planar(
            core.controller
                .borrow()
                .drawing()
                .expect("a drawing is open")
                .entities(),
            world_of(&core, press),
            press_radius(&core),
        )
        .is_some(),
        "the enlarged square covers the press"
    );
    // Well beyond the drag threshold, so the release commits instead of clicking.
    let release = [
        press[0] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 40.0,
        press[1] - cad_app::DRAG_THRESHOLD_LOGICAL_PX - 25.0,
    ];
    let expected = world_of(&core, release);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);

    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    assert!(core.grip_drag_active(), "the enlarged square arms the drag");
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    primary(&core, cad_app::interaction::PointerPhase::Up, release);
    assert!(!core.grip_drag_active(), "the release consumes the drag");

    let (new_start, new_end) = line_endpoints(&core, line);
    assert!(
        (new_start.x - expected.x).abs() < 1e-9,
        "x moved to the release"
    );
    assert!(
        (new_start.y - expected.y).abs() < 1e-9,
        "y moved to the release"
    );
    assert_eq!(new_start.z, start.z, "a plan-view drag keeps the elevation");
    assert_eq!(new_end, end, "the other endpoint is untouched");
    assert_eq!(
        drawing_revision(&core),
        cad_domain::Revision(revision_before.0 + 1),
        "one committed transaction"
    );
    assert_eq!(
        undo_depth(&core),
        undo_before + 1,
        "one undo entry for one grip drag"
    );
    assert_eq!(
        line_endpoints(&core, other),
        (other_start, other_end),
        "no other entity was touched"
    );

    core.command(CommandId::Undo, CommandPayload::None)
        .expect("the drag is one undo step");
    assert_eq!(
        line_endpoints(&core, line),
        (start, end),
        "one Undo restored the endpoint"
    );
    assert_eq!(undo_depth(&core), undo_before, "the undo entry is consumed");
}
