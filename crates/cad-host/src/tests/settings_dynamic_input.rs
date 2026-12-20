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
        57,
        "one writable key per contract"
    );
    for (key, wire, path) in [
        (CadSettingKey::DynMode, "dynMode", "interaction.dynMode"),
        (
            CadSettingKey::DynamicPrompt,
            "dynamicPrompt",
            "interaction.dynamicPrompt",
        ),
        (CadSettingKey::DynPiVis, "dynPiVis", "interaction.dynPiVis"),
        (
            CadSettingKey::DynPiCoords,
            "dynPiCoords",
            "interaction.dynPiCoords",
        ),
        (
            CadSettingKey::DynPiFormat,
            "dynPiFormat",
            "interaction.dynPiFormat",
        ),
        (
            CadSettingKey::DynDigrip,
            "dynDigrip",
            "interaction.dynDigrip",
        ),
        (CadSettingKey::DynDiVis, "dynDiVis", "interaction.dynDiVis"),
        (
            CadSettingKey::DynTooltips,
            "dynTooltips",
            "interaction.dynTooltips",
        ),
        (
            CadSettingKey::DynInfoTips,
            "dynInfoTips",
            "interaction.dynInfoTips",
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
    // The seven dynamic-input tokens keep the documented defaults until chosen.
    assert_eq!(interaction.dyn_pi_vis, None);
    assert_eq!(interaction.dyn_pi_coords, None);
    assert_eq!(interaction.dyn_pi_format, None);
    assert_eq!(interaction.dyn_digrip, None);
    assert_eq!(interaction.dyn_di_vis, None);
    assert_eq!(interaction.dyn_tooltips, None);
    assert_eq!(interaction.dyn_info_tips, None);
    let settings = core.settings();
    assert_eq!(settings.dyn_pi_vis, 1);
    assert_eq!(settings.dyn_pi_coords, 0);
    assert_eq!(settings.dyn_pi_format, 0);
    assert_eq!(settings.dyn_digrip, 31);
    assert_eq!(settings.dyn_di_vis, 1);
    assert_eq!(settings.dyn_tooltips, 1);
    assert_eq!(settings.dyn_info_tips, 1);
    assert_eq!(
        core.dyn_input_settings(),
        cad_app::DynInputSettings::default()
    );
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

    // The seven dynamic-input tokens each persist under their own camelCase
    // `interaction.*` leaf and update the session mirror the command layer reads.
    for (key, value, wire, setting) in [
        (
            CadSettingKey::DynPiVis,
            2u32,
            "dynPiVis",
            cad_app::DynInputSetting::PiVis,
        ),
        (
            CadSettingKey::DynPiCoords,
            1,
            "dynPiCoords",
            cad_app::DynInputSetting::PiCoords,
        ),
        (
            CadSettingKey::DynPiFormat,
            1,
            "dynPiFormat",
            cad_app::DynInputSetting::PiFormat,
        ),
        (
            CadSettingKey::DynDigrip,
            17,
            "dynDigrip",
            cad_app::DynInputSetting::DiGrip,
        ),
        (
            CadSettingKey::DynDiVis,
            2,
            "dynDiVis",
            cad_app::DynInputSetting::DiVis,
        ),
        (
            CadSettingKey::DynTooltips,
            0,
            "dynTooltips",
            cad_app::DynInputSetting::Tooltips,
        ),
        (
            CadSettingKey::DynInfoTips,
            0,
            "dynInfoTips",
            cad_app::DynInputSetting::InfoTips,
        ),
    ] {
        core.apply_setting(key, CadSettingValue::Number(value))
            .unwrap();
        assert_eq!(
            core.config_snapshot()
                .effective
                .interaction
                .dyn_input_settings()
                .get(setting),
            value as u8,
            "{wire}"
        );
        assert_eq!(
            core.controller.borrow().session.dyn_input_setting(setting),
            value as u8,
            "{wire} reaches the session mirror"
        );
    }

    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&written).expect("the persisted preference is JSON");
    assert_eq!(document["interaction"]["dynMode"], serde_json::json!(1));
    assert_eq!(
        document["interaction"]["dynamicPrompt"],
        serde_json::json!(false)
    );
    assert_eq!(document["interaction"]["dynPiVis"], serde_json::json!(2));
    assert_eq!(document["interaction"]["dynPiCoords"], serde_json::json!(1));
    assert_eq!(document["interaction"]["dynPiFormat"], serde_json::json!(1));
    assert_eq!(document["interaction"]["dynDigrip"], serde_json::json!(17));
    assert_eq!(document["interaction"]["dynDiVis"], serde_json::json!(2));
    assert_eq!(document["interaction"]["dynTooltips"], serde_json::json!(0));
    assert_eq!(document["interaction"]["dynInfoTips"], serde_json::json!(0));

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
    assert_eq!(reloaded.dyn_input_settings(), core.dyn_input_settings());
    // The reloaded session mirror is seeded from the preference too.
    for (setting, expected) in [
        (cad_app::DynInputSetting::PiVis, 2),
        (cad_app::DynInputSetting::PiCoords, 1),
        (cad_app::DynInputSetting::PiFormat, 1),
        (cad_app::DynInputSetting::DiGrip, 17),
        (cad_app::DynInputSetting::DiVis, 2),
        (cad_app::DynInputSetting::Tooltips, 0),
        (cad_app::DynInputSetting::InfoTips, 0),
    ] {
        assert_eq!(
            reloaded
                .controller
                .borrow()
                .session
                .dyn_input_setting(setting),
            expected,
            "{setting:?}"
        );
    }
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

    // The seven dynamic-input tokens: each closed domain refuses out-of-range,
    // wrong-shape and fractional values, and nothing is written.
    for (key, max) in [
        (CadSettingKey::DynPiVis, 2u32),
        (CadSettingKey::DynPiCoords, 1),
        (CadSettingKey::DynPiFormat, 1),
        (CadSettingKey::DynDigrip, 31),
        (CadSettingKey::DynDiVis, 2),
        (CadSettingKey::DynTooltips, 1),
        (CadSettingKey::DynInfoTips, 1),
    ] {
        for value in [
            CadSettingValue::Number(max + 1),
            CadSettingValue::Real(f64::from(max)),
            CadSettingValue::Text(max.to_string()),
            CadSettingValue::Bool(true),
        ] {
            let error = core.apply_setting(key, value.clone()).unwrap_err();
            assert!(
                matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
                "{key:?} {value:?} must be refused with the stable code: {error:?}"
            );
        }
    }

    assert_eq!(persisted(&config), before, "a refusal writes nothing");
    assert_eq!(core.dyn_mode(), 3);
    assert!(core.dynamic_prompt());
    assert_eq!(
        core.dyn_input_settings(),
        cad_app::DynInputSettings::default()
    );
}

#[test]
fn sysvdlg_apply_of_dynamic_input_tokens_persists_and_reloads() {
    let (core, config) = settings_core();
    core.command(
        CommandId::Extended(cad_app::ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(cad_app::SysVarDialogCommand::Apply(vec![
            cad_app::SysVarAssignment {
                name: "DYNPIVIS".into(),
                value: "2".into(),
            },
            cad_app::SysVarAssignment {
                name: "DYNPICOORDS".into(),
                value: "1".into(),
            },
            cad_app::SysVarAssignment {
                name: "DYNDIGRIP".into(),
                value: "5".into(),
            },
        ])),
    )
    .expect("a valid SYSVDLG apply succeeds");

    // The session mirror changed and the host persisted the changed leaves
    // through the one settings path, without touching the drawing.
    assert_eq!(
        core.controller
            .borrow()
            .session
            .dyn_input_setting(cad_app::DynInputSetting::PiVis),
        2
    );
    assert_eq!(core.settings().dyn_pi_vis, 2);
    assert_eq!(core.settings().dyn_pi_coords, 1);
    assert_eq!(core.settings().dyn_digrip, 5);
    let written = persisted(&config).expect("the SYSVDLG change persists");
    let document: serde_json::Value =
        serde_json::from_str(&written).expect("the persisted preference is JSON");
    assert_eq!(document["interaction"]["dynPiVis"], serde_json::json!(2));
    assert_eq!(document["interaction"]["dynPiCoords"], serde_json::json!(1));
    assert_eq!(document["interaction"]["dynDigrip"], serde_json::json!(5));

    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&written)));
    reloaded.load_startup();
    assert_eq!(reloaded.settings(), core.settings());
    assert_eq!(reloaded.dyn_input_settings(), core.dyn_input_settings());
}
