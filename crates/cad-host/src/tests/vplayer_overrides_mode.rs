//! `VPLAYEROVERRIDESMODE` at the host boundary: the root
//! `vplayerOverridesMode` preference (default `1`), its real gate on PLOT and
//! EXPORTPDF, and the display-settings projection that feeds the scene build.

#![allow(unused_imports, unused_macros)]
use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

fn point(x: f64, y: f64) -> cad_domain::Point3 {
    cad_domain::Point3 { x, y, z: 0.0 }
}

fn paper_line(id: u128, y: f64) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(0),
        space: cad_domain::SpaceId::Paper(cad_domain::LayoutId(1)),
        geometry: cad_domain::SemanticGeometry::Line {
            start: point(10.0, y),
            end: point(190.0, y),
        },
        draw_order: 1,
    }
}

fn model_line(id: u128, y: f64) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(1),
        space: cad_domain::SpaceId::Model,
        geometry: cad_domain::SemanticGeometry::Line {
            start: point(20.0, y),
            end: point(80.0, y),
        },
        draw_order: 1,
    }
}

fn viewport() -> cad_db::PaperViewport {
    let mut layer_overrides = std::collections::BTreeMap::new();
    layer_overrides.insert(cad_domain::LayerId(1), true);
    cad_db::PaperViewport {
        clip: vec![
            point(10.0, 10.0),
            point(90.0, 10.0),
            point(90.0, 60.0),
            point(10.0, 60.0),
        ],
        model_to_paper: cad_domain::Transform3::translation(point(0.0, 0.0)),
        completeness: cad_domain::Completeness::Complete,
        layer_overrides,
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

fn plot_record() -> cad_db::PlotSettingsRecord {
    cad_db::PlotSettingsRecord {
        layout: cad_domain::LayoutId(1),
        paper_size_name: "ISO A4".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: cad_db::PlotMargins::default(),
        rotation: cad_db::PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: cad_db::PlotType::Layout,
        paper_units: cad_db::PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: None,
        provenance: cad_db::PlotProvenance::Authored,
    }
}

fn install_frozen_viewport_drawing(core: &HostCore) {
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(1),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(1),
            name: "Layout1".into(),
            viewports: vec![viewport()],
        })
        .unwrap();
    builder.set_plot_settings(plot_record()).unwrap();
    builder.insert_entity(paper_line(101, 15.0)).unwrap();
    builder.insert_entity(model_line(201, 30.0)).unwrap();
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
    controller.session.active_space = cad_domain::SpaceId::Paper(cad_domain::LayoutId(1));
}

fn expected_pdf_page(core: &HostCore, layout: u128, override_mode: bool) -> String {
    let database = core
        .controller
        .borrow()
        .drawing()
        .expect("fixture drawing")
        .clone();
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = core.plot_context().unwrap();
    let record = database.plot_settings_for(cad_domain::LayoutId(layout));
    let page = cad_representation::plan_plot_for_record(
        &record,
        cad_representation::PlotTarget::Dpi(96.0),
    )
    .unwrap();
    let representation = cad_representation::build_paper_space_plot_with_viewport_overrides(
        &registry,
        &database,
        cad_domain::LayoutId(layout),
        &context,
        &|_| true,
        override_mode,
    )
    .unwrap();
    let document = cad_representation::build_vector_document(&representation, &page).unwrap();
    let bytes = cad_representation::render_pdf(&document).unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let start = text.find("stream\n").expect("stream start") + "stream\n".len();
    let end = text.find("endstream").expect("stream end");
    text[start..end].to_owned()
}

fn expected_svg(core: &HostCore, override_mode: bool) -> Vec<u8> {
    let database = core
        .controller
        .borrow()
        .drawing()
        .expect("fixture drawing")
        .clone();
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = core.plot_context().unwrap();
    let record = database.plot_settings_for(cad_domain::LayoutId(1));
    let page = cad_representation::plan_plot_for_record(
        &record,
        cad_representation::PlotTarget::Dpi(96.0),
    )
    .unwrap();
    let representation = cad_representation::build_paper_space_plot_with_viewport_overrides(
        &registry,
        &database,
        cad_domain::LayoutId(1),
        &context,
        &|_| true,
        override_mode,
    )
    .unwrap();
    let document = cad_representation::build_vector_document(&representation, &page).unwrap();
    cad_representation::render_svg(&document).unwrap()
}

#[test]
fn vplayer_overrides_mode_defaults_to_one_and_seeds_the_session_mirror() {
    let core = core();
    assert!(core.vplayer_overrides_mode(), "default root leaf is 1");
    assert!(
        core.controller.borrow().session.vplayer_overrides_mode(),
        "session mirror starts at the documented default"
    );
}

#[test]
fn vplayer_overrides_mode_round_trips_through_the_root_preference() {
    let (core, config) = settings_core();
    core.apply_vplayer_overrides_mode(false)
        .expect("mode 0 persists");
    assert!(!core.vplayer_overrides_mode());
    assert!(!core.controller.borrow().session.vplayer_overrides_mode());
    let written = persisted(&config).expect("the write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["vplayerOverridesMode"], serde_json::json!(false));

    // Unrelated preference writes keep the root leaf.
    core.apply_setting(CadSettingKey::SnapEnabled, CadSettingValue::Bool(true))
        .expect("unrelated write");
    let after = persisted(&config).expect("the unrelated write persists");
    let document: serde_json::Value = serde_json::from_str(&after).expect("JSON");
    assert_eq!(document["vplayerOverridesMode"], serde_json::json!(false));

    let reloaded_config = Rc::new(SettingsConfig::with_preference(&after));
    let reloaded = core_with_settings(reloaded_config.clone());
    reloaded.load_startup();
    assert!(
        reloaded.startup_diagnostics.borrow().is_empty(),
        "{:?}",
        reloaded.startup_diagnostics.borrow()
    );
    assert!(!reloaded.vplayer_overrides_mode());
    assert!(!reloaded
        .controller
        .borrow()
        .session
        .vplayer_overrides_mode());

    reloaded
        .apply_vplayer_overrides_mode(true)
        .expect("mode 1 persists");
    assert!(reloaded.vplayer_overrides_mode());
    assert!(reloaded
        .controller
        .borrow()
        .session
        .vplayer_overrides_mode());
    let written = persisted(&reloaded_config).expect("the reloaded write persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert_eq!(document["vplayerOverridesMode"], serde_json::json!(true));
}

#[test]
fn clearing_preferences_drops_the_leaf_and_returns_to_one() {
    let (core, config) = settings_core();
    core.apply_vplayer_overrides_mode(false)
        .expect("mode 0 persists");
    core.clear_user_preference().expect("a real clear");
    assert!(
        core.vplayer_overrides_mode(),
        "default 1 applies after clear"
    );
    assert!(core.controller.borrow().session.vplayer_overrides_mode());
    let written = persisted(&config).expect("the clear persists");
    let document: serde_json::Value = serde_json::from_str(&written).expect("JSON");
    assert!(
        document.get("vplayerOverridesMode").is_none(),
        "a real clear removes the chosen leaf"
    );
}

#[test]
fn exportpdf_honours_the_vplayer_overrides_mode_gate() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
    install_frozen_viewport_drawing(&core);

    let enabled = core.export_pdf_layouts().unwrap();
    let enabled_text = String::from_utf8_lossy(&enabled.bytes).into_owned();
    assert!(
        enabled_text.contains(&expected_pdf_page(&core, 1, true)),
        "mode 1 plots with the viewport freeze applied"
    );

    core.apply_vplayer_overrides_mode(false)
        .expect("mode 0 persists");
    let disabled = core.export_pdf_layouts().unwrap();
    let disabled_text = String::from_utf8_lossy(&disabled.bytes).into_owned();
    assert!(
        disabled_text.contains(&expected_pdf_page(&core, 1, false)),
        "mode 0 ignores the stored viewport freeze"
    );
    assert_ne!(
        expected_pdf_page(&core, 1, true),
        expected_pdf_page(&core, 1, false),
        "the fixture's frozen layer must change the page"
    );
    // The override row itself is still stored: mode 0 only gates the effect.
    assert!(
        core.controller
            .borrow()
            .drawing()
            .expect("drawing")
            .layout(cad_domain::LayoutId(1))
            .expect("layout")
            .viewports[0]
            .layer_overrides
            .get(&cad_domain::LayerId(1))
            == Some(&true)
    );
}

#[test]
fn plot_honours_the_vplayer_overrides_mode_gate() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
    install_frozen_viewport_drawing(&core);

    let enabled_expected = expected_svg(&core, true);
    let disabled_expected = expected_svg(&core, false);
    assert_ne!(enabled_expected, disabled_expected);

    core.request_plot().expect("PLOT with default mode 1");
    {
        let written = files.written.borrow();
        assert_eq!(written.len(), 1);
        assert_eq!(
            written[0].1, enabled_expected,
            "PLOT mode 1 applies the viewport freeze"
        );
    }

    core.apply_vplayer_overrides_mode(false)
        .expect("mode 0 persists");
    core.request_plot().expect("PLOT with mode 0");
    {
        let written = files.written.borrow();
        assert_eq!(written.len(), 2);
        assert_eq!(
            written[1].1, disabled_expected,
            "PLOT mode 0 ignores the viewport freeze"
        );
    }
}

#[test]
fn display_settings_carry_the_session_mirror_into_the_scene_build() {
    let core = core();
    let enabled = {
        let controller = core.controller.borrow();
        crate::state::display_settings(&controller.session, None)
    };
    assert!(enabled.viewport_layer_overrides);
    core.controller
        .borrow_mut()
        .session
        .set_vplayer_overrides_mode(false);
    let disabled = {
        let controller = core.controller.borrow();
        crate::state::display_settings(&controller.session, None)
    };
    assert!(!disabled.viewport_layer_overrides);
}
