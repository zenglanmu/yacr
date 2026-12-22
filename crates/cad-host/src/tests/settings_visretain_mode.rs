//! The persisted `VISRETAINMODE` root preference (`visRetainMode`, default
//! `0`, bitcode `0..=2047`): defaults, strict parsing, the durable root leaf,
//! session mirror seeding, rollback on a read-only store, the real clear and
//! the multi-assignment `SYSVDLG` host sync. The xref reload behavior itself is
//! pinned in `cad-app` and `cad-connector-acadrust`.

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
fn vis_retain_mode_defaults_to_zero_and_seeds_the_session_mirror() {
    let core = core();
    assert_eq!(core.vis_retain_mode(), 0, "visRetainMode default is 0");
    assert_eq!(
        core.controller.borrow().session.vis_retain_mode(),
        0,
        "the session mirror starts at the documented default"
    );
}

#[test]
fn vis_retain_mode_persists_reloads_and_survives_an_unrelated_write() {
    let (core, config) = settings_core();
    core.apply_vis_retain_mode(16)
        .expect("VISRETAINMODE 16 persists");
    assert_eq!(core.vis_retain_mode(), 16);
    assert_eq!(core.controller.borrow().session.vis_retain_mode(), 16);
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["visRetainMode"], serde_json::json!(16));

    // An unrelated preference write keeps the root leaf.
    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(true))
        .expect("unrelated write");
    let after = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&after).expect("JSON");
    assert_eq!(document["visRetainMode"], serde_json::json!(16));

    // A reload seeds the preference and the session mirror from the leaf.
    let reloaded_config = Rc::new(SettingsConfig::with_preference(&after));
    let reloaded = core_with_settings(reloaded_config.clone());
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(reloaded.vis_retain_mode(), 16);
    assert_eq!(reloaded.controller.borrow().session.vis_retain_mode(), 16);

    reloaded
        .apply_vis_retain_mode(1023)
        .expect("VISRETAINMODE 1023 persists");
    let written = persisted(&reloaded_config).expect("the reloaded write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["visRetainMode"], serde_json::json!(1023));
}

#[test]
fn vis_retain_mode_is_parsed_strictly_from_the_preference_leaf() {
    for (leaf, expected) in [
        (serde_json::json!(0), 0),
        (serde_json::json!(16), 16),
        (serde_json::json!(2047), 2047),
        // Out of the closed 0..=2047 bitcode domain or wrong JSON type: the
        // documented 0 default applies, never a clamped value.
        (serde_json::json!(2048), 0),
        (serde_json::json!(-1), 0),
        (serde_json::json!("16"), 0),
        (serde_json::json!(16.5), 0),
        (serde_json::json!(true), 0),
        (serde_json::json!(null), 0),
    ] {
        let text = serde_json::json!({ "visRetainMode": leaf }).to_string();
        let config = Rc::new(SettingsConfig::with_preference(&text));
        let core = core_with_settings(config);
        core.load_startup();
        assert_eq!(core.vis_retain_mode(), expected, "leaf {leaf}");
        assert_eq!(
            core.controller.borrow().session.vis_retain_mode(),
            expected,
            "session mirror for leaf {leaf}"
        );
    }
    // An absent leaf keeps the default 0.
    let core = core();
    assert_eq!(core.vis_retain_mode(), 0);
    // The setter refuses an out-of-domain value before any persistence.
    assert!(core.apply_vis_retain_mode(2048).is_err());
    assert_eq!(core.vis_retain_mode(), 0);
    assert_eq!(core.controller.borrow().session.vis_retain_mode(), 0);
}

#[test]
fn sysvdlg_multi_assignment_persists_vis_retain_mode_through_the_host_sync() {
    let (core, config) = settings_core();
    core.command(
        cad_app::CommandId::Extended(cad_app::ExtendedCommandId::SysVarDialog),
        cad_app::CommandPayload::SysVarDialog(cad_app::SysVarDialogCommand::Apply(vec![
            cad_app::SysVarAssignment {
                name: "VISRETAINMODE".into(),
                value: "128".into(),
            },
        ])),
    )
    .expect("SYSVDLG multi-assignment applies");
    assert_eq!(core.vis_retain_mode(), 128);
    assert_eq!(core.controller.borrow().session.vis_retain_mode(), 128);
    let written = persisted(&config).expect("the host sync persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["visRetainMode"], serde_json::json!(128));
}

#[test]
fn vis_retain_mode_write_rolls_back_when_the_store_is_read_only() {
    let core = core_with_config(Rc::new(RejectingPreferenceStore));
    let error = core
        .apply_vis_retain_mode(16)
        .expect_err("the read-only store refuses the write");
    assert!(
        error.to_string().contains("settings.not_persisted"),
        "{error}"
    );
    assert_eq!(
        core.vis_retain_mode(),
        0,
        "the in-memory value is rolled back"
    );
    assert_eq!(core.controller.borrow().session.vis_retain_mode(), 0);
}

#[test]
fn clearing_preferences_drops_the_vis_retain_mode_leaf_and_restores_zero() {
    let (core, config) = settings_core();
    core.apply_vis_retain_mode(1023)
        .expect("VISRETAINMODE 1023 persists");
    core.clear_user_preference().expect("a real clear");
    assert_eq!(
        core.vis_retain_mode(),
        0,
        "the default 0 applies after a clear"
    );
    assert_eq!(core.controller.borrow().session.vis_retain_mode(), 0);
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(document.get("visRetainMode").is_none());
}
