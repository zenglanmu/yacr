//! P0 plot contract: `PLOT` prints **the sheet the session is on**.
//!
//! The host used to choose the layout with the most viewports, so plotting
//! from Layout2 could write Layout1's page. The two sheets in this fixture have
//! different paper sizes and their own paper-space line, so the written bytes
//! identify the sheet exactly: the test re-renders both sheets with the public
//! representation API and compares bytes, rather than searching for a marker
//! string that a prolog could also contain.
#![allow(unused_imports, unused_macros)]
use super::*;

fn point(x: f64, y: f64) -> cad_domain::Point3 {
    cad_domain::Point3 { x, y, z: 0.0 }
}

fn paper_line(id: u128, layout: u128, y: f64) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(0),
        space: cad_domain::SpaceId::Paper(cad_domain::LayoutId(layout)),
        geometry: cad_domain::SemanticGeometry::Line {
            start: point(10.0, y),
            end: point(190.0, y),
        },
        draw_order: 1,
    }
}

fn viewport(y: f64) -> cad_db::PaperViewport {
    cad_db::PaperViewport {
        clip: vec![
            point(10.0, y),
            point(190.0, y),
            point(190.0, y + 100.0),
            point(10.0, y + 100.0),
        ],
        model_to_paper: cad_domain::Transform3::translation(point(0.0, 0.0)),
        completeness: cad_domain::Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

fn plot_record(layout: u128, paper: &str, width: f64, height: f64) -> cad_db::PlotSettingsRecord {
    cad_db::PlotSettingsRecord {
        layout: cad_domain::LayoutId(layout),
        paper_size_name: paper.into(),
        paper_width: width,
        paper_height: height,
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

/// Two real sheets: `Layout1` is the *richest* (two viewports), `Layout2` — the
/// one the session is on in the test — has no viewport at all, and each sheet
/// carries its own paper line and page size.
fn install_two_sheets(core: &HostCore) {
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
            name: "Layout1".into(),
            viewports: vec![viewport(10.0), viewport(120.0)],
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(2),
            name: "Layout2".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .set_plot_settings(plot_record(1, "ISO A4", 210.0, 297.0))
        .unwrap();
    builder
        .set_plot_settings(plot_record(2, "ISO A3", 420.0, 297.0))
        .unwrap();
    builder.insert_entity(paper_line(101, 1, 40.0)).unwrap();
    builder.insert_entity(paper_line(102, 2, 60.0)).unwrap();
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

/// Render one sheet exactly the way `export_plot` renders the plot target.
fn render_sheet(core: &HostCore, layout: cad_domain::LayoutId) -> Vec<u8> {
    let database = core
        .controller
        .borrow()
        .drawing()
        .expect("the fixture document")
        .clone();
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = core.plot_context().unwrap();
    let record = database.plot_settings_for(layout);
    let page = cad_representation::plan_plot_for_record(
        &record,
        cad_representation::PlotTarget::Dpi(96.0),
    )
    .unwrap();
    let representation =
        cad_representation::build_paper_space_plot(&registry, &database, layout, &context, &|_| {
            true
        })
        .unwrap();
    let document = cad_representation::build_vector_document(&representation, &page).unwrap();
    cad_representation::render_svg(&document).unwrap()
}

#[test]
pub(crate) fn plot_prints_the_layout_the_session_is_on_not_the_richest_sheet() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
    install_two_sheets(&core);
    // The fixture must be able to tell the two sheets apart, or the whole
    // comparison would be vacuous.
    let layout1 = render_sheet(&core, cad_domain::LayoutId(1));
    let layout2 = render_sheet(&core, cad_domain::LayoutId(2));
    assert_ne!(
        layout1, layout2,
        "the two sheets render different pages (paper size + own paper line)"
    );

    {
        let mut controller = core.controller.borrow_mut();
        controller.session.active_space = cad_domain::SpaceId::Paper(cad_domain::LayoutId(2));
    }
    // With `Layout2` current the richer `Layout1` must not be chosen.
    core.request_plot().unwrap();
    let written = files.written.borrow();
    assert_eq!(written.len(), 1, "one vector file is written");
    assert!(
        written[0].0.ends_with(".svg"),
        "the default plot format is svg: {}",
        written[0].0
    );
    assert_eq!(
        written[0].1, layout2,
        "PLOT writes the active layout's page, byte for byte"
    );
    assert_ne!(
        written[0].1, layout1,
        "the sheet with the most viewports is not plotted while another sheet is current"
    );
}

#[test]
pub(crate) fn model_space_keeps_the_documented_populated_sheet_fallback() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
    install_two_sheets(&core);
    // Model space owns no page setup, so the fallback stays: the populated
    // sheet (the one with viewports) rather than a refusal or a blank page.
    assert!(matches!(
        core.controller.borrow().session.active_space,
        cad_domain::SpaceId::Model
    ));
    core.request_plot().unwrap();
    let written = files.written.borrow();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].1, render_sheet(&core, cad_domain::LayoutId(1)));
}

#[test]
pub(crate) fn a_stale_session_layout_falls_back_instead_of_failing_the_plot() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
    install_two_sheets(&core);
    {
        let mut controller = core.controller.borrow_mut();
        // A layout deleted while selected leaves this id behind; the plot must
        // still produce a page instead of failing on a sheet that is gone.
        controller.session.active_space = cad_domain::SpaceId::Paper(cad_domain::LayoutId(99));
    }
    core.request_plot().unwrap();
    let written = files.written.borrow();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].1, render_sheet(&core, cad_domain::LayoutId(1)));
}

/// `Include layer information` is a real PDF plot option: with
/// `ui.export.pdfIncludeLayers` off (default) the `.pdf` output is the
/// historical layer-free PDF 1.4; with it on the PDF carries one Optional
/// Content Group per drawing layer and wraps each layer's paths in
/// `/OC /L<n> BDC ... EMC`. Setting it changes no document data.
#[test]
pub(crate) fn pdf_plot_include_layers_setting_controls_optional_content_groups() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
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
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .set_plot_settings(plot_record(1, "ISO A4", 210.0, 297.0))
        .unwrap();
    let mut line = paper_line(201, 1, 50.0);
    line.layer = cad_domain::LayerId(1);
    builder.insert_entity(line).unwrap();
    let drawing = std::sync::Arc::new(builder.finish().unwrap());
    {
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
    core.apply_setting(
        CadSettingKey::PlotFormat,
        CadSettingValue::Text("pdf".to_string()),
    )
    .unwrap();

    // Default: layer information off, PDF 1.4, no optional-content objects.
    core.request_plot().unwrap();
    let plain = files.written.borrow()[0].clone();
    assert!(plain.0.ends_with(".pdf"), "pdf plot target: {}", plain.0);
    let plain_text = String::from_utf8_lossy(&plain.1).into_owned();
    assert!(plain_text.starts_with("%PDF-1.4\n"), "{plain_text}");
    assert!(!plain_text.contains("/OCProperties"), "{plain_text}");
    assert!(!plain_text.contains("/Type /OCG"), "{plain_text}");

    // Opt in: the next PDF plot carries the WALLS layer as an OCG.
    core.apply_setting(CadSettingKey::PdfIncludeLayers, CadSettingValue::Bool(true))
        .unwrap();
    core.request_plot().unwrap();
    let layered = files.written.borrow()[1].clone();
    assert!(layered.0.ends_with(".pdf"));
    let layered_text = String::from_utf8_lossy(&layered.1).into_owned();
    assert!(layered_text.starts_with("%PDF-1.5\n"), "{layered_text}");
    assert!(layered_text.contains("/OCProperties"), "{layered_text}");
    assert!(
        layered_text.contains("/Type /OCG /Name (WALLS)"),
        "{layered_text}"
    );
    assert!(layered_text.contains("/OC /L0 BDC\n"), "{layered_text}");
    assert!(layered_text.contains("\nEMC\n"), "{layered_text}");
}
