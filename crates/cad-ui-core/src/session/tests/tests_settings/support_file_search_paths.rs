#![allow(unused_imports, unused_macros)]
use super::*;

/// The Support File Search Path list is reported under the camelCase root wire
/// key with the documented empty default, round-trips as one ordered array and
/// is trimmed by the key table/host rather than by the wire parser.
#[test]
pub(crate) fn session_support_file_search_paths_defaults_and_round_trips() {
    let session = plain_session();
    assert_eq!(
        session.settings().support_file_search_paths,
        Vec::<String>::new(),
        "no product default folders are invented"
    );
    assert_eq!(
        serde_json::to_value(session.settings()).expect("settings serialize")
            ["supportFileSearchPaths"],
        serde_json::json!([])
    );

    let (key, value) = parse_setting_request(
        "supportFileSearchPaths",
        &serde_json::json!([" /opt/a ", "/opt/b"]),
    )
    .expect("a string array parses as a whole list");
    assert_eq!(key, CadSettingKey::SupportFileSearchPaths);
    assert_eq!(
        value,
        CadSettingValue::TextList(vec![" /opt/a ".to_string(), "/opt/b".to_string()]),
        "the parser forwards the strings; the host trims and validates them"
    );
    let settings = session
        .apply_setting(key, value)
        .expect("the whole list is accepted");
    assert_eq!(
        settings.support_file_search_paths,
        vec!["/opt/a".to_string(), "/opt/b".to_string()]
    );
    assert_eq!(
        serde_json::to_value(&settings).expect("settings serialize")["supportFileSearchPaths"],
        serde_json::json!(["/opt/a", "/opt/b"])
    );
    // Order is significant: the reversed list is a distinct stored value.
    let reversed = session
        .apply_setting(
            CadSettingKey::SupportFileSearchPaths,
            CadSettingValue::TextList(vec!["/opt/b".to_string(), "/opt/a".to_string()]),
        )
        .expect("the reordered list is accepted");
    assert_eq!(
        reversed.support_file_search_paths,
        vec!["/opt/b".to_string(), "/opt/a".to_string()]
    );
}

/// Bad array shapes, bad entries and wrong scalar shapes are refused with the
/// stable code and leave the reported list untouched; an older host that omits
/// the additive field deserializes to the empty list; a startup preference is
/// honored as soon as the config loads.
#[test]
pub(crate) fn session_support_file_search_paths_refuses_bad_values_and_reads_preference() {
    let session = plain_session();
    for value in [
        serde_json::json!("support"),
        serde_json::json!({"path": "/opt/a"}),
        serde_json::json!(null),
        serde_json::json!([1]),
        serde_json::json!(["/ok", null]),
        serde_json::json!([""]),
        serde_json::json!(["   "]),
        serde_json::json!(["/bad\nline"]),
        serde_json::json!(["/bad\u{7f}del"]),
    ] {
        assert_eq!(
            parse_setting_request("supportFileSearchPaths", &value).unwrap_err(),
            SETTINGS_INVALID_VALUE,
            "{value} must be refused before admission"
        );
    }
    for value in [
        CadSettingValue::Bool(true),
        CadSettingValue::Text("/opt/a".to_string()),
        CadSettingValue::Number(1),
        CadSettingValue::Real(1.0),
    ] {
        let error = session
            .apply_setting(CadSettingKey::SupportFileSearchPaths, value.clone())
            .unwrap_err();
        assert_eq!(error, SETTINGS_INVALID_VALUE, "{value:?}");
    }
    assert_eq!(
        session.settings().support_file_search_paths,
        Vec::<String>::new()
    );

    // An older host snapshot without the additive field still parses: the
    // missing list is the empty default, never an error or a fake path.
    let mut old = serde_json::to_value(session.settings()).expect("settings serialize");
    old.as_object_mut()
        .expect("object")
        .remove("supportFileSearchPaths");
    let decoded: CadSettings = serde_json::from_value(old).expect("an old host snapshot parses");
    assert_eq!(decoded.support_file_search_paths, Vec::<String>::new());

    // A durable preference with surrounding whitespace is trimmed on load.
    let seeded = session_with_config(Rc::new(StaticConfig::preference(
        r#"{"supportFileSearchPaths":[" /opt/a ","/opt/b"]}"#,
    )));
    assert_eq!(
        seeded.settings().support_file_search_paths,
        vec!["/opt/a".to_string(), "/opt/b".to_string()]
    );
}
