//! The two-finger gesture policy (`interaction.pinch*`).
//!
//! These are plain preferences like `interaction.leftDragPans` and the orbit
//! sensitivity: the chrome's pointer binding reads them from the status
//! projection, the host only persists and reports them, so there is no session
//! state to seed. The contracts here are the closed key table, the schema range,
//! the durable round-trip and the refusal of unusable values.

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

/// `ALL` is the one key table: each new key is present exactly once, parses from
/// its camelCase wire spelling and names the leaf it is persisted under.
#[test]
fn the_pinch_gesture_keys_are_in_the_closed_table() {
    assert_eq!(
        CadSettingKey::ALL.len(),
        39,
        "one writable key per contract"
    );
    for (key, wire, path) in [
        (
            CadSettingKey::PinchPanDeadzonePx,
            "pinchPanDeadzonePx",
            "interaction.pinchPanDeadzonePx",
        ),
        (
            CadSettingKey::PinchZoomDeadzonePx,
            "pinchZoomDeadzonePx",
            "interaction.pinchZoomDeadzonePx",
        ),
        (
            CadSettingKey::PinchSwitchChannel,
            "pinchSwitchChannel",
            "interaction.pinchSwitchChannel",
        ),
    ] {
        assert_eq!(
            CadSettingKey::ALL
                .into_iter()
                .filter(|candidate| *candidate == key)
                .count(),
            1,
            "{wire} is declared exactly once"
        );
        assert_eq!(key.key(), wire);
        assert_eq!(CadSettingKey::parse(wire), Some(key));
        assert!(
            HOST_ALLOWED_PATHS_JSON.contains(path),
            "{path} must be in the host's closed allowed-path policy"
        );
    }

    // The defaults come from the effective config, never a local constant.
    let core = core();
    let settings = core.settings();
    assert_eq!(settings.pinch_pan_deadzone_px, 8);
    assert_eq!(settings.pinch_zoom_deadzone_px, 8);
    assert!(!settings.pinch_switch_channel);
    let interaction = core.config_snapshot().effective.interaction;
    assert_eq!(interaction.pinch_pan_deadzone_px, 8);
    assert_eq!(interaction.pinch_zoom_deadzone_px, 8);
    assert!(!interaction.pinch_switch_channel);
}

/// A write persists all three leaves, the snapshot reports them and a fresh
/// startup reads the same document back.
#[test]
fn a_pinch_policy_write_persists_and_reloads() {
    let (core, config) = settings_core();
    core.apply_setting(
        CadSettingKey::PinchPanDeadzonePx,
        CadSettingValue::Number(20),
    )
    .unwrap();
    core.apply_setting(
        CadSettingKey::PinchZoomDeadzonePx,
        CadSettingValue::Number(12),
    )
    .unwrap();
    core.apply_setting(
        CadSettingKey::PinchSwitchChannel,
        CadSettingValue::Bool(true),
    )
    .unwrap();

    let settings = core.settings();
    assert_eq!(settings.pinch_pan_deadzone_px, 20);
    assert_eq!(settings.pinch_zoom_deadzone_px, 12);
    assert!(settings.pinch_switch_channel);

    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&written).expect("the persisted preference is JSON");
    assert_eq!(
        document["interaction"]["pinchPanDeadzonePx"],
        serde_json::json!(20)
    );
    assert_eq!(
        document["interaction"]["pinchZoomDeadzonePx"],
        serde_json::json!(12)
    );
    assert_eq!(
        document["interaction"]["pinchSwitchChannel"],
        serde_json::json!(true)
    );

    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&written)));
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(reloaded.settings(), settings);
}

/// Values outside the schema range or with the wrong shape are refused with the
/// stable code and change nothing durable.
#[test]
fn unusable_pinch_policy_values_are_refused_without_writing() {
    let (core, config) = settings_core();
    for (key, value) in [
        (
            CadSettingKey::PinchPanDeadzonePx,
            CadSettingValue::Number(0),
        ),
        (
            CadSettingKey::PinchPanDeadzonePx,
            CadSettingValue::Number(49),
        ),
        (
            CadSettingKey::PinchPanDeadzonePx,
            CadSettingValue::Real(8.0),
        ),
        (
            CadSettingKey::PinchZoomDeadzonePx,
            CadSettingValue::Number(1),
        ),
        (
            CadSettingKey::PinchZoomDeadzonePx,
            CadSettingValue::Text("8".to_string()),
        ),
        (
            CadSettingKey::PinchSwitchChannel,
            CadSettingValue::Number(1),
        ),
    ] {
        let error = core.apply_setting(key, value.clone()).unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{key:?} {value:?} must be refused with the stable code: {error:?}"
        );
    }
    assert!(
        persisted(&config).is_none(),
        "a refused write must not change the preference file"
    );
    let settings = core.settings();
    assert_eq!(settings.pinch_pan_deadzone_px, 8);
    assert_eq!(settings.pinch_zoom_deadzone_px, 8);
    assert!(!settings.pinch_switch_channel);
}

/// A startup preference is honoured as soon as the config is loaded; there is no
/// session seeding step because the pointer binding reads the effective config.
#[test]
fn a_startup_pinch_policy_survives_without_seeding() {
    let config = Rc::new(SettingsConfig::with_preference(
        r#"{"interaction":{"pinchPanDeadzonePx":24,"pinchZoomDeadzonePx":16,"pinchSwitchChannel":true}}"#,
    ));
    let core = core_with_settings(config);
    core.load_startup();

    assert!(
        core.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        core.startup_diagnostics.borrow()
    );
    let settings = core.settings();
    assert_eq!(settings.pinch_pan_deadzone_px, 24);
    assert_eq!(settings.pinch_zoom_deadzone_px, 16);
    assert!(settings.pinch_switch_channel);
}
