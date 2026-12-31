//! The persisted `HPGAPTOL` hatch gap tolerance (root `hpgapTol` preference,
//! default `0.0` world units): the session mirror seeding, the durable round
//! trip, survival across an unrelated preference write, the real clear, the
//! rollback on an unwritable store and the multi-assignment `SYSVDLG` host sync.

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
        Err(CadError::InvalidInput("read-only preference store".into()))
    }
}

#[test]
fn hpgaptol_defaults_to_zero_and_seeds_the_session_mirror() {
    let core = core();
    assert_eq!(core.hpgap_tol(), 0.0, "the root hpgapTol default is 0");
    assert_eq!(
        core.controller.borrow().session.hpgap_tol(),
        0.0,
        "the session mirror starts at the documented default"
    );
    assert!(
        ROOT_PREFERENCE_KEYS.contains(&"hpgapTol"),
        "the root key table names the hpgapTol leaf"
    );
    assert_eq!(
        ROOT_PREFERENCE_KEYS.len(),
        21,
        "the root key table extends to 21"
    );
}

#[test]
fn hpgaptol_write_persists_as_a_root_number_and_reloads_into_the_session_mirror() {
    let (core, config) = settings_core();
    core.apply_hpgap_tol(0.5).expect("HPGAPTOL 0.5 persists");
    assert_eq!(core.hpgap_tol(), 0.5);
    assert_eq!(core.controller.borrow().session.hpgap_tol(), 0.5);
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&written).expect("the persisted preference is JSON");
    assert_eq!(
        document["hpgapTol"].as_f64(),
        Some(0.5),
        "the tolerance is stored as a root JSON number"
    );

    // An unrelated preference write keeps the root leaf (it is merged into
    // every projected preference document).
    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(true))
        .expect("unrelated write");
    let after = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&after).expect("JSON");
    assert_eq!(document["hpgapTol"].as_f64(), Some(0.5));

    let reloaded_config = Rc::new(SettingsConfig::with_preference(&after));
    let reloaded = core_with_settings(reloaded_config.clone());
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(reloaded.hpgap_tol(), 0.5);
    assert_eq!(
        reloaded.controller.borrow().session.hpgap_tol(),
        0.5,
        "the reloaded session mirror is seeded from the preference"
    );

    // A chosen `0` is persisted as a real zero (distinct from "never chose").
    reloaded.apply_hpgap_tol(0.0).expect("HPGAPTOL 0 persists");
    assert_eq!(reloaded.hpgap_tol(), 0.0);
    assert_eq!(reloaded.controller.borrow().session.hpgap_tol(), 0.0);
    let written = persisted(&reloaded_config).expect("the reloaded write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["hpgapTol"].as_f64(), Some(0.0));
}

#[test]
fn clearing_preferences_drops_the_root_leaf_and_returns_to_the_default() {
    let (core, config) = settings_core();
    core.apply_hpgap_tol(0.75).expect("HPGAPTOL 0.75 persists");
    core.clear_user_preference().expect("a real clear");
    assert_eq!(core.hpgap_tol(), 0.0, "the default 0 applies after a clear");
    assert_eq!(
        core.controller.borrow().session.hpgap_tol(),
        0.0,
        "the session mirror follows the cleared preference"
    );
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(
        document.get("hpgapTol").is_none(),
        "a real clear removes the chosen leaf"
    );
}

#[test]
fn hpgaptol_write_rolls_back_when_the_store_is_read_only() {
    let core = core_with_config(Rc::new(RejectingPreferenceStore));
    let error = core
        .apply_hpgap_tol(0.5)
        .expect_err("the read-only store refuses the write");
    assert!(
        error.to_string().contains("settings.not_persisted"),
        "{error}"
    );
    assert_eq!(core.hpgap_tol(), 0.0, "the in-memory value is rolled back");
    assert_eq!(
        core.controller.borrow().session.hpgap_tol(),
        0.0,
        "the session mirror is untouched"
    );
    assert!(
        core.apply_hpgap_tol(-1.0).is_err(),
        "a negative tolerance is refused before any persistence"
    );
    assert!(core.apply_hpgap_tol(f64::NAN).is_err());
    assert!(core.apply_hpgap_tol(f64::INFINITY).is_err());
    assert_eq!(core.hpgap_tol(), 0.0);
}

#[test]
fn invalid_persisted_hpgaptol_leaves_fall_back_to_the_default() {
    for leaf in [
        serde_json::json!(-1.0),
        serde_json::json!("0.5"),
        serde_json::json!(true),
        serde_json::json!(null),
        serde_json::json!([0.5]),
    ] {
        let text = serde_json::json!({ "hpgapTol": leaf }).to_string();
        let config = Rc::new(SettingsConfig::with_preference(&text));
        let core = core_with_settings(config);
        core.load_startup();
        assert_eq!(core.hpgap_tol(), 0.0, "leaf {leaf}");
        assert_eq!(
            core.controller.borrow().session.hpgap_tol(),
            0.0,
            "session mirror for leaf {leaf}"
        );
    }
    // A JSON integer is still a valid number and is read as its real value.
    let text = serde_json::json!({ "hpgapTol": 2 }).to_string();
    let core = core_with_settings(Rc::new(SettingsConfig::with_preference(&text)));
    core.load_startup();
    assert_eq!(core.hpgap_tol(), 2.0);
    assert_eq!(core.controller.borrow().session.hpgap_tol(), 2.0);
}

#[test]
fn sysvdlg_multi_assignment_persists_hpgaptol_through_the_host_sync() {
    let (core, config) = settings_core();
    core.command(
        cad_app::CommandId::Extended(cad_app::ExtendedCommandId::SysVarDialog),
        cad_app::CommandPayload::SysVarDialog(cad_app::SysVarDialogCommand::Apply(vec![
            cad_app::SysVarAssignment {
                name: "HPGAPTOL".into(),
                value: "0.25".into(),
            },
        ])),
    )
    .expect("SYSVDLG multi-assignment applies");
    assert_eq!(core.hpgap_tol(), 0.25);
    assert_eq!(core.controller.borrow().session.hpgap_tol(), 0.25);
    let written = persisted(&config).expect("the host sync persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["hpgapTol"].as_f64(), Some(0.25));
}
