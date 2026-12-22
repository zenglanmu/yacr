//! The host-owned appearance/navigation/notice/display preferences and the UI theme.
//!
//! `theme`, `navbarVisible`, `navvcubeDisplay`, `viewCubeIn2d`,
//! `viewCubeIn3d`, `formatNoticeEnabled`, `toolPalettesView` and
//! `vplayerOverridesMode` are **root-level**
//! `preference.json` leaves outside the `ViewerConfig` schema (exactly like
//! `wgpu_backend`). This
//! module owns their in-memory shape, their extraction/merge helpers and the
//! writes that keep them durable; [`crate::settings`] owns the closed key table
//! and the projection into [`crate::settings::HostSettings`].

use super::*;

use crate::settings::{
    preference_persist_refusal, support_file_search_paths_from_value, CadSettingValue,
    ToolPalettesViewSettings, SETTINGS_INVALID_VALUE,
};

// The renderer backend choice is the same kind of root preference: one leaf
// outside the `ViewerConfig` schema. Its helpers live here with the others.

/// The two UI themes this build really draws.
///
/// The tokens are the wire values of `CadSettingValue::Text` for
/// [`crate::settings::CadSettingKey::Theme`], the durable `theme` preference leaf and the status
/// `theme` field. Each theme is one pair of canvas backgrounds
/// ([`THEME_DARK_BACKGROUND`] / [`THEME_LIGHT_BACKGROUND`]); nothing else about
/// the chrome is re-skinned here.
pub const THEME_VALUES: [&str; 2] = ["dark", "light"];
/// The model/paper canvas background the `dark` theme applies.
pub const THEME_DARK_BACKGROUND: &str = "#000000";
/// The model/paper canvas background the `light` theme applies.
pub const THEME_LIGHT_BACKGROUND: &str = "#ffffff";

/// Host policy mirroring the web host: users may persist the two dock panels'
/// initial-open flags and the Options-dialog settings that have real behavioural
/// backing (overlay visibility, the plot default, the ACIS payload and DXF
/// container versions, the five persisted interaction
/// values — object snap, hover preview, `SNAP` grid snap, `ORTHO` and the
/// `SNAPUNIT` spacing —, the 2D left-drag input scheme, the 3D orbit
/// sensitivity/pole policy, the two-finger gesture policy (pan/zoom deadzones
/// and mid-gesture switching), the dynamic-input `DYNMODE`/`DYNPROMPT` pair plus the seven
/// `DYNPIVIS`..`DYNINFOTIPS` tokens, the model/paper backgrounds, the crosshair size and the pickbox/aperture sizes,
/// the grip display limit and grip square size, and the CAD font directory). A
/// host `config.json` replaces this policy wholesale.
///
/// The settings leaves are listed individually (never a `view.overlays` prefix)
/// so no other configuration field becomes user-writable by inheritance.
pub const HOST_ALLOWED_PATHS_JSON: &str = r#"{"ui":{"userCustomization":{"allowedPaths":[
    "ui.components.layerPanel.initiallyOpen",
    "ui.components.propertiesPanel.initiallyOpen",
    "view.overlays.grid",
    "view.overlays.axes",
    "view.overlays.selectionHighlight",
    "view.overlays.snapHints",
    "view.background.model",
    "view.background.paper",
    "view.crosshair.sizePercent",
    "view.pickbox.sizePixels",
    "view.aperture.sizePixels",
    "view.grip.objLimit",
    "view.grip.size",
    "view.gpuStorage.disabled",
    "view.gpuBudget.percent",
    "view.msaa.mode",
    "import.maxMeshEdges",
    "ui.export.plotFormat",
    "ui.export.pdfIncludeLayers",
    "ui.export.acisVersion",
    "ui.export.dxfVersion",
    "interaction.snapEnabled",
    "interaction.hoverPreview",
    "interaction.gridSnapEnabled",
    "interaction.orthoEnabled",
    "interaction.snapSpacing",
    "interaction.leftDragPans",
    "interaction.orbitSensitivityPercent",
    "interaction.orbitPoleMode",
    "interaction.pinchPanDeadzonePx",
    "interaction.pinchZoomDeadzonePx",
    "interaction.pinchSwitchChannel",
    "interaction.dynMode",
    "interaction.dynamicPrompt",
    "interaction.dynPiVis",
    "interaction.dynPiCoords",
    "interaction.dynPiFormat",
    "interaction.dynDigrip",
    "interaction.dynDiVis",
    "interaction.dynTooltips",
    "interaction.dynInfoTips",
    "ui.units.drawingUnit",
    "ui.units.displayUnit",
    "ui.units.decimalPlaces",
    "ui.recovery.intervalSeconds",
    "ui.paths.fontsDir",
    "ui.quickProperties.quadrant",
    "ui.quickProperties.distancePx",
    "ui.quickProperties.autoCollapse",
    "ui.quickProperties.minRows"
]}}}"#;

/// The seventeen host-owned appearance/navigation/notice/sysvar/display/Layer
/// Settings preference keys.
///
/// They are **root-level** leaves of `preference.json`, exactly like
/// [`WGPU_BACKEND_PREFERENCE_KEY`]: they describe the React shell (theme,
/// navigation bar, ViewCube, reverse-engineering notice, Tool Palettes View
/// Options, local Quick Properties customization), not the `ViewerConfig` scene
/// schema, so they are not camelCased into a dotted viewer path and are not in
/// [`HOST_ALLOWED_PATHS_JSON`].
pub const ROOT_PREFERENCE_KEYS: [&str; 17] = [
    "theme",
    "navbarVisible",
    "navvcubeDisplay",
    "viewCubeIn2d",
    "viewCubeIn3d",
    "formatNoticeEnabled",
    // `HPASSOC` (registry-scoped hatch-associativity switch, default `1`).
    "hatchAssoc",
    // `VPLAYEROVERRIDESMODE` (registry-scoped display/plot gate, default `1`).
    "vplayerOverridesMode",
    // `QPMODE` (registry-scoped Quick Properties mode, default `-1`).
    "qpMode",
    // `QPLOCATION` (registry-scoped Quick Properties location, default `0`).
    "qpLocation",
    // `ZOOMWHEEL` (registry-scoped mouse-wheel zoom direction, default `0`).
    "zoomWheel",
    // `LAYEREVALCTL` (user-scoped new-layer evaluation control, default `1`).
    "layerEvalCtl",
    // `SHOWLAYERUSAGE` (registry-scoped empty-layer indicator, default `0`).
    "showLayerUsage",
    // Local Quick Properties customization object (default applied when absent;
    // untrusted leaves are rejected at startup and fall back to the default).
    crate::quick_properties_customization::QUICK_PROPERTIES_CUSTOMIZATION_PREFERENCE_KEY,
    // Tool Palettes View Options (`style`/`size`/`applyTo`; a display preference,
    // never drawing data).
    "toolPalettesView",
    // Support File Search Path list (user-ordered folders; default empty, never
    // invented product default paths).
    "supportFileSearchPaths",
    // `REFPATHTYPE` (`full`/`relative`/`none`, default `relative`): the path
    // type a new external-reference attachment defaults to. A user preference,
    // never drawing data.
    "refPathType",
];

/// The seventeen host-owned leaves, in the shape the host keeps in memory.
///
/// `None` means "the user never chose", which is exactly the documented default
/// ([`HostSettings::theme`] etc.). Keeping `None` present-or-absent lets a real
/// clear remove the leaves instead of writing defaults the user never picked.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct RootPreferences {
    pub(crate) theme: Option<String>,
    pub(crate) navbar_visible: Option<bool>,
    pub(crate) navvcube_display: Option<u32>,
    pub(crate) view_cube_in_2d: Option<bool>,
    pub(crate) view_cube_in_3d: Option<bool>,
    pub(crate) format_notice_enabled: Option<bool>,
    /// `HPASSOC` (`hatchAssoc`, default `1`): whether a newly created hatch
    /// records its boundary source association.
    pub(crate) hatch_assoc: Option<bool>,
    /// `VPLAYEROVERRIDESMODE` (`vplayerOverridesMode`, default `1`): whether
    /// paper viewport layer overrides apply to display and plot.
    pub(crate) vplayer_overrides_mode: Option<bool>,
    /// `ZOOMWHEEL` (`zoomWheel`, default `false` = `0`): whether wheel-forward
    /// zooms out and wheel-backward zooms in.
    pub(crate) zoom_wheel: Option<bool>,
    /// `LAYEREVALCTL` (`layerEvalCtl`, default `true` = `1`): whether new-layer
    /// evaluation is controlled. Stored and reported only; no unreconciled-layer
    /// filter or new-layer notification consumes it in this build.
    pub(crate) layer_eval_ctl: Option<bool>,
    /// `SHOWLAYERUSAGE` (`showLayerUsage`, default `false` = `0`): whether the
    /// Layers palette indicates unused layers.
    pub(crate) show_layer_usage: Option<bool>,
    /// `QPMODE` (`qpMode`, default `-1`): the registry-scoped Quick Properties
    /// mode stored verbatim in `-32768..=32767`.
    pub(crate) qp_mode: Option<i16>,
    /// `QPLOCATION` (`qpLocation`, default `0`): `0` cursor-dependent or `1`
    /// static.
    pub(crate) qp_location: Option<u8>,
    /// Local Quick Properties customization (root `quickPropertiesCustomization`
    /// object). `None` means "not customised": the default configuration applies.
    pub(crate) quick_properties_customization:
        Option<crate::quick_properties_customization::QuickPropertiesCustomization>,
    /// Whether the persisted `quickPropertiesCustomization` leaf was rejected
    /// at startup and the default is being shown instead.
    pub(crate) quick_properties_customization_rejected: bool,
    /// Tool Palettes View Options (`toolPalettesView`, default
    /// `iconWithText`/`medium`/`currentPalette`): the three display choices the
    /// View Options dialog persists. `None` = the user never chose one, so the
    /// documented default applies and the leaf is absent from the file.
    pub(crate) tool_palettes_view: Option<ToolPalettesViewSettings>,
    /// Support File Search Path list (root `supportFileSearchPaths` array):
    /// the user's ordered search folders. `None` = the user never saved a list
    /// (or cleared it), so the documented empty default applies and the leaf is
    /// absent from the file. No product default folders are ever fabricated.
    pub(crate) support_file_search_paths: Option<Vec<String>>,
    /// `REFPATHTYPE` (`refPathType`, default `relative`): the path type a new
    /// external-reference attachment uses when the command does not name one.
    /// `None` = never chosen (the default applies and the leaf is absent).
    pub(crate) ref_path_type: Option<cad_db::XrefPathType>,
}

impl RootPreferences {
    /// The `theme` token, or the documented `dark` default.
    pub(crate) fn theme(&self) -> &str {
        self.theme.as_deref().unwrap_or(THEME_VALUES[0])
    }

    pub(crate) fn navbar_visible(&self) -> bool {
        self.navbar_visible.unwrap_or(true)
    }

    pub(crate) fn navvcube_display(&self) -> u32 {
        self.navvcube_display.unwrap_or(3)
    }

    pub(crate) fn view_cube_in_2d(&self) -> bool {
        self.view_cube_in_2d.unwrap_or(true)
    }

    pub(crate) fn view_cube_in_3d(&self) -> bool {
        self.view_cube_in_3d.unwrap_or(true)
    }

    /// The reverse-engineering format notice, or the documented `true` default.
    pub(crate) fn format_notice_enabled(&self) -> bool {
        self.format_notice_enabled.unwrap_or(true)
    }

    /// The `HPASSOC` hatch-associativity switch, or the documented `true`
    /// default (`1`: record the source association on new hatches).
    pub(crate) fn hatch_assoc(&self) -> bool {
        self.hatch_assoc.unwrap_or(true)
    }

    /// The `VPLAYEROVERRIDESMODE` gate, or the documented `true` default (`1`:
    /// display and plot honour per-viewport freeze overrides).
    pub(crate) fn vplayer_overrides_mode(&self) -> bool {
        self.vplayer_overrides_mode.unwrap_or(true)
    }

    /// The `ZOOMWHEEL` direction, or the documented `false` (`0`) default:
    /// wheel forward zooms in, backward zooms out.
    pub(crate) fn zoom_wheel(&self) -> bool {
        self.zoom_wheel.unwrap_or(false)
    }

    /// The `LAYEREVALCTL` switch, or the documented `true` default (`1`).
    pub(crate) fn layer_eval_ctl(&self) -> bool {
        self.layer_eval_ctl.unwrap_or(true)
    }

    /// The `SHOWLAYERUSAGE` switch, or the documented `false` default (`0`).
    pub(crate) fn show_layer_usage(&self) -> bool {
        self.show_layer_usage.unwrap_or(false)
    }

    /// The `QPMODE` preference, or the documented `-1` initial value.
    pub(crate) fn qp_mode(&self) -> i16 {
        self.qp_mode.unwrap_or(-1)
    }

    /// The `QPLOCATION` preference, or the documented `0` (cursor) initial
    /// value.
    pub(crate) fn qp_location(&self) -> u8 {
        self.qp_location.unwrap_or(0)
    }

    /// The Tool Palettes View Options preference, or the documented default
    /// (`iconWithText` / `medium` / `currentPalette`).
    pub(crate) fn tool_palettes_view(&self) -> ToolPalettesViewSettings {
        self.tool_palettes_view.clone().unwrap_or_default()
    }

    /// The Support File Search Path list, or the documented empty default.
    pub(crate) fn support_file_search_paths(&self) -> Vec<String> {
        self.support_file_search_paths.clone().unwrap_or_default()
    }

    /// The `REFPATHTYPE` preference, or the documented `relative` default.
    pub(crate) fn ref_path_type(&self) -> cad_db::XrefPathType {
        self.ref_path_type.unwrap_or(cad_db::XrefPathType::Relative)
    }
}

/// Extract the seventeen host-owned leaves from a durable preference document.
///
/// One malformed or absent leaf yields that leaf's default (`None` = "not
/// chosen"), never an error and never a whole-document rejection: a preference
/// file written by another build must still open.
pub(crate) fn root_preferences_from_preference(text: &str) -> RootPreferences {
    let Ok(document) = serde_json::from_str::<serde_json::Value>(text) else {
        return RootPreferences::default();
    };
    let theme = document
        .get("theme")
        .and_then(serde_json::Value::as_str)
        .filter(|token| THEME_VALUES.contains(token))
        .map(str::to_string);
    let navbar_visible = document
        .get("navbarVisible")
        .and_then(serde_json::Value::as_bool);
    let navvcube_display = document
        .get("navvcubeDisplay")
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .filter(|value| *value <= 3);
    let view_cube_in_2d = document
        .get("viewCubeIn2d")
        .and_then(serde_json::Value::as_bool);
    let view_cube_in_3d = document
        .get("viewCubeIn3d")
        .and_then(serde_json::Value::as_bool);
    let format_notice_enabled = document
        .get("formatNoticeEnabled")
        .and_then(serde_json::Value::as_bool);
    let hatch_assoc = document
        .get("hatchAssoc")
        .and_then(serde_json::Value::as_bool);
    let vplayer_overrides_mode = document
        .get("vplayerOverridesMode")
        .and_then(serde_json::Value::as_bool);
    let zoom_wheel = document
        .get("zoomWheel")
        .and_then(serde_json::Value::as_bool);
    let layer_eval_ctl = document
        .get("layerEvalCtl")
        .and_then(serde_json::Value::as_bool);
    let show_layer_usage = document
        .get("showLayerUsage")
        .and_then(serde_json::Value::as_bool);
    // `QPMODE` is stored verbatim in the signed 16-bit domain; anything else
    // (non-integer, out of range) is ignored as absent so the default applies.
    let qp_mode = document
        .get("qpMode")
        .and_then(serde_json::Value::as_i64)
        .and_then(|value| i16::try_from(value).ok());
    // `QPLOCATION` is the closed domain `0`/`1`; another value is ignored as
    // absent, never coerced.
    let qp_location = document
        .get("qpLocation")
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| u8::try_from(value).ok())
        .filter(|value| *value <= 1);
    // The Tool Palettes View Options leaf is parsed strictly: exactly the three
    // camelCase fields, each in its closed token set. A malformed leaf (bad
    // JSON, a missing/extra field, an unknown token) is ignored as absent so the
    // documented default applies — never partially applied or clamped.
    let tool_palettes_view = document
        .get("toolPalettesView")
        .and_then(ToolPalettesViewSettings::from_value_strict);
    // The Support File Search Path list is parsed strictly: an array whose
    // entries are all valid strings (each trimmed, non-empty, control-character
    // free). A malformed leaf is ignored as absent so the empty default applies.
    let support_file_search_paths = document
        .get(crate::settings::SUPPORT_FILE_SEARCH_PATHS_PREFERENCE_KEY)
        .and_then(support_file_search_paths_from_value);
    // `refPathType` is the closed token set `full`/`relative`/`none`; another
    // value or a non-string is ignored as absent, so the documented `relative`
    // default applies instead of a coerced guess.
    let ref_path_type = document
        .get("refPathType")
        .and_then(serde_json::Value::as_str)
        .and_then(|token| match token {
            "full" => Some(cad_db::XrefPathType::Full),
            "relative" => Some(cad_db::XrefPathType::Relative),
            "none" => Some(cad_db::XrefPathType::None),
            _ => None,
        });
    RootPreferences {
        theme,
        navbar_visible,
        navvcube_display,
        view_cube_in_2d,
        view_cube_in_3d,
        format_notice_enabled,
        hatch_assoc,
        vplayer_overrides_mode,
        zoom_wheel,
        layer_eval_ctl,
        show_layer_usage,
        qp_mode,
        qp_location,
        quick_properties_customization: None,
        quick_properties_customization_rejected: false,
        tool_palettes_view,
        support_file_search_paths,
        ref_path_type,
    }
}

/// Remove the seventeen host-owned leaves from a durable preference document.
///
/// The store's allowed-path validation is strict, so the leaves are captured
/// separately ([`root_preferences_from_preference`]) and stripped here before the
/// rest of the document is applied. Only the root level is touched: these keys
/// have no `ViewerConfig` path. Text that is not valid JSON is returned as-is so
/// the store reports its own parse error.
pub(crate) fn without_root_preferences(text: &str) -> String {
    let Ok(mut document) = serde_json::from_str::<serde_json::Value>(text) else {
        return text.to_string();
    };
    if let Some(object) = document.as_object_mut() {
        for key in ROOT_PREFERENCE_KEYS {
            object.remove(key);
        }
    }
    serde_json::to_string(&document).unwrap_or_else(|_| text.to_string())
}

/// Merge the seventeen host-owned leaves into the projected preference document.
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
    serde_json::to_string(&document)
        .map_err(|error| CadError::InvalidInput(format!("preference write is not JSON: {error}")))
}

/// The durable preference key of the renderer backend choice.
///
/// It is a **root-level** leaf of the host preference document (`preference.json`)
/// with exactly this spelling — the same key the UI writes and the hosts' late
/// presenter construction reads. Unlike the other settings it is not camelCased
/// into the `ViewerConfig` schema: it is renderer state, so the host owns it.
pub const WGPU_BACKEND_PREFERENCE_KEY: &str = "wgpu_backend";

/// The closed set of renderer backend tokens, `auto` first (the default).
///
/// These are the wire values of the `wgpu_backend` preference *and* of
/// `CadSettingValue::Text` for [`CadSettingKey::WgpuBackend`]: the Options dialog,
/// the durable preference and the renderer policy parse the same three strings,
/// so a new spelling would have to be added in all three places at once.
pub const WGPU_BACKEND_VALUES: [&str; 3] = ["auto", "vulkan", "dx12"];

/// Normalize a raw durable value to the closed set; absent/unknown → `auto`.
pub fn normalize_wgpu_backend(raw: Option<&str>) -> &'static str {
    let Some(raw) = raw else {
        return WGPU_BACKEND_VALUES[0];
    };
    WGPU_BACKEND_VALUES
        .into_iter()
        .find(|candidate| *candidate == raw)
        .unwrap_or(WGPU_BACKEND_VALUES[0])
}

/// Extract the `wgpu_backend` leaf from a durable preference document.
///
/// The root key is canonical; a nested `ui.wgpu_backend` is tolerated so a
/// projection that nests it cannot silently disable the setting. A non-string or
/// an unknown token yields `None` (the caller falls back to `auto`), never an
/// invented value.
pub(crate) fn wgpu_backend_from_preference(text: &str) -> Option<String> {
    let document: serde_json::Value = serde_json::from_str(text).ok()?;
    let raw = document
        .get(WGPU_BACKEND_PREFERENCE_KEY)
        .or_else(|| {
            document
                .get("ui")
                .and_then(|ui| ui.get(WGPU_BACKEND_PREFERENCE_KEY))
        })
        .and_then(serde_json::Value::as_str)?;
    WGPU_BACKEND_VALUES.contains(&raw).then(|| raw.to_string())
}

/// Remove the renderer backend leaf from a durable preference document.
///
/// The store's allowed-path validation is strict: one leaf outside the host
/// allowances rejects the whole patch. The backend choice is the one leaf the
/// `ViewerConfig` schema cannot express, so it is captured separately
/// ([`wgpu_backend_from_preference`]) and stripped here before the rest of the
/// document is applied — every other leaf is passed through unchanged. Text that
/// is not valid JSON is returned as-is so the store reports its own parse error
/// instead of this helper inventing one.
pub(crate) fn without_wgpu_backend(text: &str) -> String {
    let Ok(mut document) = serde_json::from_str::<serde_json::Value>(text) else {
        return text.to_string();
    };
    if let Some(object) = document.as_object_mut() {
        object.remove(WGPU_BACKEND_PREFERENCE_KEY);
        if let Some(ui) = object.get_mut("ui").and_then(|ui| ui.as_object_mut()) {
            ui.remove(WGPU_BACKEND_PREFERENCE_KEY);
        }
    }
    serde_json::to_string(&document).unwrap_or_else(|_| text.to_string())
}

/// Merge the renderer backend choice into the projected preference document.
///
/// `projected` is the store's allowed-leaf projection (exactly what the host
/// persists). The backend leaf is added at the root — or removed when the choice
/// is `None` — so every preference write keeps the one leaf the schema cannot
/// express. A projection that is not a JSON object is an explicit error, never a
/// silently rewritten file.
pub(crate) fn merge_wgpu_backend_into_preference(
    projected: &str,
    backend: Option<&str>,
) -> CadResult<String> {
    let mut document: serde_json::Value = serde_json::from_str(projected).map_err(|error| {
        CadError::InvalidInput(format!("preference projection is not JSON: {error}"))
    })?;
    let object = document.as_object_mut().ok_or_else(|| {
        CadError::InvalidInput("preference projection is not a JSON object".into())
    })?;
    match backend {
        Some(token) => {
            object.insert(
                WGPU_BACKEND_PREFERENCE_KEY.to_string(),
                serde_json::Value::String(token.to_string()),
            );
        }
        None => {
            object.remove(WGPU_BACKEND_PREFERENCE_KEY);
        }
    }
    serde_json::to_string(&document)
        .map_err(|error| CadError::InvalidInput(format!("preference write is not JSON: {error}")))
}

impl HostCore {
    /// The persisted `QPMODE` preference (root `qpMode` leaf, default `-1`).
    pub fn qp_mode(&self) -> i16 {
        self.root_preferences.borrow().qp_mode()
    }

    /// The persisted `QPLOCATION` preference (root `qpLocation` leaf, default
    /// `0`, cursor-dependent).
    pub fn qp_location(&self) -> u8 {
        self.root_preferences.borrow().qp_location()
    }

    /// Apply `QPMODE <mode>`: persist the root `qpMode` leaf and keep the
    /// session mirror in step.
    ///
    /// All-or-nothing: a failed preference write restores the previous root
    /// value and leaves the session mirror untouched, so neither a later status
    /// read nor `SETVAR QPMODE` sees a value the next start would lose.
    pub fn apply_qp_mode(&self, mode: i16) -> CadResult<()> {
        let previous = self.root_preferences.borrow_mut().qp_mode.replace(mode);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().qp_mode = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_qp_mode(i32::from(mode))
            .expect("an i16 QPMODE is always in the accepted range");
        Ok(())
    }

    /// Apply `QPLOCATION <0|1>`: persist the root `qpLocation` leaf and keep the
    /// session mirror in step. All-or-nothing like [`Self::apply_qp_mode`].
    pub fn apply_qp_location(&self, location: u8) -> CadResult<()> {
        if location > 1 {
            return Err(CadError::InvalidInput(
                "qp_location.invalid_value: QPLOCATION needs 0 (cursor-dependent) or 1 (static)"
                    .into(),
            ));
        }
        let previous = self
            .root_preferences
            .borrow_mut()
            .qp_location
            .replace(location);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().qp_location = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_qp_location(location)
            .expect("a validated QPLOCATION cannot be refused");
        Ok(())
    }

    /// Persist one boolean root preference (`navbarVisible`, `viewCubeIn2d`,
    /// `viewCubeIn3d`, `formatNoticeEnabled`).
    ///
    /// The leaf lives outside the `ViewerConfig` schema, so this is the
    /// `apply_wgpu_backend` pattern: keep the live value in memory, write
    /// the whole projected document with the leaf merged in
    /// ([`HostCore::persist_preference`]), and roll the in-memory value back and
    /// return the error when the write fails. Never a success the next start
    /// would lose.
    pub(crate) fn apply_root_flag(
        &self,
        value: &CadSettingValue,
        field: fn(&mut RootPreferences) -> &mut Option<bool>,
    ) -> CadResult<()> {
        let CadSettingValue::Bool(enabled) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let previous = {
            let mut preferences = self.root_preferences.borrow_mut();
            field(&mut preferences).replace(*enabled)
        };
        if let Err(error) = self.persist_preference() {
            *field(&mut self.root_preferences.borrow_mut()) = previous;
            return Err(preference_persist_refusal(&error));
        }
        Ok(())
    }

    /// The persisted `HPASSOC` hatch-associativity switch (root `hatchAssoc`
    /// leaf, default `true` = `1`).
    pub fn hatch_assoc(&self) -> bool {
        self.root_preferences.borrow().hatch_assoc()
    }

    /// The persisted `REFPATHTYPE` default for a new external-reference
    /// attachment (root `refPathType` leaf, default `relative`).
    pub fn ref_path_type(&self) -> cad_db::XrefPathType {
        self.root_preferences.borrow().ref_path_type()
    }

    /// Apply `HPASSOC 0|1`: persist the root `hatchAssoc` leaf and keep the
    /// session mirror the HATCH creation path reads in step.
    ///
    /// All-or-nothing: a failed preference write restores the previous root
    /// value and leaves the session mirror untouched, so neither a later status
    /// read nor a new HATCH sees a value that would disappear on restart.
    pub fn apply_hatch_assoc(&self, enabled: bool) -> CadResult<()> {
        let previous = self
            .root_preferences
            .borrow_mut()
            .hatch_assoc
            .replace(enabled);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().hatch_assoc = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_hatch_assoc(enabled);
        Ok(())
    }

    /// The persisted `VPLAYEROVERRIDESMODE` gate (root `vplayerOverridesMode`
    /// leaf, default `true` = `1`).
    pub fn vplayer_overrides_mode(&self) -> bool {
        self.root_preferences.borrow().vplayer_overrides_mode()
    }

    /// Apply `VPLAYEROVERRIDESMODE 0|1`: persist the root
    /// `vplayerOverridesMode` leaf and keep the session mirror the display
    /// build reads in step.
    ///
    /// All-or-nothing: a failed preference write restores the previous root
    /// value and leaves the session mirror untouched, so neither a later status
    /// read nor a display/plot frame sees a value that would disappear on
    /// restart. `0` only suppresses the effect of viewport overrides; it never
    /// prevents storing them.
    pub fn apply_vplayer_overrides_mode(&self, enabled: bool) -> CadResult<()> {
        let previous = self
            .root_preferences
            .borrow_mut()
            .vplayer_overrides_mode
            .replace(enabled);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().vplayer_overrides_mode = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_vplayer_overrides_mode(enabled);
        Ok(())
    }

    /// The persisted `ZOOMWHEEL` direction (root `zoomWheel` leaf, default
    /// `false` = `0`: wheel forward zooms in, backward zooms out).
    pub fn zoom_wheel(&self) -> bool {
        self.root_preferences.borrow().zoom_wheel()
    }

    /// Apply `ZOOMWHEEL 0|1`: persist the root `zoomWheel` leaf and keep the
    /// session mirror the host's wheel handler reads in step.
    ///
    /// All-or-nothing: a failed preference write restores the previous root
    /// value and leaves the session mirror untouched, so neither a later
    /// `SETVAR` read nor the next wheel notch sees a value that would disappear
    /// on restart. The drawing is never touched.
    pub fn apply_zoom_wheel(&self, reversed: bool) -> CadResult<()> {
        let previous = self
            .root_preferences
            .borrow_mut()
            .zoom_wheel
            .replace(reversed);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().zoom_wheel = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_zoom_wheel_reversed(reversed);
        Ok(())
    }

    /// The persisted `LAYEREVALCTL` switch (root `layerEvalCtl` leaf, default
    /// `true` = `1`). Stored and reported only.
    pub fn layer_eval_ctl(&self) -> bool {
        self.root_preferences.borrow().layer_eval_ctl()
    }

    /// Apply `LAYEREVALCTL 0|1`: persist the root `layerEvalCtl` leaf and keep
    /// the session mirror in step. All-or-nothing like [`Self::apply_hatch_assoc`].
    pub fn apply_layer_eval_ctl(&self, enabled: bool) -> CadResult<()> {
        let previous = self
            .root_preferences
            .borrow_mut()
            .layer_eval_ctl
            .replace(enabled);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().layer_eval_ctl = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_layer_eval_ctl(enabled);
        Ok(())
    }

    /// The persisted `SHOWLAYERUSAGE` switch (root `showLayerUsage` leaf,
    /// default `false` = `0`).
    pub fn show_layer_usage(&self) -> bool {
        self.root_preferences.borrow().show_layer_usage()
    }

    /// Apply `SHOWLAYERUSAGE 0|1`: persist the root `showLayerUsage` leaf and
    /// keep the session mirror the Layers palette reads in step. All-or-nothing
    /// like [`Self::apply_hatch_assoc`].
    pub fn apply_show_layer_usage(&self, enabled: bool) -> CadResult<()> {
        let previous = self
            .root_preferences
            .borrow_mut()
            .show_layer_usage
            .replace(enabled);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().show_layer_usage = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_show_layer_usage(enabled);
        Ok(())
    }

    /// Apply the Tool Palettes View Options preference: validate the strict
    /// JSON-text payload, persist the root `toolPalettesView` leaf and keep the
    /// in-memory mirror in step.
    ///
    /// All-or-nothing: a failed preference write restores the previous root
    /// value and returns the real persistence error, so `cad_settings` never
    /// reports a view the next start would lose. The drawing is never touched.
    pub(crate) fn apply_tool_palettes_view(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Text(text) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let Some(view) = ToolPalettesViewSettings::parse_json(text) else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let previous = self
            .root_preferences
            .borrow_mut()
            .tool_palettes_view
            .replace(view);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().tool_palettes_view = previous;
            return Err(preference_persist_refusal(&error));
        }
        Ok(())
    }

    /// Persist the ViewCube display bitmask (root `navvcubeDisplay`).
    pub(crate) fn apply_navvcube_display(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Number(display) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        if *display > 3 {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        }
        let previous = self
            .root_preferences
            .borrow_mut()
            .navvcube_display
            .replace(*display);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().navvcube_display = previous;
            return Err(preference_persist_refusal(&error));
        }
        Ok(())
    }

    /// Apply the UI theme: persist the root `theme` leaf **and** the two canvas
    /// backgrounds the theme names.
    ///
    /// All-or-nothing: the backgrounds are written first (a failure restores the
    /// one already written and leaves the theme leaf untouched), then the theme
    /// leaf; if that write fails both backgrounds are restored from the values
    /// captured before the call. The function never returns `Ok` with only part
    /// of the theme applied.
    pub(crate) fn apply_theme(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Text(token) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        if !THEME_VALUES.contains(&token.as_str()) {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        }
        let (previous_model, previous_paper) = {
            let store = self.viewer_config.borrow();
            let effective = store.effective();
            (
                effective.view.background.model.to_hex(),
                effective.view.background.paper.to_hex(),
            )
        };
        let colour = if token == "light" {
            THEME_LIGHT_BACKGROUND
        } else {
            THEME_DARK_BACKGROUND
        };
        let background = |value: &str| CadSettingValue::Text(value.to_string());
        // 1. Model background. A failure here changes nothing durable: the write
        //    path restores its own store snapshot.
        self.apply_background_preference("model", &background(colour))?;
        // 2. Paper background. A failure restores the model background.
        if let Err(error) = self.apply_background_preference("paper", &background(colour)) {
            let _ = self.apply_background_preference("model", &background(&previous_model));
            return Err(error);
        }
        // 3. The theme leaf itself. A failure restores both backgrounds.
        let previous_theme = self
            .root_preferences
            .borrow_mut()
            .theme
            .replace(token.clone());
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().theme = previous_theme;
            let _ = self.apply_background_preference("model", &background(&previous_model));
            let _ = self.apply_background_preference("paper", &background(&previous_paper));
            return Err(preference_persist_refusal(&error));
        }
        Ok(())
    }
}
