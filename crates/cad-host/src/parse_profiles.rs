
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
