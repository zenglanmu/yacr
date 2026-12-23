//! User profiles preference (root `profiles` leaf).
//!
//! A profile is a **restricted snapshot of user preferences**: only keys from
//! [`PROFILE_SETTING_KEYS`] are captured, applied and persisted. Drawing-scoped,
//! machine/GPU and path settings are deliberately excluded
//! ([`PROFILE_EXCLUDED_SETTING_KEYS`]), and the `profiles` leaf itself is never
//! part of a snapshot, so switching profiles can never rewrite a drawing header
//! or restart a renderer.
//!
//! # Trust rule
//!
//! The persisted leaf is parsed strictly: unknown fields, unknown setting keys,
//! wrong value shapes, invalid/duplicate names and a current name that does not
//! name an entry reject the **whole** leaf. Startup falls back to the default
//! single profile (`<<Unnamed Profile>>` with the factory-default snapshot),
//! records a diagnostic and never partially salvages the leaf.
//!
//! # Actions
//!
//! Writes arrive through the closed settings table as
//! [`CadSettingKey::Profiles`] with one JSON-text action:
//! `setCurrent`, `add`, `rename`, `delete` or `reset`. Export/Import are not
//! implemented and are refused as `profiles.invalid_action`; the UI keeps those
//! buttons disabled. Every action is all-or-nothing for the preference leaf
//! (the in-memory leaf is restored when the write fails). Applying a profile to
//! live settings goes through the same [`HostCore::apply_setting`] path as an
//! individual Options write: when a key fails midway, the already-applied keys
//! stay real (honest partial application) and `current` is **not** switched;
//! the error names the failed key.

use super::*;

use std::collections::{BTreeMap, HashSet};

use crate::settings::{preference_persist_refusal, CadSettingKey, CadSettingValue};

/// The name of the default profile (also the fallback when no leaf is stored).
pub const DEFAULT_PROFILE_NAME: &str = "<<Unnamed Profile>>";
/// The root-level durable preference key holding the profiles object.
pub const PROFILES_PREFERENCE_KEY: &str = "profiles";
/// The maximum number of stored profiles.
pub const PROFILES_MAX_ENTRIES: usize = 32;
/// Maximum profile-name length in characters.
pub const PROFILE_NAME_MAX_CHARS: usize = 64;
/// Maximum profile-description length in characters.
pub const PROFILE_DESCRIPTION_MAX_CHARS: usize = 256;

/// Stable refusal codes returned by the profiles action channel.
pub const PROFILES_INVALID_ACTION: &str = "profiles.invalid_action";
pub const PROFILES_NOT_FOUND: &str = "profiles.not_found";
pub const PROFILES_DUPLICATE_NAME: &str = "profiles.duplicate_name";
pub const PROFILES_NAME_INVALID: &str = "profiles.name_invalid";
pub const PROFILES_DESCRIPTION_INVALID: &str = "profiles.description_invalid";
pub const PROFILES_CANNOT_DELETE_CURRENT: &str = "profiles.cannot_delete_current";
pub const PROFILES_LAST_PROFILE: &str = "profiles.last_profile";
pub const PROFILES_INVALID_SETTINGS: &str = "profiles.invalid_settings";
pub const PROFILES_TOO_MANY_PROFILES: &str = "profiles.too_many_profiles";
pub const PROFILES_UNKNOWN_CURRENT: &str = "profiles.unknown_current";
pub const PROFILES_APPLY_FAILED: &str = "profiles.apply_failed";

/// Settings that are never part of a profile snapshot.
///
/// Drawing-scoped/host-file values (`Grid`, `GridSnapEnabled`, `OrthoEnabled`,
/// `SnapSpacing`), document header units/precision (`DrawingUnit`, `DisplayUnit`,
/// `UnitPrecision`), machine/GPU/runtime choices (`WgpuBackend`,
/// `GpuBudgetPercent`, `GpuStorageDisabled`, `MsaaMode`, `ImportMaxMeshEdges`),
/// local paths/timing (`FontsDir`, `RecoveryInterval`, `SupportFileSearchPaths`),
/// the xref path-type default (`RefPathType`) and the profiles leaf itself. The
/// remaining keys are exactly
/// [`PROFILE_SETTING_KEYS`]; a test pins that the union of the two lists is
/// [`CadSettingKey::ALL`] with no overlap.
pub const PROFILE_EXCLUDED_SETTING_KEYS: [CadSettingKey; 17] = [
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
];

/// The user-preference keys a profile snapshot may carry.
///
/// This is the explicit whitelist (not "everything except") so a future key is
/// never captured by accident: adding a key requires deciding its profile status
/// in the same change.
pub const PROFILE_SETTING_KEYS: [CadSettingKey; 44] = [
    CadSettingKey::Axes,
    CadSettingKey::SelectionHighlight,
    CadSettingKey::SnapHints,
    CadSettingKey::PlotFormat,
    CadSettingKey::PdfIncludeLayers,
    CadSettingKey::AcisVersion,
    CadSettingKey::DxfVersion,
    CadSettingKey::SnapEnabled,
    CadSettingKey::HoverPreview,
    CadSettingKey::LeftDragPans,
    CadSettingKey::OrbitSensitivityPercent,
    CadSettingKey::OrbitPoleMode,
    CadSettingKey::PinchPanDeadzonePx,
    CadSettingKey::PinchZoomDeadzonePx,
    CadSettingKey::PinchSwitchChannel,
    CadSettingKey::DynMode,
    CadSettingKey::DynamicPrompt,
    CadSettingKey::DynPiVis,
    CadSettingKey::DynPiCoords,
    CadSettingKey::DynPiFormat,
    CadSettingKey::DynDigrip,
    CadSettingKey::DynDiVis,
    CadSettingKey::DynTooltips,
    CadSettingKey::DynInfoTips,
    CadSettingKey::BackgroundModel,
    CadSettingKey::BackgroundPaper,
    CadSettingKey::CrosshairSize,
    CadSettingKey::PickboxSize,
    CadSettingKey::ApertureSize,
    CadSettingKey::GripObjLimit,
    CadSettingKey::GripSize,
    CadSettingKey::Theme,
    CadSettingKey::NavbarVisible,
    CadSettingKey::NavvcubeDisplay,
    CadSettingKey::ViewCubeIn2d,
    CadSettingKey::ViewCubeIn3d,
    CadSettingKey::FormatNoticeEnabled,
    CadSettingKey::QpQuadrant,
    CadSettingKey::QpDistancePx,
    CadSettingKey::QpAutoCollapse,
    CadSettingKey::QpMinRows,
    CadSettingKey::ZoomWheel,
    CadSettingKey::QuickPropertiesCustomization,
    CadSettingKey::ToolPalettesView,
];

/// One stored profile: name, description and the snapshot of whitelist settings.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ProfileEntry {
    pub name: String,
    pub description: String,
    pub settings: BTreeMap<String, serde_json::Value>,
}

/// The persisted profiles object (`current` plus the entry list).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ProfilesPreference {
    pub current: String,
    pub entries: Vec<ProfileEntry>,
}

/// The wire projection (`cad_settings.profiles`): names and descriptions only.
///
/// Settings values are never broadcast to the UI; the host owns the snapshot and
/// applies it. The empty `Default` is what an older host that omits the field
/// decodes to — the UI treats it as "no profiles reported" instead of inventing
/// a profile name.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProfilesView {
    pub current: String,
    pub entries: Vec<ProfileEntryView>,
}

/// One wire profile summary.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ProfileEntryView {
    pub name: String,
    pub description: String,
}

impl ProfilesPreference {
    /// The name/description projection broadcast on `cad_settings`.
    pub fn view(&self) -> ProfilesView {
        ProfilesView {
            current: self.current.clone(),
            entries: self
                .entries
                .iter()
                .map(|entry| ProfileEntryView {
                    name: entry.name.clone(),
                    description: entry.description.clone(),
                })
                .collect(),
        }
    }

    /// Parse and validate one stored `profiles` value.
    pub fn parse_stored_value(value: &serde_json::Value) -> Result<Self, &'static str> {
        let Some(object) = value.as_object() else {
            return Err(PROFILES_INVALID_SETTINGS);
        };
        if object
            .keys()
            .any(|key| key != "current" && key != "entries")
        {
            return Err(PROFILES_INVALID_SETTINGS);
        }
        let Some(current) = object.get("current").and_then(serde_json::Value::as_str) else {
            return Err(PROFILES_INVALID_SETTINGS);
        };
        let Some(items) = object.get("entries").and_then(serde_json::Value::as_array) else {
            return Err(PROFILES_INVALID_SETTINGS);
        };
        if items.is_empty() || items.len() > PROFILES_MAX_ENTRIES {
            return Err(PROFILES_INVALID_SETTINGS);
        }
        let mut entries = Vec::with_capacity(items.len());
        let mut seen: HashSet<String> = HashSet::new();
        for item in items {
            let entry = ProfileEntry::parse_stored_value(item)?;
            if !seen.insert(entry.name.to_lowercase()) {
                return Err(PROFILES_DUPLICATE_NAME);
            }
            entries.push(entry);
        }
        if !entries.iter().any(|entry| entry.name == current) {
            return Err(PROFILES_UNKNOWN_CURRENT);
        }
        Ok(Self {
            current: current.to_string(),
            entries,
        })
    }
}

impl ProfileEntry {
    fn parse_stored_value(value: &serde_json::Value) -> Result<Self, &'static str> {
        let Some(object) = value.as_object() else {
            return Err(PROFILES_INVALID_SETTINGS);
        };
        if object
            .keys()
            .any(|key| key != "name" && key != "description" && key != "settings")
        {
            return Err(PROFILES_INVALID_SETTINGS);
        }
        let Some(name) = object.get("name").and_then(serde_json::Value::as_str) else {
            return Err(PROFILES_INVALID_SETTINGS);
        };
        validate_profile_name(name)?;
        let Some(description) = object
            .get("description")
            .and_then(serde_json::Value::as_str)
        else {
            return Err(PROFILES_INVALID_SETTINGS);
        };
        validate_profile_description(description)?;
        let Some(settings_value) = object.get("settings") else {
            return Err(PROFILES_INVALID_SETTINGS);
        };
        let Some(settings_object) = settings_value.as_object() else {
            return Err(PROFILES_INVALID_SETTINGS);
        };
        let mut settings = BTreeMap::new();
        for (key, raw) in settings_object {
            let Some(setting_key) = CadSettingKey::parse(key) else {
                return Err(PROFILES_INVALID_SETTINGS);
            };
            if !PROFILE_SETTING_KEYS.contains(&setting_key) {
                return Err(PROFILES_INVALID_SETTINGS);
            }
            setting_value_from_json(setting_key, raw)?;
            settings.insert(key.clone(), raw.clone());
        }
        Ok(Self {
            name: name.to_string(),
            description: description.to_string(),
            settings,
        })
    }
}

/// Validate a canonical stored profile name (already trimmed).
pub fn validate_profile_name(name: &str) -> Result<(), &'static str> {
    if name.is_empty()
        || name.trim() != name
        || name.chars().count() > PROFILE_NAME_MAX_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(PROFILES_NAME_INVALID);
    }
    Ok(())
}

/// Trim and validate a user-entered profile name.
pub fn normalize_profile_name(raw: &str) -> Result<String, &'static str> {
    // Reject control characters before trimming: a newline or tab is not
    // whitespace a user typed by accident around an otherwise valid name.
    if raw.chars().any(char::is_control) {
        return Err(PROFILES_NAME_INVALID);
    }
    let trimmed = raw.trim();
    validate_profile_name(trimmed)?;
    Ok(trimmed.to_string())
}

/// Validate a profile description length.
pub fn validate_profile_description(description: &str) -> Result<(), &'static str> {
    if description.chars().count() > PROFILE_DESCRIPTION_MAX_CHARS {
        return Err(PROFILES_DESCRIPTION_INVALID);
    }
    Ok(())
}

/// Convert one JSON setting value into the typed wire value and validate it
/// against its key.
pub(crate) fn setting_value_from_json(
    key: CadSettingKey,
    value: &serde_json::Value,
) -> Result<CadSettingValue, &'static str> {
    let parsed = match value {
        serde_json::Value::Bool(enabled) => CadSettingValue::Bool(*enabled),
        serde_json::Value::String(text) => CadSettingValue::Text(text.clone()),
        serde_json::Value::Number(number) => {
            if let Some(integer) = number.as_u64().and_then(|n| u32::try_from(n).ok()) {
                CadSettingValue::Number(integer)
            } else if number.is_f64() {
                match number.as_f64() {
                    Some(real) if real.is_finite() => CadSettingValue::Real(real),
                    _ => return Err(PROFILES_INVALID_SETTINGS),
                }
            } else {
                return Err(PROFILES_INVALID_SETTINGS);
            }
        }
        _ => return Err(PROFILES_INVALID_SETTINGS),
    };
    key.validate(&parsed)
        .map_err(|_| PROFILES_INVALID_SETTINGS)?;
    Ok(parsed)
}

fn validate_settings_map(
    settings: &BTreeMap<String, serde_json::Value>,
) -> Result<(), &'static str> {
    for (key, raw) in settings {
        let Some(setting_key) = CadSettingKey::parse(key) else {
            return Err(PROFILES_INVALID_SETTINGS);
        };
        if !PROFILE_SETTING_KEYS.contains(&setting_key) {
            return Err(PROFILES_INVALID_SETTINGS);
        }
        setting_value_from_json(setting_key, raw)?;
    }
    Ok(())
}

/// The factory-default snapshot for every whitelist key.
///
/// These are the documented defaults of the live settings surface (no site
/// `config.json` values are mixed in): `reset` returns a profile to this map.
pub fn default_profile_settings() -> BTreeMap<String, serde_json::Value> {
    use serde_json::Value;
    let mut map: BTreeMap<String, Value> = BTreeMap::new();
    let mut put = |key: CadSettingKey, value: Value| {
        map.insert(key.key().to_string(), value);
    };
    put(CadSettingKey::Axes, Value::Bool(true));
    put(CadSettingKey::SelectionHighlight, Value::Bool(true));
    put(CadSettingKey::SnapHints, Value::Bool(true));
    put(CadSettingKey::PlotFormat, Value::from("svg"));
    put(CadSettingKey::PdfIncludeLayers, Value::Bool(false));
    put(CadSettingKey::AcisVersion, Value::from("7.0"));
    put(CadSettingKey::DxfVersion, Value::from("2010"));
    put(CadSettingKey::SnapEnabled, Value::Bool(true));
    put(CadSettingKey::HoverPreview, Value::Bool(true));
    put(CadSettingKey::LeftDragPans, Value::Bool(false));
    put(
        CadSettingKey::OrbitSensitivityPercent,
        Value::from(crate::settings::DEFAULT_ORBIT_SENSITIVITY_PERCENT),
    );
    put(CadSettingKey::OrbitPoleMode, Value::from("clamp"));
    put(CadSettingKey::PinchPanDeadzonePx, Value::from(8_u32));
    put(CadSettingKey::PinchZoomDeadzonePx, Value::from(8_u32));
    put(CadSettingKey::PinchSwitchChannel, Value::Bool(false));
    put(CadSettingKey::DynMode, Value::from(3_u32));
    put(CadSettingKey::DynamicPrompt, Value::Bool(true));
    put(CadSettingKey::DynPiVis, Value::from(1_u32));
    put(CadSettingKey::DynPiCoords, Value::from(0_u32));
    put(CadSettingKey::DynPiFormat, Value::from(0_u32));
    put(CadSettingKey::DynDigrip, Value::from(31_u32));
    put(CadSettingKey::DynDiVis, Value::from(1_u32));
    put(CadSettingKey::DynTooltips, Value::from(1_u32));
    put(CadSettingKey::DynInfoTips, Value::from(1_u32));
    put(CadSettingKey::BackgroundModel, Value::from("#000000"));
    put(CadSettingKey::BackgroundPaper, Value::from("#000000"));
    put(CadSettingKey::CrosshairSize, Value::from(5_u32));
    put(CadSettingKey::PickboxSize, Value::from(3_u32));
    put(CadSettingKey::ApertureSize, Value::from(12_u32));
    put(CadSettingKey::GripObjLimit, Value::from(100_u32));
    put(CadSettingKey::GripSize, Value::from(5_u32));
    put(CadSettingKey::Theme, Value::from("dark"));
    put(CadSettingKey::NavbarVisible, Value::Bool(true));
    put(CadSettingKey::NavvcubeDisplay, Value::from(3_u32));
    put(CadSettingKey::ViewCubeIn2d, Value::Bool(true));
    put(CadSettingKey::ViewCubeIn3d, Value::Bool(true));
    put(CadSettingKey::FormatNoticeEnabled, Value::Bool(true));
    put(CadSettingKey::QpQuadrant, Value::from("top-right"));
    put(CadSettingKey::QpDistancePx, Value::from(50_u32));
    put(CadSettingKey::QpAutoCollapse, Value::Bool(false));
    put(CadSettingKey::QpMinRows, Value::from(3_u32));
    put(CadSettingKey::ZoomWheel, Value::Bool(false));
    put(
        CadSettingKey::QuickPropertiesCustomization,
        Value::from(
            serde_json::to_string(
                &crate::quick_properties_customization::QuickPropertiesCustomization::default(),
            )
            .unwrap_or_default(),
        ),
    );
    put(
        CadSettingKey::ToolPalettesView,
        Value::from(
            serde_json::to_string(&crate::settings::ToolPalettesViewSettings::default())
                .unwrap_or_default(),
        ),
    );
    map
}

/// The default single-profile preference (`<<Unnamed Profile>>`).
pub fn default_single() -> ProfilesPreference {
    ProfilesPreference {
        current: DEFAULT_PROFILE_NAME.to_string(),
        entries: vec![ProfileEntry {
            name: DEFAULT_PROFILE_NAME.to_string(),
            description: String::new(),
            settings: default_profile_settings(),
        }],
    }
}

/// Extract the `profiles` leaf from a durable preference document.
///
/// `Ok(None)` is an absent key. `Err(reason)` is an untrusted leaf: the caller
/// falls back to the default single profile, records a startup diagnostic and
/// never partially applies the leaf.
pub fn profiles_from_preference(text: &str) -> Result<Option<ProfilesPreference>, &'static str> {
    let Ok(document) = serde_json::from_str::<serde_json::Value>(text) else {
        return Ok(None);
    };
    let Some(value) = document.get(PROFILES_PREFERENCE_KEY) else {
        return Ok(None);
    };
    ProfilesPreference::parse_stored_value(value).map(Some)
}

fn find_profile(entries: &[ProfileEntry], name: &str) -> Option<usize> {
    let wanted = name.to_lowercase();
    entries
        .iter()
        .position(|entry| entry.name.to_lowercase() == wanted)
}

/// One parsed profiles action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfilesAction {
    SetCurrent {
        name: String,
    },
    Add {
        name: String,
        description: String,
    },
    Rename {
        name: String,
        new_name: String,
        description: String,
    },
    Delete {
        name: String,
    },
    Reset {
        name: String,
    },
}

/// Parse one action JSON text strictly: exact field set, recognized action,
/// trimmed valid names and a bounded description. Export/Import are unknown
/// actions and are refused as [`PROFILES_INVALID_ACTION`].
pub fn parse_profiles_action(text: &str) -> Result<ProfilesAction, &'static str> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|_| PROFILES_INVALID_ACTION)?;
    let Some(object) = value.as_object() else {
        return Err(PROFILES_INVALID_ACTION);
    };
    let Some(action) = object.get("action").and_then(serde_json::Value::as_str) else {
        return Err(PROFILES_INVALID_ACTION);
    };
    let allowed: &[&str] = match action {
        "setCurrent" | "delete" | "reset" => &["action", "name"],
        "add" => &["action", "name", "description"],
        "rename" => &["action", "name", "newName", "description"],
        _ => return Err(PROFILES_INVALID_ACTION),
    };
    if object.keys().any(|key| !allowed.contains(&key.as_str())) {
        return Err(PROFILES_INVALID_ACTION);
    }
    let field = |name: &str| -> Result<String, &'static str> {
        object
            .get(name)
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
            .ok_or(PROFILES_INVALID_ACTION)
    };
    match action {
        "setCurrent" => Ok(ProfilesAction::SetCurrent {
            name: normalize_profile_name(&field("name")?)?,
        }),
        "add" => {
            let name = normalize_profile_name(&field("name")?)?;
            let description = field("description")?;
            validate_profile_description(&description)?;
            Ok(ProfilesAction::Add { name, description })
        }
        "rename" => {
            let name = normalize_profile_name(&field("name")?)?;
            let new_name = normalize_profile_name(&field("newName")?)?;
            let description = field("description")?;
            validate_profile_description(&description)?;
            Ok(ProfilesAction::Rename {
                name,
                new_name,
                description,
            })
        }
        "delete" => Ok(ProfilesAction::Delete {
            name: normalize_profile_name(&field("name")?)?,
        }),
        "reset" => Ok(ProfilesAction::Reset {
            name: normalize_profile_name(&field("name")?)?,
        }),
        _ => Err(PROFILES_INVALID_ACTION),
    }
}

/// Validate one `profiles` action payload for the settings key table.
pub fn validate_profiles_action_text(text: &str) -> Result<(), &'static str> {
    parse_profiles_action(text).map(|_| ())
}

fn invalid(code: &'static str) -> CadError {
    CadError::InvalidInput(code.to_string())
}

impl HostCore {
    /// The effective profiles preference (the default single profile when the
    /// leaf was absent or rejected).
    pub(crate) fn profiles(&self) -> ProfilesPreference {
        self.root_preferences.borrow().profiles()
    }

    /// The wire projection (`cad_settings.profiles`).
    pub fn profiles_view(&self) -> ProfilesView {
        self.profiles().view()
    }

    /// Capture the current values of every whitelist setting.
    ///
    /// Covers the live effective values reported by `cad_settings` plus the
    /// Quick Properties palette preferences (which live in the effective config
    /// but not on the settings wire).
    pub(crate) fn capture_profile_settings(&self) -> BTreeMap<String, serde_json::Value> {
        use serde_json::Value;
        let settings = self.settings();
        let quick_properties = self.quick_properties_config();
        let customization = self.quick_properties_customization();
        let mut map: BTreeMap<String, Value> = BTreeMap::new();
        let mut put = |key: CadSettingKey, value: Value| {
            map.insert(key.key().to_string(), value);
        };
        put(CadSettingKey::Axes, Value::Bool(settings.axes));
        put(
            CadSettingKey::SelectionHighlight,
            Value::Bool(settings.selection_highlight),
        );
        put(CadSettingKey::SnapHints, Value::Bool(settings.snap_hints));
        put(CadSettingKey::PlotFormat, Value::from(settings.plot_format));
        put(
            CadSettingKey::PdfIncludeLayers,
            Value::Bool(settings.pdf_include_layers),
        );
        put(
            CadSettingKey::AcisVersion,
            Value::from(settings.acis_version),
        );
        put(CadSettingKey::DxfVersion, Value::from(settings.dxf_version));
        put(
            CadSettingKey::SnapEnabled,
            Value::Bool(settings.snap_enabled),
        );
        put(
            CadSettingKey::HoverPreview,
            Value::Bool(settings.hover_preview),
        );
        put(
            CadSettingKey::LeftDragPans,
            Value::Bool(settings.left_drag_pans),
        );
        put(
            CadSettingKey::OrbitSensitivityPercent,
            Value::from(settings.orbit_sensitivity_percent),
        );
        put(
            CadSettingKey::OrbitPoleMode,
            Value::from(settings.orbit_pole_mode),
        );
        put(
            CadSettingKey::PinchPanDeadzonePx,
            Value::from(settings.pinch_pan_deadzone_px),
        );
        put(
            CadSettingKey::PinchZoomDeadzonePx,
            Value::from(settings.pinch_zoom_deadzone_px),
        );
        put(
            CadSettingKey::PinchSwitchChannel,
            Value::Bool(settings.pinch_switch_channel),
        );
        put(
            CadSettingKey::DynMode,
            Value::from(u32::from(settings.dyn_mode)),
        );
        put(
            CadSettingKey::DynamicPrompt,
            Value::Bool(settings.dynamic_prompt),
        );
        put(
            CadSettingKey::DynPiVis,
            Value::from(u32::from(settings.dyn_pi_vis)),
        );
        put(
            CadSettingKey::DynPiCoords,
            Value::from(u32::from(settings.dyn_pi_coords)),
        );
        put(
            CadSettingKey::DynPiFormat,
            Value::from(u32::from(settings.dyn_pi_format)),
        );
        put(
            CadSettingKey::DynDigrip,
            Value::from(u32::from(settings.dyn_digrip)),
        );
        put(
            CadSettingKey::DynDiVis,
            Value::from(u32::from(settings.dyn_di_vis)),
        );
        put(
            CadSettingKey::DynTooltips,
            Value::from(u32::from(settings.dyn_tooltips)),
        );
        put(
            CadSettingKey::DynInfoTips,
            Value::from(u32::from(settings.dyn_info_tips)),
        );
        put(
            CadSettingKey::BackgroundModel,
            Value::from(settings.background_model),
        );
        put(
            CadSettingKey::BackgroundPaper,
            Value::from(settings.background_paper),
        );
        put(
            CadSettingKey::CrosshairSize,
            Value::from(settings.crosshair_percent),
        );
        put(
            CadSettingKey::PickboxSize,
            Value::from(settings.pickbox_size),
        );
        put(
            CadSettingKey::ApertureSize,
            Value::from(settings.aperture_size),
        );
        put(
            CadSettingKey::GripObjLimit,
            Value::from(settings.grip_obj_limit),
        );
        put(CadSettingKey::GripSize, Value::from(settings.grip_size));
        put(CadSettingKey::Theme, Value::from(settings.theme));
        put(
            CadSettingKey::NavbarVisible,
            Value::Bool(settings.navbar_visible),
        );
        put(
            CadSettingKey::NavvcubeDisplay,
            Value::from(settings.navvcube_display),
        );
        put(
            CadSettingKey::ViewCubeIn2d,
            Value::Bool(settings.view_cube_in_2d),
        );
        put(
            CadSettingKey::ViewCubeIn3d,
            Value::Bool(settings.view_cube_in_3d),
        );
        put(
            CadSettingKey::FormatNoticeEnabled,
            Value::Bool(settings.format_notice_enabled),
        );
        put(
            CadSettingKey::QpQuadrant,
            Value::from(quick_properties.quadrant.as_token()),
        );
        put(
            CadSettingKey::QpDistancePx,
            Value::from(quick_properties.distance_px),
        );
        put(
            CadSettingKey::QpAutoCollapse,
            Value::Bool(quick_properties.auto_collapse),
        );
        put(
            CadSettingKey::QpMinRows,
            Value::from(quick_properties.min_rows),
        );
        put(CadSettingKey::ZoomWheel, Value::Bool(settings.zoom_wheel));
        put(
            CadSettingKey::QuickPropertiesCustomization,
            Value::from(serde_json::to_string(&customization).unwrap_or_default()),
        );
        put(
            CadSettingKey::ToolPalettesView,
            Value::from(serde_json::to_string(&settings.tool_palettes_view).unwrap_or_default()),
        );
        map
    }

    /// Persist one whole profiles preference, restoring the previous in-memory
    /// leaf when the durable write fails.
    fn commit_profiles(&self, next: ProfilesPreference) -> CadResult<()> {
        let previous = self.root_preferences.borrow_mut().profiles.replace(next);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().profiles = previous;
            return Err(preference_persist_refusal(&error));
        }
        Ok(())
    }

    /// Apply one profile snapshot to the live settings through the normal
    /// single-key path. A failure names the failed key and stops; keys already
    /// applied stay real.
    fn apply_profile_settings(
        &self,
        settings: &BTreeMap<String, serde_json::Value>,
    ) -> CadResult<()> {
        // Validate every key/value first: a malformed snapshot is refused
        // before any live setting changes.
        let mut resolved = Vec::with_capacity(settings.len());
        for (key, raw) in settings {
            let Some(setting_key) = CadSettingKey::parse(key) else {
                return Err(invalid(PROFILES_INVALID_SETTINGS));
            };
            if !PROFILE_SETTING_KEYS.contains(&setting_key) {
                return Err(invalid(PROFILES_INVALID_SETTINGS));
            }
            let setting_value = setting_value_from_json(setting_key, raw).map_err(invalid)?;
            resolved.push((setting_key, setting_value));
        }
        for (setting_key, setting_value) in resolved {
            if let Err(error) = self.apply_setting(setting_key, setting_value) {
                let reason = match &error {
                    CadError::InvalidInput(text) => text.clone(),
                    other => error_text(other),
                };
                return Err(CadError::InvalidInput(format!(
                    "{PROFILES_APPLY_FAILED}: {}: {reason}",
                    setting_key.key()
                )));
            }
        }
        Ok(())
    }

    /// Apply one validated profiles action.
    pub(crate) fn apply_profiles_action(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Text(text) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let action = parse_profiles_action(text).map_err(invalid)?;
        let mut preference = self.profiles();
        match action {
            ProfilesAction::SetCurrent { name } => {
                let Some(index) = find_profile(&preference.entries, &name) else {
                    return Err(invalid(PROFILES_NOT_FOUND));
                };
                let target = preference.entries[index].clone();
                if target.name == preference.current {
                    return Ok(());
                }
                self.apply_profile_settings(&target.settings)?;
                preference.current = target.name;
                self.commit_profiles(preference)
            }
            ProfilesAction::Add { name, description } => {
                if find_profile(&preference.entries, &name).is_some() {
                    return Err(invalid(PROFILES_DUPLICATE_NAME));
                }
                if preference.entries.len() >= PROFILES_MAX_ENTRIES {
                    return Err(invalid(PROFILES_TOO_MANY_PROFILES));
                }
                let settings = self.capture_profile_settings();
                validate_settings_map(&settings).map_err(invalid)?;
                preference.entries.push(ProfileEntry {
                    name,
                    description,
                    settings,
                });
                self.commit_profiles(preference)
            }
            ProfilesAction::Rename {
                name,
                new_name,
                description,
            } => {
                let Some(index) = find_profile(&preference.entries, &name) else {
                    return Err(invalid(PROFILES_NOT_FOUND));
                };
                if let Some(existing) = find_profile(&preference.entries, &new_name) {
                    if existing != index {
                        return Err(invalid(PROFILES_DUPLICATE_NAME));
                    }
                }
                let old_name = preference.entries[index].name.clone();
                preference.entries[index].name = new_name.clone();
                preference.entries[index].description = description;
                if preference.current == old_name {
                    preference.current = new_name;
                }
                self.commit_profiles(preference)
            }
            ProfilesAction::Delete { name } => {
                let Some(index) = find_profile(&preference.entries, &name) else {
                    return Err(invalid(PROFILES_NOT_FOUND));
                };
                if preference.entries.len() <= 1 {
                    return Err(invalid(PROFILES_LAST_PROFILE));
                }
                if preference.entries[index].name == preference.current {
                    return Err(invalid(PROFILES_CANNOT_DELETE_CURRENT));
                }
                preference.entries.remove(index);
                self.commit_profiles(preference)
            }
            ProfilesAction::Reset { name } => {
                let Some(index) = find_profile(&preference.entries, &name) else {
                    return Err(invalid(PROFILES_NOT_FOUND));
                };
                let defaults = default_profile_settings();
                validate_settings_map(&defaults).map_err(invalid)?;
                if preference.entries[index].name == preference.current {
                    self.apply_profile_settings(&defaults)?;
                }
                preference.entries[index].settings = defaults;
                self.commit_profiles(preference)
            }
        }
    }
}
