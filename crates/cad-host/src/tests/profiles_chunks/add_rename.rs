
#[test]
fn add_rename_delete_set_current_and_reset_round_trip_and_persist() {
    let (core, config) = settings_core();
    // Change two whitelist settings, then capture them into a new profile.
    core.apply_setting(
        CadSettingKey::Theme,
        CadSettingValue::Text("light".to_string()),
    )
    .unwrap();
    core.apply_setting(CadSettingKey::CrosshairSize, CadSettingValue::Number(30))
        .unwrap();
    action(
        &core,
        serde_json::json!({ "action": "add", "name": "Day", "description": "light look" }),
    )
    .unwrap();
    let settings = core.settings();
    assert_eq!(settings.profiles.current, DEFAULT_PROFILE_NAME);
    assert_eq!(settings.profiles.entries.len(), 2);
    assert_eq!(settings.profiles.entries[1].name, "Day");
    assert_eq!(settings.profiles.entries[1].description, "light look");

    let stored: serde_json::Value =
        serde_json::from_str(&persisted(&config).expect("add persists")).unwrap();
    let day = entry(&stored, "Day");
    assert_eq!(day["settings"]["theme"], "light");
    assert_eq!(day["settings"]["crosshairSize"], 30);
    assert!(
        day["settings"].get("grid").is_none(),
        "drawing-scoped keys excluded"
    );
    assert!(
        day["settings"].get("profiles").is_none(),
        "profiles never nests"
    );
    assert_eq!(stored["profiles"]["current"], DEFAULT_PROFILE_NAME);

    // An unrelated write keeps the stored profiles leaf.
    core.apply_setting(CadSettingKey::Grid, CadSettingValue::Bool(true))
        .unwrap();
    let stored: serde_json::Value =
        serde_json::from_str(&persisted(&config).expect("grid write persists")).unwrap();
    assert_eq!(stored["profiles"]["current"], DEFAULT_PROFILE_NAME);
    assert_eq!(entry(&stored, "Day")["settings"]["theme"], "light");

    // The default profile is already current: switching to it is a no-op.
    action(
        &core,
        serde_json::json!({ "action": "setCurrent", "name": DEFAULT_PROFILE_NAME }),
    )
    .unwrap();
    assert_eq!(core.settings().profiles.current, DEFAULT_PROFILE_NAME);
    assert_eq!(core.settings().theme, "light");
    assert_eq!(core.settings().crosshair_percent, 30);

    // Switch to "Day" (lookup is case-insensitive, current stores the canonical
    // name): the captured light/30 settings apply.
    action(
        &core,
        serde_json::json!({ "action": "setCurrent", "name": "day" }),
    )
    .unwrap();
    assert_eq!(core.settings().profiles.current, "Day");
    assert_eq!(core.settings().theme, "light");
    assert_eq!(core.settings().crosshair_percent, 30);

    // Switch back to the default profile: its factory-default snapshot applies.
    action(
        &core,
        serde_json::json!({ "action": "setCurrent", "name": DEFAULT_PROFILE_NAME }),
    )
    .unwrap();
    assert_eq!(core.settings().profiles.current, DEFAULT_PROFILE_NAME);
    assert_eq!(core.settings().theme, "dark");
    assert_eq!(core.settings().crosshair_percent, 5);

    // Return to "Day" for the remaining rename/delete/reset checks.
    action(
        &core,
        serde_json::json!({ "action": "setCurrent", "name": "day" }),
    )
    .unwrap();
    assert_eq!(core.settings().profiles.current, "Day");

    // Switching to the current profile is a no-op success.
    action(
        &core,
        serde_json::json!({ "action": "setCurrent", "name": "Day" }),
    )
    .unwrap();
    assert_eq!(core.settings().profiles.current, "Day");

    // A case-insensitive duplicate name is refused.
    let error = action(
        &core,
        serde_json::json!({ "action": "add", "name": "DAY", "description": "" }),
    )
    .unwrap_err();
    assert!(matches!(&error, CadError::InvalidInput(code) if code == "profiles.duplicate_name"));
    assert_eq!(core.settings().profiles.entries.len(), 2);

    // Rename a non-current profile, then the current one (current follows).
    action(
        &core,
        serde_json::json!({
            "action": "rename",
            "name": DEFAULT_PROFILE_NAME,
            "newName": "Default",
            "description": "factory"
        }),
    )
    .unwrap();
    action(
        &core,
        serde_json::json!({
            "action": "rename",
            "name": "Day",
            "newName": "Night",
            "description": "new desc"
        }),
    )
    .unwrap();
    assert_eq!(core.settings().profiles.current, "Night");
    assert!(core
        .settings()
        .profiles
        .entries
        .iter()
        .any(|entry| entry.name == "Night" && entry.description == "new desc"));
    assert!(core
        .settings()
        .profiles
        .entries
        .iter()
        .any(|entry| entry.name == "Default" && entry.description == "factory"));

    // Deleting the current profile or an unknown name is refused.
    let error = action(
        &core,
        serde_json::json!({ "action": "delete", "name": "Night" }),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(code) if code == "profiles.cannot_delete_current")
    );
    let error = action(
        &core,
        serde_json::json!({ "action": "delete", "name": "Missing" }),
    )
    .unwrap_err();
    assert!(matches!(&error, CadError::InvalidInput(code) if code == "profiles.not_found"));

    // Deleting a non-current profile succeeds.
    action(
        &core,
        serde_json::json!({ "action": "delete", "name": "Default" }),
    )
    .unwrap();
    assert_eq!(core.settings().profiles.entries.len(), 1);

    // Deleting the last (also current) profile is refused as last_profile.
    let error = action(
        &core,
        serde_json::json!({ "action": "delete", "name": "Night" }),
    )
    .unwrap_err();
    assert!(matches!(&error, CadError::InvalidInput(code) if code == "profiles.last_profile"));

    // Reset the current profile: live and stored settings return to defaults.
    action(
        &core,
        serde_json::json!({ "action": "reset", "name": "Night" }),
    )
    .unwrap();
    assert_eq!(core.settings().theme, "dark");
    assert_eq!(core.settings().crosshair_percent, 5);
    let stored_text = persisted(&config).expect("reset persists");
    let stored: serde_json::Value = serde_json::from_str(&stored_text).unwrap();
    assert_eq!(stored["profiles"]["current"], "Night");
    assert_eq!(entry(&stored, "Night")["settings"]["theme"], "dark");
    assert_eq!(entry(&stored, "Night")["settings"]["crosshairSize"], 5);

    // Reloading the persisted document returns the same view and current.
    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&stored_text)));
    reloaded.load_startup();
    assert_eq!(reloaded.settings().profiles, core.settings().profiles);
}

#[test]
fn reset_of_a_non_current_profile_updates_only_the_stored_snapshot() {
    let (core, config) = settings_core();
    core.apply_setting(
        CadSettingKey::Theme,
        CadSettingValue::Text("light".to_string()),
    )
    .unwrap();
    action(
        &core,
        serde_json::json!({ "action": "add", "name": "Light", "description": "" }),
    )
    .unwrap();
    core.apply_setting(
        CadSettingKey::Theme,
        CadSettingValue::Text("dark".to_string()),
    )
    .unwrap();
    action(
        &core,
        serde_json::json!({ "action": "add", "name": "Dark", "description": "" }),
    )
    .unwrap();

    // Reset the non-current "Light": live stays dark, stored entry becomes the
    // factory-default snapshot.
    action(
        &core,
        serde_json::json!({ "action": "reset", "name": "Light" }),
    )
    .unwrap();
    assert_eq!(core.settings().theme, "dark");
    let stored: serde_json::Value =
        serde_json::from_str(&persisted(&config).expect("reset persists")).unwrap();
    assert_eq!(entry(&stored, "Light")["settings"]["theme"], "dark");

    // Switching to the reset profile now applies the default (dark) snapshot.
    core.apply_setting(
        CadSettingKey::Theme,
        CadSettingValue::Text("light".to_string()),
    )
    .unwrap();
    action(
        &core,
        serde_json::json!({ "action": "setCurrent", "name": "Light" }),
    )
    .unwrap();
    assert_eq!(core.settings().profiles.current, "Light");
    assert_eq!(core.settings().theme, "dark");
}

#[test]
fn a_failed_profile_write_rolls_the_in_memory_leaf_back_and_reports_not_persisted() {
    let config = Rc::new(RefusingPreferenceStore);
    let core = core_with_config(config);
    let before = core.settings().profiles;
    let error = action(
        &core,
        serde_json::json!({ "action": "add", "name": "X", "description": "" }),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::Unsupported(reason) if reason.starts_with(SETTINGS_NOT_PERSISTED)),
        "{error:?}"
    );
    assert_eq!(core.settings().profiles, before, "the leaf is rolled back");
}

#[test]
fn a_midway_apply_failure_keeps_applied_keys_and_does_not_switch_current() {
    // 1. Build a persisted document with a "Big" profile whose acisVersion and
    //    apertureSize differ from the default snapshot.
    let (seed, seed_config) = settings_core();
    seed.apply_setting(
        CadSettingKey::AcisVersion,
        CadSettingValue::Text("21.0".to_string()),
    )
    .unwrap();
    seed.apply_setting(CadSettingKey::ApertureSize, CadSettingValue::Number(20))
        .unwrap();
    action(
        &seed,
        serde_json::json!({ "action": "add", "name": "Big", "description": "" }),
    )
    .unwrap();
    let text = persisted(&seed_config).expect("seed persists");

    // 2. Load it in a store whose writes can be limited.
    let store = Rc::new(SwitchFailStore {
        preference: Some(text),
        persisted: RefCell::new(Vec::new()),
        remaining_ok: Cell::new(None),
    });
    let core = core_with_config(store.clone());
    core.load_startup();
    // Revert the live values to factory defaults so switching to "Big" really
    // applies at least one key before the failure.
    core.apply_setting(
        CadSettingKey::AcisVersion,
        CadSettingValue::Text("7.0".to_string()),
    )
    .unwrap();
    core.apply_setting(CadSettingKey::ApertureSize, CadSettingValue::Number(12))
        .unwrap();
    assert_eq!(core.settings().acis_version, "7.0");
    assert_eq!(core.settings().aperture_size, 12);
    let current_before = core.settings().profiles.current.clone();
    assert_eq!(current_before, DEFAULT_PROFILE_NAME);

    // Allow exactly one persist: `acisVersion` applies, `apertureSize` fails.
    store.remaining_ok.set(Some(1));
    let error = action(
        &core,
        serde_json::json!({ "action": "setCurrent", "name": "Big" }),
    )
    .unwrap_err();
    let message = match &error {
        CadError::InvalidInput(reason) => reason.clone(),
        other => error_text(other),
    };
    assert!(
        message.starts_with("profiles.apply_failed: apertureSize"),
        "the failure names the failed key: {message}"
    );
    // Already-applied key stays real; the failed key is rolled back by its own
    // write path; current is not switched.
    assert_eq!(core.settings().acis_version, "21.0");
    assert_eq!(core.settings().aperture_size, 12);
    assert_eq!(core.settings().profiles.current, DEFAULT_PROFILE_NAME);
}

#[test]
fn startup_falls_back_to_the_default_single_profile_and_diagnoses_a_rejected_leaf() {
    let config = Rc::new(SettingsConfig::with_preference(
        r#"{"profiles":{"current":"A","entries":[{"name":"A","description":"","settings":{"grid":true}}]}}"#,
    ));
    let core = core_with_settings(config);
    let diagnostics = core.load_startup();
    assert!(
        diagnostics
            .iter()
            .any(|line| line.contains("rejected profiles")),
        "{diagnostics:?}"
    );
    let settings = core.settings();
    assert_eq!(settings.profiles.current, DEFAULT_PROFILE_NAME);
    assert_eq!(settings.profiles.entries.len(), 1);
    assert_eq!(settings.profiles.entries[0].name, DEFAULT_PROFILE_NAME);

    // A preference without the leaf uses the default without a diagnostic.
    let config = Rc::new(SettingsConfig::with_preference(r#"{"theme":"dark"}"#));
    let core = core_with_settings(config);
    let diagnostics = core.load_startup();
    assert!(!diagnostics.iter().any(|line| line.contains("profiles")));
    assert_eq!(core.settings().profiles.current, DEFAULT_PROFILE_NAME);
    assert_eq!(core.settings().profiles.entries.len(), 1);
}

#[test]
fn without_root_preferences_strips_the_profiles_leaf() {
    let text = r#"{"profiles":{"current":"A","entries":[]},"grid":true}"#;
    let stripped = crate::settings_root::without_root_preferences(text);
    let document: serde_json::Value = serde_json::from_str(&stripped).expect("stripped JSON");
    assert!(document.get("profiles").is_none());
    assert_eq!(document["grid"], true);
}
