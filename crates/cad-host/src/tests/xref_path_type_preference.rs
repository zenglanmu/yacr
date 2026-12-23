//! `REFPATHTYPE` (root `refPathType` leaf, default `relative`): the persisted
//! default a new external-reference attachment uses, read strictly and kept
//! across unrelated preference writes.

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

/// A store that reads a durable document but refuses every write, so the
/// failed-persist rollback of the root setter can be observed without a
/// filesystem.
struct ReadOnlyPreferenceStore(&'static str);

impl ConfigStore for ReadOnlyPreferenceStore {
    fn load_config(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn load_preference(&self) -> ConfigLoad {
        ConfigLoad::Text {
            path: "preference.json".to_string(),
            text: self.0.to_string(),
        }
    }
    fn persist_preference(&self, _text: &str) -> CadResult<()> {
        Err(CadError::InvalidInput(
            "preference store is read-only".into(),
        ))
    }
}

#[test]
fn refpathtype_defaults_to_relative_and_reads_the_root_leaf_strictly() {
    let core = core();
    assert_eq!(core.ref_path_type(), cad_db::XrefPathType::Relative);

    let config = Rc::new(SettingsConfig::with_preference(r#"{"refPathType":"full"}"#));
    let full = core_with_settings(config);
    full.load_startup();
    assert!(
        full.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        full.startup_diagnostics.borrow()
    );
    assert_eq!(full.ref_path_type(), cad_db::XrefPathType::Full);

    let config = Rc::new(SettingsConfig::with_preference(r#"{"refPathType":"none"}"#));
    let none = core_with_settings(config);
    none.load_startup();
    assert_eq!(none.ref_path_type(), cad_db::XrefPathType::None);

    // An unknown token (or a non-string) is ignored as absent: the documented
    // relative default applies instead of a guessed value.
    for preference in [r#"{"refPathType":"bogus"}"#, r#"{"refPathType":1}"#] {
        let config = Rc::new(SettingsConfig::with_preference(preference));
        let core = core_with_settings(config);
        core.load_startup();
        assert_eq!(
            core.ref_path_type(),
            cad_db::XrefPathType::Relative,
            "{preference}"
        );
    }
}

#[test]
fn refpathtype_survives_an_unrelated_preference_write() {
    let config = Rc::new(SettingsConfig::with_preference(r#"{"refPathType":"none"}"#));
    let core = core_with_settings(config.clone());
    core.load_startup();
    assert_eq!(core.ref_path_type(), cad_db::XrefPathType::None);

    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(true))
        .expect("unrelated preference write");
    let written = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["refPathType"], serde_json::json!("none"));

    // A preference without the leaf can still be loaded; the default applies.
    let absent = Rc::new(SettingsConfig::with_preference(r#"{"theme":"dark"}"#));
    let core = core_with_settings(absent);
    core.load_startup();
    assert_eq!(core.ref_path_type(), cad_db::XrefPathType::Relative);
}

#[test]
fn refpathtype_setting_key_is_in_the_closed_table() {
    let key = CadSettingKey::RefPathType;
    assert_eq!(
        CadSettingKey::ALL.len(),
        61,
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
    for candidate in CadSettingKey::ALL {
        assert_eq!(CadSettingKey::parse(candidate.key()), Some(candidate));
    }
    assert_eq!(key.key(), "refPathType");
    assert_eq!(CadSettingKey::parse("refPathType"), Some(key));
    // The root leaf is the wire key, never a dotted `ViewerConfig` path.
    assert_eq!(CadSettingKey::parse("view.refPathType"), None);
    assert_eq!(CadSettingKey::parse("xref.refPathType"), None);
    assert!(ROOT_PREFERENCE_KEYS.contains(&"refPathType"));
    assert!(
        !HOST_ALLOWED_PATHS_JSON.contains("refPathType"),
        "the root leaf is not a ViewerConfig allowed path"
    );
}

#[test]
fn refpathtype_setting_applies_persists_and_reads_back() {
    let (core, config) = settings_core();
    assert_eq!(core.ref_path_type(), cad_db::XrefPathType::Relative);
    assert_eq!(core.settings().ref_path_type, "relative");
    assert!(
        persisted(&config).is_none(),
        "reading the snapshot never writes a preference"
    );

    for (token, expected) in [
        ("full", cad_db::XrefPathType::Full),
        ("none", cad_db::XrefPathType::None),
        ("relative", cad_db::XrefPathType::Relative),
    ] {
        core.apply_setting(
            CadSettingKey::RefPathType,
            CadSettingValue::Text(token.to_string()),
        )
        .expect("a closed token persists");
        assert_eq!(core.ref_path_type(), expected);
        assert_eq!(core.settings().ref_path_type, expected.as_str());
        let written = persisted(&config).expect("the write persists");
        let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
        assert_eq!(document["refPathType"], serde_json::json!(token));
    }

    // `XrefPathType::parse` accepts surrounding whitespace and any case; the
    // durable leaf is the canonical lower-case token that startup reads back.
    core.apply_setting(
        CadSettingKey::RefPathType,
        CadSettingValue::Text(" FULL ".to_string()),
    )
    .expect("the parser's spelling is accepted");
    assert_eq!(core.ref_path_type(), cad_db::XrefPathType::Full);
    assert_eq!(core.settings().ref_path_type, "full");
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["refPathType"], serde_json::json!("full"));

    // A reload reports the same value from the persisted root leaf.
    let reloaded_config = Rc::new(SettingsConfig::with_preference(&written));
    let reloaded = core_with_settings(reloaded_config);
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(reloaded.ref_path_type(), cad_db::XrefPathType::Full);
    assert_eq!(reloaded.settings().ref_path_type, "full");

    // A real clear drops the leaf and returns the documented default.
    core.clear_user_preference().expect("a real clear");
    assert_eq!(core.ref_path_type(), cad_db::XrefPathType::Relative);
    assert_eq!(core.settings().ref_path_type, "relative");
    let cleared = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&cleared).expect("JSON");
    assert!(
        document.get("refPathType").is_none(),
        "a real clear removes the chosen leaf"
    );
}

#[test]
fn refpathtype_setting_refuses_invalid_values_without_writing() {
    let (core, config) = settings_core();
    core.apply_setting(
        CadSettingKey::RefPathType,
        CadSettingValue::Text("none".to_string()),
    )
    .expect("a closed token persists");
    let persisted_writes = config.persisted.borrow().len();

    for value in [
        CadSettingValue::Text("bogus".to_string()),
        CadSettingValue::Text(String::new()),
        CadSettingValue::Text("relative-ish".to_string()),
        CadSettingValue::Bool(true),
        CadSettingValue::Number(1),
        CadSettingValue::Real(1.0),
        CadSettingValue::TextList(vec!["full".to_string()]),
    ] {
        let error = core
            .apply_setting(CadSettingKey::RefPathType, value.clone())
            .expect_err("only the three tokens are accepted");
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{value:?}: {error:?}"
        );
    }
    assert_eq!(
        config.persisted.borrow().len(),
        persisted_writes,
        "a refused write must not change the preference file"
    );
    assert_eq!(core.ref_path_type(), cad_db::XrefPathType::None);
    assert_eq!(core.settings().ref_path_type, "none");
}

#[test]
fn refpathtype_setting_rolls_back_when_the_preference_cannot_persist() {
    let store = Rc::new(ReadOnlyPreferenceStore(r#"{"refPathType":"none"}"#));
    let core = core_with_config(store);
    core.load_startup();
    assert_eq!(core.ref_path_type(), cad_db::XrefPathType::None);
    assert_eq!(core.settings().ref_path_type, "none");

    let error = core
        .apply_setting(
            CadSettingKey::RefPathType,
            CadSettingValue::Text("full".to_string()),
        )
        .expect_err("the store refuses the write");
    assert!(
        matches!(&error, CadError::Unsupported(reason) if reason.starts_with(SETTINGS_NOT_PERSISTED)),
        "{error:?}"
    );
    assert_eq!(
        core.ref_path_type(),
        cad_db::XrefPathType::None,
        "a failed persist restores the previous root value"
    );
    assert_eq!(core.settings().ref_path_type, "none");
}
