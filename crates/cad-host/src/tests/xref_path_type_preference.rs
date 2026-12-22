//! `REFPATHTYPE` (root `refPathType` leaf, default `relative`): the persisted
//! default a new external-reference attachment uses, read strictly and kept
//! across unrelated preference writes.

use super::settings::{core_with_settings, persisted, SettingsConfig};
use super::*;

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
