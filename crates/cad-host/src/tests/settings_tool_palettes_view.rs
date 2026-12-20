//! The persisted Tool Palettes View Options preference (root `toolPalettesView`
//! leaf): the closed key table, the strict JSON-text validation, the durable
//! round-trip, the startup/reload seed, the failed-write rollback and the real
//! clear. No palette/group/tool model and no drawing data are involved.

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

/// A store that can read a durable document but refuses every write, so the
/// failed-write rollback is observable without a filesystem.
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

fn payload(style: &str, size: &str, apply_to: &str) -> String {
    format!(r#"{{"style":"{style}","size":"{size}","applyTo":"{apply_to}"}}"#)
}

#[test]
fn tool_palettes_view_is_one_closed_key_with_the_documented_default() {
    let key = CadSettingKey::ToolPalettesView;
    assert_eq!(CadSettingKey::ALL.len(), 57, "one writable key per contract");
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
    assert_eq!(key.key(), "toolPalettesView");
    assert_eq!(CadSettingKey::parse("toolPalettesView"), Some(key));
    assert_eq!(
        CadSettingKey::parse("ui.toolPalettesView"),
        None,
        "the wire key is never a dotted path"
    );
    assert!(
        !HOST_ALLOWED_PATHS_JSON.contains("toolPalettesView"),
        "the root leaf is outside the ViewerConfig allowed paths"
    );

    let core = core();
    let settings = core.settings();
    assert_eq!(
        settings.tool_palettes_view,
        ToolPalettesViewSettings::default()
    );
    assert_eq!(settings.tool_palettes_view.style, "iconWithText");
    assert_eq!(settings.tool_palettes_view.size, "medium");
    assert_eq!(settings.tool_palettes_view.apply_to, "currentPalette");
    // The report is the documented default even before any write; a valid
    // preference is written to a root leaf, not to the drawing.
    let wire = serde_json::to_value(&settings).expect("settings serialize");
    assert_eq!(
        wire["toolPalettesView"],
        serde_json::json!({
            "style": "iconWithText",
            "size": "medium",
            "applyTo": "currentPalette",
        })
    );
}

#[test]
fn a_valid_write_persists_the_root_leaf_and_survives_reload_and_other_writes() {
    let (core, config) = settings_core();
    let value = payload("iconOnly", "large", "allPalettes");
    core.apply_setting(
        CadSettingKey::ToolPalettesView,
        CadSettingValue::Text(value),
    )
    .expect("a closed-token payload persists");
    assert_eq!(
        core.settings().tool_palettes_view,
        ToolPalettesViewSettings {
            style: "iconOnly".to_string(),
            size: "large".to_string(),
            apply_to: "allPalettes".to_string(),
        }
    );
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(
        document["toolPalettesView"],
        serde_json::json!({
            "style": "iconOnly",
            "size": "large",
            "applyTo": "allPalettes",
        })
    );

    // An unrelated preference write keeps the root leaf.
    core.apply_setting(CadSettingKey::Grid, CadSettingValue::Bool(true))
        .expect("an unrelated write persists");
    let after = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&after).expect("JSON");
    assert_eq!(
        document["toolPalettesView"],
        serde_json::json!({
            "style": "iconOnly",
            "size": "large",
            "applyTo": "allPalettes",
        })
    );

    // A fresh host reads the same preference back at startup, and a document
    // replacement does not reset it (it is a user preference, not drawing state).
    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&after)));
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(
        reloaded.settings().tool_palettes_view,
        core.settings().tool_palettes_view
    );
    reloaded.controller.borrow_mut().new_blank_document().unwrap();
    reloaded.note_document_replaced();
    assert_eq!(
        reloaded.settings().tool_palettes_view,
        core.settings().tool_palettes_view,
        "the persisted view choice survives open/new"
    );
}

#[test]
fn malformed_payloads_are_refused_without_writing_or_moving_the_value() {
    let (core, config) = settings_core();
    let before = core.settings().tool_palettes_view;
    let invalid = [
        // Bad JSON / not a JSON object.
        "".to_string(),
        "not json".to_string(),
        "[]".to_string(),
        "null".to_string(),
        // Missing or extra fields: the payload is strict, never partially filled.
        r#"{"style":"iconOnly","size":"large"}"#.to_string(),
        r#"{"style":"iconOnly","size":"large","applyTo":"allPalettes","extra":1}"#.to_string(),
        // Unknown tokens and wrong shapes.
        payload("details", "medium", "currentPalette"),
        payload("list", "huge", "currentPalette"),
        payload("list", "medium", "somePalettes"),
        r#"{"style":"list","size":"medium","applyTo":"allPalettes","extra":null}"#.to_string(),
        // Case / whitespace variants are not the closed tokens.
        payload("IconOnly", "medium", "currentPalette"),
        payload("list", "medium ", "allPalettes"),
    ];
    for text in invalid {
        let error = core
            .apply_setting(
                CadSettingKey::ToolPalettesView,
                CadSettingValue::Text(text.clone()),
            )
            .expect_err("only the three closed fields are accepted");
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{text:?} must be refused: {error:?}"
        );
        assert_eq!(core.settings().tool_palettes_view, before);
    }
    for value in [
        CadSettingValue::Bool(true),
        CadSettingValue::Number(1),
        CadSettingValue::Real(1.0),
    ] {
        let error = core
            .apply_setting(CadSettingKey::ToolPalettesView, value.clone())
            .expect_err("the preference is a text JSON payload");
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{value:?} must be refused: {error:?}"
        );
    }
    assert!(
        config.persisted.borrow().is_empty(),
        "a refused write must not change the preference file"
    );
}

#[test]
fn a_malformed_durable_leaf_falls_back_to_the_default() {
    for preference in [
        r#"{"toolPalettesView":{"style":"details","size":"medium","applyTo":"currentPalette"}}"#,
        r#"{"toolPalettesView":{"style":"list","size":"medium"}}"#,
        r#"{"toolPalettesView":{"style":"list","size":"medium","applyTo":"allPalettes","extra":true}}"#,
        r#"{"toolPalettesView":"list"}"#,
        r#"{"toolPalettesView":["list","medium","allPalettes"]}"#,
    ] {
        let core = core_with_settings(Rc::new(SettingsConfig::with_preference(preference)));
        core.load_startup();
        assert_eq!(
            core.settings().tool_palettes_view,
            ToolPalettesViewSettings::default(),
            "{preference} must fall back to the documented default"
        );
    }
}

#[test]
fn a_write_that_cannot_persist_rolls_back_and_reports_the_real_error() {
    let core = core_with_config(Rc::new(ReadOnlyPreferenceStore(
        r#"{"toolPalettesView":{"style":"list","size":"small","applyTo":"allPalettes"}}"#,
    )));
    core.load_startup();
    let before = core.settings().tool_palettes_view;
    assert_eq!(before.style, "list", "the durable document is honored");

    let error = core
        .apply_setting(
            CadSettingKey::ToolPalettesView,
            CadSettingValue::Text(payload("iconOnly", "large", "currentPalette")),
        )
        .expect_err("a runtime write cannot be persisted");
    assert!(
        matches!(&error, CadError::Unsupported(reason) if reason.starts_with(SETTINGS_NOT_PERSISTED)),
        "the refusal names the persistence failure: {error:?}"
    );
    assert_eq!(
        core.settings().tool_palettes_view,
        before,
        "the failed write is rolled back in memory"
    );
}

#[test]
fn a_real_clear_removes_the_leaf_and_returns_to_the_default() {
    let (core, config) = settings_core();
    core.apply_setting(
        CadSettingKey::ToolPalettesView,
        CadSettingValue::Text(payload("iconOnly", "large", "allPalettes")),
    )
    .expect("the preference persists");
    core.clear_user_preference().expect("a real clear");
    assert_eq!(
        core.settings().tool_palettes_view,
        ToolPalettesViewSettings::default()
    );
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(
        document.get("toolPalettesView").is_none(),
        "a real clear removes the chosen leaf: {written}"
    );
}
