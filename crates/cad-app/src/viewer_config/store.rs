use super::*;

impl ViewerConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.schema_version != 1 {
            return Err(ConfigError::new(
                "schemaVersion",
                "unsupported schema version",
            ));
        }
        let b = &self.ui.layout.breakpoints;
        if !b.mobile_below.is_finite() || b.mobile_below <= 0.0 {
            return Err(ConfigError::new(
                "ui.layout.breakpoints.mobileBelow",
                "expected positive finite logical pixels",
            ));
        }
        if !b.compact_below.is_finite() || b.compact_below <= b.mobile_below {
            return Err(ConfigError::new(
                "ui.layout.breakpoints.compactBelow",
                "must exceed mobileBelow",
            ));
        }
        // A crosshair percentage outside 1..=100 is a refusal, never a clamp: the
        // overlay's own floor is a defence for direct callers, not a policy.
        let crosshair = self.view.crosshair.size_percent;
        if !(1..=100).contains(&crosshair) {
            return Err(ConfigError::new(
                "view.crosshair.sizePercent",
                "crosshair size must be an integer percentage from 1 to 100",
            ));
        }
        // Pickbox and aperture sizes are refusals outside AutoCAD's own option
        // ranges, never clamps; a fractional/negative/string value never reaches
        // here because the schema types them as integers.
        if !ViewPickbox::RANGE.contains(&self.view.pickbox.size_pixels) {
            return Err(ConfigError::new(
                "view.pickbox.sizePixels",
                "pickbox size must be an integer pixel count from 1 to 50",
            ));
        }
        if !ViewAperture::RANGE.contains(&self.view.aperture.size_pixels) {
            return Err(ConfigError::new(
                "view.aperture.sizePixels",
                "aperture size must be an integer pixel count from 1 to 50",
            ));
        }
        // The grip display limit is `GRIPOBJLIMIT`: the documented system
        // variable range, refused outside it rather than clamped. `0` is a real
        // value here ("always display grips"), not a missing one.
        if !ViewGrip::RANGE.contains(&self.view.grip.obj_limit) {
            return Err(ConfigError::new(
                "view.grip.objLimit",
                "grip object limit must be an integer from 0 to 32767",
            ));
        }
        // The grip square size (`GRIPSIZE`) is a logical-pixel count the marker
        // and the hit radius both derive from: refused outside `1..=255` rather
        // than clamped, so a typed size the overlay cannot honour is visible.
        if !ViewGrip::SIZE_RANGE.contains(&self.view.grip.size) {
            return Err(ConfigError::new(
                "view.grip.size",
                "grip size must be an integer pixel count from 1 to 255",
            ));
        }
        // The GPU memory budget is a percentage of the card, refused outside
        // `10..=80` rather than clamped: a budget below the floor or above the
        // headroom the compositor/WebView need is never a value the renderer
        // should silently accept.
        if !ViewGpuBudget::RANGE.contains(&self.view.gpu_budget.percent) {
            return Err(ConfigError::new(
                "view.gpuBudget.percent",
                "GPU budget must be an integer percentage from 10 to 80",
            ));
        }
        // The edge-segment import budget is a real count of stored segments:
        // refused outside `100_000..=100_000_000` rather than clamped, so a
        // typed value the reader will not honour is visible instead of being
        // replaced by a number the user did not choose.
        if !ImportConfig::RANGE.contains(&self.import.max_mesh_edges) {
            return Err(ConfigError::new(
                "import.maxMeshEdges",
                "edge-segment import budget must be an integer from 100000 to 100000000",
            ));
        }
        // Canvas anti-aliasing has no numeric leaf to bound: `MsaaMode` is a
        // closed enum whose serde tokens (`off`/`2x`/`4x`) are the accepted set,
        // so an unknown token (including `8x`) is refused by name at
        // deserialization and `samples()` is total (`1`/`2`/`4`). There is
        // deliberately nothing here to clamp or range-check.
        // The `SNAPUNIT` spacing is a real drafting quantity: a non-finite or
        // non-positive value is refused by name (it would otherwise divide by
        // zero in the grid quantiser), never replaced with the default.
        if let Some(spacing) = self.interaction.snap_spacing {
            if !crate::snap::snap_spacing_is_valid(spacing) {
                return Err(ConfigError::new(
                    "interaction.snapSpacing",
                    "snap spacing must be finite and greater than zero drawing units",
                ));
            }
        }
        // The 3D orbit sensitivity is a percentage of the base rate: a
        // non-finite or out-of-`25..=200` value is refused by name, never
        // clamped — a configuration that asks for a rate the host does not
        // support must be visible, not silently rewritten.
        let orbit_percent = self.interaction.orbit_sensitivity_percent;
        if !orbit_percent.is_finite() || !(25.0..=200.0).contains(&orbit_percent) {
            return Err(ConfigError::new(
                "interaction.orbitSensitivityPercent",
                "orbit sensitivity must be a finite percentage from 25 to 200",
            ));
        }
        // The two-finger gesture deadzones are CSS-pixel thresholds. Both are
        // bounded so a hand-edited document can neither disable the deadzone nor
        // make a real gesture disappear; out of range is a refusal by name.
        for (path, deadzone) in [
            (
                "interaction.pinchPanDeadzonePx",
                self.interaction.pinch_pan_deadzone_px,
            ),
            (
                "interaction.pinchZoomDeadzonePx",
                self.interaction.pinch_zoom_deadzone_px,
            ),
        ] {
            if !InteractionConfig::PINCH_DEADZONE_RANGE.contains(&deadzone) {
                return Err(ConfigError::new(
                    path,
                    "pinch deadzone must be an integer CSS-pixel count from 2 to 48",
                ));
            }
        }
        // `DYNMODE` is the closed AutoCAD 0..=3 set. An out-of-range value is a
        // refusal by name, never clamped to a neighbouring mode.
        if let Some(mode) = self.interaction.dyn_mode {
            if mode > 3 {
                return Err(ConfigError::new(
                    "interaction.dynMode",
                    "dynamic input mode must be 0, 1, 2 or 3",
                ));
            }
        }
        // The seven dynamic-input preference tokens each have a closed
        // integer domain; out-of-range values are refused by name, never
        // clamped to a neighbour.
        for (path, value, max) in [
            ("interaction.dynPiVis", self.interaction.dyn_pi_vis, 2u8),
            ("interaction.dynPiCoords", self.interaction.dyn_pi_coords, 1),
            ("interaction.dynPiFormat", self.interaction.dyn_pi_format, 1),
            ("interaction.dynDigrip", self.interaction.dyn_digrip, 31),
            ("interaction.dynDiVis", self.interaction.dyn_di_vis, 2),
            ("interaction.dynTooltips", self.interaction.dyn_tooltips, 1),
            ("interaction.dynInfoTips", self.interaction.dyn_info_tips, 1),
        ] {
            if let Some(value) = value {
                if value > max {
                    return Err(ConfigError::new(
                        path,
                        format!("dynamic-input value must be an integer from 0 to {max}"),
                    ));
                }
            }
        }
        // The units preference has one cross-field rule and two bounds; all are
        // refusals by name, never clamps. `drawing → drawing` is the shipped
        // default and keeps untyped coordinates untyped; a typed display unit
        // over an untyped source would present coordinates as a measured length,
        // so `UnitsConfig::unit_context` names it as a refusal.
        let units = &self.ui.units;
        if units.decimal_places > UnitsConfig::MAX_DECIMAL_PLACES {
            return Err(ConfigError::new(
                "ui.units.decimalPlaces",
                "decimal places must be an integer from 0 to 8",
            ));
        }
        units.unit_context()?;
        // Quick Properties palette preferences: the distance and row ranges are
        // refusals by name, never clamped. The quadrant is a closed enum whose
        // kebab-case tokens are enforced by serde at decode time.
        let quick_properties = &self.ui.quick_properties;
        if !QuickPropertiesConfig::DISTANCE_RANGE.contains(&quick_properties.distance_px) {
            return Err(ConfigError::new(
                "ui.quickProperties.distancePx",
                "Quick Properties distance must be an integer pixel count from 0 to 400",
            ));
        }
        if !QuickPropertiesConfig::MIN_ROWS_RANGE.contains(&quick_properties.min_rows) {
            return Err(ConfigError::new(
                "ui.quickProperties.minRows",
                "Quick Properties minimum rows must be an integer from 1 to 30",
            ));
        }
        // The recovery interval: `0` disables the writes, one hour is the
        // documented ceiling. Anything above it is refused by name.
        if self.ui.recovery.interval_seconds > RecoveryConfig::MAX_INTERVAL_SECONDS {
            return Err(ConfigError::new(
                "ui.recovery.intervalSeconds",
                "recovery interval must be an integer number of seconds from 0 to 3600",
            ));
        }
        for key in self.ui.command_overrides.keys() {
            if !is_known_command(key) {
                return Err(ConfigError::new(
                    format!("ui.commandOverrides.{key}"),
                    "unknown command id",
                ));
            }
        }
        let mut seen_tabs: Vec<&str> = Vec::new();
        for (tab_index, tab) in self.ui.components.ribbon.tabs.iter().enumerate() {
            let tab_path = format!("ui.components.ribbon.tabs[{tab_index}]");
            if tab.id.is_empty() {
                return Err(ConfigError::new(
                    format!("{tab_path}.id"),
                    "ribbon tab id must not be empty",
                ));
            }
            if seen_tabs.contains(&tab.id.as_str()) {
                return Err(ConfigError::new(
                    format!("{tab_path}.id"),
                    "duplicate ribbon tab id",
                ));
            }
            seen_tabs.push(tab.id.as_str());
            let mut seen_groups: Vec<&str> = Vec::new();
            for (group_index, group) in tab.groups.iter().enumerate() {
                let group_path = format!("{tab_path}.groups[{group_index}]");
                if group.id.is_empty() {
                    return Err(ConfigError::new(
                        format!("{group_path}.id"),
                        "ribbon group id must not be empty",
                    ));
                }
                if seen_groups.contains(&group.id.as_str()) {
                    return Err(ConfigError::new(
                        format!("{group_path}.id"),
                        "duplicate ribbon group id",
                    ));
                }
                seen_groups.push(group.id.as_str());
                for (command_index, command) in group.commands.iter().enumerate() {
                    if !is_known_command(command) {
                        return Err(ConfigError::new(
                            format!("{group_path}.commands[{command_index}]"),
                            "unknown command id",
                        ));
                    }
                }
            }
        }
        for (index, command) in self
            .ui
            .components
            .navigation_toolbar
            .commands
            .iter()
            .enumerate()
        {
            if !is_known_command(command) {
                return Err(ConfigError::new(
                    format!("ui.components.navigationToolbar.commands[{index}]"),
                    "unknown command id",
                ));
            }
        }
        let value = serde_json::to_value(self).expect("serializable config");
        for (index, path) in self.ui.user_customization.allowed_paths.iter().enumerate() {
            if !allowed_path_is_known(&value, path) {
                return Err(ConfigError::new(
                    format!("ui.userCustomization.allowedPaths[{index}]"),
                    "unknown configuration path",
                ));
            }
        }
        Ok(())
    }
}

/// Receives an effective-config change. Data-driven Rust callbacks only; the
/// configuration JSON itself never carries script.
pub type ConfigObserver = Rc<dyn Fn(&ViewerConfig, u64)>;

/// Configuration store that never owns a CAD session.
///
/// It keeps the host config, the accumulated host-allowed user preference and
/// the resolved effective config. Failed updates are atomic: the previous
/// effective config and revision are preserved. Observers fire only when the
/// effective config really changed.
pub struct ViewerConfigStore {
    host: ViewerConfig,
    preference: Value,
    effective: ViewerConfig,
    pub revision: u64,
    observers: Vec<ConfigObserver>,
}

impl Default for ViewerConfigStore {
    fn default() -> Self {
        Self {
            host: ViewerConfig::default(),
            preference: Value::Object(Map::new()),
            effective: ViewerConfig::default(),
            revision: 0,
            observers: Vec::new(),
        }
    }
}

impl fmt::Debug for ViewerConfigStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ViewerConfigStore")
            .field("host", &self.host)
            .field("preference", &self.preference)
            .field("effective", &self.effective)
            .field("revision", &self.revision)
            .field("observers", &self.observers.len())
            .finish()
    }
}

impl ViewerConfigStore {
    /// The resolved config (host + allowed user preference, clamped).
    pub fn effective(&self) -> &ViewerConfig {
        &self.effective
    }
    /// The host-supplied config before user preference.
    pub fn host_config(&self) -> &ViewerConfig {
        &self.host
    }

    /// The accumulated user preference patch (possibly empty object).
    pub fn user_preference(&self) -> &Value {
        &self.preference
    }

    /// Subscribe to effective-config changes. Observers receive `(config, revision)`.
    pub fn subscribe(&mut self, observer: ConfigObserver) {
        self.observers.push(observer);
    }

    /// Parse and replace the whole host config from JSON. The stored user
    /// preference is re-applied and clamped. Atomic on any failure.
    pub fn set_config_json(&mut self, text: &str) -> Result<(), ConfigError> {
        let config: ViewerConfig = serde_json::from_str(text).map_err(|e| {
            ConfigError::new(
                "config",
                format!("configuration does not match schema: {e}"),
            )
        })?;
        self.set_config(config)
    }

    /// Parse a JSON patch and merge it into the host config.
    pub fn update_config_json(&mut self, text: &str) -> Result<(), ConfigError> {
        let patch: Value = serde_json::from_str(text)
            .map_err(|e| ConfigError::new("config", format!("invalid JSON: {e}")))?;
        self.update_config(patch)
    }

    /// Parse a JSON user-preference patch and merge it under the host's allowed
    /// paths. Atomic on any failure.
    pub fn apply_user_preference_json(&mut self, text: &str) -> Result<(), ConfigError> {
        let patch: Value = serde_json::from_str(text)
            .map_err(|e| ConfigError::new("preference", format!("invalid JSON: {e}")))?;
        self.apply_user_preference(patch)
    }

    /// Replace the accumulated user preference with a previously captured
    /// document (the inverse of one accepted patch merge).
    ///
    /// This exists for the host's rollback: a preference that cannot be made
    /// durable must not stay applied in memory either. The snapshot came from
    /// this store's own accepted state under the same host config, so resolving
    /// it again succeeds; a malformed document or one that no longer validates
    /// returns an error and leaves the store untouched (atomic like every other
    /// update).
    pub fn restore_user_preference_json(&mut self, text: &str) -> Result<(), ConfigError> {
        let patch: Value = serde_json::from_str(text)
            .map_err(|e| ConfigError::new("preference", format!("invalid JSON: {e}")))?;
        if !patch.is_object() {
            return Err(ConfigError::new(
                "preference",
                "user preference must be an object",
            ));
        }
        let effective = self.resolve(&self.host, &patch)?;
        self.preference = patch;
        self.publish(effective);
        Ok(())
    }

    /// The effective config as JSON (never fails for an in-memory config).
    pub fn effective_json(&self) -> String {
        serde_json::to_string(&self.effective).unwrap_or_else(|_| "{}".to_string())
    }

    /// The accumulated user preference patch as JSON.
    pub fn user_preference_json(&self) -> String {
        serde_json::to_string(&self.preference).unwrap_or_else(|_| "{}".to_string())
    }

    /// The persisted projection of the user preference: only leaves still under
    /// `allowedPaths`. What a host may safely write to durable storage.
    pub fn projected_user_preference_json(&self) -> String {
        let allowed = &self.effective.ui.user_customization.allowed_paths;
        let projected = project_allowed(&self.preference, "", allowed);
        serde_json::to_string(&projected).unwrap_or_else(|_| "{}".to_string())
    }

    /// Replace the host config; the stored user preference is re-applied and
    /// clamped against the new host allowances. Atomic on validation failure.
    pub fn set_config(&mut self, config: ViewerConfig) -> Result<(), ConfigError> {
        config.validate()?;
        let effective = self.resolve(&config, &self.preference)?;
        self.host = config;
        self.publish(effective);
        Ok(())
    }

    /// Structured merge into the host config (see [`ViewerConfigStore`]).
    pub fn update_config(&mut self, patch: Value) -> Result<(), ConfigError> {
        let mut candidate = serde_json::to_value(&self.host).expect("serializable config");
        merge(&mut candidate, patch, "")?;
        let host = serde_json::from_value(candidate).map_err(|e| {
            ConfigError::new(
                "config",
                format!("configuration does not match schema: {e}"),
            )
        })?;
        self.set_config(host)
    }

    /// Merge a user preference patch. Every leaf must be inside the host's
    /// `allowedPaths`; capabilities/components are clamped, never re-enabled.
    /// Atomic: a rejected or invalid preference leaves the store unchanged.
    pub fn apply_user_preference(&mut self, patch: Value) -> Result<(), ConfigError> {
        if !patch.is_object() {
            return Err(ConfigError::new(
                "preference",
                "user preference must be an object",
            ));
        }
        let allowed = self.host.ui.user_customization.allowed_paths.clone();
        // Validate strictly against the host allowances before mutating state.
        apply_preference(
            &mut serde_json::to_value(&self.host).expect("serializable config"),
            &patch,
            "",
            &allowed,
            true,
        )?;
        let mut preference = self.preference.clone();
        deep_merge_create(&mut preference, &patch)?;
        let effective = self.resolve(&self.host, &preference)?;
        self.preference = preference;
        self.publish(effective);
        Ok(())
    }

    /// Drop every stored user preference and recompute.
    pub fn clear_user_preference(&mut self) {
        self.preference = Value::Object(Map::new());
        if let Ok(effective) = self.resolve(&self.host, &self.preference) {
            self.publish(effective);
        }
    }

    /// Resolve `host` + `preference` into a validated effective config.
    fn resolve(
        &self,
        host: &ViewerConfig,
        preference: &Value,
    ) -> Result<ViewerConfig, ConfigError> {
        let mut candidate = serde_json::to_value(host).expect("serializable config");
        let allowed = host.ui.user_customization.allowed_paths.clone();
        apply_preference(&mut candidate, preference, "", &allowed, false)?;
        let effective: ViewerConfig = serde_json::from_value(candidate).map_err(|e| {
            ConfigError::new(
                "config",
                format!("configuration does not match schema: {e}"),
            )
        })?;
        effective.validate()?;
        Ok(effective)
    }

    /// Store the new effective config and notify observers iff it changed.
    fn publish(&mut self, effective: ViewerConfig) {
        if effective == self.effective {
            return;
        }
        self.effective = effective;
        self.revision += 1;
        let observers = self.observers.clone();
        for observer in &observers {
            observer(&self.effective, self.revision);
        }
    }
}
