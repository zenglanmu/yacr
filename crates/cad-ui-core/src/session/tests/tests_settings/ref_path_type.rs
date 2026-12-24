#![allow(unused_imports, unused_macros)]
use super::*;

/// The xref path-type default is reported on `cad_settings` under its root
/// camelCase key, defaults to `relative`, and round-trips through the closed
/// key table and `cad_set_setting`'s wire parse.
#[test]
pub(crate) fn session_ref_path_type_reports_the_default_and_round_trips() {
    let session = plain_session();
    let settings = session.settings();
    assert_eq!(settings.ref_path_type, "relative");
    let wire = serde_json::to_value(&settings).expect("settings serialize");
    assert_eq!(wire["refPathType"], serde_json::json!("relative"));

    assert_eq!(
        CadSettingKey::parse("refPathType"),
        Some(CadSettingKey::RefPathType)
    );
    let (key, value) = parse_setting_request(
        "refPathType",
        &serde_json::Value::String("none".to_string()),
    )
    .expect("the text request parses");
    assert_eq!(key, CadSettingKey::RefPathType);
    assert_eq!(value, CadSettingValue::Text("none".to_string()));

    let settings = session
        .apply_setting(
            CadSettingKey::RefPathType,
            CadSettingValue::Text("full".to_string()),
        )
        .expect("a closed token is accepted");
    assert_eq!(settings.ref_path_type, "full");
    assert_eq!(
        serde_json::to_value(&settings).expect("settings serialize")["refPathType"],
        serde_json::json!("full")
    );
    assert_eq!(session.core.ref_path_type(), cad_db::XrefPathType::Full);
    let status_wire =
        serde_json::to_value(&session.snapshot(None, None, 0)).expect("status serializes");
    assert_eq!(
        status_wire["uiConfig"]["refPathType"],
        serde_json::json!("full")
    );
}

/// Malformed payloads are refused with the stable code and leave the reported
/// value untouched; a startup preference is honored as soon as the config loads.
#[test]
pub(crate) fn session_ref_path_type_refuses_bad_values_and_reads_startup_preference() {
    let session = plain_session();
    for value in [
        CadSettingValue::Text("bogus".to_string()),
        CadSettingValue::Text(String::new()),
        CadSettingValue::Bool(true),
        CadSettingValue::Number(1),
        CadSettingValue::Real(1.0),
        CadSettingValue::TextList(vec!["full".to_string()]),
    ] {
        let error = session
            .apply_setting(CadSettingKey::RefPathType, value.clone())
            .unwrap_err();
        assert_eq!(error, SETTINGS_INVALID_VALUE, "{value:?}");
    }
    assert_eq!(session.settings().ref_path_type, "relative");
    for bad in [
        serde_json::Value::String("bogus".to_string()),
        serde_json::Value::String(String::new()),
        serde_json::Value::Bool(true),
        serde_json::Value::Number(1.into()),
    ] {
        let error = parse_setting_request("refPathType", &bad).unwrap_err();
        assert_eq!(error, SETTINGS_INVALID_VALUE, "{bad}");
    }

    let seeded = session_with_config(Rc::new(StaticConfig::preference(
        r#"{"refPathType":"none"}"#,
    )));
    let settings = seeded.settings();
    assert_eq!(settings.ref_path_type, "none");
    let status_wire =
        serde_json::to_value(&seeded.snapshot(None, None, 0)).expect("status serializes");
    assert_eq!(
        status_wire["uiConfig"]["refPathType"],
        serde_json::json!("none")
    );

    // An older host that omits the additive field decodes to the documented
    // `relative` default instead of failing or reporting an empty token.
    let mut old = serde_json::to_value(plain_session().settings()).expect("settings serialize");
    old.as_object_mut().expect("object").remove("refPathType");
    let decoded: CadSettings = serde_json::from_value(old).expect("an old host snapshot parses");
    assert_eq!(decoded.ref_path_type, "relative");
}

/// Export default versions are reported on `cad_settings` under the same
/// camelCase keys the Options writes use, and an older host that omits the
/// additive fields decodes to the documented defaults.
#[test]
pub(crate) fn session_export_version_settings_report_and_default() {
    let session = plain_session();
    let settings = session.settings();
    let wire = serde_json::to_value(&settings).expect("settings serialize");
    assert_eq!(wire["plotFormat"], serde_json::json!("svg"));
    assert_eq!(wire["dxfVersion"], serde_json::json!("2010"));
    assert_eq!(wire["acisVersion"], serde_json::json!("7.0"));

    let mut old = wire.clone();
    let object = old.as_object_mut().expect("object");
    object.remove("dxfVersion");
    object.remove("acisVersion");
    let decoded: CadSettings = serde_json::from_value(old).expect("old host JSON decodes");
    assert_eq!(decoded.dxf_version, "2010");
    assert_eq!(decoded.acis_version, "7.0");
}
