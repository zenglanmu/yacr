//! Typed settings wire surface for the Options dialog.
//!
//! The session exposes the same closed key surface the host persists; it adds
//! no second validation and no raw-JSON entry point. A UI writes one typed
//! key/value pair, the host validates it against the closed table, persists the
//! matching preference leaf and applies it to the live scene/session.

use serde::{Deserialize, Serialize};

use super::diagnostics::cad_error_text;
use super::CadSession;

pub use cad_host::QuickPropertiesCustomizationView;
pub use cad_host::{
    CadSettingKey, CadSettingValue, HostSettings, ProfilesView, ToolPalettesViewSettings,
    SETTINGS_INVALID_PLOT_FORMAT, SETTINGS_INVALID_VALUE, SETTINGS_UNKNOWN_KEY,
};

/// Default xref path-type token for an older host snapshot that omits the
/// additive `refPathType` field.
fn default_ref_path_type() -> String {
    "relative".to_string()
}

fn default_dxf_version() -> String {
    "2010".to_string()
}

fn default_acis_version() -> String {
    "7.0".to_string()
}

/// The effective settings an Options dialog reads and writes.
///
/// A flat camelCase wire object (like the status/session types). `fontsDir` is
/// the font directory actually used and `fontsDirOverride` the persisted choice
/// behind it; both are omitted when the carrier cannot answer them (the Web
/// `dom-canvas` host has no local font directory), which renders the row
/// disabled rather than inventing a path. The other fields correspond
/// to [`CadSettingKey`] (`fontsDir` included), the two
/// backgrounds as canonical `#rrggbb` strings, the crosshair and the GPU memory
/// budget as integer percentages, the pickbox/aperture as integer pixel counts,
/// the canvas anti-aliasing as one of `off`/`2x`/`4x`, the grip square size as an
/// integer logical-pixel count, the snap spacing as a real
/// number of drawing units, the orbit sensitivity as
/// a real percentage of the host's base rate, the graphics backend as
/// one of `auto`/`vulkan`/`dx12`, the theme as `dark`/`light`, the
/// navigation/ViewCube switches as their host-owned values, the drawing/display
/// units as their schema tokens, and the unit precision / recovery interval as
/// integers. `refPathType` is the xref path-type default (`full`/`relative`/
/// `none`, default `relative`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CadSettings {
    pub grid: bool,
    pub axes: bool,
    pub selection_highlight: bool,
    pub snap_hints: bool,
    /// `"svg"` or `"pdf"` only.
    pub plot_format: String,
    /// DXF container written by the next Save-As (`ui.export.dxfVersion`):
    /// `"2010"`, `"2013"` or `"2018"`. An older host that omits the additive
    /// field decodes to the documented `"2010"` default.
    #[serde(default = "default_dxf_version")]
    pub dxf_version: String,
    /// ACIS payload version written by the next Save-As
    /// (`ui.export.acisVersion`): `"7.0"` or `"21.0"`. An older host that omits
    /// the additive field decodes to the documented `"7.0"` default.
    #[serde(default = "default_acis_version")]
    pub acis_version: String,
    /// Whether a PDF plot writes per-layer optional-content groups
    /// (`ui.export.pdfIncludeLayers`, default `false`).
    pub pdf_include_layers: bool,
    pub snap_enabled: bool,
    pub hover_preview: bool,
    /// `SNAP` (grid snap, F9) session switch, persisted as
    /// `interaction.gridSnapEnabled`.
    pub grid_snap_enabled: bool,
    /// `ORTHO` (F8) session switch, persisted as `interaction.orthoEnabled`.
    pub ortho_enabled: bool,
    /// `SNAPUNIT` session spacing in drawing units, persisted as
    /// `interaction.snapSpacing`. Finite and strictly positive.
    pub snap_spacing: f64,
    /// 2D input scheme: when `true`, a primary-button drag in the 2D view pans
    /// instead of box-selecting. Persisted as `interaction.leftDragPans`,
    /// default `false`.
    pub left_drag_pans: bool,
    /// 3D orbit sensitivity as a **percentage** of the host's base rate: `100`
    /// (the default) is the base rate, `50` halves the rotation per logical
    /// pixel and `200` doubles it. Persisted as
    /// `interaction.orbitSensitivityPercent`. Finite and `25.0..=200.0`; the
    /// preference is read per gesture, so a write is live on the next drag.
    pub orbit_sensitivity_percent: f64,
    /// 3D orbit pole policy ([`cad_app::OrbitPoleMode`]): `"clamp"` (the
    /// default), `"free"` or `"roll"`. Persisted as `interaction.orbitPoleMode`,
    /// read live on the next drag.
    pub orbit_pole_mode: String,
    /// Two-finger pan commit threshold in CSS pixels
    /// (`interaction.pinchPanDeadzonePx`, default `8`, valid `2..=48`).
    pub pinch_pan_deadzone_px: u32,
    /// Two-finger zoom commit threshold in CSS pixels
    /// (`interaction.pinchZoomDeadzonePx`, default `8`, valid `2..=48`).
    pub pinch_zoom_deadzone_px: u32,
    /// Whether a committed two-finger gesture may switch pan/zoom mid-gesture
    /// (`interaction.pinchSwitchChannel`, default `false`).
    pub pinch_switch_channel: bool,
    /// AutoCAD `DYNMODE` (`interaction.dynMode`, default `3`): `0` off, `1`
    /// pointer input (coordinate tooltips), `2` dimensional input (distance/angle
    /// tooltips), `3` both. This closed set is `0..=3`; the official negative
    /// "off but remembered" value is not represented by this build's wire.
    /// Dynamic prompts are a separate `DYNPROMPT` switch, not mode `2`. The React
    /// shell reads it from `cad_status.dynMode` and writes the `dynMode` setting.
    pub dyn_mode: u8,
    /// AutoCAD `DYNPROMPT` (`interaction.dynamicPrompt`, default `true`):
    /// whether the near-cursor prompt is shown while dynamic input is on
    /// (`DYNMODE` 1, 2 or 3). Independent of [`Self::dyn_mode`]'s pointer and
    /// dimensional halves.
    pub dynamic_prompt: bool,
    /// AutoCAD `DYNPIVIS` (`interaction.dynPiVis`, default `1`): `0` only
    /// while typing at a point prompt, `1` automatically at a point prompt,
    /// `2` always.
    pub dyn_pi_vis: u8,
    /// AutoCAD `DYNPICOORDS` (`interaction.dynPiCoords`, default `0`): `0`
    /// relative, `1` absolute for the second/next pointer point.
    pub dyn_pi_coords: u8,
    /// AutoCAD `DYNPIFORMAT` (`interaction.dynPiFormat`, default `0`): `0`
    /// polar, `1` Cartesian for the second/next pointer point.
    pub dyn_pi_format: u8,
    /// AutoCAD `DYNDIGRIP` (`interaction.dynDigrip`, default `31`): bitcode of
    /// the dynamic dimensions shown while stretching grips.
    pub dyn_digrip: u8,
    /// AutoCAD `DYNDIVIS` (`interaction.dynDiVis`, default `1`): how many
    /// dynamic dimensions are shown while stretching grips.
    pub dyn_di_vis: u8,
    /// AutoCAD `DYNTOOLTIPS` (`interaction.dynTooltips`, default `1`): `0`
    /// only dynamic-input value fields, `1` all drafting tooltips.
    pub dyn_tooltips: u8,
    /// AutoCAD `DYNINFOTIPS` (`interaction.dynInfoTips`, default `1`): `0`
    /// hides the Shift/Ctrl grip tips, `1` displays them.
    pub dyn_info_tips: u8,
    /// Model-space canvas background, canonical lower-case `#rrggbb`.
    pub background_model: String,
    /// Paper-space canvas background, canonical lower-case `#rrggbb`.
    pub background_paper: String,
    /// Crosshair total span as an integer percentage of the viewport (`1..=100`),
    /// split into equal arms about the cursor and clipped at the edges.
    pub crosshair_percent: u32,
    /// Pickbox half-side in logical pixels (`1..=50`, the AutoCAD `PICKBOX`
    /// option).
    pub pickbox_size: u32,
    /// Object-snap aperture in logical pixels (`1..=50`, the AutoCAD `APERTURE`
    /// option).
    pub aperture_size: u32,
    /// Grip display limit (`view.grip.objLimit`, the AutoCAD `GRIPOBJLIMIT`
    /// system variable, default `100`): grips are hidden when more than this
    /// many objects are selected, `0` = no limit, `32767` is the ceiling.
    pub grip_obj_limit: u32,
    /// Grip square size in **logical pixels** (`view.grip.size`, the AutoCAD
    /// `GRIPSIZE` option, default `5`, valid `1..=255`): the square a handle is
    /// drawn with **and** the square a press grabs. The host derives both from
    /// this one value, so a larger setting draws and hits a larger square.
    pub grip_size: u32,
    /// GPU memory budget as an integer percentage of the graphics card's memory
    /// (`10..=80`): a budget for CAD rendering, not the card's total memory.
    pub gpu_budget_percent: u32,
    /// Accelerated GPU storage opt-out (`view.gpuStorage.disabled`, default
    /// `true`). `true` keeps the universal per-run renderer and allocates no
    /// vertex-stage storage copy; `false` lets a capable device build the pulled
    /// accelerated organisation. Applies at the next device attach.
    pub gpu_storage_disabled: bool,
    /// Canvas anti-aliasing (`view.msaa.mode`): `"off"`, `"2x"` or `"4x"`
    /// (default `"4x"`). The host resolves the token to the renderer's sample
    /// count (`1`/`2`/`4`) on the next frame; `off` is exactly one sample.
    pub msaa_mode: String,
    /// Stored edge segments one import may emit (`import.maxMeshEdges`):
    /// `100000..=100000000`, default `16000000`. Read by the next open; an open
    /// already in flight keeps the budget it started with.
    pub import_max_mesh_edges: u32,
    /// Graphics backend preference: `"auto"` (default), `"vulkan"` or `"dx12"`.
    ///
    /// Deliberately the **snake_case** wire key, unlike every other field: the
    /// `cad_set_setting` key and the persisted `preference.json` leaf are the
    /// same `wgpu_backend`, so the read field and the write key cannot drift
    /// apart. Takes effect on the next presenter construction.
    #[serde(rename = "wgpu_backend")]
    pub wgpu_backend: String,
    /// UI theme: `"dark"` (default) or `"light"`
    /// (root `preference.json` leaf `theme`).
    pub theme: String,
    /// Navigation-bar visibility (root leaf `navbarVisible`, default `true`).
    pub navbar_visible: bool,
    /// ViewCube display bitmask `0..=3` (root leaf `navvcubeDisplay`, default
    /// `3`). Bit 1 is the 3D view class, bit 2 the 2D view class.
    pub navvcube_display: u32,
    /// ViewCube visibility in 2D views (root leaf `viewCubeIn2d`, default
    /// `true`).
    pub view_cube_in_2d: bool,
    /// ViewCube visibility in 3D views (root leaf `viewCubeIn3d`, default
    /// `true`).
    pub view_cube_in_3d: bool,
    /// Reverse-engineered-format notice (root leaf `formatNoticeEnabled`, default
    /// `true`). When `true` the shell shows the post-open hint that the drawing
    /// came from a reverse-engineered format; `false` silences it. Written with
    /// the same key through `cad_set_setting`.
    pub format_notice_enabled: bool,
    /// Xref path-type default for a new external-reference attachment (root
    /// `refPathType` leaf, default `relative`): `full`, `relative` or `none`.
    /// Written with the same key through `cad_set_setting`. An older host that
    /// omits the additive field decodes to the documented `relative` default.
    #[serde(default = "default_ref_path_type")]
    pub ref_path_type: String,
    /// `ZOOMWHEEL` mouse-wheel zoom direction (root leaf `zoomWheel`, default
    /// `false` = `0`): `false` zooms in when the wheel rolls forward and zooms
    /// out when it rolls backward; `true` reverses the direction. The same
    /// value is the `ZOOMWHEEL` system variable (`SETVAR`/`SYSVDLG`), stored in
    /// the preference file and never in the drawing.
    pub zoom_wheel: bool,
    /// Tool Palettes View Options (root `toolPalettesView` leaf, default
    /// `iconWithText` / `medium` / `currentPalette`): the strict
    /// `{style, size, applyTo}` display preference the palette's View Options
    /// dialog reads and writes. A user preference, never drawing data.
    pub tool_palettes_view: ToolPalettesViewSettings,
    /// Drawing unit of the document's coordinates (`ui.units.drawingUnit`):
    /// `drawing` (default), `mm`, `cm`, `m`, `in` or `ft`.
    pub drawing_unit: String,
    /// Unit lengths are displayed in (`ui.units.displayUnit`), the same closed
    /// token set. A typed token over the `drawing` source is refused.
    pub display_unit: String,
    /// Decimal places the display uses (`ui.units.decimalPlaces`, `0..=8`).
    pub unit_precision: u32,
    /// Recovery-snapshot interval in seconds (`ui.recovery.intervalSeconds`,
    /// `0..=3600`); `0` disables the writes.
    pub recovery_interval: u32,
    /// The font directory actually used for font loading (`--fonts-dir` > a
    /// usable persisted `ui.paths.fontsDir` > discovery), or absent when the
    /// carrier has no local directory (Web) or nothing resolves.
    ///
    /// Omitted rather than `null` when `None`: a carrier that cannot answer the
    /// question must not be read as "answered with an empty value". The Options
    /// dialog renders an omitted key as a disabled row with the missing badge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fonts_dir: Option<String>,
    /// The persisted font-directory choice (`ui.paths.fontsDir`), absent when the
    /// user never chose one, cleared it, or the carrier has no local
    /// filesystem (Web). This is the **editable** value: it is what the row
    /// shows and what `cad_set_setting` writes with the key `fontsDir`.
    ///
    /// A choice that no longer exists is still reported here, while
    /// [`Self::fonts_dir`] carries the directory in use (the CLI value or the
    /// discovered default); [`Self::fonts_dir_missing`] is the row state the
    /// dialog turns into `options.status.fontsDirMissing`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fonts_dir_override: Option<String>,
    /// Support File Search Path list (root `supportFileSearchPaths` leaf,
    /// default empty, never fabricated product folders). The order is the
    /// search order. Always serialized, including the empty list; an older host
    /// that omits it deserializes to the empty list (the field is additive).
    #[serde(default)]
    pub support_file_search_paths: Vec<String>,
    /// Whether [`Self::fonts_dir_override`] no longer names a usable directory.
    ///
    /// `false` when the user never chose one (and on the Web carrier, which has
    /// no saved local directory at all); the font-directory row there is disabled
    /// by the omitted [`Self::fonts_dir`], not by this flag.
    pub fonts_dir_missing: bool,
    /// Local Quick Properties customization (root `quickPropertiesCustomization`
    /// preference, default applied when uncustomised). Omitted when the carrier
    /// does not provide the local customization model (an older host), which the
    /// React dialog reads as "not supported here" and never writes back as an
    /// empty configuration. Carries the effective `general`/`types` plus the
    /// host-owned closed type/key vocabularies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quick_properties_customization: Option<QuickPropertiesCustomizationView>,
    /// Profiles view (root `profiles` preference): current profile name and the
    /// available profile summaries (never the settings snapshots). Always
    /// serialized by this host; an older host that omits the field decodes to an
    /// empty view, which the Options dialog reads as "no profiles reported"
    /// (a neutral dash, never an invented profile name).
    #[serde(default)]
    pub profiles: ProfilesView,
}

impl From<HostSettings> for CadSettings {
    fn from(value: HostSettings) -> Self {
        Self {
            grid: value.grid,
            axes: value.axes,
            selection_highlight: value.selection_highlight,
            snap_hints: value.snap_hints,
            plot_format: value.plot_format,
            dxf_version: value.dxf_version,
            acis_version: value.acis_version,
            pdf_include_layers: value.pdf_include_layers,
            snap_enabled: value.snap_enabled,
            hover_preview: value.hover_preview,
            grid_snap_enabled: value.grid_snap_enabled,
            ortho_enabled: value.ortho_enabled,
            snap_spacing: value.snap_spacing,
            left_drag_pans: value.left_drag_pans,
            orbit_sensitivity_percent: value.orbit_sensitivity_percent,
            orbit_pole_mode: value.orbit_pole_mode,
            pinch_pan_deadzone_px: value.pinch_pan_deadzone_px,
            pinch_zoom_deadzone_px: value.pinch_zoom_deadzone_px,
            pinch_switch_channel: value.pinch_switch_channel,
            dyn_mode: value.dyn_mode,
            dynamic_prompt: value.dynamic_prompt,
            dyn_pi_vis: value.dyn_pi_vis,
            dyn_pi_coords: value.dyn_pi_coords,
            dyn_pi_format: value.dyn_pi_format,
            dyn_digrip: value.dyn_digrip,
            dyn_di_vis: value.dyn_di_vis,
            dyn_tooltips: value.dyn_tooltips,
            dyn_info_tips: value.dyn_info_tips,
            background_model: value.background_model,
            background_paper: value.background_paper,
            crosshair_percent: value.crosshair_percent,
            pickbox_size: value.pickbox_size,
            aperture_size: value.aperture_size,
            grip_obj_limit: value.grip_obj_limit,
            grip_size: value.grip_size,
            gpu_budget_percent: value.gpu_budget_percent,
            gpu_storage_disabled: value.gpu_storage_disabled,
            msaa_mode: value.msaa_mode,
            import_max_mesh_edges: value.import_max_mesh_edges,
            wgpu_backend: value.wgpu_backend,
            theme: value.theme,
            navbar_visible: value.navbar_visible,
            navvcube_display: value.navvcube_display,
            view_cube_in_2d: value.view_cube_in_2d,
            view_cube_in_3d: value.view_cube_in_3d,
            format_notice_enabled: value.format_notice_enabled,
            ref_path_type: value.ref_path_type,
            zoom_wheel: value.zoom_wheel,
            tool_palettes_view: value.tool_palettes_view,
            drawing_unit: value.drawing_unit,
            display_unit: value.display_unit,
            unit_precision: value.unit_precision,
            recovery_interval: value.recovery_interval,
            fonts_dir: value.fonts_dir,
            fonts_dir_override: value.fonts_dir_override,
            fonts_dir_missing: value.fonts_dir_missing,
            support_file_search_paths: value.support_file_search_paths,
            quick_properties_customization: Some(value.quick_properties_customization),
            profiles: value.profiles,
        }
    }
}

impl CadSession {
    /// The current effective settings (config defaults + `config.json` +
    /// `preference.json`, plus the live session switches).
    pub fn settings(&self) -> CadSettings {
        self.core.settings().into()
    }

    /// The import limits every open through this session uses.
    ///
    /// The shared contract for every carrier: `import.maxMeshEdges` from the
    /// effective config, with every other connector budget left at its reader
    /// default. A worker path that builds its own `ImportRequest` must call
    /// this rather than `ImportLimits::default()`.
    pub fn import_limits(&self) -> cad_app::import::ImportLimits {
        self.core.import_limits()
    }

    /// Apply one typed setting and return the new effective snapshot.
    ///
    /// The key/value pair is validated by the host's closed table *before* any
    /// durable write; an unknown key cannot reach this method (the wire parse
    /// rejects it), and a wrong type/format returns the stable refusal code
    /// with no file change.
    pub fn apply_setting(
        &self,
        key: CadSettingKey,
        value: CadSettingValue,
    ) -> Result<CadSettings, String> {
        // Validate here as well so a bad key/value pair returns the stable code
        // as-is (`CadError::InvalidInput` would otherwise render as a Debug
        // wrapper). The host validates again before it persists anything.
        if let Err(code) = key.validate(&value) {
            let text = code.to_string();
            *self.error.borrow_mut() = Some(text.clone());
            return Err(text);
        }
        match self.core.apply_setting(key, value) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(self.settings())
            }
            Err(error) => {
                // Surface a real persistence/live-apply refusal through the
                // session error (and therefore `cad_status.error`), never only
                // in a log line.
                // A host refusal already names its stable code (for example
                // `profiles.not_found` or `profiles.apply_failed: ...`); keep
                // the inner sentence instead of the `InvalidInput(..)` debug
                // wrapper so the Options dialog can map the exact code.
                let text = match &error {
                    cad_domain::CadError::InvalidInput(reason) => reason.clone(),
                    _ => cad_error_text(&error),
                };
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }
}
