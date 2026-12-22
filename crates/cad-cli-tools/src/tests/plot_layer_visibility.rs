//! CLI plot-layer visibility: PNG, SVG and PDF share one representation built
//! with the display-consistent effective visibility (global off/frozen layers,
//! baked `invisible`, block members judged on their effective layer).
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

fn fixture() -> cad_db::DrawingDatabase {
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
            viewports: vec![cad_db::PaperViewport {
                clip: vec![pt(0.0, 0.0), pt(50.0, 0.0), pt(50.0, 50.0), pt(0.0, 50.0)],
                model_to_paper: cad_domain::Transform3::identity(),
                completeness: cad_domain::Completeness::Complete,
                layer_overrides: std::collections::BTreeMap::new(),
                frame: None,
                source_handle: None,
                locked: false,
                hide_plot: false,
                off: false,
            }],
        })
        .unwrap();
    builder
        .set_plot_settings(cad_db::PlotSettingsRecord {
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
        })
        .unwrap();
    builder
        .insert_block(cad_db::BlockDefinition {
            id: cad_domain::BlockId(9),
            entities: vec![
                cad_domain::EntityId(301),
                cad_domain::EntityId(302),
                cad_domain::EntityId(303),
                cad_domain::EntityId(304),
            ],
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
    for (id, layer) in [(201u128, 1u128), (202, 2)] {
        builder
            .insert_entity(cad_db::DbEntity {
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
                    block: cad_domain::BlockId(9),
                    transform: cad_domain::Transform3::identity(),
                    attributes: Vec::new(),
                },
                draw_order: if id == 201 { 1 } else { 2 },
            })
            .unwrap();
    }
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
    builder.finish().unwrap()
}

fn has_fragment(
    representation: &cad_representation::DisplayRepresentation,
    entity: u128,
    insert: Option<u128>,
) -> bool {
    representation.fragments.iter().any(|fragment| {
        fragment.source.entity.0 == entity
            && match insert {
                None => fragment.source.instance.0.is_empty(),
                Some(insert) => fragment.source.instance.0.iter().any(|id| id.0 == insert),
            }
    })
}

#[test]
pub(crate) fn cli_plot_effective_visibility_filters_png_and_vector_layers() {
    let database = fixture();
    let registry = cad_representation::ProviderRegistry::with_default_provider();
    let context = cad_representation::RepresentationContext::new(
        cad_domain::DocumentId(1),
        cad_domain::TolerancePolicy::default(),
        cad_domain::TaskStamp::new(cad_domain::DocumentId(1), 0),
    );

    // The predicate every CLI format passes as the visible closure.
    assert!(plot_visible(
        &database,
        database
            .entity(cad_domain::EntityId(101))
            .expect("normal paper line")
    ));
    for hidden in [103u128, 104, 203] {
        assert!(
            !plot_visible(
                &database,
                database
                    .entity(cad_domain::EntityId(hidden))
                    .expect("hidden fixture entity")
            ),
            "entity {hidden} on an off/frozen layer is not visible"
        );
    }

    // Both `run_plot_png` and `run_plot_vector` call this one helper.
    let representation =
        plot_representation(&registry, &database, cad_domain::LayoutId(1), &context).unwrap();

    assert!(has_fragment(&representation, 101, None));
    assert!(has_fragment(&representation, 102, None));
    assert!(!has_fragment(&representation, 103, None));
    assert!(!has_fragment(&representation, 104, None));
    assert!(!has_fragment(&representation, 105, None));
    assert!(!has_fragment(&representation, 203, None));
    // Layer-0 block member on the INSERT's NORMAL layer plots; members on OFF /
    // FROZEN do not; the INSERT on OFF hides all of its members.
    assert!(has_fragment(&representation, 301, Some(201)));
    assert!(has_fragment(&representation, 304, Some(201)));
    assert!(!has_fragment(&representation, 302, Some(201)));
    assert!(!has_fragment(&representation, 303, Some(201)));
    assert!(!has_fragment(&representation, 301, Some(202)));
    assert!(!has_fragment(&representation, 304, Some(202)));

    let record = database.plot_settings_for(cad_domain::LayoutId(1));
    let page = cad_representation::plan_plot_for_record(
        &record,
        cad_representation::PlotTarget::Dpi(96.0),
    )
    .unwrap();
    let document = cad_representation::build_vector_document(&representation, &page).unwrap();
    assert_eq!(
        document.paths.len(),
        4,
        "two visible paper lines + two visible block members"
    );

    // SVG and PDF output (the vector CLI path's writers) contain only those
    // four paths; the raster path feeds the same representation to the GPU.
    let svg = cad_representation::render_svg(&document).unwrap();
    let svg_text = String::from_utf8(svg).unwrap();
    assert_eq!(svg_text.matches("<polyline").count(), 4, "{svg_text}");
    let pdf = cad_representation::render_pdf(&document).unwrap();
    let pdf_text = String::from_utf8_lossy(&pdf);
    assert_eq!(pdf_text.matches(" m\n").count(), 4);
}
