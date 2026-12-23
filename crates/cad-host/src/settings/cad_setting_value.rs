#![allow(unused_imports, unused_macros)]
use super::*;

/// A typed setting value: the wire surface carries one boolean, one string, one
/// non-negative integer (a percentage or a pixel count), one real, or one list
/// of strings (the Support File Search Path folders; whole-list atomic writes).
#[derive(Debug, Clone, PartialEq)]
pub enum CadSettingValue {
    Bool(bool),
    Text(String),
    Number(u32),
    /// A real quantity: the [`CadSettingKey::SnapSpacing`] `SNAPUNIT` spacing in
    /// drawing units. Deliberately a separate shape from [`Self::Number`] so an
    /// integer-only leaf can never receive `90.5` and the spacing can carry
    /// `2.5`; the key table decides which of the two a key accepts.
    Real(f64),
    /// A string list, currently the ordered Support File Search Path folders.
    /// A distinct shape so no scalar-only key can receive an array and the list
    /// key cannot receive a scalar; the key table decides which keys accept it.
    TextList(Vec<String>),
}
impl HostCore {
    /// The one interaction tolerance policy the effective config describes.
    ///
    /// Built by [`cad_app::viewer_config::ViewConfig::tolerance_policy`], so the
    /// configuration is turned into a policy in exactly one place. Every pick,
    /// hover and snap path reads this value (the live paths call it per dispatch;
    /// [`HostCore::sync_render`] also installs it on the controller), which is why
    /// a settings write takes effect on the next interaction without reopening the
    /// document.
    pub(crate) fn tolerance_policy(&self) -> cad_domain::TolerancePolicy {
        self.viewer_config
            .borrow()
            .effective()
            .view
            .tolerance_policy()
    }

    /// Apply one typed setting: persist it under the allowed preference leaves
    /// and make it take effect on the live scene/session immediately.
    ///
    /// The value is validated against the closed key table first, so a wrong
    /// type or an unsupported plot format is refused before any file write.
    pub fn apply_setting(&self, key: CadSettingKey, value: CadSettingValue) -> CadResult<()> {
        key.validate(&value)
            .map_err(|code| CadError::InvalidInput(code.to_string()))?;
        match key {
            CadSettingKey::Grid => {
                self.apply_overlay_preference("grid", &value)?;
                // The display grid has two gates: the persisted preference AND
                // the live session switch. An Options write is an explicit user
                // choice, so it also drives the live switch — otherwise checking
                // "Grid" would persist a preference that stays hidden until F7.
                // F7/`GRID` still toggles the session gate on its own.
                if let CadSettingValue::Bool(enabled) = value {
                    if self.controller.borrow().grid_enabled() != enabled {
                        self.controller.borrow_mut().set_grid_enabled(enabled);
                        self.sync_render()?;
                    }
                }
                Ok(())
            }
            CadSettingKey::Axes => self.apply_overlay_preference("axes", &value),
            CadSettingKey::SelectionHighlight => {
                self.apply_overlay_preference("selectionHighlight", &value)
            }
            CadSettingKey::SnapHints => self.apply_overlay_preference("snapHints", &value),
            CadSettingKey::PlotFormat => self.apply_plot_format(&value),
            CadSettingKey::PdfIncludeLayers => self.apply_pdf_include_layers(&value),
            CadSettingKey::AcisVersion => self.apply_acis_version(&value),
            CadSettingKey::DxfVersion => self.apply_dxf_version(&value),
            CadSettingKey::SnapEnabled => self.apply_session_switch(key, &value),
            CadSettingKey::HoverPreview => self.apply_session_switch(key, &value),
            CadSettingKey::GridSnapEnabled | CadSettingKey::OrthoEnabled => {
                self.apply_drafting_switch(key, &value)
            }
            CadSettingKey::SnapSpacing => self.apply_snap_spacing(&value),
            CadSettingKey::LeftDragPans => self.apply_interaction_flag("leftDragPans", &value),
            CadSettingKey::OrbitSensitivityPercent => self.apply_orbit_sensitivity_percent(&value),
            CadSettingKey::OrbitPoleMode => self.apply_orbit_pole_mode(&value),
            CadSettingKey::PinchPanDeadzonePx => {
                self.apply_interaction_number("pinchPanDeadzonePx", &value)
            }
            CadSettingKey::PinchZoomDeadzonePx => {
                self.apply_interaction_number("pinchZoomDeadzonePx", &value)
            }
            CadSettingKey::PinchSwitchChannel => {
                self.apply_interaction_flag("pinchSwitchChannel", &value)
            }
            CadSettingKey::DynMode => self.apply_interaction_number("dynMode", &value),
            CadSettingKey::DynamicPrompt => self.apply_interaction_flag("dynamicPrompt", &value),
            CadSettingKey::DynPiVis => {
                self.apply_dyn_input_number(cad_app::DynInputSetting::PiVis, "dynPiVis", &value)
            }
            CadSettingKey::DynPiCoords => self.apply_dyn_input_number(
                cad_app::DynInputSetting::PiCoords,
                "dynPiCoords",
                &value,
            ),
            CadSettingKey::DynPiFormat => self.apply_dyn_input_number(
                cad_app::DynInputSetting::PiFormat,
                "dynPiFormat",
                &value,
            ),
            CadSettingKey::DynDigrip => {
                self.apply_dyn_input_number(cad_app::DynInputSetting::DiGrip, "dynDigrip", &value)
            }
            CadSettingKey::DynDiVis => {
                self.apply_dyn_input_number(cad_app::DynInputSetting::DiVis, "dynDiVis", &value)
            }
            CadSettingKey::DynTooltips => self.apply_dyn_input_number(
                cad_app::DynInputSetting::Tooltips,
                "dynTooltips",
                &value,
            ),
            CadSettingKey::DynInfoTips => self.apply_dyn_input_number(
                cad_app::DynInputSetting::InfoTips,
                "dynInfoTips",
                &value,
            ),
            CadSettingKey::BackgroundModel => self.apply_background_preference("model", &value),
            CadSettingKey::BackgroundPaper => self.apply_background_preference("paper", &value),
            CadSettingKey::CrosshairSize => self.apply_crosshair_size(&value),
            CadSettingKey::PickboxSize => self.apply_pixel_size("pickbox", &value),
            CadSettingKey::ApertureSize => self.apply_pixel_size("aperture", &value),
            CadSettingKey::GripObjLimit => self.apply_grip_obj_limit(&value),
            CadSettingKey::GripSize => self.apply_grip_size(&value),
            CadSettingKey::GpuBudgetPercent => self.apply_gpu_budget_percent(&value),
            CadSettingKey::GpuStorageDisabled => self.apply_gpu_storage_disabled(&value),
            CadSettingKey::WgpuBackend => self.apply_wgpu_backend(&value),
            CadSettingKey::Theme => self.apply_theme(&value),
            CadSettingKey::NavbarVisible => {
                self.apply_root_flag(&value, |preferences| &mut preferences.navbar_visible)
            }
            CadSettingKey::NavvcubeDisplay => self.apply_navvcube_display(&value),
            CadSettingKey::ViewCubeIn2d => {
                self.apply_root_flag(&value, |preferences| &mut preferences.view_cube_in_2d)
            }
            CadSettingKey::ViewCubeIn3d => {
                self.apply_root_flag(&value, |preferences| &mut preferences.view_cube_in_3d)
            }
            CadSettingKey::DrawingUnit => self.apply_drawing_unit(&value),
            CadSettingKey::DisplayUnit => self.apply_display_unit(&value),
            CadSettingKey::UnitPrecision => self.apply_unit_precision(&value),
            CadSettingKey::RecoveryInterval => self.apply_recovery_interval(&value),
            CadSettingKey::FontsDir => self.apply_fonts_dir(&value),
            CadSettingKey::FormatNoticeEnabled => {
                self.apply_root_flag(&value, |preferences| &mut preferences.format_notice_enabled)
            }
            CadSettingKey::MsaaMode => self.apply_msaa_mode(&value),
            CadSettingKey::ImportMaxMeshEdges => self.apply_import_max_mesh_edges(&value),
            CadSettingKey::QpQuadrant => self.apply_quick_properties_text("quadrant", &value),
            CadSettingKey::QpDistancePx => self.apply_quick_properties_number("distancePx", &value),
            CadSettingKey::QpAutoCollapse => {
                self.apply_quick_properties_flag("autoCollapse", &value)
            }
            CadSettingKey::QpMinRows => self.apply_quick_properties_number("minRows", &value),
            CadSettingKey::ZoomWheel => {
                let CadSettingValue::Bool(reversed) = value else {
                    return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
                };
                self.apply_zoom_wheel(reversed)
            }
            CadSettingKey::QuickPropertiesCustomization => {
                self.apply_quick_properties_customization(&value)
            }
            CadSettingKey::ToolPalettesView => self.apply_tool_palettes_view(&value),
            CadSettingKey::SupportFileSearchPaths => self.apply_support_file_search_paths(&value),
            CadSettingKey::Profiles => self.apply_profiles_action(&value),
            CadSettingKey::RefPathType => self.apply_ref_path_type(&value),
        }
    }

    /// Persist the renderer backend choice at the root of the preference document.
    ///
    /// This is the one setting that is not a `ViewerConfig` leaf, so it cannot go
    /// through [`Self::apply_user_preference_json`] (the host-allowed path
    /// projection would reject it). It is written through the same
    /// [`ConfigStore`] every other preference uses, merged into the projected
    /// document, and kept in memory so
    /// [`HostCore::persist_preference`](crate::HostCore) re-emits it on every
    /// later write instead of dropping it. A failed write rolls the in-memory
    /// value back and returns the error — never a silent success.
    fn apply_wgpu_backend(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Text(token) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        if !WGPU_BACKEND_VALUES.contains(&token.as_str()) {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        }
        let previous = self.wgpu_backend.replace(Some(token.clone()));
        if let Err(error) = self.persist_preference() {
            *self.wgpu_backend.borrow_mut() = previous;
            return Err(preference_persist_refusal(&error));
        }
        Ok(())
    }

    /// Persist one `view.background.<leaf>` colour.
    ///
    /// The value is already validated, so the canonical spelling written here is
    /// the same colour the store parses back; the write path republishes the
    /// render inputs through `sync_render`, so the active space's next frame
    /// clears to the new colour without reopening the document.
    pub(crate) fn apply_background_preference(
        &self,
        leaf: &str,
        value: &CadSettingValue,
    ) -> CadResult<()> {
        let CadSettingValue::Text(text) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let colour =
            HexColor::parse(text).ok_or(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()))?;
        self.apply_user_preference_json(&format!(
            r#"{{"view":{{"background":{{"{leaf}":"{colour}"}}}}}}"#
        ))
    }

    /// Persist `view.crosshair.sizePercent`.
    ///
    /// The live overlay reads the effective config on the next `sync_render`, so a
    /// resize shows on the next frame.
    fn apply_crosshair_size(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Number(percent) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(
            r#"{{"view":{{"crosshair":{{"sizePercent":{percent}}}}}}}"#
        ))
    }

    /// Persist one integer pixel-size leaf: `view.pickbox.sizePixels` or
    /// `view.aperture.sizePixels`.
    ///
    /// The key table has already refused an out-of-range value, so the number
    /// written here is exactly what the schema validates back. The write path
    /// republishes through `sync_render`, which installs the derived
    /// [`cad_domain::TolerancePolicy`] on the session and on the cursor overlay
    /// inputs, so the next hover/pick/snap uses the new size without reopening the
    /// document.
    fn apply_pixel_size(&self, leaf: &str, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Number(pixels) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(
            r#"{{"view":{{"{leaf}":{{"sizePixels":{pixels}}}}}}}"#
        ))
    }

    /// Persist `view.grip.objLimit` (`GRIPOBJLIMIT`).
    ///
    /// The key table has already refused a value outside `0..=32767`, so the
    /// integer written here is exactly what the schema validates back (`0` is a
    /// legal "no limit"). The grip paths read the effective config per marker
    /// build and per press, so the durable write **is** the live application on
    /// the next selection — no session state is seeded and no document is
    /// touched.
    fn apply_grip_obj_limit(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Number(limit) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(r#"{{"view":{{"grip":{{"objLimit":{limit}}}}}}}"#))
    }

    /// Persist `view.grip.size` (`GRIPSIZE`), the grip square in logical pixels.
    ///
    /// The key table has already refused a value outside `1..=255`, so the
    /// integer written here is exactly what the schema validates back. This one
    /// preference sizes **both** the drawn handle marker and the press hit
    /// region (`cad_app::grips::grip_half_extent_world`), and both read it from
    /// the effective config per marker build and per press — so the durable write
    /// is the live application on the next selection, with no session state to
    /// seed and no document touched.
    fn apply_grip_size(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Number(pixels) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(r#"{{"view":{{"grip":{{"size":{pixels}}}}}}}"#))
    }

    /// Persist `view.gpuBudget.percent`.
    ///
    /// The value is already validated against `10..=80`, so the number written
    /// here is exactly what the schema validates back. The renderer lane that
    /// applies the budget reads the effective config (or the same durable
    /// preference document); this host only stores and republishes it, so an
    /// unrelated setting write keeps it.
    fn apply_gpu_budget_percent(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Number(percent) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(
            r#"{{"view":{{"gpuBudget":{{"percent":{percent}}}}}}}"#
        ))
    }

    /// Persist `view.msaa.mode`.
    ///
    /// The value is already validated against the schema's three tokens, so the
    /// token written here is exactly what the schema parses back. The live path is
    /// the next `ViewSnapshot`: the host resolves this leaf to the renderer's
    /// sample count when `sync_render` publishes the frame, so this write persists
    /// and republishes without touching a render session directly.
    fn apply_msaa_mode(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Text(token) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(r#"{{"view":{{"msaa":{{"mode":"{token}"}}}}}}"#))?;
        // Keep the next device attach in sync with the persisted request. The
        // live frame path reads the same leaf through `ViewSnapshot`, so this is
        // only startup/re-attach bookkeeping, not a second source of truth.
        if let Some(mode) = cad_app::viewer_config::MsaaMode::parse(token) {
            self.render.set_requested_msaa_samples(mode.samples());
        }
        Ok(())
    }

    /// Persist one `view.overlays.<leaf>` preference. `apply_user_preference_json`
    /// recomputes the effective config and republishes the render inputs through
    /// `sync_render`, so the overlay visibility changes immediately.
    fn apply_overlay_preference(&self, leaf: &str, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Bool(enabled) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(
            r#"{{"view":{{"overlays":{{"{leaf}":{enabled}}}}}}}"#
        ))
    }

    /// Persist `ui.export.plotFormat`; the save path reads it on the next plot.
    fn apply_plot_format(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Text(format) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(
            r#"{{"ui":{{"export":{{"plotFormat":"{format}"}}}}}}"#
        ))
    }

    /// Persist `ui.export.pdfIncludeLayers`; the PDF plot path reads it on the
    /// next plot. `true` makes the PDF writer emit one Optional Content Group
    /// per drawing layer; `false` (default) keeps the layer-free PDF.
    fn apply_pdf_include_layers(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Bool(enabled) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(
            r#"{{"ui":{{"export":{{"pdfIncludeLayers":{enabled}}}}}}}"#
        ))
    }

    /// Persist an interaction switch and drive the existing session toggle when
    /// the live value differs.
    ///
    /// The toggle is the same `CommandId` path the F3/`HOVERPREVIEW` selectors
    /// use (never a second implementation), so its side effects — including the
    /// hover-tint clear when the preview is switched off — stay identical.
    fn apply_session_switch(&self, key: CadSettingKey, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Bool(enabled) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let (leaf, command) = match key {
            CadSettingKey::SnapEnabled => ("snapEnabled", CommandId::ToggleSnap),
            CadSettingKey::HoverPreview => ("hoverPreview", CommandId::ToggleHoverPreview),
            _ => return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into())),
        };
        self.apply_user_preference_json(&format!(r#"{{"interaction":{{"{leaf}":{enabled}}}}}"#))?;
        let current = match key {
            CadSettingKey::SnapEnabled => self.controller.borrow().snap_enabled(),
            _ => self.controller.borrow().hover_preview_enabled(),
        };
        if current != *enabled {
            self.command(command, CommandPayload::None)?;
        }
        Ok(())
    }

    /// Persist a drafting-session switch (`SNAP` grid snap or `ORTHO`) and drive
    /// the existing session toggle when the live value differs.
    ///
    /// The toggle is the same `CommandId` path the F9/`F8` selectors and the
    /// typed `SNAP`/`ORTHO` lines use (never a second implementation), and it is
    /// dispatched **only** when the live value really differs: a write that
    /// matches the current state is a pure preference write, so it cannot flip the
    /// switch back and cannot stage anything.
    fn apply_drafting_switch(&self, key: CadSettingKey, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Bool(enabled) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let (leaf, command) = match key {
            CadSettingKey::GridSnapEnabled => ("gridSnapEnabled", CommandId::ToggleSnapGrid),
            CadSettingKey::OrthoEnabled => ("orthoEnabled", CommandId::ToggleOrtho),
            _ => return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into())),
        };
        self.apply_user_preference_json(&format!(r#"{{"interaction":{{"{leaf}":{enabled}}}}}"#))?;
        let current = match key {
            CadSettingKey::GridSnapEnabled => self.controller.borrow().snap_grid_enabled(),
            _ => self.controller.borrow().ortho_enabled(),
        };
        if current != *enabled {
            self.command(command, CommandPayload::None)?;
        }
        Ok(())
    }

    /// Persist `interaction.snapSpacing` and apply it through the typed
    /// `SNAPUNIT` command path when the live spacing differs.
    ///
    /// The key table has already refused a non-finite or non-positive spacing, so
    /// the number written here is exactly the value the schema validates back. The
    /// live application reuses [`CommandId::SetSnapSpacing`], whose payload is
    /// validated by the session again; a spacing that already matches is not
    /// re-dispatched.
    fn apply_snap_spacing(&self, value: &CadSettingValue) -> CadResult<()> {
        let spacing = match value {
            CadSettingValue::Real(spacing) => *spacing,
            CadSettingValue::Number(spacing) => f64::from(*spacing),
            _ => return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into())),
        };
        if !cad_app::snap_spacing_is_valid(spacing) {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        }
        self.apply_user_preference_json(&format!(
            r#"{{"interaction":{{"snapSpacing":{spacing}}}}}"#
        ))?;
        if self.controller.borrow().snap_spacing() != spacing {
            self.command(
                CommandId::SetSnapSpacing,
                CommandPayload::SnapSpacing(spacing),
            )?;
        }
        Ok(())
    }

    /// Persist one boolean `interaction.<leaf>` flag (`leftDragPans`).
    ///
    /// Unlike the F8/F9 switches this flag has no session state to drive: the
    /// gesture arbitration reads the effective config per event, so persisting
    /// the leaf is the live application. The write goes through
    /// [`HostCore::apply_user_preference_json`], which persists the allowed
    /// projection, so the choice survives a restart and the next drag honours it
    /// without reopening the document.
    fn apply_interaction_flag(&self, leaf: &str, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Bool(enabled) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(r#"{{"interaction":{{"{leaf}":{enabled}}}}}"#))
    }

    /// Persist one of the seven dynamic-input preference tokens and keep the
    /// session mirror the command layer reads in step.
    ///
    /// The key table already bounded the value against the token's closed
    /// domain. The preference write is all-or-nothing, so the session mirror is
    /// updated only after it succeeded; a failed persistence leaves both
    /// untouched.
    fn apply_dyn_input_number(
        &self,
        setting: cad_app::DynInputSetting,
        leaf: &str,
        value: &CadSettingValue,
    ) -> CadResult<()> {
        let CadSettingValue::Number(number) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let parsed = u8::try_from(*number)
            .map_err(|_| CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()))?;
        self.apply_interaction_number(leaf, &CadSettingValue::Number(u32::from(parsed)))?;
        self.controller
            .borrow_mut()
            .session
            .set_dyn_input_setting(setting, parsed)?;
        Ok(())
    }

    /// Persist one unsigned `interaction.<leaf>` number
    /// (`pinchPanDeadzonePx` / `pinchZoomDeadzonePx`).
    ///
    /// The key table has already bounded the value against the schema's own
    /// range, so the integer written here is exactly what the schema validates
    /// back. Like the boolean interaction flags the gesture reads the effective
    /// config per event, so the durable write **is** the live application.
    fn apply_interaction_number(&self, leaf: &str, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Number(number) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(r#"{{"interaction":{{"{leaf}":{number}}}}}"#))
    }

    /// Persist one `ui.quickProperties.<leaf>` text preference.
    fn apply_quick_properties_text(&self, leaf: &str, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Text(token) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(
            r#"{{"ui":{{"quickProperties":{{"{leaf}":"{token}"}}}}}}"#
        ))
    }

    /// Persist one `ui.quickProperties.<leaf>` integer preference.
    fn apply_quick_properties_number(&self, leaf: &str, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Number(number) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(
            r#"{{"ui":{{"quickProperties":{{"{leaf}":{number}}}}}}}"#
        ))
    }

    /// Persist one `ui.quickProperties.<leaf>` boolean preference.
    fn apply_quick_properties_flag(&self, leaf: &str, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Bool(enabled) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(
            r#"{{"ui":{{"quickProperties":{{"{leaf}":{enabled}}}}}}}"#
        ))
    }

    /// Apply the persisted interaction values to the live session.
    ///
    /// Called after startup config load and after every authoritative document
    /// replacement (a replacement rebuilds `SessionState`, which would otherwise
    /// reset the switches and the spacing to their defaults). `None` means "the
    /// user never chose", so the session default is left untouched.
    pub(crate) fn seed_session_interaction(&self) {
        let (snap_enabled, hover_preview, grid_snap_enabled, ortho_enabled, snap_spacing) = {
            let store = self.viewer_config.borrow();
            let interaction = &store.effective().interaction;
            (
                interaction.snap_enabled,
                interaction.hover_preview,
                interaction.grid_snap_enabled,
                interaction.ortho_enabled,
                interaction.snap_spacing,
            )
        };
        // The seven dynamic-input preference tokens (`DYNPIVIS`..`DYNINFOTIPS`)
        // are always seeded from the effective preference (defaults applied), so
        // a fresh session mirror and `SETVAR`/`SYSVDLG` reads agree with
        // `cad_settings`/`cad_status` even when the user never chose a value.
        let dyn_settings = self
            .viewer_config
            .borrow()
            .effective()
            .interaction
            .dyn_input_settings();
        self.controller
            .borrow_mut()
            .session
            .set_dyn_input_settings(dyn_settings);
        // `HPASSOC` is a root preference: seed its session mirror from the
        // effective `hatchAssoc` leaf (default `1`) so a fresh session and a
        // document replacement agree with `SETVAR HPASSOC` and the creation path.
        let hatch_assoc = self.hatch_assoc();
        self.controller
            .borrow_mut()
            .session
            .set_hatch_assoc(hatch_assoc);
        // `VPLAYEROVERRIDESMODE` is a root preference too: seed its session
        // mirror from the effective `vplayerOverridesMode` leaf (default `1`)
        // so a fresh session and a document replacement agree with
        // `SETVAR VPLAYEROVERRIDESMODE` and the display/plot gate.
        let vplayer_overrides_mode = self.vplayer_overrides_mode();
        self.controller
            .borrow_mut()
            .session
            .set_vplayer_overrides_mode(vplayer_overrides_mode);
        // `ZOOMWHEEL` is a root preference too: seed its session mirror from the
        // effective `zoomWheel` leaf (default `0`) so a fresh session and a
        // document replacement agree with `SETVAR ZOOMWHEEL` and the wheel path.
        let zoom_wheel = self.zoom_wheel();
        self.controller
            .borrow_mut()
            .session
            .set_zoom_wheel_reversed(zoom_wheel);
        // `LAYEREVALCTL`/`SHOWLAYERUSAGE` are root preferences as well: seed
        // their session mirrors from the effective leaves (defaults `1` and `0`)
        // so a fresh session and a document replacement agree with `SETVAR`.
        let layer_eval_ctl = self.layer_eval_ctl();
        self.controller
            .borrow_mut()
            .session
            .set_layer_eval_ctl(layer_eval_ctl);
        let show_layer_usage = self.show_layer_usage();
        self.controller
            .borrow_mut()
            .session
            .set_show_layer_usage(show_layer_usage);
        // `VISRETAINMODE` is a root preference too: seed its session mirror
        // from the effective `visRetainMode` leaf (default `0`) so a fresh
        // session and a document replacement agree with `SETVAR` and the xref
        // attach/reload merge.
        let vis_retain_mode = self.vis_retain_mode();
        self.controller
            .borrow_mut()
            .session
            .set_vis_retain_mode(vis_retain_mode)
            .expect("a stored VISRETAINMODE is in range");
        // `QPMODE`/`QPLOCATION` are persisted root preferences (registry-style):
        // seed their session mirrors from the effective leaves (defaults `-1`
        // and `0`) so a fresh session/replaced document agrees with `SETVAR`.
        let qp_mode = self.qp_mode();
        self.controller
            .borrow_mut()
            .session
            .set_qp_mode(i32::from(qp_mode))
            .expect("a stored QPMODE is in range");
        let qp_location = self.qp_location();
        self.controller
            .borrow_mut()
            .session
            .set_qp_location(qp_location)
            .expect("a stored QPLOCATION is valid");
        if snap_enabled.is_none()
            && hover_preview.is_none()
            && grid_snap_enabled.is_none()
            && ortho_enabled.is_none()
            && snap_spacing.is_none()
        {
            return;
        }
        // AutoCAD saves `SNAP`/`ORTHO`/`SNAPUNIT` **in the drawing**. A
        // `.ymodel` that carries its own `file_settings` block restores those
        // values in `install_snapshot`; the app-level preference must not
        // clobber them on open. A blank/imported document has no such block
        // (or sits at the header default) and keeps the existing seeding.
        let persisted_file_settings = self.controller.borrow().drawing().is_some_and(|drawing| {
            drawing.file_settings() != &cad_db::DocumentFileSettings::default()
        });
        let mut controller = self.controller.borrow_mut();
        if let Some(enabled) = snap_enabled {
            controller.session.set_snap_enabled(enabled);
        }
        if let Some(enabled) = hover_preview {
            controller.session.set_hover_preview(enabled);
        }
        if let Some(enabled) = grid_snap_enabled.filter(|_| !persisted_file_settings) {
            controller.session.set_snap_grid_enabled(enabled);
        }
        if let Some(enabled) = ortho_enabled.filter(|_| !persisted_file_settings) {
            controller.session.set_ortho_enabled(enabled);
        }
        if let Some(spacing) = snap_spacing.filter(|_| !persisted_file_settings) {
            // The effective config is validated (`interaction.snapSpacing` must be
            // finite and > 0), so the session setter cannot refuse it; a refusal
            // here would be a validator bug, not a value to silently replace with
            // the default.
            controller
                .session
                .set_snap_spacing(spacing)
                .expect("a validated interaction.snapSpacing cannot be refused");
        }
    }

    /// Install the configured tolerance policy on the live session.
    ///
    /// The pickbox/aperture are not session switches: they are derived from the
    /// effective config every time they are read. This installer exists for the
    /// two paths that rebuild the controller state out from under the
    /// configuration — startup and document replacement — so a persisted
    /// pickbox/aperture survives open/new exactly like `snapEnabled` does, and for
    /// `sync_render` so a live write reaches the snap engine immediately.
    pub(crate) fn seed_interaction_tolerance(&self) {
        let policy = self.tolerance_policy();
        self.controller.borrow_mut().set_tolerance_policy(policy);
    }
}
