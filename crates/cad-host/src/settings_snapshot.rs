//! The effective settings snapshot an Options dialog reads.
//!
//! Split out of [`crate::settings`] so both files stay inside the file-size gate;
//! the closed key table, its validation and the write path stay there.
use super::*;
use crate::settings::ToolPalettesViewSettings;

/// The effective settings an Options dialog reads.
///
/// Derived from the effective config (defaults, then `config.json`, then the
/// host-allowed `preference.json`) plus the live session state. `fonts_dir` is
/// the directory actually used for font loading; `fonts_dir_override` is the
/// persisted choice behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct HostSettings {
    pub grid: bool,
    pub axes: bool,
    pub selection_highlight: bool,
    pub snap_hints: bool,
    pub plot_format: String,
    /// Whether a PDF plot writes per-layer optional-content groups
    /// (`ui.export.pdfIncludeLayers`, default `false`).
    pub pdf_include_layers: bool,
    /// ACIS payload version for a Save-As (`ui.export.acisVersion`): `"7.0"`
    /// (default) or `"21.0"`. Selects the payload header version only; it never
    /// changes which bodies are exportable.
    pub acis_version: String,
    /// DXF container version for a Save-As (`ui.export.dxfVersion`): `"2010"`
    /// (default), `"2013"` or `"2018"`. A DWG is always AC1032 (R2018) because
    /// the DWG writer's version derives from the document.
    pub dxf_version: String,
    pub snap_enabled: bool,
    pub hover_preview: bool,
    /// `SNAP` (grid snap, F9) session switch. `false` until the user turns it on.
    pub grid_snap_enabled: bool,
    /// `ORTHO` (F8) drafting-constraint session switch.
    pub ortho_enabled: bool,
    /// `SNAPUNIT` session spacing in drawing units
    /// ([`cad_app::DEFAULT_SNAP_SPACING`] until the user sets one).
    pub snap_spacing: f64,
    /// 2D input scheme: `true` means a primary-button drag pans instead of
    /// box-selecting (`interaction.leftDragPans`, default `false`).
    pub left_drag_pans: bool,
    /// 3D orbit sensitivity as a percentage of the host's base rate
    /// (`interaction.orbitSensitivityPercent`, default `100`, valid
    /// `25.0..=200.0`).
    pub orbit_sensitivity_percent: f64,
    /// 3D orbit pole policy token (`interaction.orbitPoleMode`): `"clamp"`
    /// (default), `"free"` or `"roll"`. Read per gesture, so a write is live on
    /// the next drag.
    pub orbit_pole_mode: String,
    /// Two-finger pan commit threshold in CSS pixels
    /// (`interaction.pinchPanDeadzonePx`, default `8`, valid `2..=48`). The
    /// chrome's pointer binding reads it; the host only persists and reports it.
    pub pinch_pan_deadzone_px: u32,
    /// Two-finger zoom commit threshold in CSS pixels
    /// (`interaction.pinchZoomDeadzonePx`, default `8`, valid `2..=48`).
    pub pinch_zoom_deadzone_px: u32,
    /// Whether a committed two-finger gesture may switch pan/zoom mid-gesture
    /// (`interaction.pinchSwitchChannel`, default `false`).
    pub pinch_switch_channel: bool,
    /// AutoCAD `DYNMODE` (`interaction.dynMode`, default `3`): `0` off, `1`
    /// pointer input, `2` dimensional input, `3` both.
    pub dyn_mode: u8,
    /// AutoCAD `DYNPROMPT` (`interaction.dynamicPrompt`, default `true`):
    /// whether the near-cursor prompt is shown while dynamic input is on. The
    /// pointer and dimensional halves are governed by [`Self::dyn_mode`] alone.
    pub dynamic_prompt: bool,
    /// AutoCAD `DYNPIVIS` (`interaction.dynPiVis`, default `1`): `0` only
    /// while typing at a point prompt, `1` automatically at a point prompt,
    /// `2` always.
    pub dyn_pi_vis: u8,
    /// AutoCAD `DYNPICOORDS` (`interaction.dynPiCoords`, default `0`): `0`
    /// relative, `1` absolute coordinates for the second/next pointer point.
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
    /// Canonical lower-case `#rrggbb` of the model-space background.
    pub background_model: String,
    /// Canonical lower-case `#rrggbb` of the paper-space background.
    pub background_paper: String,
    /// Crosshair total span as an integer percentage of the viewport
    /// (`1..=100`); equal arms about the cursor, clipped at the edges.
    pub crosshair_percent: u32,
    /// Pickbox half-side in logical pixels (`1..=50`, the AutoCAD `PICKBOX`
    /// option).
    pub pickbox_size: u32,
    /// Object-snap aperture in logical pixels (`1..=50`, the AutoCAD `APERTURE`
    /// option).
    pub aperture_size: u32,
    /// Grip display limit (`view.grip.objLimit`, the AutoCAD `GRIPOBJLIMIT`
    /// system variable): grips are hidden when more than this many objects are
    /// selected. `0` is "no limit" (grips are always displayed), `100` is the
    /// initial value and `32767` the accepted ceiling.
    pub grip_obj_limit: u32,
    /// Grip square size in **logical pixels** (`view.grip.size`, the AutoCAD
    /// `GRIPSIZE` option): the square a handle is drawn with and the square a
    /// press grabs. `5` is the initial value and `1..=255` the accepted range;
    /// `0` is refused (a zero-size square would draw nothing and be unhittable).
    pub grip_size: u32,
    /// GPU memory budget as an integer percentage of the graphics card's memory
    /// (`10..=80`). A budget for CAD rendering, not the card's total memory.
    pub gpu_budget_percent: u32,
    /// Accelerated GPU storage opt-out (`view.gpuStorage.disabled`, default
    /// `true`): `true` means the renderer keeps no vertex-stage storage copy of
    /// the scene and draws with the universal per-run path. The tier is chosen
    /// per device, so a change applies at the next device attach.
    pub gpu_storage_disabled: bool,
    /// Canvas anti-aliasing token (`view.msaa.mode`): `"off"`, `"2x"` or `"4x"`
    /// (default `"4x"`). The host resolves it to the frame's sample count
    /// (`1`/`2`/`4`) when it publishes the next view snapshot.
    pub msaa_mode: String,
    /// Stored edge segments one import may emit (`import.maxMeshEdges`):
    /// `100_000..=100_000_000`, default `16_000_000`. Read by the next open.
    pub import_max_mesh_edges: u32,
    /// Renderer graphics backend: one of [`WGPU_BACKEND_VALUES`], `"auto"` when
    /// the user never chose one. Takes effect on the next presenter
    /// construction (the renderer backend cannot change inside a live surface).
    pub wgpu_backend: String,
    /// UI theme: one of [`THEME_VALUES`], `"dark"` when the user never chose one.
    /// Applying a theme also writes the model/paper canvas backgrounds
    /// ([`THEME_DARK_BACKGROUND`] / [`THEME_LIGHT_BACKGROUND`]).
    pub theme: String,
    /// Navigation-bar visibility (root `navbarVisible` leaf, default `true`).
    pub navbar_visible: bool,
    /// ViewCube display bitmask `0..=3` (root `navvcubeDisplay` leaf, default
    /// `3` = both view classes). Bit 1 is the 3D class, bit 2 the 2D class.
    pub navvcube_display: u32,
    /// ViewCube visibility in 2D views (root `viewCubeIn2d` leaf, default
    /// `true`).
    pub view_cube_in_2d: bool,
    /// ViewCube visibility in 3D views (root `viewCubeIn3d` leaf, default
    /// `true`).
    pub view_cube_in_3d: bool,
    /// Reverse-engineered-format notice (root `formatNoticeEnabled` leaf, default
    /// `true`): `true` shows the post-open hint for reverse-engineered formats,
    /// `false` silences it. The React shell is the only consumer.
    pub format_notice_enabled: bool,
    /// Xref path-type default for a new external-reference attachment (root
    /// `refPathType` leaf, default `relative`): `"full"`, `"relative"` or
    /// `"none"`. A user preference, never drawing data.
    pub ref_path_type: String,
    /// `ZOOMWHEEL` mouse-wheel zoom direction (root `zoomWheel` leaf, default
    /// `false` = `0`): `false` zooms in when the wheel rolls forward and zooms
    /// out when it rolls backward; `true` reverses the direction. The host's
    /// wheel handler reads the session mirror, so a write is live on the next
    /// notch; the drawing is untouched.
    pub zoom_wheel: bool,
    /// Tool Palettes View Options (root `toolPalettesView` leaf, default
    /// `iconWithText` / `medium` / `currentPalette`): the three display choices
    /// the React palette's View Options dialog reads and writes through
    /// `cad_settings` / `cad_set_setting`. A user preference, never drawing data.
    pub tool_palettes_view: ToolPalettesViewSettings,
    /// Drawing unit token (`ui.units.drawingUnit`): `drawing` (default), `mm`,
    /// `cm`, `m`, `in` or `ft`.
    pub drawing_unit: String,
    /// Display unit token (`ui.units.displayUnit`), the same closed set. A typed
    /// token over the untyped `drawing` source is refused by the schema.
    pub display_unit: String,
    /// Decimal places the display uses (`ui.units.decimalPlaces`, `0..=8`).
    pub unit_precision: u32,
    /// Recovery-snapshot interval in seconds (`ui.recovery.intervalSeconds`,
    /// `0..=3600`); `0` disables the writes.
    pub recovery_interval: u32,
    /// The CAD font directory actually used for font loading: `--fonts-dir`
    /// when given, else a usable persisted `ui.paths.fontsDir`, else the first
    /// discovered candidate. `None` when nothing resolves and no explicit path
    /// was configured.
    pub fonts_dir: Option<String>,
    /// The persisted font-directory choice (`ui.paths.fontsDir`), `None` when
    /// the user never chose one or cleared it. This is the **editable** value.
    pub fonts_dir_override: Option<String>,
    /// Whether [`Self::fonts_dir_override`] no longer names a usable directory,
    /// so the Options row can show `options.status.fontsDirMissing` for the saved
    /// value. The directory in use is still [`Self::fonts_dir`] (the CLI value or
    /// the discovered default). `false` when nothing was ever chosen.
    pub fonts_dir_missing: bool,
    /// Support File Search Path list (root `supportFileSearchPaths` leaf,
    /// default empty): user-ordered folders searched for support files. Never
    /// drawing data and never a fabricated product default list.
    pub support_file_search_paths: Vec<String>,
    /// Local Quick Properties customization (root `quickPropertiesCustomization`
    /// object, default applied when uncustomised). The projection carries the
    /// effective `general`/`types` plus the host-owned closed vocabularies so
    /// the React dialog and the `QPMODE=2` filter never keep a second list.
    pub quick_properties_customization:
        crate::quick_properties_customization::QuickPropertiesCustomizationView,
    /// Profiles view (root `profiles` preference): the current profile name
    /// and the available profile summaries. Settings values are host-owned and
    /// never broadcast on this wire.
    pub profiles: crate::profiles::ProfilesView,
}

impl HostCore {
    /// The effective Quick Properties palette preferences
    /// (`ui.quickProperties.*`, defaults applied).
    pub fn quick_properties_config(&self) -> cad_app::viewer_config::QuickPropertiesConfig {
        self.viewer_config.borrow().effective().ui.quick_properties
    }

    /// The effective settings snapshot (never a guess: config + live session).
    pub fn settings(&self) -> HostSettings {
        let (
            grid,
            axes,
            selection_highlight,
            snap_hints,
            plot_format,
            background_model,
            background_paper,
            crosshair_percent,
            pickbox_size,
            aperture_size,
            grip_obj_limit,
            grip_size,
            gpu_budget_percent,
            gpu_storage_disabled,
            msaa_mode,
        ) = {
            let store = self.viewer_config.borrow();
            let effective = store.effective();
            (
                effective.view.overlays.grid,
                effective.view.overlays.axes,
                effective.view.overlays.selection_highlight,
                effective.view.overlays.snap_hints,
                effective.ui.export.plot_format.as_str().to_string(),
                effective.view.background.model.to_hex(),
                effective.view.background.paper.to_hex(),
                effective.view.crosshair.size_percent,
                effective.view.pickbox.size_pixels,
                effective.view.aperture.size_pixels,
                effective.view.grip.obj_limit,
                effective.view.grip.size,
                effective.view.gpu_budget.percent,
                effective.view.gpu_storage.disabled,
                effective.view.msaa.mode.as_token().to_string(),
            )
        };
        // A plain preference (no session state): the gesture reads the effective
        // config, so the snapshot reports it directly.
        let left_drag_pans = self
            .viewer_config
            .borrow()
            .effective()
            .interaction
            .left_drag_pans;
        let (
            pinch_pan_deadzone_px,
            pinch_zoom_deadzone_px,
            pinch_switch_channel,
            dyn_mode,
            dynamic_prompt,
        ) = {
            let store = self.viewer_config.borrow();
            let interaction = &store.effective().interaction;
            (
                interaction.pinch_pan_deadzone_px,
                interaction.pinch_zoom_deadzone_px,
                interaction.pinch_switch_channel,
                interaction.dyn_mode.unwrap_or(3),
                interaction.dynamic_prompt.unwrap_or(true),
            )
        };
        let dyn_input = {
            let store = self.viewer_config.borrow();
            store.effective().interaction.dyn_input_settings()
        };
        let (acis_version, dxf_version, pdf_include_layers) = {
            let store = self.viewer_config.borrow();
            let export = &store.effective().ui.export;
            (
                export.acis_version.label().to_string(),
                export.dxf_version.label().to_string(),
                export.pdf_include_layers,
            )
        };
        let orbit_sensitivity_percent = self.orbit_sensitivity_percent();
        let orbit_pole_mode = self.orbit_pole_mode().token().to_string();
        // The units the **document** really carries are the ones in effect: a
        // `.ymodel` open installs the header's units, so the config preference is
        // only the value a write applies (and the fallback when no document is
        // open). Reporting the preference over a differing header would show a
        // unit that is not what the coordinates mean.
        let (drawing_unit, display_unit, unit_precision) = {
            let controller = self.controller.borrow();
            let from_document = controller
                .application
                .workspace
                .documents
                .get(&controller.document_id)
                .map(|document| &document.units);
            match from_document {
                Some(units) => (
                    cad_app::viewer_config::UnitToken::from_unit(&units.source)
                        .as_token()
                        .to_string(),
                    cad_app::viewer_config::UnitToken::from_unit(&units.display)
                        .as_token()
                        .to_string(),
                    u32::from(units.decimal_places),
                ),
                None => {
                    let store = self.viewer_config.borrow();
                    let units = store.effective().ui.units;
                    (
                        units.drawing_unit.as_token().to_string(),
                        units.display_unit.as_token().to_string(),
                        u32::from(units.decimal_places),
                    )
                }
            }
        };
        // The recovery interval is not document state: it is exactly the
        // effective preference the tick reads.
        let recovery_interval = self
            .viewer_config
            .borrow()
            .effective()
            .ui
            .recovery
            .interval_seconds;
        let (snap_enabled, hover_preview, grid_snap_enabled, ortho_enabled, snap_spacing) = {
            let controller = self.controller.borrow();
            (
                controller.snap_enabled(),
                controller.hover_preview_enabled(),
                controller.snap_grid_enabled(),
                controller.ortho_enabled(),
                controller.snap_spacing(),
            )
        };
        let import_max_mesh_edges = self
            .viewer_config
            .borrow()
            .effective()
            .import
            .max_mesh_edges;
        HostSettings {
            grid,
            axes,
            selection_highlight,
            snap_hints,
            plot_format,
            pdf_include_layers,
            acis_version,
            dxf_version,
            snap_enabled,
            hover_preview,
            grid_snap_enabled,
            ortho_enabled,
            snap_spacing,
            left_drag_pans,
            orbit_sensitivity_percent,
            orbit_pole_mode,
            pinch_pan_deadzone_px,
            pinch_zoom_deadzone_px,
            pinch_switch_channel,
            dyn_mode,
            dynamic_prompt,
            dyn_pi_vis: dyn_input.pi_vis,
            dyn_pi_coords: dyn_input.pi_coords,
            dyn_pi_format: dyn_input.pi_format,
            dyn_digrip: dyn_input.digrip,
            dyn_di_vis: dyn_input.di_vis,
            dyn_tooltips: dyn_input.tooltips,
            dyn_info_tips: dyn_input.info_tips,
            background_model,
            background_paper,
            crosshair_percent,
            pickbox_size,
            aperture_size,
            grip_obj_limit,
            grip_size,
            gpu_budget_percent,
            gpu_storage_disabled,
            msaa_mode,
            import_max_mesh_edges,
            wgpu_backend: normalize_wgpu_backend(self.wgpu_backend.borrow().as_deref()).to_string(),
            // The six host-owned appearance/navigation/notice leaves live outside
            // the `ViewerConfig` schema; the documented defaults apply when the
            // user never chose one.
            theme: {
                let preferences = self.root_preferences.borrow();
                preferences.theme().to_string()
            },
            navbar_visible: self.root_preferences.borrow().navbar_visible(),
            navvcube_display: self.root_preferences.borrow().navvcube_display(),
            view_cube_in_2d: self.root_preferences.borrow().view_cube_in_2d(),
            view_cube_in_3d: self.root_preferences.borrow().view_cube_in_3d(),
            format_notice_enabled: self.root_preferences.borrow().format_notice_enabled(),
            ref_path_type: self
                .root_preferences
                .borrow()
                .ref_path_type()
                .as_str()
                .to_string(),
            zoom_wheel: self.root_preferences.borrow().zoom_wheel(),
            tool_palettes_view: self.root_preferences.borrow().tool_palettes_view(),
            drawing_unit,
            display_unit,
            unit_precision,
            recovery_interval,
            // `--fonts-dir` > usable persisted `ui.paths.fontsDir` > discovery.
            // The persisted choice is reported separately so the Options row can
            // show what the user picked even when it is stale.
            fonts_dir: self
                .effective_fonts_dir()
                .map(|path| path.display().to_string()),
            fonts_dir_override: self.fonts_dir_override(),
            fonts_dir_missing: self.fonts_dir_is_missing(),
            support_file_search_paths: self.root_preferences.borrow().support_file_search_paths(),
            quick_properties_customization: self.quick_properties_customization_view(),
            profiles: self.profiles_view(),
        }
    }

    /// The effective `DYNMODE` (`0..=3`), default `3`.
    pub fn dyn_mode(&self) -> u8 {
        self.viewer_config
            .borrow()
            .effective()
            .interaction
            .dyn_mode
            .unwrap_or(3)
    }

    /// The effective `DYNPROMPT`, default `true`.
    pub fn dynamic_prompt(&self) -> bool {
        self.viewer_config
            .borrow()
            .effective()
            .interaction
            .dynamic_prompt
            .unwrap_or(true)
    }

    /// The seven dynamic-input preference values with their documented defaults
    /// (`DYNPIVIS`/`DYNPICOORDS`/`DYNPIFORMAT`/`DYNDIGRIP`/`DYNDIVIS`/
    /// `DYNTOOLTIPS`/`DYNINFOTIPS`).
    ///
    /// Read from the effective preference, like [`Self::dyn_mode`]: the session
    /// mirror is seeded from these values and `SETVAR`/`SYSVDLG` writes sync back
    /// through the same settings path, so the status projection and
    /// `cad_settings` report one authority.
    pub fn dyn_input_settings(&self) -> cad_app::DynInputSettings {
        self.viewer_config
            .borrow()
            .effective()
            .interaction
            .dyn_input_settings()
    }
}
