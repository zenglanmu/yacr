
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
