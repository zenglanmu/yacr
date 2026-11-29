#![allow(unused_imports, unused_macros)]
use super::*;

/// The pole-policy key is in the one closed table, parses from its camelCase
/// leaf, and the dotted path is not a wire key.
#[test]
pub(crate) fn the_orbit_pole_mode_key_is_in_the_closed_table() {
    let key = CadSettingKey::OrbitPoleMode;
    assert_eq!(
        CadSettingKey::ALL.len(),
        35,
        "one writable key per contract"
    );
    assert_eq!(
        CadSettingKey::ALL
            .into_iter()
            .filter(|candidate| *candidate == key)
            .count(),
        1,
        "the key is declared exactly once"
    );
    assert_eq!(key.key(), "orbitPoleMode");
    assert_eq!(CadSettingKey::parse("orbitPoleMode"), Some(key));
    assert_eq!(
        CadSettingKey::parse("interaction.orbitPoleMode"),
        None,
        "the wire key is the leaf, not the dotted path"
    );
    assert_eq!(
        CadSettingKey::parse("orbit_pole_mode"),
        None,
        "the wire spelling is camelCase, like the sibling interaction keys"
    );
    assert!(
        HOST_ALLOWED_PATHS_JSON.contains(r#""interaction.orbitPoleMode""#),
        "the leaf must be listed by name in the host's closed allowed-path policy"
    );
    assert_eq!(
        cad_app::OrbitPoleMode::default(),
        cad_app::OrbitPoleMode::Clamp,
        "the schema default is clamp"
    );
}
/// Only the three schema tokens are accepted; an unknown token or a non-string is
/// the stable refusal and changes nothing.
#[test]
pub(crate) fn orbit_pole_mode_accepts_only_its_three_tokens() {
    let (core, _config) = settings_core();
    for token in ["clamp", "free", "roll"] {
        core.apply_setting(
            CadSettingKey::OrbitPoleMode,
            CadSettingValue::Text(token.to_string()),
        )
        .unwrap_or_else(|error| panic!("{token:?} is a token: {error:?}"));
    }
    let before = core.settings();
    for refused in [
        CadSettingValue::Text("nope".to_string()),
        CadSettingValue::Text("Clamp".to_string()),
        CadSettingValue::Text("".to_string()),
        CadSettingValue::Bool(true),
        CadSettingValue::Number(1),
        CadSettingValue::Real(1.0),
    ] {
        let error = core
            .apply_setting(CadSettingKey::OrbitPoleMode, refused.clone())
            .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{refused:?} must be refused with the stable code: {error:?}"
        );
    }
    assert_eq!(
        core.settings(),
        before,
        "a refused write changes nothing that is visible"
    );
}
/// A write persists `interaction.orbitPoleMode` under one key, the gesture reader
/// reports it, and a fresh startup reads the same value back.
#[test]
pub(crate) fn an_orbit_pole_mode_write_persists_and_reloads() {
    let (core, config) = settings_core();
    core.apply_setting(
        CadSettingKey::OrbitPoleMode,
        CadSettingValue::Text("roll".to_string()),
    )
    .unwrap();
    assert_eq!(core.settings().orbit_pole_mode, "roll");
    assert_eq!(core.orbit_pole_mode(), cad_app::OrbitPoleMode::Roll);
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&written).expect("the persisted preference is JSON");
    assert_eq!(
        document["interaction"]["orbitPoleMode"],
        serde_json::json!("roll"),
        "the token is persisted under interaction.orbitPoleMode: {written}"
    );
    assert_eq!(
        written.matches("\"orbitPoleMode\"").count(),
        1,
        "the leaf is written exactly once: {written}"
    );

    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&written)));
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(reloaded.orbit_pole_mode(), cad_app::OrbitPoleMode::Roll);
    assert_eq!(reloaded.settings(), core.settings());
}
/// An absent leaf is the documented `clamp` default, in both the snapshot and the
/// effective config — never an invented mode.
#[test]
pub(crate) fn a_missing_orbit_pole_mode_defaults_to_clamp() {
    let core = core_with_settings(Rc::new(SettingsConfig::default()));
    core.load_startup();
    assert_eq!(core.orbit_pole_mode(), cad_app::OrbitPoleMode::Clamp);
    assert_eq!(core.settings().orbit_pole_mode, "clamp");
    assert_eq!(
        core.config_snapshot().effective.interaction.orbit_pole_mode,
        cad_app::OrbitPoleMode::Clamp,
        "an absent preference is the schema's `clamp` default"
    );
}
