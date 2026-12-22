//! Multi-page PDF host export: every non-empty paper layout becomes one page.
//!
//! These are synthetic CPU contracts: no GPU, no window and no file write (the
//! host export returns bytes; the session owns the named-file write). They pin
//! the page selection rule, the per-layout page setup (paper size and
//! rotation), the model-row exclusion and the report data.
#![allow(unused_imports, unused_macros)]
use super::*;

fn point(x: f64, y: f64) -> cad_domain::Point3 {
    cad_domain::Point3 { x, y, z: 0.0 }
}

fn paper_line(id: u128, layout: u128, layer: u128, y: f64) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(layer),
        space: cad_domain::SpaceId::Paper(cad_domain::LayoutId(layout)),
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
            end: point(30.0, y),
        },
        draw_order: 1,
    }
}

fn viewport() -> cad_db::PaperViewport {
    cad_db::PaperViewport {
        clip: vec![
            point(10.0, 10.0),
            point(90.0, 10.0),
            point(90.0, 60.0),
            point(10.0, 60.0),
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

fn plot_record(
    layout: u128,
    paper: &str,
    width: f64,
    height: f64,
    rotation: cad_db::PlotRotation,
) -> cad_db::PlotSettingsRecord {
    cad_db::PlotSettingsRecord {
        layout: cad_domain::LayoutId(layout),
        paper_size_name: paper.into(),
        paper_width: width,
        paper_height: height,
        margins: cad_db::PlotMargins::default(),
        rotation,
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

fn install_drawing(core: &HostCore, drawing: cad_db::DrawingDatabase) {
    let drawing = std::sync::Arc::new(drawing);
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

/// The exact content stream a single-layout plot of `layout` writes, rendered
/// through the public vector API with the same page setup. The multi-page
/// export must carry these streams verbatim on its pages, in layout order.
fn expected_page_content(core: &HostCore, layout: u128) -> String {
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
    let representation = cad_representation::build_paper_space_plot(
        &registry,
        &database,
        cad_domain::LayoutId(layout),
        &context,
        &|_| true,
    )
    .unwrap();
    let document = cad_representation::build_vector_document(&representation, &page).unwrap();
    let bytes = cad_representation::render_pdf(&document).unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let start = text.find("stream\n").expect("stream start") + "stream\n".len();
    let end = text.find("endstream").expect("stream end");
    text[start..end].to_owned()
}

/// Four real sheets plus a model-space line: Layout1/2 carry their own paper
/// line and page setup (A4 portrait and A4 rotated 90 degrees), Layout3 is
/// empty, and Layout4 has a viewport but no paper entity.
fn install_multi_sheet_drawing(core: &HostCore) {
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
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(2),
            name: "GRID".into(),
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
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(2),
            name: "Layout2".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(3),
            name: "Empty".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(4),
            name: "ViewportOnly".into(),
            viewports: vec![viewport()],
        })
        .unwrap();
    builder
        .set_plot_settings(plot_record(
            1,
            "ISO A4",
            210.0,
            297.0,
            cad_db::PlotRotation::None,
        ))
        .unwrap();
    builder
        .set_plot_settings(plot_record(
            2,
            "ISO A4",
            210.0,
            297.0,
            cad_db::PlotRotation::Degrees90,
        ))
        .unwrap();
    builder
        .set_plot_settings(plot_record(
            4,
            "ISO A4",
            210.0,
            297.0,
            cad_db::PlotRotation::None,
        ))
        .unwrap();
    builder.insert_entity(paper_line(101, 1, 1, 40.0)).unwrap();
    builder.insert_entity(paper_line(102, 2, 2, 60.0)).unwrap();
    builder.insert_entity(model_line(201, 20.0)).unwrap();
    install_drawing(core, builder.finish().unwrap());
}

#[test]
pub(crate) fn export_pdf_layouts_writes_one_page_per_non_empty_paper_layout() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
    install_multi_sheet_drawing(&core);
    let before = core
        .controller
        .borrow()
        .drawing()
        .expect("fixture drawing")
        .revision();
    let export = core.export_pdf_layouts().unwrap();
    assert_eq!(
        export.page_names,
        vec!["Layout1", "Layout2", "ViewportOnly"],
        "the model row is not a page and the empty sheet is skipped"
    );
    assert_eq!(export.skipped_empty, vec!["Empty"]);
    assert_eq!(export.dropped, 0);
    assert!(!export.bytes.is_empty());
    let text = String::from_utf8_lossy(&export.bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 5 0 R 7 0 R] /Count 3"),
        "{text}"
    );
    assert_eq!(
        text.matches("/Type /Page /Parent 2 0 R").count(),
        3,
        "{text}"
    );
    // At 96 DPI the planner rounds A4 to 794 x 1123 px, which the PDF writes as
    // 595.5 x 842.25 pt. Layout1 and ViewportOnly are portrait; Layout2 is
    // rotated 90 degrees, so the page size swaps.
    assert_eq!(
        text.matches("/MediaBox [0 0 595.5 842.25]").count(),
        2,
        "{text}"
    );
    assert_eq!(
        text.matches("/MediaBox [0 0 842.25 595.5]").count(),
        1,
        "{text}"
    );
    // Each page carries its own sheet's content stream verbatim, in layout
    // order: Layout1's paper line, Layout2's paper line and the model line seen
    // through ViewportOnly's viewport (the empty sheet has no page).
    let layout1 = expected_page_content(&core, 1);
    let layout2 = expected_page_content(&core, 2);
    let viewport_only = expected_page_content(&core, 4);
    let layout1_at = text.find(&layout1).expect("Layout1 content stream");
    let layout2_at = text.find(&layout2).expect("Layout2 content stream");
    let viewport_at = text
        .find(&viewport_only)
        .expect("ViewportOnly content stream");
    assert!(
        layout1_at < layout2_at && layout2_at < viewport_at,
        "pages keep layout order"
    );
    // The export is a pure read: no revision bump.
    let after = core
        .controller
        .borrow()
        .drawing()
        .expect("fixture drawing")
        .revision();
    assert_eq!(after, before);
}

#[test]
pub(crate) fn export_pdf_layouts_reports_no_pages_when_only_model_and_empty_sheets_exist() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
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
            name: "Empty".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder.insert_entity(model_line(201, 20.0)).unwrap();
    install_drawing(&core, builder.finish().unwrap());

    let export = core.export_pdf_layouts().unwrap();
    assert!(export.page_names.is_empty());
    assert!(export.bytes.is_empty(), "no zero-page PDF is fabricated");
    assert_eq!(export.skipped_empty, vec!["Empty"]);
    assert_eq!(export.dropped, 0);
}

#[test]
pub(crate) fn export_pdf_layouts_applies_the_pdf_include_layers_preference_to_every_page() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
    install_multi_sheet_drawing(&core);
    core.apply_setting(CadSettingKey::PdfIncludeLayers, CadSettingValue::Bool(true))
        .unwrap();
    let export = core.export_pdf_layouts().unwrap();
    let text = String::from_utf8_lossy(&export.bytes).into_owned();
    assert!(text.starts_with("%PDF-1.5\n"), "{text}");
    assert!(text.contains("/Type /OCG /Name (WALLS)"), "{text}");
    assert!(text.contains("/Type /OCG /Name (GRID)"), "{text}");
    // One BDC wrapper per layered path (the model line and the two paper lines).
    assert_eq!(text.matches(" BDC\n").count(), 3, "{text}");
}

#[test]
pub(crate) fn export_pdf_layouts_selected_follows_the_given_order_and_subset() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
    install_multi_sheet_drawing(&core);
    let before = core
        .controller
        .borrow()
        .drawing()
        .expect("fixture drawing")
        .revision();

    let export = core
        .export_pdf_layouts_selected(&[cad_domain::LayoutId(2), cad_domain::LayoutId(1)])
        .unwrap();
    assert_eq!(
        export.page_names,
        vec!["Layout2", "Layout1"],
        "the selected order is the page order"
    );
    assert!(export.skipped_empty.is_empty());
    assert_eq!(export.dropped, 0);
    let text = String::from_utf8_lossy(&export.bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 5 0 R] /Count 2"),
        "{text}"
    );
    let rotated = text
        .find("/MediaBox [0 0 842.25 595.5]")
        .expect("Layout2 page box");
    let portrait = text
        .find("/MediaBox [0 0 595.5 842.25]")
        .expect("Layout1 page box");
    assert!(rotated < portrait, "Layout2 is page 1: {text}");
    let layout2 = expected_page_content(&core, 2);
    let layout1 = expected_page_content(&core, 1);
    let layout2_at = text.find(&layout2).expect("Layout2 content stream");
    let layout1_at = text.find(&layout1).expect("Layout1 content stream");
    assert!(layout2_at < layout1_at, "page content follows the order");

    let single = core
        .export_pdf_layouts_selected(&[cad_domain::LayoutId(4)])
        .unwrap();
    assert_eq!(single.page_names, vec!["ViewportOnly"]);
    let single_text = String::from_utf8_lossy(&single.bytes).into_owned();
    assert!(
        single_text.contains("/Type /Pages /Kids [3 0 R] /Count 1"),
        "{single_text}"
    );
    assert!(
        single_text.contains(&expected_page_content(&core, 4)),
        "the viewport-only layout carries its model content through the viewport"
    );

    let after = core
        .controller
        .borrow()
        .drawing()
        .expect("fixture drawing")
        .revision();
    assert_eq!(after, before, "selected export is a pure read");
}

#[test]
pub(crate) fn export_pdf_layouts_selected_refuses_model_duplicate_unknown_and_empty_layouts() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
    install_multi_sheet_drawing(&core);

    let empty_error = match core.export_pdf_layouts_selected(&[]) {
        Ok(_) => panic!("an empty selection must be refused"),
        Err(error) => format!("{error:?}"),
    };
    assert!(
        empty_error.contains("publish.no_layout"),
        "an empty selection is refused: {empty_error}"
    );
    for (ids, code) in [
        (vec![cad_domain::LayoutId(0)], "publish.model_space"),
        (
            vec![cad_domain::LayoutId(1), cad_domain::LayoutId(1)],
            "publish.duplicate_layout",
        ),
        (vec![cad_domain::LayoutId(99)], "publish.unknown_layout"),
        (vec![cad_domain::LayoutId(3)], "publish.empty_layout"),
    ] {
        let error = match core.export_pdf_layouts_selected(&ids) {
            Ok(_) => panic!("{ids:?} must be refused"),
            Err(error) => format!("{error:?}"),
        };
        assert!(error.contains(code), "{ids:?}: {error}");
    }
}
