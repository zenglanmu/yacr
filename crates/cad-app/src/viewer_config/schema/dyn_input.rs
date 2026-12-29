impl InteractionConfig {
    /// The seven dynamic-input preference values with their documented
    /// defaults applied (`None` means the user never chose one).
    pub fn dyn_input_settings(&self) -> crate::DynInputSettings {
        let defaults = crate::DynInputSettings::default();
        crate::DynInputSettings {
            pi_vis: self.dyn_pi_vis.unwrap_or(defaults.pi_vis),
            pi_coords: self.dyn_pi_coords.unwrap_or(defaults.pi_coords),
            pi_format: self.dyn_pi_format.unwrap_or(defaults.pi_format),
            digrip: self.dyn_digrip.unwrap_or(defaults.digrip),
            di_vis: self.dyn_di_vis.unwrap_or(defaults.di_vis),
            tooltips: self.dyn_tooltips.unwrap_or(defaults.tooltips),
            info_tips: self.dyn_info_tips.unwrap_or(defaults.info_tips),
        }
    }

    /// The accepted pinch-deadzone range in CSS pixels (both channels).
    ///
    /// Zero would commit on the first jittery sample and a large value would
    /// swallow a real gesture, so the range is bounded and out-of-range values are
    /// refused by name in both the schema and the closed settings table.
    pub const PINCH_DEADZONE_RANGE: std::ops::RangeInclusive<u32> = 2..=48;
}
impl Default for InteractionConfig {
    fn default() -> Self {
        Self {
            pointer: true,
            touch: true,
            keyboard_shortcuts: true,
            snap_enabled: None,
            hover_preview: None,
            grid_snap_enabled: None,
            ortho_enabled: None,
            snap_spacing: None,
            left_drag_pans: false,
            orbit_sensitivity_percent: 100.0,
            orbit_pole_mode: crate::OrbitPoleMode::Clamp,
            pinch_pan_deadzone_px: 8,
            pinch_zoom_deadzone_px: 8,
            pinch_switch_channel: false,
            dyn_mode: None,
            dynamic_prompt: None,
            dyn_pi_vis: None,
            dyn_pi_coords: None,
            dyn_pi_format: None,
            dyn_digrip: None,
            dyn_di_vis: None,
            dyn_tooltips: None,
            dyn_info_tips: None,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewerConfig {
    pub schema_version: u32,
    pub ui: UiConfig,
    pub features: FeaturesConfig,
    pub view: ViewConfig,
    pub interaction: InteractionConfig,
    /// Read-side import budgets (`import.maxMeshEdges`). Not a view/scene
    /// value: it is consumed by the format dispatch before a document exists.
    pub import: super::ImportConfig,
}
impl Default for ViewerConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            ui: UiConfig::default(),
            features: FeaturesConfig::default(),
            view: ViewConfig::default(),
            interaction: InteractionConfig::default(),
            import: super::ImportConfig::default(),
        }
    }
}
