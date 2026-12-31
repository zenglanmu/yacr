//! Merge the root-level host preferences back into the projected preference
//! document.
//!
//! Split out of [`super`] so both files stay inside the file-size gate. The
//! merge is the one write-side companion of
//! [`super::root_preferences_from_preference`]: every leaf this module names is
//! stripped by [`super::without_root_preferences`] before the strict allowed
//! path projection runs, and merged back here so the projection keeps exactly
//! those leaves.

#![allow(unused_imports, unused_macros)]
use super::RootPreferences;
use super::*;
use cad_domain::{CadError, CadResult};

/// Merge the twenty-one host-owned leaves into the projected preference document.
///
/// `projected` is the store's allowed-leaf projection (exactly what the host
/// persists). A chosen leaf is written at the root; an unchosen (`None`) leaf is
/// removed, so a real clear drops it and the documented default applies. A
/// projection that is not a JSON object is an explicit error, never a silently
/// rewritten file.
pub(crate) fn merge_root_preferences_into_preference(
    projected: &str,
    preferences: &RootPreferences,
) -> CadResult<String> {
    let mut document: serde_json::Value = serde_json::from_str(projected).map_err(|error| {
        CadError::InvalidInput(format!("preference projection is not JSON: {error}"))
    })?;
    let object = document.as_object_mut().ok_or_else(|| {
        CadError::InvalidInput("preference projection is not a JSON object".into())
    })?;
    match &preferences.theme {
        Some(theme) => {
            object.insert(
                "theme".to_string(),
                serde_json::Value::String(theme.clone()),
            );
        }
        None => {
            object.remove("theme");
        }
    }
    for (key, value) in [
        ("navbarVisible", preferences.navbar_visible),
        ("viewCubeIn2d", preferences.view_cube_in_2d),
        ("viewCubeIn3d", preferences.view_cube_in_3d),
        ("formatNoticeEnabled", preferences.format_notice_enabled),
        ("hatchAssoc", preferences.hatch_assoc),
        ("vplayerOverridesMode", preferences.vplayer_overrides_mode),
        ("zoomWheel", preferences.zoom_wheel),
        ("layerEvalCtl", preferences.layer_eval_ctl),
        ("showLayerUsage", preferences.show_layer_usage),
    ] {
        match value {
            Some(enabled) => {
                object.insert(key.to_string(), serde_json::Value::Bool(enabled));
            }
            None => {
                object.remove(key);
            }
        }
    }
    match preferences.dim_assoc {
        Some(mode) => {
            object.insert(
                "dimAssoc".to_string(),
                serde_json::Value::Number(serde_json::Number::from(mode)),
            );
        }
        None => {
            object.remove("dimAssoc");
        }
    }
    // `HPGAPTOL` (`hpgapTol`): a chosen tolerance is written as a root number;
    // an unchosen/cleared one removes the leaf so the documented `0.0` default
    // applies. The stored value is always finite and non-negative.
    match preferences.hpgap_tol {
        Some(tolerance) => {
            let number = serde_json::Number::from_f64(tolerance).ok_or_else(|| {
                CadError::InvalidInput("hpgapTol preference is not a finite number".into())
            })?;
            object.insert("hpgapTol".to_string(), serde_json::Value::Number(number));
        }
        None => {
            object.remove("hpgapTol");
        }
    }
    match preferences.navvcube_display {
        Some(display) => {
            object.insert(
                "navvcubeDisplay".to_string(),
                serde_json::Value::Number(serde_json::Number::from(display)),
            );
        }
        None => {
            object.remove("navvcubeDisplay");
        }
    }
    match preferences.qp_mode {
        Some(mode) => {
            object.insert(
                "qpMode".to_string(),
                serde_json::Value::Number(serde_json::Number::from(i64::from(mode))),
            );
        }
        None => {
            object.remove("qpMode");
        }
    }
    match preferences.qp_location {
        Some(location) => {
            object.insert(
                "qpLocation".to_string(),
                serde_json::Value::Number(serde_json::Number::from(u64::from(location))),
            );
        }
        None => {
            object.remove("qpLocation");
        }
    }
    match preferences.vis_retain_mode {
        Some(mode) => {
            object.insert(
                "visRetainMode".to_string(),
                serde_json::Value::Number(serde_json::Number::from(u64::from(mode))),
            );
        }
        None => {
            object.remove("visRetainMode");
        }
    }
    match &preferences.quick_properties_customization {
        Some(customization) => {
            let value = serde_json::to_value(customization).map_err(|error| {
                CadError::InvalidInput(format!(
                    "quick properties customization is not JSON: {error}"
                ))
            })?;
            object.insert(
                crate::quick_properties_customization::QUICK_PROPERTIES_CUSTOMIZATION_PREFERENCE_KEY
                    .to_string(),
                value,
            );
        }
        None => {
            object.remove(
                crate::quick_properties_customization::QUICK_PROPERTIES_CUSTOMIZATION_PREFERENCE_KEY,
            );
        }
    }
    match &preferences.tool_palettes_view {
        Some(view) => {
            let value = serde_json::to_value(view).map_err(|error| {
                CadError::InvalidInput(format!("toolPalettesView preference is not JSON: {error}"))
            })?;
            object.insert("toolPalettesView".to_string(), value);
        }
        None => {
            object.remove("toolPalettesView");
        }
    }
    match &preferences.support_file_search_paths {
        Some(paths) => {
            let value = serde_json::Value::Array(
                paths
                    .iter()
                    .cloned()
                    .map(serde_json::Value::String)
                    .collect(),
            );
            object.insert(
                crate::settings::SUPPORT_FILE_SEARCH_PATHS_PREFERENCE_KEY.to_string(),
                value,
            );
        }
        None => {
            object.remove(crate::settings::SUPPORT_FILE_SEARCH_PATHS_PREFERENCE_KEY);
        }
    }
    match preferences.ref_path_type {
        Some(path_type) => {
            object.insert(
                "refPathType".to_string(),
                serde_json::Value::String(path_type.as_str().to_string()),
            );
        }
        None => {
            object.remove("refPathType");
        }
    }
    match &preferences.profiles {
        Some(profiles) => {
            let value = serde_json::to_value(profiles).map_err(|error| {
                CadError::InvalidInput(format!("profiles preference is not JSON: {error}"))
            })?;
            object.insert(crate::profiles::PROFILES_PREFERENCE_KEY.to_string(), value);
        }
        None => {
            object.remove(crate::profiles::PROFILES_PREFERENCE_KEY);
        }
    }
    serde_json::to_string(&document)
        .map_err(|error| CadError::InvalidInput(format!("preference write is not JSON: {error}")))
}
