//! Host `PLOT` and `EXPORTPDF` layer-visibility contracts.
//!
//! Both vector exports use the same effective visibility the display layer
//! state defines: a globally off/frozen layer is hidden, a baked `invisible`
//! entity is hidden, and a block member is judged on its effective layer (a
//! layer-`0` member follows its containing `INSERT`'s layer). The expected
//! bytes are rendered from a reference database that simply does not contain
//! the hidden entities, so the comparison proves they are absent.
#![allow(unused_imports, unused_macros)]
use super::*;

fn pt(x: f64, y: f64) -> cad_domain::Point3 {
    cad_domain::Point3 { x, y, z: 0.0 }
}

fn line(
    id: u128,
    layer: u128,
    space: cad_domain::SpaceId,
    start: (f64, f64),
    end: (f64, f64),
    order: i64,
) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(layer),
        space,
        geometry: cad_domain::SemanticGeometry::Line {
            start: pt(start.0, start.1),
            end: pt(end.0, end.1),
        },
        draw_order: order,
    }
}

fn text(id: u128, layer: u128, space: cad_domain::SpaceId, order: i64) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbText".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(layer),
        space,
        geometry: cad_domain::SemanticGeometry::Text {
            text: "hidden".into(),
            position: pt(20.0, 215.0),
            style: cad_domain::StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: cad_domain::TextAlignH::Left,
            v_align: cad_domain::TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: order,
    }
}

fn insert(id: u128, layer: u128, block: u128, order: i64) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: cad_domain::EntityId(id),
        layer: cad_domain::LayerId(layer),
        space: cad_domain::SpaceId::Model,
        geometry: cad_domain::SemanticGeometry::Insert {
            block: cad_domain::BlockId(block),
            transform: cad_domain::Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: order,
    }
}

fn viewport() -> cad_db::PaperViewport {
    cad_db::PaperViewport {
        clip: vec![pt(0.0, 0.0), pt(50.0, 0.0), pt(50.0, 50.0), pt(0.0, 50.0)],
        model_to_paper: cad_domain::Transform3::identity(),
        completeness: cad_domain::Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

fn plot_record(layout: u128) -> cad_db::PlotSettingsRecord {
    cad_db::PlotSettingsRecord {
        layout: cad_domain::LayoutId(layout),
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

/// Build the fixture. `include_hidden` adds the entities on the off/frozen
/// layers and the block member on the off layer; the reference database is the
/// same fixture without them.
fn fixture(include_hidden: bool) -> cad_db::DrawingDatabase {
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    for (id, name, visible) in [
        (cad_domain::LayerId(0), "0", true),
        (cad_domain::LayerId(1), "NORMAL", true),
        (cad_domain::LayerId(2), "OFF", false),
        (cad_domain::LayerId(3), "FROZEN", false),
    ] {
        builder
            .insert_layer(cad_db::Layer {
                id,
                name: name.into(),
                visible,
            })
            .unwrap();
    }
    builder
        .set_layer_attributes(
            cad_domain::LayerId(2),
            cad_db::LayerAttributes {
                off: true,
                ..cad_db::LayerAttributes::default()
            },
        )
        .unwrap();
    builder
        .set_layer_attributes(
            cad_domain::LayerId(3),
            cad_db::LayerAttributes {
                frozen: true,
                ..cad_db::LayerAttributes::default()
            },
        )
        .unwrap();
    builder
        .insert_style(cad_db::Style {
            id: cad_domain::StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(1),
            name: "Sheet".into(),
            viewports: vec![viewport()],
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(2),
            name: "Second".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: cad_domain::LayoutId(3),
            name: "Third".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for layout in 1..=3 {
        builder.set_plot_settings(plot_record(layout)).unwrap();
    }

    let mut members = vec![cad_domain::EntityId(301)];
    if include_hidden {
        members.extend([
            cad_domain::EntityId(302),
            cad_domain::EntityId(303),
            cad_domain::EntityId(304),
        ]);
    } else {
        members.push(cad_domain::EntityId(304));
    }
    builder
        .insert_block(cad_db::BlockDefinition {
            id: cad_domain::BlockId(9),
            entities: members,
            dynamic_visibility: None,
        })
        .unwrap();
    let block_space = cad_domain::SpaceId::Block(cad_domain::BlockId(9));
    builder
        .insert_entity(line(
            301,
            0,
            block_space.clone(),
            (5.0, 5.0),
            (15.0, 5.0),
            1,
        ))
        .unwrap();
    builder
        .insert_entity(line(
            304,
            1,
            block_space.clone(),
            (5.0, 8.0),
            (15.0, 8.0),
            4,
        ))
        .unwrap();
    if include_hidden {
        builder
            .insert_entity(line(
                302,
                2,
                block_space.clone(),
                (5.0, 6.0),
                (15.0, 6.0),
                2,
            ))
            .unwrap();
        builder
            .insert_entity(text(303, 3, block_space.clone(), 3))
            .unwrap();
    }
    // INSERT on NORMAL keeps its layer-0 member (301) and NORMAL member (304).
    builder.insert_entity(insert(201, 1, 9, 1)).unwrap();
    if include_hidden {
        // INSERT on the off layer: every member is hidden with it.
        builder.insert_entity(insert(202, 2, 9, 2)).unwrap();
        builder
            .insert_entity(line(
                203,
                3,
                cad_domain::SpaceId::Model,
                (5.0, 9.0),
                (15.0, 9.0),
                3,
            ))
            .unwrap();
    }

    let sheet = cad_domain::SpaceId::Paper(cad_domain::LayoutId(1));
    builder
        .insert_entity(line(
            101,
            0,
            sheet.clone(),
            (20.0, 200.0),
            (80.0, 200.0),
            10,
        ))
        .unwrap();
    builder
        .insert_entity(line(
            102,
            1,
            sheet.clone(),
            (20.0, 205.0),
            (80.0, 205.0),
            11,
        ))
        .unwrap();
    if include_hidden {
        builder
            .insert_entity(line(
                103,
                2,
                sheet.clone(),
                (20.0, 210.0),
                (80.0, 210.0),
                12,
            ))
            .unwrap();
        builder
            .insert_entity(text(104, 3, sheet.clone(), 13))
            .unwrap();
        builder
            .insert_entity(line(
                105,
                3,
                sheet.clone(),
                (20.0, 220.0),
                (80.0, 220.0),
                14,
            ))
            .unwrap();
    }
    // Layout 2 carries an off-layer paper line; Layout 3 a frozen-layer one.
    let second = cad_domain::SpaceId::Paper(cad_domain::LayoutId(2));
    let third = cad_domain::SpaceId::Paper(cad_domain::LayoutId(3));
    builder
        .insert_entity(line(111, 1, second.clone(), (20.0, 60.0), (80.0, 60.0), 20))
        .unwrap();
    builder
        .insert_entity(line(121, 1, third.clone(), (20.0, 60.0), (80.0, 60.0), 30))
        .unwrap();
    if include_hidden {
        builder
            .insert_entity(line(112, 2, second.clone(), (20.0, 65.0), (80.0, 65.0), 21))
            .unwrap();
        builder
            .insert_entity(line(122, 3, third.clone(), (20.0, 65.0), (80.0, 65.0), 31))
            .unwrap();
    }
    builder.finish().unwrap()
}

fn install(core: &HostCore, drawing: cad_db::DrawingDatabase) {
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

fn expected_svg(
    core: &HostCore,
    database: &cad_db::DrawingDatabase,
    layout: cad_domain::LayoutId,
) -> Vec<u8> {
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = core.plot_context().unwrap();
    let record = database.plot_settings_for(layout);
    let page = cad_representation::plan_plot_for_record(
        &record,
        cad_representation::PlotTarget::Dpi(96.0),
    )
    .unwrap();
    let representation = cad_representation::build_paper_space_plot(
        &registry,
        database,
        layout,
        &context,
        &|entity| cad_representation::entity_effectively_visible(database, entity),
    )
    .unwrap();
    let document = cad_representation::build_vector_document(&representation, &page).unwrap();
    cad_representation::render_svg(&document).unwrap()
}

#[test]
pub(crate) fn plot_svg_hides_off_and_frozen_layers_and_block_members() {
    let files = std::rc::Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
    install(&core, fixture(true));
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.active_space = cad_domain::SpaceId::Paper(cad_domain::LayoutId(1));
    }
    core.apply_setting(
        CadSettingKey::PlotFormat,
        CadSettingValue::Text("svg".to_string()),
    )
    .unwrap();
    core.request_plot().unwrap();

    let reference = fixture(false);
    let expected = expected_svg(&core, &reference, cad_domain::LayoutId(1));
    let written = files.written.borrow();
    assert_eq!(written.len(), 1, "one vector plot writes one file");
    assert!(written[0].0.ends_with(".svg"), "{}", written[0].0);
    assert_eq!(
        written[0].1, expected,
        "PLOT writes exactly the reference sheet without the off/frozen layers, \
         hidden TEXT or hidden block members"
    );
}

#[test]
pub(crate) fn export_pdf_hides_off_and_frozen_layers_on_every_page() {
    let files = std::rc::Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
    install(&core, fixture(true));

    let export = core.export_pdf_layouts().unwrap();
    assert_eq!(
        export.page_names,
        vec!["Sheet", "Second", "Third"],
        "three non-empty sheets"
    );

    // The reference database omits the hidden entities; rendering its three
    // pages through the same PDF writer proves no hidden geometry reaches any
    // page (Layout1 model/paper, Layout2 off paper, Layout3 frozen paper).
    let reference = fixture(false);
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = core.plot_context().unwrap();
    let target = cad_representation::PlotTarget::Dpi(96.0);
    let mut documents = Vec::new();
    for layout in 1..=3 {
        let record = reference.plot_settings_for(cad_domain::LayoutId(layout));
        let page = cad_representation::plan_plot_for_record(&record, target).unwrap();
        let representation = cad_representation::build_paper_space_plot(
            &registry,
            &reference,
            cad_domain::LayoutId(layout),
            &context,
            &|entity| cad_representation::entity_effectively_visible(&reference, entity),
        )
        .unwrap();
        documents.push(cad_representation::build_vector_document(&representation, &page).unwrap());
    }
    let expected = cad_representation::render_pdf_pages(&documents).unwrap();
    assert_eq!(
        export.bytes, expected,
        "every page matches the reference export without the hidden entities"
    );
}

#[test]
pub(crate) fn export_pdf_include_layers_does_not_name_hidden_layers() {
    let files = std::rc::Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files, capabilities(false));
    install(&core, fixture(true));
    core.apply_setting(CadSettingKey::PdfIncludeLayers, CadSettingValue::Bool(true))
        .unwrap();
    let export = core.export_pdf_layouts().unwrap();
    let text = String::from_utf8_lossy(&export.bytes).into_owned();
    assert!(
        text.contains("/Type /OCG /Name (NORMAL)"),
        "the visible layer is named: {text}"
    );
    assert!(
        !text.contains("/Name (OFF)") && !text.contains("/Name (FROZEN)"),
        "globally off/frozen layers contribute no optional-content group: {text}"
    );
}
