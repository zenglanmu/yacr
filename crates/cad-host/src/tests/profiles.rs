//! The user profiles preference (root `profiles` leaf): default single
//! profile, strict parsing/rejection, whitelist/exclusion partition, action
//! semantics (`setCurrent`/`add`/`rename`/`delete`/`reset`), persistence,
//! rollback and honest partial application.
//!
//! Every test here is a synthetic contract on `HostCore`; none of them claims a
//! UI or platform run.

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;
use crate::profiles::{DEFAULT_PROFILE_NAME, PROFILE_EXCLUDED_SETTING_KEYS, PROFILE_SETTING_KEYS};

struct RefusingPreferenceStore;

impl ConfigStore for RefusingPreferenceStore {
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

/// A preference store that loads a fixed document and can refuse writes after
/// a caller-controlled number of successful persists (to exercise the failed
/// apply path midway through a profile switch).
struct SwitchFailStore {
    preference: Option<String>,
    persisted: RefCell<Vec<String>>,
    remaining_ok: Cell<Option<usize>>,
}

impl ConfigStore for SwitchFailStore {
    fn load_config(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn load_preference(&self) -> ConfigLoad {
        match &self.preference {
            Some(text) => ConfigLoad::Text {
                path: "preference.json".to_string(),
                text: text.clone(),
            },
            None => ConfigLoad::Absent,
        }
    }
    fn persist_preference(&self, text: &str) -> CadResult<()> {
        if let Some(remaining) = self.remaining_ok.get() {
            if remaining == 0 {
                return Err(CadError::InvalidInput(
                    "preference store is read-only".into(),
                ));
            }
            self.remaining_ok.set(Some(remaining - 1));
        }
        self.persisted.borrow_mut().push(text.to_string());
        Ok(())
    }
}

fn action(core: &HostCore, value: serde_json::Value) -> CadResult<()> {
    core.apply_setting(
        CadSettingKey::Profiles,
        CadSettingValue::Text(value.to_string()),
    )
}

fn profile_entries(value: &serde_json::Value) -> &Vec<serde_json::Value> {
    value["profiles"]["entries"]
        .as_array()
        .expect("profiles.entries is an array")
}

fn entry<'a>(value: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
    profile_entries(value)
        .iter()
        .find(|entry| entry["name"] == name)
        .unwrap_or_else(|| panic!("profile {name} is stored"))
}

#[test]
fn profiles_default_to_one_unnamed_profile_and_the_closed_key_table_has_sixty_one_keys() {
    let core = core();
    let settings = core.settings();
    assert_eq!(DEFAULT_PROFILE_NAME, "<<Unnamed Profile>>");
    assert_eq!(settings.profiles.current, DEFAULT_PROFILE_NAME);
    assert_eq!(settings.profiles.entries.len(), 1);
    assert_eq!(settings.profiles.entries[0].name, DEFAULT_PROFILE_NAME);
    assert_eq!(settings.profiles.entries[0].description, "");
    // The wire view broadcasts names/descriptions only, never settings values.
    let view = serde_json::to_value(&settings.profiles).expect("the view serializes");
    assert_eq!(view["current"], DEFAULT_PROFILE_NAME);
    assert_eq!(
        view["entries"][0],
        serde_json::json!({ "name": DEFAULT_PROFILE_NAME, "description": "" })
    );
    assert!(view["entries"][0].get("settings").is_none());

    // `CadSettingKey::Profiles` is one closed key with wire key `profiles`.
    assert_eq!(
        CadSettingKey::ALL.len(),
        61,
        "one writable key per contract"
    );
    let key = CadSettingKey::Profiles;
    assert_eq!(
        CadSettingKey::ALL
            .into_iter()
            .filter(|candidate| *candidate == key)
            .count(),
        1,
        "the key is declared exactly once"
    );
    assert_eq!(key.key(), "profiles");
    assert_eq!(CadSettingKey::parse("profiles"), Some(key));
    assert_eq!(CadSettingKey::parse("profiles.Profiles"), None);
}

#[test]
fn the_profile_whitelist_and_exclusion_table_partition_the_closed_key_table() {
    let mut seen = std::collections::BTreeSet::new();
    for key in PROFILE_SETTING_KEYS
        .into_iter()
        .chain(PROFILE_EXCLUDED_SETTING_KEYS)
    {
        assert!(seen.insert(key.key()), "{key:?} appears twice");
    }
    assert_eq!(seen.len(), CadSettingKey::ALL.len());
    for key in CadSettingKey::ALL {
        assert!(
            seen.contains(key.key()),
            "{key:?} is neither included nor excluded"
        );
    }
    for excluded in [
        CadSettingKey::Grid,
        CadSettingKey::GridSnapEnabled,
        CadSettingKey::OrthoEnabled,
        CadSettingKey::SnapSpacing,
        CadSettingKey::DrawingUnit,
        CadSettingKey::DisplayUnit,
        CadSettingKey::UnitPrecision,
        CadSettingKey::RecoveryInterval,
        CadSettingKey::FontsDir,
        CadSettingKey::WgpuBackend,
        CadSettingKey::GpuBudgetPercent,
        CadSettingKey::GpuStorageDisabled,
        CadSettingKey::MsaaMode,
        CadSettingKey::ImportMaxMeshEdges,
        CadSettingKey::SupportFileSearchPaths,
        CadSettingKey::Profiles,
        CadSettingKey::RefPathType,
    ] {
        assert!(PROFILE_EXCLUDED_SETTING_KEYS.contains(&excluded));
        assert!(!PROFILE_SETTING_KEYS.contains(&excluded));
    }

    // Default and captured snapshots cover exactly the whitelist keys.
    let defaults = crate::profiles::default_profile_settings();
    let core = core();
    let captured = core.capture_profile_settings();
    for snapshot in [&defaults, &captured] {
        assert_eq!(snapshot.len(), PROFILE_SETTING_KEYS.len());
        for key in PROFILE_SETTING_KEYS {
            let value = snapshot
                .get(key.key())
                .unwrap_or_else(|| panic!("{} is captured/defaulted", key.key()));
            crate::profiles::setting_value_from_json(key, value).unwrap_or_else(|code| {
                panic!("{} default/captured value validates: {code}", key.key())
            });
        }
    }
    for key in PROFILE_EXCLUDED_SETTING_KEYS {
        assert!(
            !captured.contains_key(key.key()),
            "{} is excluded",
            key.key()
        );
        assert!(
            !defaults.contains_key(key.key()),
            "{} is excluded",
            key.key()
        );
    }
    // Factory defaults match the live defaults of a fresh host.
    assert_eq!(captured, defaults);
}

#[test]
fn profiles_from_preference_is_strict_and_refuses_untrusted_leaves() {
    assert!(crate::profiles::profiles_from_preference("not json")
        .expect("bad JSON is treated as absent")
        .is_none());
    assert!(crate::profiles::profiles_from_preference("{}")
        .expect("absent key")
        .is_none());

    let valid = serde_json::json!({
        "current": "A",
        "entries": [
            { "name": "A", "description": "main", "settings": { "theme": "dark" } },
            { "name": "B", "description": "", "settings": {} }
        ]
    });
    let parsed =
        crate::profiles::ProfilesPreference::parse_stored_value(&valid).expect("valid leaf");
    assert_eq!(parsed.current, "A");
    assert_eq!(parsed.entries.len(), 2);
    assert_eq!(
        parsed.entries[0].settings["theme"],
        serde_json::json!("dark")
    );

    let cases: [(serde_json::Value, &str); 9] = [
        (
            serde_json::json!({
                "current": "A",
                "entries": [
                    { "name": "A", "description": "", "settings": {} },
                    { "name": "a", "description": "", "settings": {} }
                ]
            }),
            "profiles.duplicate_name",
        ),
        (
            serde_json::json!({
                "current": "Missing",
                "entries": [{ "name": "A", "description": "", "settings": {} }]
            }),
            "profiles.unknown_current",
        ),
        (
            serde_json::json!({
                "current": "A",
                "entries": [{ "name": "A", "description": "", "settings": {}, "extra": 1 }]
            }),
            "profiles.invalid_settings",
        ),
        (
            serde_json::json!({
                "current": "A",
                "extra": true,
                "entries": [{ "name": "A", "description": "", "settings": {} }]
            }),
            "profiles.invalid_settings",
        ),
        (
            serde_json::json!({
                "current": "A",
                "entries": [{ "name": "A", "description": "", "settings": { "grid": true } }]
            }),
            "profiles.invalid_settings",
        ),
        (
            serde_json::json!({
                "current": "A",
                "entries": [{ "name": "A", "description": "", "settings": { "bogus": true } }]
            }),
            "profiles.invalid_settings",
        ),
        (
            serde_json::json!({
                "current": "A",
                "entries": [{ "name": "A", "description": "", "settings": { "theme": true } }]
            }),
            "profiles.invalid_settings",
        ),
        (
            serde_json::json!({
                "current": "A",
                "entries": [{ "name": "A", "description": "", "settings": { "profiles": {} } }]
            }),
            "profiles.invalid_settings",
        ),
        (
            serde_json::json!({
                "current": "A",
                "entries": "not an array"
            }),
            "profiles.invalid_settings",
        ),
    ];
    for (value, expected) in &cases {
        assert_eq!(
            crate::profiles::ProfilesPreference::parse_stored_value(value).unwrap_err(),
            *expected,
            "{value}"
        );
    }
    // An empty name is a name error (not a generic shape error).
    assert_eq!(
        crate::profiles::ProfilesPreference::parse_stored_value(&serde_json::json!({
            "current": "",
            "entries": [{ "name": "", "description": "", "settings": {} }]
        }))
        .unwrap_err(),
        "profiles.name_invalid"
    );
    // A name with surrounding whitespace or a control character is invalid.
    for bad_name in ["A ", " A", "A\nB"] {
        let value = serde_json::json!({
            "current": bad_name,
            "entries": [{ "name": bad_name, "description": "", "settings": {} }]
        });
        assert_eq!(
            crate::profiles::ProfilesPreference::parse_stored_value(&value).unwrap_err(),
            "profiles.name_invalid",
            "{bad_name:?}"
        );
    }
    // Overlong name and description.
    let long_name = "n".repeat(65);
    assert_eq!(
        crate::profiles::ProfilesPreference::parse_stored_value(&serde_json::json!({
            "current": long_name,
            "entries": [{ "name": long_name, "description": "", "settings": {} }]
        }))
        .unwrap_err(),
        "profiles.name_invalid"
    );
    let long_description = "d".repeat(257);
    assert_eq!(
        crate::profiles::ProfilesPreference::parse_stored_value(&serde_json::json!({
            "current": "A",
            "entries": [{ "name": "A", "description": long_description, "settings": {} }]
        }))
        .unwrap_err(),
        "profiles.description_invalid"
    );
    // More than 32 entries is refused.
    let entries: Vec<serde_json::Value> = (0..33)
        .map(|index| {
            serde_json::json!({
                "name": format!("P{index}"),
                "description": "",
                "settings": {}
            })
        })
        .collect();
    assert_eq!(
        crate::profiles::ProfilesPreference::parse_stored_value(&serde_json::json!({
            "current": "P0",
            "entries": entries
        }))
        .unwrap_err(),
        "profiles.invalid_settings"
    );
}

#[test]
fn profiles_actions_are_strict_and_export_import_are_refused() {
    let action_text = |value: serde_json::Value| {
        CadSettingKey::Profiles.validate(&CadSettingValue::Text(value.to_string()))
    };
    for value in [
        serde_json::json!({ "action": "export", "name": "A" }),
        serde_json::json!({ "action": "import", "name": "A" }),
        serde_json::json!({ "action": "bogus", "name": "A" }),
        serde_json::json!({ "action": "add", "name": "A", "description": "", "extra": 1 }),
        serde_json::json!({ "action": "add", "name": "A" }),
        serde_json::json!({ "action": "setCurrent" }),
        serde_json::json!({ "action": "rename", "name": "A", "newName": "B" }),
        serde_json::json!({ "action": "reset", "name": 7 }),
    ] {
        assert_eq!(
            action_text(value.clone()).unwrap_err(),
            "profiles.invalid_action",
            "{value}"
        );
    }
    assert_eq!(
        action_text(serde_json::json!({ "action": "add", "name": "", "description": "" }))
            .unwrap_err(),
        "profiles.name_invalid"
    );
    assert_eq!(
        action_text(serde_json::json!({
            "action": "add",
            "name": "n".repeat(65),
            "description": ""
        }))
        .unwrap_err(),
        "profiles.name_invalid"
    );
    assert_eq!(
        action_text(serde_json::json!({
            "action": "rename",
            "name": "A",
            "newName": "B\n",
            "description": ""
        }))
        .unwrap_err(),
        "profiles.name_invalid"
    );
    assert_eq!(
        action_text(serde_json::json!({
            "action": "add",
            "name": "A",
            "description": "d".repeat(257)
        }))
        .unwrap_err(),
        "profiles.description_invalid"
    );
    // Non-text values are the generic invalid value, not an action error.
    for value in [
        CadSettingValue::Bool(true),
        CadSettingValue::Number(1),
        CadSettingValue::Real(1.0),
        CadSettingValue::TextList(vec!["a".to_string()]),
    ] {
        assert_eq!(
            CadSettingKey::Profiles.validate(&value).unwrap_err(),
            SETTINGS_INVALID_VALUE
        );
    }
}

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
