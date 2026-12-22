//! The local Quick Properties customization root preference
//! (`quickPropertiesCustomization`): defaults, strict validation, durable
//! round-trip, rollback, clear and untrusted-leaf fallback.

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

fn custom_json() -> serde_json::Value {
    serde_json::json!({
        "general": ["layer", "color"],
        "types": {
            "AcDbLine": ["layer", "color", "start", "end", "length"],
            "AcDbCircle": ["center", "radius", "layer", "color"]
        }
    })
}

fn custom_text() -> String {
    custom_json().to_string()
}

#[test]
fn quick_properties_customization_defaults_to_every_supported_type_and_key() {
    let core = core();
    let view = core.quick_properties_customization_view();
    assert!(!view.rejected);
    assert_eq!(
        view.general,
        crate::QUICK_PROPERTIES_GENERAL_KEYS
            .iter()
            .map(|key| (*key).to_string())
            .collect::<Vec<_>>()
    );
    assert_eq!(view.candidate_keys.len(), 24);
    assert_eq!(view.supported_types.len(), 28);
    assert_eq!(view.types.len(), view.supported_types.len());
    for type_key in &view.supported_types {
        let keys = view
            .types
            .get(type_key)
            .unwrap_or_else(|| panic!("{type_key} is enabled by default"));
        assert_eq!(
            keys, &view.candidate_keys,
            "{type_key} keeps the 24-key default"
        );
    }
    // The key is in the closed table exactly once and parses from its wire key.
    assert_eq!(
        CadSettingKey::ALL.len(),
        59,
        "one writable key per contract"
    );
    let key = CadSettingKey::QuickPropertiesCustomization;
    assert_eq!(
        CadSettingKey::ALL
            .into_iter()
            .filter(|candidate| *candidate == key)
            .count(),
        1
    );
    assert_eq!(key.key(), "quickPropertiesCustomization");
    assert_eq!(
        CadSettingKey::parse("quickPropertiesCustomization"),
        Some(key)
    );
}

#[test]
fn quick_properties_customization_writes_persists_and_reloads() {
    let (core, config) = settings_core();
    core.apply_setting(
        CadSettingKey::QuickPropertiesCustomization,
        CadSettingValue::Text(custom_text()),
    )
    .expect("a valid customization persists");

    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(
        document["quickPropertiesCustomization"]["general"],
        serde_json::json!(["layer", "color"])
    );
    assert_eq!(
        document["quickPropertiesCustomization"]["types"]["AcDbLine"],
        serde_json::json!(["layer", "color", "start", "end", "length"])
    );
    assert_eq!(
        document["quickPropertiesCustomization"]["types"]["AcDbCircle"],
        serde_json::json!(["layer", "color", "center", "radius"])
    );
    // Only the enabled types are stored; disabling a type omits it.
    assert!(document["quickPropertiesCustomization"]["types"]
        .get("AcDbArc")
        .is_none());

    // An unrelated settings write must not drop the root leaf.
    core.apply_setting(CadSettingKey::QpDistancePx, CadSettingValue::Number(120))
        .expect("an unrelated write persists");
    let rewritten = persisted(&config).expect("the second write persists");
    let document: serde_json::Value = serde_json::from_str(&rewritten).expect("JSON");
    assert_eq!(
        document["quickPropertiesCustomization"]["types"]["AcDbLine"],
        serde_json::json!(["layer", "color", "start", "end", "length"])
    );

    let reloaded_config = Rc::new(SettingsConfig::with_preference(&rewritten));
    let reloaded = core_with_settings(reloaded_config);
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    let view = reloaded.quick_properties_customization_view();
    assert!(!view.rejected);
    assert_eq!(view.general, vec!["layer", "color"]);
    assert_eq!(view.types.len(), 2);
    assert_eq!(
        view.types["AcDbLine"],
        vec!["layer", "color", "start", "end", "length"]
    );
    assert_eq!(
        view.types["AcDbCircle"],
        vec!["layer", "color", "center", "radius"]
    );
}

#[test]
fn invalid_quick_properties_customization_writes_are_refused_without_writing() {
    let (core, config) = settings_core();
    for text in [
        "not json".to_string(),
        "[]".to_string(),
        r#"{"general":["layer"]}"#.to_string(),
        r#"{"general":["layer"],"types":{}}"#.to_string(),
        r#"{"general":["layer"],"types":{"AcDbLine":["layer"]},"extra":true}"#.to_string(),
        r#"{"general":["layer"],"types":{"NoSuchType":["layer"]}}"#.to_string(),
        r#"{"general":["layer"],"types":{"AcDbLine":["layer","no_such_key"]}}"#.to_string(),
        r#"{"general":["layer"],"types":{"AcDbLine":["layer","layer"]}}"#.to_string(),
        r#"{"general":["start"],"types":{"AcDbLine":["layer"]}}"#.to_string(),
        r#"{"general":["layer","layer"],"types":{"AcDbLine":["layer"]}}"#.to_string(),
        r#"{"general":["layer"],"types":{"AcDbLine":"layer"}}"#.to_string(),
        r#"{"types":{"AcDbLine":["layer"]}}"#.to_string(),
    ] {
        let error = core
            .apply_setting(
                CadSettingKey::QuickPropertiesCustomization,
                CadSettingValue::Text(text.clone()),
            )
            .expect_err("an untrusted customization is refused");
        assert!(
            error.to_string().contains("settings.invalid_value"),
            "{text}: {error}"
        );
        // A non-text wire value is refused by the key table too.
        let error = core
            .apply_setting(
                CadSettingKey::QuickPropertiesCustomization,
                CadSettingValue::Bool(true),
            )
            .expect_err("a non-text value is refused");
        assert!(
            error.to_string().contains("settings.invalid_value"),
            "{error}"
        );
    }
    assert!(persisted(&config).is_none(), "nothing was written");
    let view = core.quick_properties_customization_view();
    assert!(!view.rejected);
    assert_eq!(view.types.len(), view.supported_types.len());
}

#[test]
fn a_failed_customization_persistence_rolls_back_the_in_memory_config() {
    let core = core_with_config(Rc::new(RejectingPreferenceStore));
    let error = core
        .apply_setting(
            CadSettingKey::QuickPropertiesCustomization,
            CadSettingValue::Text(custom_text()),
        )
        .expect_err("the read-only store refuses the write");
    assert!(
        error.to_string().contains("settings.not_persisted"),
        "{error}"
    );
    let view = core.quick_properties_customization_view();
    assert!(!view.rejected);
    assert_eq!(view.general.len(), 5, "the default is still reported");
    assert_eq!(view.types.len(), view.supported_types.len());
}

#[test]
fn an_untrusted_persisted_customization_falls_back_to_default_with_a_diagnostic() {
    let preference = serde_json::json!({
        "quickPropertiesCustomization": {
            "general": ["layer"],
            "types": { "AcDbLine": ["layer", "not_a_candidate"] }
        }
    })
    .to_string();
    let config = Rc::new(SettingsConfig::with_preference(&preference));
    let core = core_with_settings(config);
    let diagnostics = core.load_startup();
    assert!(
        diagnostics
            .iter()
            .any(|line| line.contains("rejected quickPropertiesCustomization")),
        "{diagnostics:?}"
    );
    let view = core.quick_properties_customization_view();
    assert!(view.rejected, "the fallback is projected as rejected");
    assert_eq!(view.general.len(), 5);
    assert_eq!(view.types.len(), view.supported_types.len());

    // Another untrusted shape (wrong value shape) is rejected the same way.
    let preference = serde_json::json!({
        "quickPropertiesCustomization": { "general": ["layer"], "types": [] }
    })
    .to_string();
    let config = Rc::new(SettingsConfig::with_preference(&preference));
    let core = core_with_settings(config);
    let diagnostics = core.load_startup();
    assert!(
        diagnostics
            .iter()
            .any(|line| line.contains("rejected quickPropertiesCustomization")),
        "{diagnostics:?}"
    );
    assert!(core.quick_properties_customization_view().rejected);
}

#[test]
fn an_empty_types_object_is_uncustomized_and_a_clear_drops_the_leaf() {
    // `types: {}` means "not customised yet": the default applies with no
    // rejection diagnostic.
    let preference = serde_json::json!({
        "quickPropertiesCustomization": { "general": ["layer"], "types": {} }
    })
    .to_string();
    let config = Rc::new(SettingsConfig::with_preference(&preference));
    let core = core_with_settings(config);
    let diagnostics = core.load_startup();
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let view = core.quick_properties_customization_view();
    assert!(!view.rejected);
    assert_eq!(view.general.len(), 5);
    assert_eq!(view.types.len(), view.supported_types.len());

    // A valid customization is dropped by a real clear; the default returns.
    let (core, config) = settings_core();
    core.apply_setting(
        CadSettingKey::QuickPropertiesCustomization,
        CadSettingValue::Text(custom_text()),
    )
    .expect("a valid customization persists");
    core.clear_user_preference().expect("a real clear");
    let view = core.quick_properties_customization_view();
    assert!(!view.rejected);
    assert_eq!(view.general.len(), 5);
    assert_eq!(view.types.len(), view.supported_types.len());
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(document.get("quickPropertiesCustomization").is_none());
}
