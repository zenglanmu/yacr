#![allow(unused_imports, unused_macros)]
use super::*;

/// The Tool Palettes View Options preference is reported on `cad_settings` with
/// the documented default under its camelCase root key, and the same key/value
/// round-trips through `CadSession::apply_setting` as strict JSON text.
#[test]
pub(crate) fn session_tool_palettes_view_reports_the_default_and_round_trips() {
    let session = plain_session();
    let settings = session.settings();
    assert_eq!(
        settings.tool_palettes_view,
        ToolPalettesViewSettings::default()
    );
    assert_eq!(settings.tool_palettes_view.style, "iconWithText");
    assert_eq!(settings.tool_palettes_view.size, "medium");
    assert_eq!(settings.tool_palettes_view.apply_to, "currentPalette");
    assert_eq!(
        serde_json::to_value(&settings).expect("settings serialize")["toolPalettesView"],
        serde_json::json!({
            "style": "iconWithText",
            "size": "medium",
            "applyTo": "currentPalette",
        })
    );

    let value = r#"{"style":"iconOnly","size":"large","applyTo":"allPalettes"}"#;
    let settings = session
        .apply_setting(
            CadSettingKey::ToolPalettesView,
            CadSettingValue::Text(value.to_string()),
        )
        .expect("the closed-token payload is accepted");
    assert_eq!(settings.tool_palettes_view.style, "iconOnly");
    assert_eq!(settings.tool_palettes_view.size, "large");
    assert_eq!(settings.tool_palettes_view.apply_to, "allPalettes");
    assert_eq!(
        serde_json::to_value(&settings).expect("settings serialize")["toolPalettesView"],
        serde_json::json!({
            "style": "iconOnly",
            "size": "large",
            "applyTo": "allPalettes",
        })
    );
    assert_eq!(
        CadSettingKey::parse("toolPalettesView"),
        Some(CadSettingKey::ToolPalettesView)
    );
    // The wire parse forwards the text shape; the key table's own validation
    // refuses a malformed shape before admission.
    let (key, value) = parse_setting_request(
        "toolPalettesView",
        &serde_json::Value::String(value.to_string()),
    )
    .expect("the JSON-text payload parses");
    assert_eq!(key, CadSettingKey::ToolPalettesView);
    assert_eq!(
        value,
        CadSettingValue::Text(
            r#"{"style":"iconOnly","size":"large","applyTo":"allPalettes"}"#.to_string()
        )
    );
}

/// Malformed payloads are refused with the stable code and leave the reported
/// value untouched; a startup preference is honored as soon as the config loads.
#[test]
pub(crate) fn session_tool_palettes_view_refuses_bad_payloads_and_reads_startup_preference() {
    let session = plain_session();
    let before = session.settings().tool_palettes_view;
    for value in [
        "not json".to_string(),
        r#"{"style":"iconOnly","size":"large"}"#.to_string(),
        r#"{"style":"details","size":"medium","applyTo":"currentPalette"}"#.to_string(),
        r#"{"style":"list","size":"huge","applyTo":"allPalettes"}"#.to_string(),
        r#"{"style":"list","size":"medium","applyTo":"allPalettes","extra":1}"#.to_string(),
    ] {
        let error = session
            .apply_setting(
                CadSettingKey::ToolPalettesView,
                CadSettingValue::Text(value.clone()),
            )
            .unwrap_err();
        assert_eq!(error, SETTINGS_INVALID_VALUE, "{value}");
    }
    for value in [
        CadSettingValue::Bool(true),
        CadSettingValue::Number(1),
        CadSettingValue::Real(1.0),
    ] {
        let error = session
            .apply_setting(CadSettingKey::ToolPalettesView, value.clone())
            .unwrap_err();
        assert_eq!(error, SETTINGS_INVALID_VALUE, "{value:?}");
    }
    assert_eq!(session.settings().tool_palettes_view, before);
    assert_eq!(
        parse_setting_request(
            "toolPalettesView",
            &serde_json::Value::String("not json".to_string()),
        )
        .unwrap_err(),
        SETTINGS_INVALID_VALUE
    );

    let seeded = session_with_config(Rc::new(StaticConfig::preference(
        r#"{"toolPalettesView":{"style":"list","size":"small","applyTo":"allPalettes"}}"#,
    )));
    let settings = seeded.settings();
    assert_eq!(settings.tool_palettes_view.style, "list");
    assert_eq!(settings.tool_palettes_view.size, "small");
    assert_eq!(settings.tool_palettes_view.apply_to, "allPalettes");
}
