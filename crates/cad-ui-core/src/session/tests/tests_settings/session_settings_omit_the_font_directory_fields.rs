#![allow(unused_imports, unused_macros)]
use super::*;

/// The font-directory **path** fields are omitted, not `null`, when the carrier
/// has no local directory: the Options dialog reads an absent key as a disabled
/// row instead of "an empty path was chosen". The `fontsDirMissing` flag stays a
/// boolean (nothing saved is nothing missing).
#[test]
pub(crate) fn session_settings_omit_the_font_directory_fields_when_unknown() {
    let session = plain_session();
    let wire = serde_json::to_value(session.settings()).expect("settings serialize");
    assert!(
        wire.get("fontsDir").is_none(),
        "an unknown directory is omitted: {wire}"
    );
    assert!(
        wire.get("fontsDirOverride").is_none(),
        "a cleared choice is omitted: {wire}"
    );
    assert_eq!(
        wire["fontsDirMissing"],
        serde_json::json!(false),
        "nothing saved is nothing missing, and the flag is always a boolean"
    );
    assert_eq!(
        serde_json::to_value(session.settings()).expect("settings serialize")["wgpu_backend"],
        serde_json::json!("auto")
    );
}
#[test]
pub(crate) fn session_unknown_keys_are_outside_the_closed_table() {
    assert_eq!(CadSettingKey::parse("bogus"), None);
    assert_eq!(CadSettingKey::parse("view.overlays.grid"), None);
    for key in CadSettingKey::ALL {
        assert_eq!(CadSettingKey::parse(key.key()), Some(key));
    }
    assert_eq!(SETTINGS_UNKNOWN_KEY, "settings.unknown_key");
}
#[test]
pub(crate) fn session_backend_setting_reports_and_accepts_only_the_wire_tokens() {
    let session = plain_session();
    assert_eq!(session.settings().wgpu_backend, "auto");

    // The Options dialog reads `settings.wgpu_backend` and writes the identical
    // `wgpu_backend` key; both are the same closed token set the host persists.
    let settings = session
        .apply_setting(
            CadSettingKey::WgpuBackend,
            CadSettingValue::Text("vulkan".to_string()),
        )
        .expect("a wire token");
    assert_eq!(settings.wgpu_backend, "vulkan");
    assert_eq!(session.settings().wgpu_backend, "vulkan");

    let error = session
        .apply_setting(
            CadSettingKey::WgpuBackend,
            CadSettingValue::Text("gl".to_string()),
        )
        .unwrap_err();
    assert_eq!(error, SETTINGS_INVALID_VALUE);
    assert_eq!(
        session.settings().wgpu_backend,
        "vulkan",
        "a refused token never rewrites the reported value"
    );
    assert_eq!(
        CadSettingKey::parse("wgpu_backend"),
        Some(CadSettingKey::WgpuBackend)
    );
}
/// The canvas anti-aliasing choice is a plain preference: `4x` by default,
/// reported under the camelCase wire key, honouring the three schema tokens and
/// refusing everything else without rewriting the reported value.
#[test]
pub(crate) fn session_msaa_mode_round_trips_only_its_tokens() {
    let session = plain_session();
    assert_eq!(session.settings().msaa_mode, "4x");
    let wire = serde_json::to_value(session.settings()).expect("settings serialize");
    assert_eq!(
        wire["msaaMode"],
        serde_json::json!("4x"),
        "the default is reported under the camelCase wire key: {wire}"
    );

    for token in ["off", "2x", "4x"] {
        let settings = session
            .apply_setting(
                CadSettingKey::MsaaMode,
                CadSettingValue::Text(token.to_string()),
            )
            .expect("a schema token");
        assert_eq!(settings.msaa_mode, token);
        assert_eq!(
            serde_json::to_value(&settings).expect("settings serialize")["msaaMode"],
            serde_json::json!(token)
        );
    }

    // Outside the closed token set every shape is the stable refusal, and the
    // reported value is exactly the last accepted one.
    for value in [
        CadSettingValue::Text("8x".to_string()),
        CadSettingValue::Text("4".to_string()),
        CadSettingValue::Number(4),
        CadSettingValue::Bool(true),
    ] {
        let error = session
            .apply_setting(CadSettingKey::MsaaMode, value.clone())
            .unwrap_err();
        assert_eq!(error, SETTINGS_INVALID_VALUE, "{value:?}");
    }
    assert_eq!(session.settings().msaa_mode, "4x");

    // A persisted startup preference is visible as soon as the config loads.
    let seeded = session_with_config(Rc::new(StaticConfig::preference(
        r#"{"view":{"msaa":{"mode":"2x"}}}"#,
    )));
    assert_eq!(seeded.settings().msaa_mode, "2x");
}
/// The status projects the effective anti-aliasing token verbatim under the
/// camelCase `msaaMode` key; a session-less snapshot omits the key.
#[test]
pub(crate) fn session_status_projects_msaa_mode_verbatim_and_omits_without_session() {
    let session = plain_session();
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.msaa_mode.as_deref(), Some("4x"));
    let wire = serde_json::to_value(&status).expect("status serialize");
    assert_eq!(wire["msaaMode"], serde_json::json!("4x"));

    session
        .apply_setting(
            CadSettingKey::MsaaMode,
            CadSettingValue::Text("2x".to_string()),
        )
        .expect("a schema token");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.msaa_mode.as_deref(),
        Some("2x"),
        "the status reads the live settings token, never a default"
    );
    let wire = serde_json::to_value(&status).expect("status serialize");
    assert_eq!(wire["msaaMode"], serde_json::json!("2x"));

    let unsupported = crate::session::unsupported_status(None);
    assert_eq!(unsupported.msaa_mode, None);
    let wire = serde_json::to_value(&unsupported).expect("status serialize");
    assert!(
        wire.get("msaaMode").is_none(),
        "without a session the key is absent, never a guessed mode"
    );
}
/// The persisted `interaction.orbitPoleMode` policy is a plain token preference:
/// `clamp` by default, camelCased on the wire, live on the next orbit, and
/// honoured from a startup preference.
#[test]
pub(crate) fn session_orbit_pole_mode_round_trips_and_reads_the_startup_preference() {
    let session = plain_session();
    assert_eq!(session.settings().orbit_pole_mode, "clamp");
    let wire = serde_json::to_value(session.settings()).expect("settings serialize");
    assert_eq!(
        wire["orbitPoleMode"],
        serde_json::json!("clamp"),
        "the default is reported under the camelCase wire key: {wire}"
    );

    let settings = session
        .apply_setting(
            CadSettingKey::OrbitPoleMode,
            CadSettingValue::Text("free".to_string()),
        )
        .expect("a schema token");
    assert_eq!(settings.orbit_pole_mode, "free");
    assert_eq!(session.settings().orbit_pole_mode, "free");
    assert_eq!(
        session.core.orbit_pole_mode(),
        cad_app::OrbitPoleMode::Free,
        "the write is live for the next orbit"
    );
    assert_eq!(
        serde_json::to_value(&settings).expect("settings serialize")["orbitPoleMode"],
        serde_json::json!("free")
    );

    // Every non-token shape is the stable refusal and never rewrites the value.
    for value in [
        CadSettingValue::Text("nope".to_string()),
        CadSettingValue::Text("Clamp".to_string()),
        CadSettingValue::Text("".to_string()),
        CadSettingValue::Bool(true),
        CadSettingValue::Number(1),
    ] {
        let error = session
            .apply_setting(CadSettingKey::OrbitPoleMode, value.clone())
            .unwrap_err();
        assert_eq!(error, SETTINGS_INVALID_VALUE, "{value:?}");
    }
    assert_eq!(session.settings().orbit_pole_mode, "free");

    let seeded = session_with_config(Rc::new(StaticConfig::preference(
        r#"{"interaction":{"orbitPoleMode":"roll"}}"#,
    )));
    assert_eq!(seeded.settings().orbit_pole_mode, "roll");
}
/// The policy reaches the **real** camera through `CadSession::orbit`: from the
/// standard isometric 3D entry, a `-PI` pitch crosses the pole under `free` and
/// stops at it under `clamp`.
#[test]
pub(crate) fn session_orbit_pole_mode_reaches_the_camera() {
    let pi = std::f64::consts::PI;

    let free = plain_session();
    free.command("SWITCH2D3D").expect("SWITCH2D3D is admitted");
    let entry = viewport_camera(&free)
        .view_basis()
        .expect("a valid view basis")
        .forward;
    assert!(
        (entry.z + 0.5773502691896257).abs() < 1e-9,
        "the 3D entry is the standard isometric observation: {entry:?}"
    );
    free.apply_setting(
        CadSettingKey::OrbitPoleMode,
        CadSettingValue::Text("free".to_string()),
    )
    .expect("a pole token");
    free.orbit(0.0, -pi).expect("a 3D orbit is applied");
    let forward = viewport_camera(&free)
        .view_basis()
        .expect("a valid view basis")
        .forward;
    assert!(forward.z > 0.0, "free mode crosses the pole: {forward:?}");

    let clamp = plain_session();
    clamp.command("SWITCH2D3D").expect("SWITCH2D3D is admitted");
    clamp
        .apply_setting(
            CadSettingKey::OrbitPoleMode,
            CadSettingValue::Text("clamp".to_string()),
        )
        .expect("a pole token");
    clamp.orbit(0.0, -pi).expect("a 3D orbit is applied");
    let forward = viewport_camera(&clamp)
        .view_basis()
        .expect("a valid view basis")
        .forward;
    assert!(
        forward.z < -0.9,
        "clamp does not cross the pole: {forward:?}"
    );
}
