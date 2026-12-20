//! The persisted Quick Properties preferences: the registry-style `QPMODE` /
//! `QPLOCATION` root leaves and the four `ui.quickProperties.*` palette
//! preferences (quadrant, distance, auto-collapse, minimum rows).

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

struct RejectingPreferenceStore;

impl ConfigStore for RejectingPreferenceStore {
    fn load_config(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn load_preference(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn persist_preference(&self, _text: &str) -> CadResult<()> {
        Err(CadError::InvalidInput(
            "preference store is read-only".into(),
        ))
    }
}

#[test]
fn quick_properties_defaults_match_the_documented_initial_values() {
    let core = core();
    assert_eq!(core.qp_mode(), -1);
    assert_eq!(core.qp_location(), 0);
    assert_eq!(core.controller.borrow().session.qp_mode(), -1);
    assert_eq!(core.controller.borrow().session.qp_location(), 0);
    let config = core.quick_properties_config();
    assert_eq!(config.quadrant.as_token(), "top-right");
    assert_eq!(config.distance_px, 50);
    assert!(!config.auto_collapse);
    assert_eq!(config.min_rows, 3);
}

#[test]
fn quick_properties_writes_persist_and_reload_into_the_session() {
    let (core, config) = settings_core();
    core.apply_qp_mode(2).expect("QPMODE 2 persists");
    core.apply_qp_location(1).expect("QPLOCATION 1 persists");
    core.apply_setting(
        CadSettingKey::QpQuadrant,
        CadSettingValue::Text("bottom-left".to_string()),
    )
    .expect("quadrant persists");
    core.apply_setting(CadSettingKey::QpDistancePx, CadSettingValue::Number(120))
        .expect("distance persists");
    core.apply_setting(CadSettingKey::QpAutoCollapse, CadSettingValue::Bool(true))
        .expect("auto-collapse persists");
    core.apply_setting(CadSettingKey::QpMinRows, CadSettingValue::Number(5))
        .expect("minimum rows persists");

    let written = persisted(&config).expect("the writes persist");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["qpMode"], serde_json::json!(2));
    assert_eq!(document["qpLocation"], serde_json::json!(1));
    assert_eq!(
        document["ui"]["quickProperties"]["quadrant"],
        serde_json::json!("bottom-left")
    );
    assert_eq!(
        document["ui"]["quickProperties"]["distancePx"],
        serde_json::json!(120)
    );
    assert_eq!(
        document["ui"]["quickProperties"]["autoCollapse"],
        serde_json::json!(true)
    );
    assert_eq!(
        document["ui"]["quickProperties"]["minRows"],
        serde_json::json!(5)
    );

    // A fresh host reads the exact same values back into both the effective
    // config and the session mirrors (`SETVAR` reads the mirror).
    let reloaded_config = Rc::new(SettingsConfig::with_preference(&written));
    let reloaded = core_with_settings(reloaded_config);
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(reloaded.qp_mode(), 2);
    assert_eq!(reloaded.qp_location(), 1);
    assert_eq!(reloaded.controller.borrow().session.qp_mode(), 2);
    assert_eq!(reloaded.controller.borrow().session.qp_location(), 1);
    let reloaded_qp = reloaded.quick_properties_config();
    assert_eq!(reloaded_qp.quadrant.as_token(), "bottom-left");
    assert_eq!(reloaded_qp.distance_px, 120);
    assert!(reloaded_qp.auto_collapse);
    assert_eq!(reloaded_qp.min_rows, 5);
}

#[test]
fn invalid_quick_properties_values_are_refused_without_writing() {
    let (core, config) = settings_core();
    let error = core
        .apply_qp_location(2)
        .expect_err("QPLOCATION 2 is refused");
    assert!(
        error.to_string().contains("qp_location.invalid_value"),
        "{error}"
    );
    for (key, value) in [
        (
            CadSettingKey::QpQuadrant,
            CadSettingValue::Text("Top-Right".to_string()),
        ),
        (
            CadSettingKey::QpQuadrant,
            CadSettingValue::Text("middle".to_string()),
        ),
        (CadSettingKey::QpDistancePx, CadSettingValue::Number(401)),
        (CadSettingKey::QpMinRows, CadSettingValue::Number(0)),
        (CadSettingKey::QpMinRows, CadSettingValue::Number(31)),
        (CadSettingKey::QpAutoCollapse, CadSettingValue::Number(1)),
    ] {
        let error = core
            .apply_setting(key, value)
            .expect_err("out-of-domain value is refused");
        assert!(
            error.to_string().contains("settings.invalid_value"),
            "{error}"
        );
    }
    assert!(persisted(&config).is_none(), "nothing was written");
    assert_eq!(core.qp_location(), 0);
    assert_eq!(core.quick_properties_config(), Default::default());
}

#[test]
fn a_failed_persistence_rolls_back_the_root_and_session_mirrors() {
    let core = core_with_config(Rc::new(RejectingPreferenceStore));
    let error = core
        .apply_qp_mode(1)
        .expect_err("the read-only store refuses the write");
    assert!(
        error.to_string().contains("settings.not_persisted"),
        "{error}"
    );
    assert_eq!(core.qp_mode(), -1);
    assert_eq!(core.controller.borrow().session.qp_mode(), -1);
    let error = core
        .apply_qp_location(1)
        .expect_err("the read-only store refuses the write");
    assert!(
        error.to_string().contains("settings.not_persisted"),
        "{error}"
    );
    assert_eq!(core.qp_location(), 0);
    assert_eq!(core.controller.borrow().session.qp_location(), 0);
    let error = core
        .apply_setting(CadSettingKey::QpMinRows, CadSettingValue::Number(7))
        .expect_err("the read-only store refuses the write");
    assert!(
        error.to_string().contains("settings.not_persisted"),
        "{error}"
    );
    assert_eq!(core.quick_properties_config().min_rows, 3);
}

#[test]
fn clearing_preferences_drops_the_quick_properties_leaves_and_restores_defaults() {
    let (core, config) = settings_core();
    core.apply_qp_mode(1).expect("QPMODE 1 persists");
    core.apply_qp_location(1).expect("QPLOCATION 1 persists");
    core.apply_setting(CadSettingKey::QpDistancePx, CadSettingValue::Number(200))
        .expect("distance persists");
    core.clear_user_preference().expect("a real clear");
    assert_eq!(core.qp_mode(), -1);
    assert_eq!(core.qp_location(), 0);
    assert_eq!(core.controller.borrow().session.qp_mode(), -1);
    assert_eq!(core.controller.borrow().session.qp_location(), 0);
    assert_eq!(core.quick_properties_config(), Default::default());
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(document.get("qpMode").is_none());
    assert!(document.get("qpLocation").is_none());
    assert!(document["ui"].get("quickProperties").is_none());
}
