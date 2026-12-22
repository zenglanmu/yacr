#![allow(unused_imports, unused_macros)]
use super::*;
use cad_host::ProfileEntryView;

/// The profiles view is reported on `cad_settings` with the host's default
/// single profile, carries no per-profile settings values, and round-trips the
/// action JSON through `CadSession::apply_setting`.
#[test]
pub(crate) fn session_profiles_report_the_default_view_and_round_trip_actions() {
    let session = plain_session();
    let settings = session.settings();
    assert_eq!(settings.profiles.current, "<<Unnamed Profile>>");
    assert_eq!(settings.profiles.entries.len(), 1);
    assert_eq!(settings.profiles.entries[0].name, "<<Unnamed Profile>>");
    assert_eq!(settings.profiles.entries[0].description, "");
    assert_eq!(
        serde_json::to_value(&settings).expect("settings serialize")["profiles"],
        serde_json::json!({
            "current": "<<Unnamed Profile>>",
            "entries": [{ "name": "<<Unnamed Profile>>", "description": "" }]
        }),
        "the wire view never broadcasts settings snapshots"
    );

    // Add captures the current whitelist values and persists the leaf.
    let settings = session
        .apply_setting(
            CadSettingKey::Profiles,
            CadSettingValue::Text(
                r#"{"action":"add","name":"Work","description":"day"}"#.to_string(),
            ),
        )
        .expect("a strict add action is accepted");
    assert_eq!(settings.profiles.current, "<<Unnamed Profile>>");
    assert_eq!(
        settings.profiles.entries,
        vec![
            ProfileEntryView {
                name: "<<Unnamed Profile>>".to_string(),
                description: String::new(),
            },
            ProfileEntryView {
                name: "Work".to_string(),
                description: "day".to_string(),
            },
        ]
    );
    let wire = serde_json::to_value(&settings).expect("settings serialize");
    assert!(wire["profiles"]["entries"][1].get("settings").is_none());

    // Set Current switches and persists; the action JSON text is forwarded.
    let settings = session
        .apply_setting(
            CadSettingKey::Profiles,
            CadSettingValue::Text(r#"{"action":"setCurrent","name":"Work"}"#.to_string()),
        )
        .expect("setCurrent is accepted");
    assert_eq!(settings.profiles.current, "Work");

    // Structural refusals surface their stable codes; Export/Import are not
    // implemented.
    for action in [
        r#"{"action":"export","name":"Work"}"#,
        r#"{"action":"import","name":"Work"}"#,
        r#"{"action":"bogus","name":"Work"}"#,
        r#"{"action":"add","name":"Work"}"#,
    ] {
        let error = session
            .apply_setting(
                CadSettingKey::Profiles,
                CadSettingValue::Text(action.to_string()),
            )
            .unwrap_err();
        assert_eq!(error, "profiles.invalid_action", "{action}");
    }
    let error = session
        .apply_setting(
            CadSettingKey::Profiles,
            CadSettingValue::Text(r#"{"action":"add","name":"","description":""}"#.to_string()),
        )
        .unwrap_err();
    assert_eq!(error, "profiles.name_invalid");
    // Semantic refusals from the host keep their exact code (no Debug wrapper).
    let error = session
        .apply_setting(
            CadSettingKey::Profiles,
            CadSettingValue::Text(r#"{"action":"delete","name":"Missing"}"#.to_string()),
        )
        .unwrap_err();
    assert_eq!(error, "profiles.not_found");
    let error = session
        .apply_setting(
            CadSettingKey::Profiles,
            CadSettingValue::Text(r#"{"action":"setCurrent","name":"Missing"}"#.to_string()),
        )
        .unwrap_err();
    assert_eq!(error, "profiles.not_found");
    let error = session
        .apply_setting(
            CadSettingKey::Profiles,
            CadSettingValue::Text(r#"{"action":"delete","name":"Work"}"#.to_string()),
        )
        .unwrap_err();
    assert_eq!(error, "profiles.cannot_delete_current");
    assert_eq!(session.settings().profiles.current, "Work");
}

/// The wire parser forwards the action string to the key table, which refuses
/// malformed actions and non-text shapes before admission.
#[test]
pub(crate) fn session_profiles_parse_setting_request_is_strict() {
    let (key, value) = parse_setting_request(
        "profiles",
        &serde_json::Value::String(r#"{"action":"reset","name":"Work"}"#.to_string()),
    )
    .expect("a strict action string parses");
    assert_eq!(key, CadSettingKey::Profiles);
    assert_eq!(
        value,
        CadSettingValue::Text(r#"{"action":"reset","name":"Work"}"#.to_string())
    );
    for bad in [
        serde_json::Value::String("not json".to_string()),
        serde_json::Value::String(r#"{"action":"export","name":"Work"}"#.to_string()),
        serde_json::Value::String(r#"{"action":"import","name":"Work"}"#.to_string()),
        serde_json::json!(true),
        serde_json::json!(1),
        serde_json::json!(["a"]),
    ] {
        let error = parse_setting_request("profiles", &bad).unwrap_err();
        if bad.is_string() {
            assert_eq!(error, "profiles.invalid_action", "{bad}");
        } else {
            assert_eq!(error, SETTINGS_INVALID_VALUE, "{bad}");
        }
    }
}

/// A startup preference with a valid leaf reports the stored view; a malformed
/// leaf falls back to the default (the host side records the diagnostic).
#[test]
pub(crate) fn session_profiles_read_startup_preference_and_old_host_missing_field() {
    let seeded = session_with_config(Rc::new(StaticConfig::preference(
        r#"{"profiles":{"current":"Work","entries":[{"name":"Work","description":"day","settings":{"theme":"light"}}]}}"#,
    )));
    let settings = seeded.settings();
    assert_eq!(settings.profiles.current, "Work");
    assert_eq!(settings.profiles.entries.len(), 1);
    assert_eq!(settings.profiles.entries[0].description, "day");

    // An older host snapshot that omits `profiles` still decodes: the view is
    // empty (no fabricated profile name), never a parse error.
    let session = plain_session();
    let mut old = serde_json::to_value(session.settings()).expect("settings serialize");
    old.as_object_mut()
        .expect("object")
        .remove("profiles");
    let decoded: CadSettings = serde_json::from_value(old).expect("an old host snapshot parses");
    assert_eq!(decoded.profiles.current, "");
    assert!(decoded.profiles.entries.is_empty());
}
