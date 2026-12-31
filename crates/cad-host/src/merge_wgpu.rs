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

    /// The persisted `DIMASSOC` dimension-associativity switch (root
    /// `dimAssoc` leaf, default `2`).
    pub fn dim_assoc(&self) -> u8 {
        self.root_preferences.borrow().dim_assoc()
    }

    /// The persisted `REFPATHTYPE` default for a new external-reference
    /// attachment (root `refPathType` leaf, default `relative`).
    pub fn ref_path_type(&self) -> cad_db::XrefPathType {
        self.root_preferences.borrow().ref_path_type()
    }

    /// Apply the `REFPATHTYPE` default (root `refPathType` leaf): validate the
    /// closed token with the database's own parser, persist the leaf and keep
    /// the in-memory value in step.
    ///
    /// All-or-nothing: a failed preference write restores the previous root
    /// value and returns the real persistence error, so neither `cad_settings`
    /// nor the next attach reports a value the next start would lose. The
    /// drawing is never touched.
    pub(crate) fn apply_ref_path_type(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Text(token) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let Some(path_type) = cad_db::XrefPathType::parse(token) else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        let previous = self
            .root_preferences
            .borrow_mut()
            .ref_path_type
            .replace(path_type);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().ref_path_type = previous;
            return Err(preference_persist_refusal(&error));
        }
        Ok(())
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

    /// Apply `DIMASSOC 0|1|2`: validate the closed domain, persist the root
    /// `dimAssoc` leaf and keep the session mirror the dimension creation paths
    /// read in step.
    ///
    /// All-or-nothing: a failed preference write restores the previous root
    /// value and leaves the session mirror untouched, so neither a later status
    /// read nor a new DIMRADIUS/DIMDIAMETER/DIMARC/DIMJOGGED sees a value that
    /// would disappear on restart. The drawing is never touched.
    pub fn apply_dim_assoc(&self, mode: u8) -> CadResult<()> {
        if mode > 2 {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        }
        let previous = self.root_preferences.borrow_mut().dim_assoc.replace(mode);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().dim_assoc = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_dim_assoc(mode)
            .expect("a validated DIMASSOC is in 0..=2");
        Ok(())
    }

    /// The persisted `HPGAPTOL` hatch gap tolerance (root `hpgapTol` leaf,
    /// default `0.0` world units = bridge nothing).
    pub fn hpgap_tol(&self) -> f64 {
        self.root_preferences.borrow().hpgap_tol()
    }

    /// Apply `HPGAPTOL <decimal>`: validate the non-negative finite decimal,
    /// persist the root `hpgapTol` leaf and keep the session mirror the HATCH
    /// creation paths read in step.
    ///
    /// All-or-nothing: a failed preference write restores the previous root
    /// value and leaves the session mirror untouched, so neither a later status
    /// read nor a new HATCH sees a value that would disappear on restart. The
    /// drawing is never touched.
    pub fn apply_hpgap_tol(&self, tolerance: f64) -> CadResult<()> {
        if !tolerance.is_finite() || tolerance < 0.0 {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        }
        // `-0.0` is the same tolerance as `0.0`; store and persist the
        // normalised value so `SETVAR`/`SYSVDLG` always render `0`.
        let tolerance = if tolerance == 0.0 { 0.0 } else { tolerance };
        let previous = self
            .root_preferences
            .borrow_mut()
            .hpgap_tol
            .replace(tolerance);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().hpgap_tol = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_hpgap_tol(tolerance)
            .expect("a validated HPGAPTOL is non-negative and finite");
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

    /// The persisted `VISRETAINMODE` bitcode (root `visRetainMode` leaf,
    /// default `0`: no xref layer property is reloaded from the source).
    pub fn vis_retain_mode(&self) -> u16 {
        self.root_preferences.borrow().vis_retain_mode()
    }

    /// Apply `VISRETAINMODE <mask>`: validate `0..=2047`, persist the root
    /// `visRetainMode` leaf and keep the session mirror in step. All-or-nothing
    /// like [`Self::apply_layer_eval_ctl`]; the drawing is never touched.
    pub fn apply_vis_retain_mode(&self, mode: u16) -> CadResult<()> {
        if mode > cad_db::VISRETAINMODE_MAX {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        }
        let previous = self
            .root_preferences
            .borrow_mut()
            .vis_retain_mode
            .replace(mode);
        if let Err(error) = self.persist_preference() {
            self.root_preferences.borrow_mut().vis_retain_mode = previous;
            return Err(preference_persist_refusal(&error));
        }
        self.controller
            .borrow_mut()
            .session
            .set_vis_retain_mode(mode)
            .expect("a validated VISRETAINMODE is in range");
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
