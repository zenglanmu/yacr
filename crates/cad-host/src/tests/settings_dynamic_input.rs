//! The near-cursor dynamic-input preferences (`interaction.dynMode` and
//! `interaction.dynamicPrompt`).
//!
//! They are plain persisted preferences like `interaction.leftDragPans`: the
//! React shell reads them from `cad_status` and writes them through
//! `cad_set_setting`, so the host only validates, persists and reports them.

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

#[test]
fn the_dynamic_input_keys_are_in_the_closed_table() {
    assert_eq!(
        CadSettingKey::ALL.len(),
        41,
        "one writable key per contract"
    );
    for (key, wire, path) in [
        (CadSettingKey::DynMode, "dynMode", "interaction.dynMode"),
        (
            CadSettingKey::DynamicPrompt,
            "dynamicPrompt",
            "interaction.dynamicPrompt",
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
    assert_eq!(core.settings().dyn_mode, 3);
    assert!(core.settings().dynamic_prompt);
    assert_eq!(core.dyn_mode(), 3);
    assert!(core.dynamic_prompt());
    let interaction = core.config_snapshot().effective.interaction;
    assert_eq!(interaction.dyn_mode, None);
    assert_eq!(interaction.dynamic_prompt, None);
}

#[test]
fn a_dynamic_input_write_persists_and_reloads() {
    let (core, config) = settings_core();
    core.apply_setting(CadSettingKey::DynMode, CadSettingValue::Number(1))
        .unwrap();
    core.apply_setting(CadSettingKey::DynamicPrompt, CadSettingValue::Bool(false))
        .unwrap();
    assert_eq!(core.settings().dyn_mode, 1);
    assert!(!core.settings().dynamic_prompt);
    assert_eq!(core.dyn_mode(), 1);
    assert!(!core.dynamic_prompt());

    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&written).expect("the persisted preference is JSON");
    assert_eq!(document["interaction"]["dynMode"], serde_json::json!(1));
    assert_eq!(
        document["interaction"]["dynamicPrompt"],
        serde_json::json!(false)
    );

    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&written)));
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(reloaded.settings(), core.settings());
    assert_eq!(reloaded.dyn_mode(), 1);
    assert!(!reloaded.dynamic_prompt());
}

#[test]
fn unusable_dynamic_input_values_are_refused_without_writing() {
    let (core, config) = settings_core();
    let before = persisted(&config);

    for value in [
        CadSettingValue::Number(4),
        CadSettingValue::Text("3".to_string()),
        CadSettingValue::Real(2.0),
    ] {
        let error = core
            .apply_setting(CadSettingKey::DynMode, value.clone())
            .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{value:?} must be refused with the stable code: {error:?}"
        );
    }
    for value in [
        CadSettingValue::Text("true".to_string()),
        CadSettingValue::Number(1),
        CadSettingValue::Real(1.0),
    ] {
        let error = core
            .apply_setting(CadSettingKey::DynamicPrompt, value.clone())
            .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{value:?} must be refused with the stable code: {error:?}"
        );
    }

    assert_eq!(persisted(&config), before, "a refusal writes nothing");
    assert_eq!(core.dyn_mode(), 3);
    assert!(core.dynamic_prompt());
}
