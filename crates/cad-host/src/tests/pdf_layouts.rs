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

/// The same record with an explicit plot scale (`numerator:denominator`).
fn plot_record_with_scale(
    layout: u128,
    paper: &str,
    width: f64,
    height: f64,
    rotation: cad_db::PlotRotation,
    numerator: f64,
    denominator: f64,
) -> cad_db::PlotSettingsRecord {
    let mut record = plot_record(layout, paper, width, height, rotation);
    record.scale_numerator = numerator;
    record.scale_denominator = denominator;
    record
}

/// The `/MediaBox` a stored record plans to at 96 DPI, formatted the way the
/// PDF writer formats it (planned pixels × 72/96).
fn expected_media_box(core: &HostCore, layout: u128) -> String {
    let database = core
        .controller
        .borrow()
        .drawing()
        .expect("fixture drawing")
        .clone();
    let record = database.plot_settings_for(cad_domain::LayoutId(layout));
    let page = cad_representation::plan_plot_for_record(
        &record,
        cad_representation::PlotTarget::Dpi(96.0),
    )
    .unwrap();
    format!(
        "/MediaBox [0 0 {} {}]",
        page.width as f64 * 0.75,
        page.height as f64 * 0.75
    )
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
pub(crate) fn export_pdf_layouts_uses_each_layouts_paper_size_and_scale() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    for (id, name) in [(0u128, "0"), (1, "WALLS")] {
        builder
            .insert_layer(cad_db::Layer {
                id: cad_domain::LayerId(id),
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for (id, name) in [(1u128, "A4Portrait"), (2, "A3Landscape"), (3, "Scaled")] {
        builder
            .insert_layout(cad_db::Layout {
                id: cad_domain::LayoutId(id),
                name: name.into(),
                viewports: Vec::new(),
            })
            .unwrap();
    }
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
            "ISO A3",
            420.0,
            297.0,
            cad_db::PlotRotation::None,
        ))
        .unwrap();
    builder
        .set_plot_settings(plot_record_with_scale(
            3,
            "ISO A4",
            210.0,
            297.0,
            cad_db::PlotRotation::None,
            2.0,
            1.0,
        ))
        .unwrap();
    builder.insert_entity(paper_line(101, 1, 1, 40.0)).unwrap();
    builder.insert_entity(paper_line(102, 2, 1, 40.0)).unwrap();
    builder.insert_entity(paper_line(103, 3, 1, 40.0)).unwrap();
    install_drawing(&core, builder.finish().unwrap());

    let export = core.export_pdf_layouts().unwrap();
    assert_eq!(
        export.page_names,
        vec!["A4Portrait", "A3Landscape", "Scaled"],
        "one page per selected layout, in layout order"
    );
    assert!(export.skipped_empty.is_empty());
    let text = String::from_utf8_lossy(&export.bytes).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    assert!(
        text.contains("/Type /Pages /Kids [3 0 R 5 0 R 7 0 R] /Count 3"),
        "{text}"
    );
    let a4_box = expected_media_box(&core, 1);
    let a3_box = expected_media_box(&core, 2);
    let scaled_box = expected_media_box(&core, 3);
    assert_ne!(a4_box, a3_box, "the paper size changes the page box");
    assert_ne!(a4_box, scaled_box, "the plot scale changes the page box");
    for (label, box_text) in [("A4", &a4_box), ("A3", &a3_box), ("scaled", &scaled_box)] {
        assert!(
            text.contains(box_text.as_str()),
            "{label} {box_text}: {text}"
        );
    }
    let a4 = expected_page_content(&core, 1);
    let a3 = expected_page_content(&core, 2);
    let scaled = expected_page_content(&core, 3);
    assert_ne!(a4, scaled, "the plot scale changes the page geometry");
    let a4_at = text.find(&a4).expect("A4 content stream");
    let a3_at = text.find(&a3).expect("A3 content stream");
    let scaled_at = text.find(&scaled).expect("scaled content stream");
    assert!(
        a4_at < a3_at && a3_at < scaled_at,
        "pages keep layout order"
    );
}

#[test]
pub(crate) fn export_pdf_layouts_refuses_more_than_the_page_budget_before_rendering() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
    let limit = crate::save::MAX_PDF_LAYOUT_PAGES;
    let count = limit + 1;
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    for (id, name) in [(0u128, "0"), (1, "WALLS")] {
        builder
            .insert_layer(cad_db::Layer {
                id: cad_domain::LayerId(id),
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for index in 0..count {
        let id = (index + 1) as u128;
        builder
            .insert_layout(cad_db::Layout {
                id: cad_domain::LayoutId(id),
                name: format!("Layout{id}"),
                viewports: Vec::new(),
            })
            .unwrap();
        builder
            .set_plot_settings(plot_record(
                id,
                "ISO A4",
                210.0,
                297.0,
                cad_db::PlotRotation::None,
            ))
            .unwrap();
        builder
            .insert_entity(paper_line(1000 + id, id, 1, 40.0))
            .unwrap();
    }
    install_drawing(&core, builder.finish().unwrap());

    let error = match core.export_pdf_layouts() {
        Ok(_) => panic!("more than the page budget must be refused"),
        Err(error) => format!("{error:?}"),
    };
    assert!(error.contains("publish.page_budget"), "{error}");
    assert!(error.contains(&limit.to_string()), "{error}");

    let all_ids: Vec<cad_domain::LayoutId> =
        (1..=count as u128).map(cad_domain::LayoutId).collect();
    let error = match core.export_pdf_layouts_selected(&all_ids) {
        Ok(_) => panic!("an over-budget selection must be refused"),
        Err(error) => format!("{error:?}"),
    };
    assert!(error.contains("publish.page_budget"), "{error}");

    let within: Vec<cad_domain::LayoutId> = (1..=limit as u128).map(cad_domain::LayoutId).collect();
    let export = core
        .export_pdf_layouts_selected(&within)
        .expect("the at-budget selection publishes");
    assert_eq!(export.page_names.len(), limit);
    assert_eq!(
        export.page_names.first().map(String::as_str),
        Some("Layout1")
    );
    let last_name = format!("Layout{limit}");
    assert_eq!(
        export.page_names.last().map(String::as_str),
        Some(last_name.as_str())
    );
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
