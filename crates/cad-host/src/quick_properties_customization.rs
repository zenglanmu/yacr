//! Local Quick Properties customization (root `quickPropertiesCustomization`).
//!
//! This is **not** a CUIx model: it is a host-owned, local preference that
//! records which supported object types show Quick Properties, which property
//! keys each type may show, and which General properties are shared. It lives
//! as a root-level object in `preference.json` outside the `ViewerConfig`
//! schema, exactly like `commandAliases` and `recentFiles`: the leaf is
//! captured before the strict allowed-path projection, re-emitted on every
//! preference write, and dropped only by a real clear.
//!
//! # Trust rule
//!
//! A present leaf must have the exact shape `{ "general": [...], "types": {
//! "<type>": [...] } }`. Unknown fields, unknown type keys, unknown property
//! keys, duplicates and wrong value shapes make the **whole** customization
//! untrusted: the host falls back to the default configuration, records a
//! startup diagnostic and projects `rejected: true`. There is no partial
//! salvage. A `types` object that is missing or empty means "not customised
//! yet" and resolves to the default configuration (all supported types
//! enabled, every candidate key shown), which is exactly the previous static
//! Quick Properties subset. A write refuses an empty `types` object with
//! `settings.invalid_value`, so the dialog can never persist a config that
//! would silently read back as the default.
//!
//! The default configuration is pinned here (one authority): all supported
//! types enabled, every type showing the 24 candidate keys, and all five
//! host-backed General keys checked.

use super::*;

use std::collections::{BTreeMap, HashSet};

use crate::settings::{preference_persist_refusal, SETTINGS_INVALID_VALUE};

/// The root-level durable preference key holding the customization object.
pub const QUICK_PROPERTIES_CUSTOMIZATION_PREFERENCE_KEY: &str = "quickPropertiesCustomization";

/// The closed candidate property keys, in the Quick Properties section order.
///
/// This is the same 24-key set the compact palette used before customization
/// existed, so a default configuration reproduces the previous static subset.
pub const QUICK_PROPERTIES_CANDIDATE_KEYS: [&str; 24] = [
    "layer",
    "color",
    "linetype",
    "lineweight",
    "transparency",
    "start",
    "end",
    "center",
    "position",
    "length",
    "radius",
    "height",
    "text",
    "style",
    "style_name",
    "name",
    "block",
    "subtype",
    "measurement",
    "closed",
    "vertices",
    "visible",
    "file",
    "pixels",
];

/// The host-backed General properties (the official General list has eight,
/// but plot style, hyperlink and thickness have no host row here).
pub const QUICK_PROPERTIES_GENERAL_KEYS: [&str; 5] = [
    "layer",
    "color",
    "linetype",
    "lineweight",
    "transparency",
];

/// The closed set of object type keys this build really classifies on a
/// selection row (`entity.object.type_key` and the importer's class names).
///
/// These are not an edited copy of a CUI object tree: they are the type keys
/// real entity producers in this build emit. A type outside this list is
/// never auto-shown under `QPMODE=2` and is never accepted in a persisted
/// customization.
pub const QUICK_PROPERTIES_SUPPORTED_TYPES: [&str; 28] = [
    "AcDbLine",
    "AcDbPolyline",
    "AcDbCircle",
    "AcDbArc",
    "AcDbEllipse",
    "AcDbSpline",
    "AcDbPoint",
    "AcDbText",
    "AcDbMText",
    "AcDbHatch",
    "AcDbDimension",
    "AcDbMultiLeader",
    "AcDbLeader",
    "AcDbTable",
    "AcDbBlockReference",
    "AcDbAttributeDefinition",
    "AcDbRasterImage",
    "AcDbWipeout",
    "AcDbShape",
    "AcDbSubDMesh",
    "AcDb3dSolid",
    "AcDbRegion",
    "AcDbSurface",
    "AcDbBody",
    "AcDbPointCloud",
    "AcDbFace",
    "AcDbViewport",
    "AcDbCompound",
];

/// The persisted Quick Properties customization (the exact `preference.json`
/// shape: `general` plus the enabled `types` map).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuickPropertiesCustomization {
    pub general: Vec<String>,
    pub types: BTreeMap<String, Vec<String>>,
}

impl Default for QuickPropertiesCustomization {
    /// The documented default: every supported type enabled with all 24
    /// candidate keys and all five General keys checked.
    fn default() -> Self {
        let keys = || {
            QUICK_PROPERTIES_CANDIDATE_KEYS
                .iter()
                .map(|key| (*key).to_string())
                .collect::<Vec<_>>()
        };
        let mut types = BTreeMap::new();
        for type_key in QUICK_PROPERTIES_SUPPORTED_TYPES {
            types.insert(type_key.to_string(), keys());
        }
        Self {
            general: QUICK_PROPERTIES_GENERAL_KEYS
                .iter()
                .map(|key| (*key).to_string())
                .collect(),
            types,
        }
    }
}

impl QuickPropertiesCustomization {
    /// Parse and validate one JSON value.
    ///
    /// `Ok(None)` is a missing or empty `types` object ("not customised yet",
    /// resolves to the default). `Err` is untrusted input and must not be
    /// partially salvaged.
    pub fn parse_stored_value(value: &serde_json::Value) -> Result<Option<Self>, &'static str> {
        let Some(object) = value.as_object() else {
            return Err("quick properties customization is not an object");
        };
        if object
            .keys()
            .any(|key| key != "general" && key != "types")
        {
            return Err("quick properties customization has an unknown field");
        }
        let Some(general_value) = object.get("general") else {
            return Err("quick properties customization is missing general");
        };
        let Some(general_array) = general_value.as_array() else {
            return Err("quick properties general is not an array");
        };
        let mut general = Vec::with_capacity(general_array.len());
        let mut seen_general = HashSet::new();
        for item in general_array {
            let Some(key) = item.as_str() else {
                return Err("quick properties general key is not a string");
            };
            if !QUICK_PROPERTIES_GENERAL_KEYS.contains(&key) {
                return Err("quick properties general key is not a General property");
            }
            if !seen_general.insert(key) {
                return Err("quick properties general has a duplicate key");
            }
            general.push(key.to_string());
        }
        general.sort_by_key(|key| {
            QUICK_PROPERTIES_GENERAL_KEYS
                .iter()
                .position(|candidate| *candidate == key.as_str())
                .unwrap_or(usize::MAX)
        });

        let Some(types_value) = object.get("types") else {
            return Ok(None);
        };
        let Some(types_object) = types_value.as_object() else {
            return Err("quick properties types is not an object");
        };
        if types_object.is_empty() {
            return Ok(None);
        }
        let mut types = BTreeMap::new();
        for (type_key, keys_value) in types_object {
            if !QUICK_PROPERTIES_SUPPORTED_TYPES.contains(&type_key.as_str()) {
                return Err("quick properties type is not supported");
            }
            let Some(keys_array) = keys_value.as_array() else {
                return Err("quick properties type keys is not an array");
            };
            let mut keys = Vec::with_capacity(keys_array.len());
            let mut seen_keys = HashSet::new();
            for item in keys_array {
                let Some(key) = item.as_str() else {
                    return Err("quick properties type key is not a string");
                };
                if !QUICK_PROPERTIES_CANDIDATE_KEYS.contains(&key) {
                    return Err("quick properties property key is not a candidate");
                }
                if !seen_keys.insert(key) {
                    return Err("quick properties type has a duplicate property key");
                }
                keys.push(key.to_string());
            }
            keys.sort_by_key(|key| {
                QUICK_PROPERTIES_CANDIDATE_KEYS
                    .iter()
                    .position(|candidate| *candidate == key.as_str())
                    .unwrap_or(usize::MAX)
            });
            types.insert(type_key.clone(), keys);
        }
        Ok(Some(Self { general, types }))
    }

    /// Parse a customization write payload. A write must carry at least one
    /// enabled type: an empty `types` object would read back as the default.
    pub fn parse_json(text: &str) -> Result<Self, &'static str> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|_| "quick properties customization is not JSON")?;
        match Self::parse_stored_value(&value)? {
            Some(config) if !config.types.is_empty() => Ok(config),
            _ => Err("quick properties customization must enable at least one object type"),
        }
    }
}

/// Extract the customization leaf from a durable preference document.
///
/// `Ok(None)` is an absent key or an uncustomised (`types` missing/empty)
/// leaf. `Err(reason)` is an untrusted leaf; the caller falls back to the
/// default, records a startup diagnostic and projects `rejected: true`.
pub fn quick_properties_customization_from_preference(
    text: &str,
) -> Result<Option<QuickPropertiesCustomization>, &'static str> {
    let Ok(document) = serde_json::from_str::<serde_json::Value>(text) else {
        return Ok(None);
    };
    let Some(value) = document.get(QUICK_PROPERTIES_CUSTOMIZATION_PREFERENCE_KEY) else {
        return Ok(None);
    };
    QuickPropertiesCustomization::parse_stored_value(value)
}

/// The host-owned wire projection consumed by `cad_settings`,
/// `cad_status.uiConfig`, the Quick Properties customization dialog and the
/// `QPMODE=2` runtime filter.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickPropertiesCustomizationView {
    /// The effective General key list (default applied when uncustomised).
    pub general: Vec<String>,
    /// The enabled types and their effective property key lists.
    pub types: BTreeMap<String, Vec<String>>,
    /// The closed supported type keys, host-owned so the UI never drifts.
    pub supported_types: Vec<String>,
    /// The closed candidate property keys, host-owned.
    pub candidate_keys: Vec<String>,
    /// The closed host-backed General keys, host-owned.
    pub general_keys: Vec<String>,
    /// `true` when a persisted leaf was rejected and the default is shown.
    pub rejected: bool,
}

impl QuickPropertiesCustomizationView {
    pub fn from_config(config: &QuickPropertiesCustomization, rejected: bool) -> Self {
        Self {
            general: config.general.clone(),
            types: config.types.clone(),
            supported_types: QUICK_PROPERTIES_SUPPORTED_TYPES
                .iter()
                .map(|key| (*key).to_string())
                .collect(),
            candidate_keys: QUICK_PROPERTIES_CANDIDATE_KEYS
                .iter()
                .map(|key| (*key).to_string())
                .collect(),
            general_keys: QUICK_PROPERTIES_GENERAL_KEYS
                .iter()
                .map(|key| (*key).to_string())
                .collect(),
            rejected,
        }
    }
}

impl HostCore {
    /// The effective local Quick Properties customization (default applied
    /// when the user never wrote one or the persisted leaf was untrusted).
    pub fn quick_properties_customization(&self) -> QuickPropertiesCustomization {
        self.root_preferences
            .borrow()
            .quick_properties_customization
            .clone()
            .unwrap_or_default()
    }

    /// Whether the persisted customization leaf was rejected at startup.
    pub fn quick_properties_customization_rejected(&self) -> bool {
        self.root_preferences
            .borrow()
            .quick_properties_customization_rejected
    }

    /// The wire projection for the settings/status surfaces.
    pub fn quick_properties_customization_view(&self) -> QuickPropertiesCustomizationView {
        QuickPropertiesCustomizationView::from_config(
            &self.quick_properties_customization(),
            self.quick_properties_customization_rejected(),
        )
    }

    /// Apply one validated customization write: store it in memory, persist the
    /// whole preference document and roll both fields back when the write fails.
    pub(crate) fn apply_quick_properties_customization(
        &self,
        value: &CadSettingValue,
    ) -> CadResult<()> {
        let CadSettingValue::Text(text) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let config = QuickPropertiesCustomization::parse_json(text)
            .map_err(|_| CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()))?;
        let previous = {
            let mut preferences = self.root_preferences.borrow_mut();
            let previous = (
                preferences.quick_properties_customization.clone(),
                preferences.quick_properties_customization_rejected,
            );
            preferences.quick_properties_customization = Some(config);
            preferences.quick_properties_customization_rejected = false;
            previous
        };
        if let Err(error) = self.persist_preference() {
            let mut preferences = self.root_preferences.borrow_mut();
            preferences.quick_properties_customization = previous.0;
            preferences.quick_properties_customization_rejected = previous.1;
            return Err(preference_persist_refusal(&error));
        }
        Ok(())
    }
}
