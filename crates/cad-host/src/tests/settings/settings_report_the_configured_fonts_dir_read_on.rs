#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn settings_report_the_configured_fonts_dir_read_only() {
    let mut options = options();
    options.fonts_dir = Some(std::path::PathBuf::from("/tmp/yacr-fonts"));
    let platform = HostPlatform {
        files: Rc::new(FakeFiles::default()),
        config_store: Rc::new(SettingsConfig::default()),
        surface: Rc::new(FakeSurface),
        resources: Rc::new(UnsupportedResources),
        capabilities: capabilities(false),
    };
    let core = HostCore::new(options, platform, RenderSessionHandle::default()).unwrap();
    // `--fonts-dir` is reported verbatim (a missing directory stays a hard load
    // error, so the snapshot must not pretend another directory is configured).
    assert_eq!(
        core.settings().fonts_dir.as_deref(),
        Some("/tmp/yacr-fonts")
    );
    // Nothing was persisted, so there is no editable override.
    assert_eq!(core.settings().fonts_dir_override, None);
    assert!(!core.settings().fonts_dir_missing);
}

// --- display options: backgrounds + crosshair --------------------------------
/// Give the demo document one empty paper layout so a space switch is real.
pub(crate) fn install_paper_layout(core: &HostCore) {
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let drawing = std::sync::Arc::new(builder.finish().unwrap());
    let mut controller = core.controller.borrow_mut();
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("the host always has a document")
        .drawing = drawing;
}
#[test]
pub(crate) fn display_settings_default_to_black_backgrounds_and_a_five_percent_crosshair() {
    let core = core();
    let settings = core.settings();
    assert_eq!(settings.background_model, "#000000");
    assert_eq!(settings.background_paper, "#000000");
    assert_eq!(
        settings.crosshair_percent, 5,
        "AutoCAD CURSORSIZE initial value"
    );
    // The defaults are the effective config's, not a second source.
    let effective = core.config_snapshot().effective;
    assert_eq!(
        settings.background_model,
        effective.view.background.model.to_hex()
    );
    assert_eq!(
        settings.background_paper,
        effective.view.background.paper.to_hex()
    );
    assert_eq!(
        settings.crosshair_percent,
        effective.view.crosshair.size_percent
    );
    // And the renderer's documented default (opaque black) is what the frame
    // input carries when no preference was ever written.
    core.sync_render().unwrap();
    assert_eq!(
        core.render.view_snapshot().clear_color,
        [0.0, 0.0, 0.0, 1.0]
    );
}
#[test]
pub(crate) fn the_display_keys_are_persisted_and_reported() {
    let (core, config) = settings_core();

    core.apply_setting(
        CadSettingKey::BackgroundModel,
        CadSettingValue::Text("#FF0000".to_string()),
    )
    .unwrap();
    assert_eq!(core.settings().background_model, "#ff0000");
    assert!(persisted(&config)
        .unwrap()
        .contains("\"model\":\"#ff0000\""));

    core.apply_setting(
        CadSettingKey::BackgroundPaper,
        CadSettingValue::Text("#00ff00".to_string()),
    )
    .unwrap();
    assert_eq!(core.settings().background_paper, "#00ff00");
    assert!(persisted(&config)
        .unwrap()
        .contains("\"paper\":\"#00ff00\""));

    core.apply_setting(CadSettingKey::CrosshairSize, CadSettingValue::Number(25))
        .unwrap();
    assert_eq!(core.settings().crosshair_percent, 25);
    assert!(persisted(&config).unwrap().contains(r#""sizePercent":25"#));

    // Only the allowed display leaves reach durable storage, under their real
    // config paths (never a flattened or invented key).
    let persisted = persisted(&config).unwrap();
    assert!(
        persisted
            .contains("{\"view\":{\"background\":{\"model\":\"#ff0000\",\"paper\":\"#00ff00\"}"),
        "the background leaves are persisted under view.background: {persisted}"
    );
    assert!(
        persisted.contains("\"crosshair\":{\"sizePercent\":25}"),
        "the crosshair leaf is persisted under view.crosshair: {persisted}"
    );
    for forbidden in ["features", "components", "preset", "commandOverrides"] {
        assert!(
            !persisted.contains(forbidden),
            "the preference projection must not carry {forbidden}: {persisted}"
        );
    }
}
#[test]
pub(crate) fn the_display_settings_apply_to_the_next_frame_live() {
    let core = core();
    // The demo document must have a paper layout for the space switch to be a
    // real switch (the same fixture shape the other host contracts use).
    install_paper_layout(&core);
    core.sync_render().unwrap();

    // Model space: the clear colour the renderer will consume is the new one.
    core.apply_setting(
        CadSettingKey::BackgroundModel,
        CadSettingValue::Text("#ff0000".to_string()),
    )
    .unwrap();
    assert_eq!(
        core.render.view_snapshot().clear_color,
        [1.0, 0.0, 0.0, 1.0],
        "the model-space frame clears to the configured colour"
    );

    // Paper space really is a different background: switching space changes the
    // clear colour without reopening anything.
    core.apply_setting(
        CadSettingKey::BackgroundPaper,
        CadSettingValue::Text("#0000ff".to_string()),
    )
    .unwrap();
    core.command(
        cad_app::CommandId::SwitchSpace,
        CommandPayload::Space(SpaceId::Paper(cad_domain::LayoutId(1))),
    )
    .expect("the fixture has the paper layout");
    core.sync_render().unwrap();
    assert_eq!(
        core.render.view_snapshot().clear_color,
        [0.0, 0.0, 1.0, 1.0],
        "the paper-space frame clears to the paper colour"
    );

    // Back to model space: the model colour is still the one configured.
    core.command(
        cad_app::CommandId::SwitchSpace,
        CommandPayload::Space(SpaceId::Model),
    )
    .expect("model space is always switchable");
    core.sync_render().unwrap();
    assert_eq!(
        core.render.view_snapshot().clear_color,
        [1.0, 0.0, 0.0, 1.0]
    );

    // The crosshair size reaches the renderer transient (ADR 0028): the total
    // span is the percentage of the view's world span, split into equal arms.
    core.apply_setting(CadSettingKey::CrosshairSize, CadSettingValue::Number(100))
        .unwrap();
    let at_100 = place_cursor(&core);
    let width_100 = crosshair_width(&at_100);
    core.apply_setting(CadSettingKey::CrosshairSize, CadSettingValue::Number(40))
        .unwrap();
    let at_40 = place_cursor(&core);
    let width_40 = crosshair_width(&at_40);
    assert!(
        (width_40 / width_100 - 0.4).abs() < 1e-9,
        "a 40% crosshair is 0.4x the full span: {width_40} vs {width_100}"
    );
}
#[test]
pub(crate) fn invalid_display_values_are_refused_without_writing() {
    let (core, config) = settings_core();

    for value in ["red", "#abc", "", "#12345", "#gggggg"] {
        let error = core
            .apply_setting(
                CadSettingKey::BackgroundModel,
                CadSettingValue::Text(value.to_string()),
            )
            .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{value:?} must be refused with the stable code: {error:?}"
        );
    }
    // A wrong shape (a number for a colour, a string or an out-of-range number
    // for the crosshair) is refused too, never coerced.
    for (key, value) in [
        (CadSettingKey::BackgroundPaper, CadSettingValue::Number(1)),
        (CadSettingKey::BackgroundPaper, CadSettingValue::Bool(true)),
        (
            CadSettingKey::CrosshairSize,
            CadSettingValue::Text("50".to_string()),
        ),
        (CadSettingKey::CrosshairSize, CadSettingValue::Number(0)),
        (CadSettingKey::CrosshairSize, CadSettingValue::Number(101)),
    ] {
        let error = core.apply_setting(key, value).unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "{key:?} must be refused: {error:?}"
        );
    }

    assert!(
        config.persisted.borrow().is_empty(),
        "a rejected write must not change the preference file"
    );
    let settings = core.settings();
    assert_eq!(settings.background_model, "#000000");
    assert_eq!(settings.background_paper, "#000000");
    assert_eq!(settings.crosshair_percent, 5);
}
#[test]
pub(crate) fn the_display_settings_survive_a_restart() {
    let (core, config) = settings_core();
    core.apply_setting(
        CadSettingKey::BackgroundModel,
        CadSettingValue::Text("#102030".to_string()),
    )
    .unwrap();
    core.apply_setting(
        CadSettingKey::BackgroundPaper,
        CadSettingValue::Text("#405060".to_string()),
    )
    .unwrap();
    core.apply_setting(CadSettingKey::CrosshairSize, CadSettingValue::Number(75))
        .unwrap();
    let persisted = persisted(&config).expect("each write persists");

    let reloaded = core_with_settings(Rc::new(SettingsConfig::with_preference(&persisted)));
    reloaded.load_startup();
    reloaded.sync_render().unwrap();
    assert_eq!(reloaded.settings(), core.settings());
    assert_eq!(reloaded.settings().background_model, "#102030");
    assert_eq!(reloaded.settings().background_paper, "#405060");
    assert_eq!(reloaded.settings().crosshair_percent, 75);
    // The reloaded values reach the live render inputs on the first sync.
    assert_eq!(
        reloaded.render.view_snapshot().clear_color,
        cad_app::viewer_config::HexColor::parse("#102030")
            .unwrap()
            .to_linear_rgba()
    );
    // The reloaded crosshair size reaches the renderer transient on the first
    // sync (a 75 % total span of the view's world width, split into equal arms).
    let segments = place_cursor(&reloaded);
    let expected = 0.75 * view_span_x(&reloaded);
    assert!(
        (crosshair_width(&segments) - expected).abs() < 1e-9,
        "the reloaded 75% crosshair must size the transient: {} vs {expected}",
        crosshair_width(&segments)
    );
}

// --- pickbox / aperture (AutoCAD PICKBOX + APERTURE options) -----------------
#[test]
pub(crate) fn the_pickbox_and_aperture_default_to_the_historical_values() {
    let core = core();
    let settings = core.settings();
    assert_eq!(settings.pickbox_size, 3, "AutoCAD's PICKBOX initial value");
    assert_eq!(
        settings.aperture_size, 12,
        "this project's existing snap aperture"
    );
    // The defaults are the effective config's, not a second source, and they are
    // the domain default bit for bit.
    let effective = core.config_snapshot().effective;
    assert_eq!(settings.pickbox_size, effective.view.pickbox.size_pixels);
    assert_eq!(settings.aperture_size, effective.view.aperture.size_pixels);
    let policy = core.tolerance_policy();
    let default = cad_domain::TolerancePolicy::default();
    assert_eq!(
        policy.pickbox_logical_pixels.to_bits(),
        default.pickbox_logical_pixels.to_bits()
    );
    assert_eq!(
        policy.interaction_logical_pixels.to_bits(),
        default.interaction_logical_pixels.to_bits()
    );
    // The renderer transient the host feeds draws the pick predicate's radius.
    let segments = place_cursor(&core);
    let expected = 3.0 * view_scale_of(&core) * 2.0;
    assert!(
        (pickbox_side(&segments) - expected).abs() < 1e-9,
        "the transient pickbox side must be 2 x 3 px x scale: {} vs {expected}",
        pickbox_side(&segments)
    );
}
#[test]
pub(crate) fn the_pickbox_and_aperture_keys_are_persisted_and_reported() {
    let (core, config) = settings_core();

    core.apply_setting(CadSettingKey::PickboxSize, CadSettingValue::Number(6))
        .unwrap();
    assert_eq!(core.settings().pickbox_size, 6);
    let written = persisted(&config).expect("the pickbox write persists");
    assert!(
        written.contains("{\"view\":{\"pickbox\":{\"sizePixels\":6}}}"),
        "the pickbox leaf is persisted under view.pickbox: {written}"
    );
    assert!(!written.contains("aperture"), "{written}");

    core.apply_setting(CadSettingKey::ApertureSize, CadSettingValue::Number(24))
        .unwrap();
    assert_eq!(core.settings().aperture_size, 24);
    let written = persisted(&config).expect("the aperture write persists");
    assert!(
        written.contains("\"aperture\":{\"sizePixels\":24}"),
        "the aperture leaf is persisted under view.aperture: {written}"
    );
    // Both leaves coexist under their real config paths.
    assert!(
        written.contains("\"pickbox\":{\"sizePixels\":6}"),
        "{written}"
    );
}
#[test]
pub(crate) fn out_of_range_pickbox_and_aperture_writes_are_refused_without_writing() {
    let (core, config) = settings_core();

    // AutoCAD's ranges: pickbox 1..=50 (0 rejected as "no pickbox" is not
    // modelled), aperture 1..=50. Both bounds are accepted and everything
    // outside is refused, never clamped.
    for pixels in [0, 51, 1000] {
        let error = core
            .apply_setting(CadSettingKey::PickboxSize, CadSettingValue::Number(pixels))
            .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "pickbox {pixels} must be refused with the stable code: {error:?}"
        );
    }
    for pixels in [0, 51, 1000] {
        let error = core
            .apply_setting(CadSettingKey::ApertureSize, CadSettingValue::Number(pixels))
            .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "aperture {pixels} must be refused with the stable code: {error:?}"
        );
    }
    // A wrong shape is refused too, never coerced.
    for value in [
        CadSettingValue::Text("6".to_string()),
        CadSettingValue::Bool(true),
    ] {
        let error = core
            .apply_setting(CadSettingKey::PickboxSize, value.clone())
            .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "pickbox {value:?} must be refused: {error:?}"
        );
        let error = core
            .apply_setting(CadSettingKey::ApertureSize, value)
            .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(code) if code == SETTINGS_INVALID_VALUE),
            "aperture must be refused: {error:?}"
        );
    }

    assert!(
        config.persisted.borrow().is_empty(),
        "a rejected write must not change the preference file"
    );
    assert_eq!(core.settings().pickbox_size, 3);
    assert_eq!(core.settings().aperture_size, 12);
}
