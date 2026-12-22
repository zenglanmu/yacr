//! The persisted `LAYEREVALCTL` / `SHOWLAYERUSAGE` root preferences
//! (`layerEvalCtl` default `1`, `showLayerUsage` default `0`): defaults, the
//! durable root leaves, session mirror seeding, survival across an unrelated
//! write, rollback on a read-only store, and the real clear.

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
fn layer_settings_preferences_default_to_one_and_zero_and_seed_the_mirrors() {
    let core = core();
    assert!(core.layer_eval_ctl(), "layerEvalCtl default is 1");
    assert!(!core.show_layer_usage(), "showLayerUsage default is 0");
    assert!(core.controller.borrow().session.layer_eval_ctl());
    assert!(!core.controller.borrow().session.show_layer_usage());
}

#[test]
fn layer_settings_preferences_persist_reload_and_survive_an_unrelated_write() {
    let (core, config) = settings_core();
    core.apply_layer_eval_ctl(false)
        .expect("LAYEREVALCTL 0 persists");
    core.apply_show_layer_usage(true)
        .expect("SHOWLAYERUSAGE 1 persists");
    assert!(!core.layer_eval_ctl());
    assert!(core.show_layer_usage());
    assert!(!core.controller.borrow().session.layer_eval_ctl());
    assert!(core.controller.borrow().session.show_layer_usage());
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["layerEvalCtl"], serde_json::json!(false));
    assert_eq!(document["showLayerUsage"], serde_json::json!(true));

    // An unrelated preference write keeps both root leaves.
    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(true))
        .expect("unrelated write");
    let after = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&after).expect("JSON");
    assert_eq!(document["layerEvalCtl"], serde_json::json!(false));
    assert_eq!(document["showLayerUsage"], serde_json::json!(true));

    // A reload seeds the preferences and both session mirrors from the leaves.
    let reloaded_config = Rc::new(SettingsConfig::with_preference(&after));
    let reloaded = core_with_settings(reloaded_config.clone());
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert!(!reloaded.layer_eval_ctl());
    assert!(reloaded.show_layer_usage());
    assert!(!reloaded.controller.borrow().session.layer_eval_ctl());
    assert!(reloaded.controller.borrow().session.show_layer_usage());

    // Turning them back persists the explicit leaves and reloads the same way.
    reloaded
        .apply_layer_eval_ctl(true)
        .expect("LAYEREVALCTL 1 persists");
    reloaded
        .apply_show_layer_usage(false)
        .expect("SHOWLAYERUSAGE 0 persists");
    let written = persisted(&reloaded_config).expect("the reloaded write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["layerEvalCtl"], serde_json::json!(true));
    assert_eq!(document["showLayerUsage"], serde_json::json!(false));
}

#[test]
fn sysvdlg_multi_assignment_persists_layer_preferences_through_the_host_sync() {
    let (core, config) = settings_core();
    core.command(
        cad_app::CommandId::Extended(cad_app::ExtendedCommandId::SysVarDialog),
        cad_app::CommandPayload::SysVarDialog(cad_app::SysVarDialogCommand::Apply(vec![
            cad_app::SysVarAssignment {
                name: "LAYEREVALCTL".into(),
                value: "0".into(),
            },
            cad_app::SysVarAssignment {
                name: "SHOWLAYERUSAGE".into(),
                value: "1".into(),
            },
        ])),
    )
    .expect("SYSVDLG multi-assignment applies");
    assert!(!core.layer_eval_ctl());
    assert!(core.show_layer_usage());
    assert!(!core.controller.borrow().session.layer_eval_ctl());
    assert!(core.controller.borrow().session.show_layer_usage());
    let written = persisted(&config).expect("the host sync persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["layerEvalCtl"], serde_json::json!(false));
    assert_eq!(document["showLayerUsage"], serde_json::json!(true));
}

#[test]
fn layer_settings_preference_write_rolls_back_when_the_store_is_read_only() {
    let core = core_with_config(Rc::new(RejectingPreferenceStore));
    let error = core
        .apply_layer_eval_ctl(false)
        .expect_err("the read-only store refuses the write");
    assert!(
        error.to_string().contains("settings.not_persisted"),
        "{error}"
    );
    assert!(core.layer_eval_ctl(), "the in-memory value is rolled back");
    assert!(core.controller.borrow().session.layer_eval_ctl());

    let error = core
        .apply_show_layer_usage(true)
        .expect_err("the read-only store refuses the write");
    assert!(
        error.to_string().contains("settings.not_persisted"),
        "{error}"
    );
    assert!(!core.show_layer_usage());
    assert!(!core.controller.borrow().session.show_layer_usage());
}

#[test]
fn clearing_preferences_drops_the_layer_settings_leaves_and_restores_defaults() {
    let (core, config) = settings_core();
    core.apply_layer_eval_ctl(false)
        .expect("LAYEREVALCTL 0 persists");
    core.apply_show_layer_usage(true)
        .expect("SHOWLAYERUSAGE 1 persists");
    core.clear_user_preference().expect("a real clear");
    assert!(core.layer_eval_ctl(), "the default 1 applies after a clear");
    assert!(
        !core.show_layer_usage(),
        "the default 0 applies after a clear"
    );
    assert!(core.controller.borrow().session.layer_eval_ctl());
    assert!(!core.controller.borrow().session.show_layer_usage());
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(document.get("layerEvalCtl").is_none());
    assert!(document.get("showLayerUsage").is_none());
}
