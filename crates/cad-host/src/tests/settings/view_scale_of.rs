#![allow(unused_imports, unused_macros)]
use super::*;

/// World units per logical pixel of the active 2D view.
pub(crate) fn view_scale_of(core: &HostCore) -> f64 {
    let c = core.controller.borrow();
    c.application.workspace.viewports[&c.viewport_id].world_per_px()
}
/// The world-space X span of the active 2D view.
pub(crate) fn view_span_x(core: &HostCore) -> f64 {
    let c = core.controller.borrow();
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    viewport.world_per_px() * viewport.logical_size[0]
}
/// Place the pointer at the viewport centre and sync; returns the renderer-owned
/// transient cursor segments the host fed (ADR 0028).
pub(crate) fn place_cursor(core: &HostCore) -> Vec<[cad_domain::Point3; 2]> {
    let pixel = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        [
            viewport.logical_size[0] * 0.5,
            viewport.logical_size[1] * 0.5,
        ]
    };
    core.cursor_logical.set(Some(pixel));
    core.sync_render().expect("the cursor sync succeeds");
    core.render
        .cursor_transient()
        .expect("a 2D cursor produces transient geometry")
        .segments
}
/// The horizontal crosshair arm length (segment 0).
pub(crate) fn crosshair_width(segments: &[[cad_domain::Point3; 2]]) -> f64 {
    (segments[0][1].x - segments[0][0].x).abs()
}
/// The length of the first pickbox side (segment 2).
pub(crate) fn pickbox_side(segments: &[[cad_domain::Point3; 2]]) -> f64 {
    let [a, b] = segments[2];
    ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
}

// --- typed settings surface -------------------------------------------------
/// A config store with a fixed config/preference text and a record of every
/// persisted projection, so a test can assert both the startup input and the
/// exact JSON leaves a write produced (the persisted projection is also reloaded
/// through the real parser below; JSON is parsed in these tests, never in the
/// host's production read/write path beyond the `wgpu_backend` merge).
#[derive(Default)]
pub(crate) struct SettingsConfig {
    config: Option<String>,
    preference: Option<String>,
    pub(crate) persisted: RefCell<Vec<String>>,
}
impl SettingsConfig {
    pub(crate) fn with_preference(text: &str) -> Self {
        Self {
            preference: Some(text.to_string()),
            ..Self::default()
        }
    }
}
impl ConfigStore for SettingsConfig {
    fn load_config(&self) -> ConfigLoad {
        match &self.config {
            Some(text) => ConfigLoad::Text {
                path: "config.json".to_string(),
                text: text.clone(),
            },
            None => ConfigLoad::Absent,
        }
    }

    fn load_preference(&self) -> ConfigLoad {
        match &self.preference {
            Some(text) => ConfigLoad::Text {
                path: "preference.json".to_string(),
                text: text.clone(),
            },
            None => ConfigLoad::Absent,
        }
    }

    fn persist_preference(&self, text: &str) -> CadResult<()> {
        self.persisted.borrow_mut().push(text.to_string());
        Ok(())
    }
}
pub(crate) fn persisted(config: &SettingsConfig) -> Option<String> {
    config.persisted.borrow().last().cloned()
}
/// A platform that records the suggested save name and refuses the picker, so
/// the suggested extension is observable without a dialog or a real export.
#[derive(Default)]
pub(crate) struct NameRecordingFiles {
    suggested: RefCell<Vec<String>>,
}
impl PlatformFiles for NameRecordingFiles {
    fn begin_open(&self) -> CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, _target: &FileTarget) -> CadResult<()> {
        Ok(())
    }
    fn begin_save(&self, _purpose: SavePurpose, default_name: &str) -> CadResult<()> {
        self.suggested.borrow_mut().push(default_name.to_string());
        Err(CadError::Cancelled)
    }
    fn write_atomic(&self, _target: &FileTarget, _bytes: &[u8]) -> CadResult<()> {
        Ok(())
    }
    fn set_source(&self, _target: Option<&FileTarget>) {}
    fn poll(&self) -> Vec<FileEvent> {
        Vec::new()
    }
}
pub(crate) fn core_with_settings(config: Rc<SettingsConfig>) -> HostCore {
    core_with_config(config)
}
pub(crate) fn settings_core() -> (HostCore, Rc<SettingsConfig>) {
    let config = Rc::new(SettingsConfig::default());
    (core_with_settings(config.clone()), config)
}
#[test]
pub(crate) fn settings_default_to_the_effective_host_config() {
    let core = core();
    let settings = core.settings();
    assert!(!settings.grid, "the host default keeps the grid off");
    assert!(settings.axes);
    assert!(settings.selection_highlight);
    assert!(settings.snap_hints);
    assert_eq!(settings.plot_format, "svg");
    assert!(settings.snap_enabled, "the session default enables snap");
    assert!(settings.hover_preview);
    assert_eq!(settings.fonts_dir, None);

    // The config-derived fields are the effective config, not a second source.
    let effective = core.config_snapshot().effective;
    assert_eq!(settings.grid, effective.view.overlays.grid);
    assert_eq!(settings.axes, effective.view.overlays.axes);
    assert_eq!(
        settings.selection_highlight,
        effective.view.overlays.selection_highlight
    );
    assert_eq!(settings.snap_hints, effective.view.overlays.snap_hints);
    assert_eq!(
        settings.plot_format,
        effective.ui.export.plot_format.as_str()
    );
}
#[test]
pub(crate) fn each_writable_key_is_persisted_and_reported() {
    let (core, config) = settings_core();

    core.apply_setting(CadSettingKey::Grid, CadSettingValue::Bool(true))
        .unwrap();
    assert!(core.settings().grid);
    assert!(persisted(&config).unwrap().contains(r#""grid":true"#));

    core.apply_setting(CadSettingKey::Axes, CadSettingValue::Bool(false))
        .unwrap();
    assert!(!core.settings().axes);
    assert!(persisted(&config).unwrap().contains(r#""axes":false"#));

    core.apply_setting(
        CadSettingKey::SelectionHighlight,
        CadSettingValue::Bool(false),
    )
    .unwrap();
    assert!(!core.settings().selection_highlight);
    assert!(persisted(&config)
        .unwrap()
        .contains(r#""selectionHighlight":false"#));

    core.apply_setting(CadSettingKey::SnapHints, CadSettingValue::Bool(false))
        .unwrap();
    assert!(!core.settings().snap_hints);
    assert!(persisted(&config).unwrap().contains(r#""snapHints":false"#));

    core.apply_setting(
        CadSettingKey::PlotFormat,
        CadSettingValue::Text("pdf".to_string()),
    )
    .unwrap();
    assert_eq!(core.settings().plot_format, "pdf");
    assert!(persisted(&config)
        .unwrap()
        .contains(r#""plotFormat":"pdf""#));

    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(false))
        .unwrap();
    assert!(!core.settings().snap_enabled);
    assert!(!core.controller.borrow().snap_enabled());
    assert!(persisted(&config)
        .unwrap()
        .contains(r#""snapEnabled":false"#));

    core.apply_setting(CadSettingKey::HoverPreview, CadSettingValue::Bool(false))
        .unwrap();
    assert!(!core.settings().hover_preview);
    assert!(!core.controller.borrow().hover_preview_enabled());
    assert!(persisted(&config)
        .unwrap()
        .contains(r#""hoverPreview":false"#));

    core.apply_setting(
        CadSettingKey::MsaaMode,
        CadSettingValue::Text("off".to_string()),
    )
    .unwrap();
    assert_eq!(core.settings().msaa_mode, "off");
    assert!(persisted(&config)
        .unwrap()
        .contains(r#""msaa":{"mode":"off"}"#));

    // The persisted projection is the allowed leaves only: no capability and no
    // unrelated configuration field leaked into durable storage.
    let persisted = persisted(&config).unwrap();
    for forbidden in ["features", "components", "preset", "commandOverrides"] {
        assert!(
            !persisted.contains(forbidden),
            "the preference projection must not carry {forbidden}: {persisted}"
        );
    }
}
#[test]
pub(crate) fn overlay_settings_change_the_values_the_render_path_reads() {
    let core = core();
    // Publish the effective config once: `HostCore::new` installs the host
    // policy in the store, and the render inputs follow on the first sync.
    core.sync_render().unwrap();
    assert!(!core.render.overlays().visibility.grid);
    assert!(!core.controller.borrow().grid_enabled(), "grid starts off");

    core.apply_setting(CadSettingKey::Grid, CadSettingValue::Bool(true))
        .unwrap();
    assert!(
        core.controller.borrow().grid_enabled(),
        "an Options write also opens the live session gate"
    );
    assert!(core.render.overlays().visibility.grid);

    core.apply_setting(CadSettingKey::Axes, CadSettingValue::Bool(false))
        .unwrap();
    assert!(!core.render.overlays().visibility.axes);

    core.apply_setting(
        CadSettingKey::SelectionHighlight,
        CadSettingValue::Bool(false),
    )
    .unwrap();
    assert!(!core.render.overlays().visibility.selection_highlight);

    core.apply_setting(CadSettingKey::SnapHints, CadSettingValue::Bool(false))
        .unwrap();
    assert!(!core.render.overlays().visibility.snap_hints);
}
#[test]
pub(crate) fn plot_format_pdf_changes_the_suggested_save_extension() {
    let files = Rc::new(NameRecordingFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
    core.apply_setting(
        CadSettingKey::PlotFormat,
        CadSettingValue::Text("pdf".to_string()),
    )
    .unwrap();
    let _ = core.request_plot();
    let suggested = files.suggested.borrow();
    assert_eq!(suggested.len(), 1);
    assert!(
        suggested[0].ends_with(".pdf"),
        "the suggested plot name is .pdf: {}",
        suggested[0]
    );
}
#[test]
pub(crate) fn startup_preference_seeds_the_live_session_switches() {
    let config = Rc::new(SettingsConfig::with_preference(
        r#"{"interaction":{"snapEnabled":false,"hoverPreview":false}}"#,
    ));
    let core = core_with_settings(config);
    core.load_startup();

    let settings = core.settings();
    assert!(!settings.snap_enabled);
    assert!(!settings.hover_preview);
    let controller = core.controller.borrow();
    assert!(!controller.snap_enabled());
    assert!(!controller.hover_preview_enabled());
}
#[test]
pub(crate) fn startup_seeding_survives_a_document_replacement() {
    let config = Rc::new(SettingsConfig::with_preference(
        r#"{"interaction":{"snapEnabled":false}}"#,
    ));
    let core = core_with_settings(config);
    core.load_startup();
    assert!(!core.settings().snap_enabled);

    // A replacement rebuilds SessionState (switches back to their defaults);
    // the host re-applies the persisted interaction choice.
    core.controller.borrow_mut().new_blank_document().unwrap();
    core.note_document_replaced();
    assert!(
        !core.settings().snap_enabled,
        "the persisted snap choice survives open/new"
    );
    assert!(
        core.settings().hover_preview,
        "an unset interaction field keeps the session default"
    );
}
#[test]
pub(crate) fn write_then_reload_returns_the_same_effective_settings() {
    let (core, config) = settings_core();
    core.apply_setting(CadSettingKey::Grid, CadSettingValue::Bool(true))
        .unwrap();
    core.apply_setting(
        CadSettingKey::PlotFormat,
        CadSettingValue::Text("pdf".to_string()),
    )
    .unwrap();
    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(false))
        .unwrap();
    let persisted = persisted(&config).expect("each write persists");

    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&persisted)));
    reloaded.load_startup();
    assert_eq!(reloaded.settings(), core.settings());
    assert!(reloaded.settings().grid);
    assert_eq!(reloaded.settings().plot_format, "pdf");
    assert!(!reloaded.settings().snap_enabled);
}
#[test]
pub(crate) fn write_rejections_are_explicit_and_leave_the_preference_untouched() {
    let (core, config) = settings_core();

    // Unknown keys are outside the closed table; the wire parse maps them to a
    // stable code instead of ignoring them.
    for key in ["bogus", "view.overlays.grid", "Grid", ""] {
        assert_eq!(CadSettingKey::parse(key), None, "{key:?} is not writable");
    }
    for key in CadSettingKey::ALL {
        assert_eq!(CadSettingKey::parse(key.key()), Some(key));
    }
    assert_eq!(SETTINGS_UNKNOWN_KEY, "settings.unknown_key");

    // A format the CPU vector path cannot produce is refused by name.
    let error = core
        .apply_setting(
            CadSettingKey::PlotFormat,
            CadSettingValue::Text("png".to_string()),
        )
        .unwrap_err();
    assert!(matches!(
        &error,
        CadError::InvalidInput(code) if code == SETTINGS_INVALID_PLOT_FORMAT
    ));

    // A wrong value type is refused, not coerced.
    let error = core
        .apply_setting(
            CadSettingKey::Grid,
            CadSettingValue::Text("true".to_string()),
        )
        .unwrap_err();
    assert!(matches!(
        &error,
        CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE
    ));
    let error = core
        .apply_setting(CadSettingKey::PlotFormat, CadSettingValue::Bool(true))
        .unwrap_err();
    assert!(matches!(
        &error,
        CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE
    ));

    // Nothing was written and the effective values are unchanged.
    assert!(
        config.persisted.borrow().is_empty(),
        "a rejected write must not change the preference file"
    );
    assert!(!core.settings().grid);
    assert_eq!(core.settings().plot_format, "svg");
}
