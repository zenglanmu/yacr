//! The persisted `ZOOMWHEEL` mouse-wheel zoom direction (root `zoomWheel`
//! preference, default `0`): the strict boolean setting, the durable root leaf,
//! the session mirror seeding, and the real wheel-zoom direction on each notch.

#![allow(unused_imports, unused_macros)]
use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

fn wheel_request(core: &HostCore, dy: f64) -> InteractionRequest {
    InteractionRequest::Scroll {
        delta_logical: [0.0, dy],
        position: PointInput::CanvasLocal {
            logical_position: [400.0, 300.0],
            metrics_revision: core.request_context().metrics_revision.unwrap(),
        },
        modifiers: cad_app::interaction::Modifiers::default(),
    }
}

/// The active 2D plan's world-units-per-pixel scale (smaller = zoomed in).
fn scale_of(core: &HostCore) -> f64 {
    let c = core.controller.borrow();
    let camera = c.application.workspace.viewports[&c.viewport_id].camera;
    let cad_app::Projection::Orthographic { scale } = camera.projection else {
        panic!("the plan view is orthographic");
    };
    scale
}

/// Dispatch one wheel notch and return the scale after it.
fn wheel(core: &HostCore, dy: f64) -> f64 {
    EngineClient::dispatch(core, EngineRequest::Interaction(wheel_request(core, dy)))
        .expect("a finite wheel notch is admitted");
    scale_of(core)
}

#[test]
fn zoom_wheel_defaults_to_zero_and_forward_zooms_in() {
    let core = core();
    assert!(!core.zoom_wheel(), "the documented default is 0");
    assert!(
        !core.settings().zoom_wheel,
        "cad_settings reports the default"
    );
    assert!(
        !core.controller.borrow().session.zoom_wheel_reversed(),
        "the session mirror starts at 0"
    );

    // Host convention: a positive delta_logical is a wheel notch forward.
    let before_in = scale_of(&core);
    let after_in = wheel(&core, 120.0);
    assert!(
        after_in < before_in,
        "ZOOMWHEEL 0: wheel forward zooms in (scale shrinks)"
    );

    let before_out = scale_of(&core);
    let after_out = wheel(&core, -120.0);
    assert!(
        after_out > before_out,
        "ZOOMWHEEL 0: wheel backward zooms out (scale grows)"
    );
}

#[test]
fn zoom_wheel_one_reverses_the_direction_live_and_round_trips() {
    let (core, config) = settings_core();
    core.apply_setting(CadSettingKey::ZoomWheel, CadSettingValue::Bool(true))
        .expect("ZOOMWHEEL 1 persists");
    assert!(core.zoom_wheel());
    assert!(core.settings().zoom_wheel);
    assert!(core.controller.borrow().session.zoom_wheel_reversed());
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["zoomWheel"], serde_json::json!(true));

    // Same wheel-forward notch now zooms out; wheel backward zooms in.
    let before_out = scale_of(&core);
    let after_out = wheel(&core, 120.0);
    assert!(
        after_out > before_out,
        "ZOOMWHEEL 1: wheel forward zooms out (scale grows)"
    );
    let before_in = scale_of(&core);
    let after_in = wheel(&core, -120.0);
    assert!(
        after_in < before_in,
        "ZOOMWHEEL 1: wheel backward zooms in (scale shrinks)"
    );

    // An unrelated preference write keeps the root leaf.
    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(true))
        .expect("unrelated write");
    let after = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&after).expect("JSON");
    assert_eq!(document["zoomWheel"], serde_json::json!(true));

    // A reload seeds both the setting and the session mirror from the leaf.
    let reloaded_config = Rc::new(SettingsConfig::with_preference(&after));
    let reloaded = core_with_settings(reloaded_config);
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert!(reloaded.zoom_wheel());
    assert!(reloaded.settings().zoom_wheel);
    assert!(reloaded.controller.borrow().session.zoom_wheel_reversed());
}

#[test]
fn zoom_wheel_refuses_non_boolean_values_and_clears_to_the_default() {
    let (core, config) = settings_core();
    for value in [
        CadSettingValue::Number(1),
        CadSettingValue::Number(0),
        CadSettingValue::Text("1".to_string()),
        CadSettingValue::Real(1.0),
    ] {
        let error = core
            .apply_setting(CadSettingKey::ZoomWheel, value)
            .expect_err("ZOOMWHEEL accepts only a boolean on the wire");
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{error:?}"
        );
    }
    assert!(
        config.persisted.borrow().is_empty(),
        "a refused write must not change the preference file"
    );
    assert!(!core.zoom_wheel());

    core.apply_setting(CadSettingKey::ZoomWheel, CadSettingValue::Bool(true))
        .expect("a boolean write");
    core.clear_user_preference().expect("a real clear");
    assert!(!core.zoom_wheel(), "the default 0 applies after a clear");
    assert!(!core.controller.borrow().session.zoom_wheel_reversed());
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(
        document.get("zoomWheel").is_none(),
        "a real clear removes the chosen leaf"
    );
}
