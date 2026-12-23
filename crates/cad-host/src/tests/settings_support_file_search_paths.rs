//! The persisted Support File Search Path list (root `supportFileSearchPaths`
//! leaf): one closed key, whole-list writes in order, strict entry validation,
//! durable round-trip, malformed-leaf fallback and failed-write rollback.
//! No product default folders are invented; the default is the empty list.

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

fn paths(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

#[test]
fn support_file_search_paths_is_one_closed_root_key_with_an_empty_default() {
    let key = CadSettingKey::SupportFileSearchPaths;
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
    assert_eq!(key.key(), "supportFileSearchPaths");
    assert_eq!(CadSettingKey::parse("supportFileSearchPaths"), Some(key));
    assert_eq!(CadSettingKey::parse("support_file_search_paths"), None);
    assert_eq!(CadSettingKey::parse("ui.paths.supportFiles"), None);
    assert!(
        !HOST_ALLOWED_PATHS_JSON.contains("supportFileSearchPaths"),
        "the root leaf is outside the ViewerConfig allowed paths"
    );

    let core = core();
    assert_eq!(
        core.settings().support_file_search_paths,
        Vec::<String>::new(),
        "the default is empty: no product default folders are invented"
    );
    let (_fresh, config) = settings_core();
    assert!(persisted(&config).is_none(), "reading writes nothing");
}

#[test]
fn a_whole_list_write_persists_in_order_and_survives_reload_other_writes_and_document_replacement()
{
    let (core, config) = settings_core();
    // Surrounding whitespace is trimmed; order and duplicates are preserved.
    core.apply_setting(
        CadSettingKey::SupportFileSearchPaths,
        CadSettingValue::TextList(paths(&[
            " /opt/support ",
            "/home/me/blocks",
            "/opt/support",
        ])),
    )
    .expect("a valid list persists");
    assert_eq!(
        core.settings().support_file_search_paths,
        paths(&["/opt/support", "/home/me/blocks", "/opt/support"])
    );
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(
        document["supportFileSearchPaths"],
        serde_json::json!(["/opt/support", "/home/me/blocks", "/opt/support"]),
        "the list is one root array in exactly the user's order: {written}"
    );

    // Order is significant: replacing with the reversed list is a new value.
    core.apply_setting(
        CadSettingKey::SupportFileSearchPaths,
        CadSettingValue::TextList(paths(&["/home/me/blocks", "/opt/support"])),
    )
    .expect("a reordered list persists");
    assert_eq!(
        core.settings().support_file_search_paths,
        paths(&["/home/me/blocks", "/opt/support"])
    );

    // An unrelated preference write keeps the root leaf.
    core.apply_setting(CadSettingKey::Grid, CadSettingValue::Bool(true))
        .expect("an unrelated write persists");
    let after = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&after).expect("JSON");
    assert_eq!(
        document["supportFileSearchPaths"],
        serde_json::json!(["/home/me/blocks", "/opt/support"])
    );

    // A fresh host reads the same list at startup, and a document replacement
    // does not reset it (a user preference, never drawing state).
    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&after)));
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert_eq!(
        reloaded.settings().support_file_search_paths,
        core.settings().support_file_search_paths
    );
    reloaded
        .controller
        .borrow_mut()
        .new_blank_document()
        .unwrap();
    reloaded.note_document_replaced();
    assert_eq!(
        reloaded.settings().support_file_search_paths,
        paths(&["/home/me/blocks", "/opt/support"]),
        "the persisted list survives open/new"
    );

    // An empty list is a legal whole-list write (remove every folder).
    core.apply_setting(
        CadSettingKey::SupportFileSearchPaths,
        CadSettingValue::TextList(Vec::new()),
    )
    .expect("an empty list persists");
    assert!(core.settings().support_file_search_paths.is_empty());
    let written = persisted(&config).expect("the empty write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["supportFileSearchPaths"], serde_json::json!([]));

    // A real clear drops the leaf and returns to the empty default.
    core.clear_user_preference().expect("a real clear");
    assert!(core.settings().support_file_search_paths.is_empty());
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(
        document.get("supportFileSearchPaths").is_none(),
        "a real clear removes the chosen leaf: {written}"
    );
}

#[test]
fn empty_entries_control_characters_and_wrong_shapes_are_refused_without_writing() {
    let (core, config) = settings_core();
    let invalid_lists = [
        vec!["".to_string()],
        vec!["   ".to_string()],
        vec!["/ok".to_string(), "  ".to_string()],
        vec!["/ok".to_string(), "/bad\nline".to_string()],
        vec!["/bad\ttab".to_string()],
        vec!["/bad\u{7f}del".to_string()],
        vec!["/bad\u{0}nul".to_string()],
    ];
    for list in invalid_lists {
        let error = core
            .apply_setting(
                CadSettingKey::SupportFileSearchPaths,
                CadSettingValue::TextList(list.clone()),
            )
            .expect_err("an invalid entry refuses the whole list");
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{list:?} must be refused: {error:?}"
        );
        assert!(core.settings().support_file_search_paths.is_empty());
    }
    for value in [
        CadSettingValue::Bool(true),
        CadSettingValue::Text("/opt/support".to_string()),
        CadSettingValue::Number(1),
        CadSettingValue::Real(1.0),
    ] {
        let error = core
            .apply_setting(CadSettingKey::SupportFileSearchPaths, value.clone())
            .expect_err("the list key accepts only a string list");
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{value:?} must be refused: {error:?}"
        );
    }
    // A scalar-only key refuses the list shape too: no implicit coercion.
    let error = core
        .apply_setting(
            CadSettingKey::Grid,
            CadSettingValue::TextList(paths(&["/opt/support"])),
        )
        .expect_err("a switch refuses a string list");
    assert!(
        matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
        "{error:?}"
    );
    assert!(
        config.persisted.borrow().is_empty(),
        "a refused write must not change the preference file"
    );
}

#[test]
fn a_malformed_durable_leaf_falls_back_to_the_empty_default() {
    for preference in [
        r#"{"supportFileSearchPaths":"/opt/support"}"#,
        r#"{"supportFileSearchPaths":42}"#,
        r#"{"supportFileSearchPaths":{}}"#,
        r#"{"supportFileSearchPaths":["/ok", 7]}"#,
        r#"{"supportFileSearchPaths":[""]}"#,
        r#"{"supportFileSearchPaths":["  "]}"#,
        r#"{"supportFileSearchPaths":["/bad\nline"]}"#,
        r#"{"supportFileSearchPaths":null}"#,
    ] {
        let core = core_with_settings(Rc::new(SettingsConfig::with_preference(preference)));
        core.load_startup();
        assert_eq!(
            core.settings().support_file_search_paths,
            Vec::<String>::new(),
            "{preference} must fall back to the empty default"
        );
    }
    // A durable entry with surrounding whitespace is normalized like a write.
    let core = core_with_settings(Rc::new(SettingsConfig::with_preference(
        r#"{"supportFileSearchPaths":[" /opt/a ","/opt/b"]}"#,
    )));
    core.load_startup();
    assert_eq!(
        core.settings().support_file_search_paths,
        paths(&["/opt/a", "/opt/b"])
    );
}

#[test]
fn a_write_that_cannot_persist_rolls_back_and_reports_the_real_error() {
    let core = core_with_config(Rc::new(ReadOnlyPreferenceStore(
        r#"{"supportFileSearchPaths":["/saved/support"]}"#,
    )));
    core.load_startup();
    assert_eq!(
        core.settings().support_file_search_paths,
        paths(&["/saved/support"]),
        "the durable document is honored"
    );

    let error = core
        .apply_setting(
            CadSettingKey::SupportFileSearchPaths,
            CadSettingValue::TextList(paths(&["/new/support"])),
        )
        .expect_err("a runtime write cannot be persisted");
    assert!(
        matches!(
            &error,
            CadError::Unsupported(reason) if reason.starts_with(SETTINGS_NOT_PERSISTED)
        ),
        "the refusal names the persistence failure: {error:?}"
    );
    assert_eq!(
        core.settings().support_file_search_paths,
        paths(&["/saved/support"]),
        "the failed whole-list write is rolled back in memory"
    );
}
