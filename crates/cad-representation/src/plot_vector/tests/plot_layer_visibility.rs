//! Plot-layer visibility: every plot path uses the effective visibility the
//! display layer state defines, without changing display's caller predicate.
#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, LayerAttributes, Layout,
    PaperViewport, PlotSettingsRecord, Style,
};
use cad_domain::{
    BlockId, Completeness, DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision,
    SemanticGeometry, SpaceId, StyleId, TextAlignH, TextAlignV, TextLineSpacing, Transform3,
};
use std::collections::BTreeMap;

fn pt(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn line(
    id: u128,
    layer: u128,
    space: SpaceId,
    start: (f64, f64),
    end: (f64, f64),
    order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer),
        space,
        geometry: SemanticGeometry::Line {
            start: pt(start.0, start.1),
            end: pt(end.0, end.1),
        },
        draw_order: order,
    }
}

fn text(id: u128, layer: u128, space: SpaceId, at: (f64, f64), order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer),
        space,
        geometry: SemanticGeometry::Text {
            text: "hidden".into(),
            position: pt(at.0, at.1),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: order,
    }
}

fn insert(id: u128, layer: u128, block: u128, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(block),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: order,
    }
}

fn viewport(min_x: f64, min_y: f64, overrides: &[(u128, bool)]) -> PaperViewport {
    PaperViewport {
        clip: vec![
            pt(min_x, min_y),
            pt(min_x + 20.0, min_y),
            pt(min_x + 20.0, min_y + 20.0),
            pt(min_x, min_y + 20.0),
        ],
        model_to_paper: Transform3::identity(),
        completeness: Completeness::Complete,
        layer_overrides: overrides
            .iter()
            .map(|(layer, frozen)| (LayerId(*layer), *frozen))
            .collect::<BTreeMap<_, _>>(),
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

fn plot_record() -> PlotSettingsRecord {
    PlotSettingsRecord {
        layout: LayoutId(1),
        paper_size_name: "ISO A4".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: PlotMargins::default(),
        rotation: PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: PlotType::Layout,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: None,
        provenance: PlotProvenance::Authored,
    }
}

/// Layers: `0` on, `NORMAL` on, `OFF` off, `FROZEN` frozen. Block 9 has
/// members on visible and hidden layers; two INSERTs place it (one on NORMAL,
/// one on OFF). The sheet carries paper entities on every kind of layer.
fn visibility_fixture() -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in [
        (LayerId(0), "0", true),
        (LayerId(1), "NORMAL", true),
        (LayerId(2), "OFF", false),
        (LayerId(3), "FROZEN", false),
    ] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible,
            })
            .unwrap();
    }
    builder
        .set_layer_attributes(
            LayerId(2),
            LayerAttributes {
                off: true,
                ..LayerAttributes::default()
            },
        )
        .unwrap();
    builder
        .set_layer_attributes(
            LayerId(3),
            LayerAttributes {
                frozen: true,
                ..LayerAttributes::default()
            },
        )
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports: vec![viewport(0.0, 0.0, &[])],
        })
        .unwrap();
    builder.set_plot_settings(plot_record()).unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(9),
            entities: vec![EntityId(301), EntityId(302), EntityId(303), EntityId(304)],
            dynamic_visibility: None,
        })
        .unwrap();
    let block_space = SpaceId::Block(BlockId(9));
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
        .insert_entity(text(303, 3, block_space.clone(), (5.0, 7.0), 3))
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
    builder.insert_entity(insert(201, 1, 9, 1)).unwrap();
    builder.insert_entity(insert(202, 2, 9, 2)).unwrap();
    // Top-level model line on a frozen layer.
    builder
        .insert_entity(line(203, 3, SpaceId::Model, (5.0, 9.0), (15.0, 9.0), 3))
        .unwrap();
    let paper = SpaceId::Paper(LayoutId(1));
    builder
        .insert_entity(line(
            101,
            0,
            paper.clone(),
            (20.0, 200.0),
            (80.0, 200.0),
            10,
        ))
        .unwrap();
    builder
        .insert_entity(line(
            102,
            1,
            paper.clone(),
            (20.0, 205.0),
            (80.0, 205.0),
            11,
        ))
        .unwrap();
    builder
        .insert_entity(line(
            103,
            2,
            paper.clone(),
            (20.0, 210.0),
            (80.0, 210.0),
            12,
        ))
        .unwrap();
    builder
        .insert_entity(text(104, 3, paper.clone(), (20.0, 215.0), 13))
        .unwrap();
    builder
        .insert_entity(line(
            105,
            3,
            paper.clone(),
            (20.0, 220.0),
            (80.0, 220.0),
            14,
        ))
        .unwrap();
    builder.finish().unwrap()
}

fn context() -> crate::RepresentationContext {
    crate::RepresentationContext::new(
        DocumentId(1),
        cad_domain::TolerancePolicy::default(),
        cad_domain::TaskStamp::new(DocumentId(1), 0),
    )
}

fn has_fragment(
    representation: &crate::DisplayRepresentation,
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
pub(crate) fn plot_hides_off_and_frozen_layers_and_block_members_but_display_does_not_change() {
    let database = visibility_fixture();
    let registry = crate::ProviderRegistry::with_default_provider();
    let context = context();
    let visible = |_: &DbEntity| true;

    // Display keeps its caller predicate: with `true` the off/frozen layers are
    // still part of the display representation (the scene passes its own
    // layer-aware closure). This pins that the plot filter did not alter display.
    let display =
        crate::build_paper_space(&registry, &database, LayoutId(1), &context, &visible).unwrap();
    for hidden in [103u128, 104, 105, 203] {
        assert!(
            has_fragment(&display, hidden, None),
            "display keeps entity {hidden} with a true caller predicate"
        );
    }
    assert!(has_fragment(&display, 302, Some(202)));

    // Plot enforces the effective visibility even when its caller predicate says
    // `true`: global off/frozen layers and block members on hidden effective
    // layers are excluded.
    let plot = crate::build_paper_space_plot(&registry, &database, LayoutId(1), &context, &visible)
        .unwrap();
    assert!(has_fragment(&plot, 101, None), "normal paper layer plots");
    assert!(has_fragment(&plot, 102, None), "visible layer plots");
    assert!(
        !has_fragment(&plot, 103, None),
        "globally off layer is hidden"
    );
    assert!(!has_fragment(&plot, 104, None), "hidden TEXT is dropped");
    assert!(!has_fragment(&plot, 105, None), "frozen layer is hidden");
    assert!(
        !has_fragment(&plot, 203, None),
        "frozen model layer is hidden"
    );
    // Layer-0 block member follows its INSERT's NORMAL layer and stays visible.
    assert!(has_fragment(&plot, 301, Some(201)));
    assert!(has_fragment(&plot, 304, Some(201)));
    assert!(
        !has_fragment(&plot, 302, Some(201)),
        "member on the off layer is hidden"
    );
    assert!(
        !has_fragment(&plot, 303, Some(201)),
        "member TEXT on the frozen layer is hidden"
    );
    // The INSERT itself is on the off layer: none of its members plot, even one
    // whose own layer is visible.
    assert!(!has_fragment(&plot, 301, Some(202)));
    assert!(!has_fragment(&plot, 304, Some(202)));

    // The same predicate used by display's layer projection (LayerOverrideSet
    // with no overrides) agrees on every top-level fixture entity.
    assert!(crate::entity_effectively_visible(
        &database,
        database.entity(EntityId(101)).unwrap()
    ));
    assert!(!crate::entity_effectively_visible(
        &database,
        database.entity(EntityId(103)).unwrap()
    ));
    assert!(!crate::entity_effectively_visible(
        &database,
        database.entity(EntityId(203)).unwrap()
    ));

    let page = crate::plan_plot_for_record(
        &database.plot_settings_for(LayoutId(1)),
        PlotTarget::Dpi(96.0),
    )
    .unwrap();
    let document = build_vector_document(&plot, &page).unwrap();
    assert_eq!(
        document.paths.len(),
        4,
        "two paper lines + two member lines"
    );
    assert!(
        !document
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == crate::vector_diagnostic::TEXT_UNSHAPED),
        "hidden TEXT never reaches the vector document: {:?}",
        document.diagnostics
    );

    // `render_plot_svg`/`render_plot_pdf` are the public vector entry points:
    // they must use the same effective visibility, not `|_| true`.
    let svg = crate::render_plot_svg(
        &registry,
        &database,
        LayoutId(1),
        PlotTarget::Dpi(96.0),
        &context,
    )
    .unwrap();
    let svg_text = String::from_utf8(svg).unwrap();
    assert_eq!(
        svg_text.matches("<polyline").count(),
        4,
        "SVG carries only effectively visible geometry:\n{svg_text}"
    );
    let pdf = crate::render_plot_pdf(
        &registry,
        &database,
        LayoutId(1),
        PlotTarget::Dpi(96.0),
        &context,
    )
    .unwrap();
    let pdf_text = String::from_utf8_lossy(&pdf);
    assert_eq!(
        pdf_text.matches(" m\n").count(),
        4,
        "PDF carries only effectively visible geometry"
    );
}

#[test]
pub(crate) fn viewport_freeze_override_keeps_its_existing_rule_under_global_visibility() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in [
        (LayerId(0), "0", true),
        (LayerId(1), "NORMAL", true),
        (LayerId(2), "OFF", false),
    ] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible,
            })
            .unwrap();
    }
    builder
        .set_layer_attributes(
            LayerId(2),
            LayerAttributes {
                off: true,
                ..LayerAttributes::default()
            },
        )
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports: vec![
                // Freezes NORMAL in this viewport only.
                viewport(0.0, 0.0, &[(1, true)]),
                // Keeps NORMAL visible; an explicit `false` override cannot thaw
                // the globally off OFF layer.
                viewport(30.0, 0.0, &[(2, false)]),
            ],
        })
        .unwrap();
    builder.set_plot_settings(plot_record()).unwrap();
    // One line that crosses both clip windows, and one on the globally off layer.
    builder
        .insert_entity(line(1, 1, SpaceId::Model, (5.0, 5.0), (45.0, 5.0), 1))
        .unwrap();
    builder
        .insert_entity(line(2, 2, SpaceId::Model, (5.0, 6.0), (45.0, 6.0), 2))
        .unwrap();
    let database = builder.finish().unwrap();
    let registry = crate::ProviderRegistry::with_default_provider();
    let context = context();
    let visible = |entity: &DbEntity| crate::entity_effectively_visible(&database, entity);

    let plot = crate::build_paper_space_plot(&registry, &database, LayoutId(1), &context, &visible)
        .unwrap();
    let normal_count = plot
        .fragments
        .iter()
        .filter(|fragment| fragment.source.entity.0 == 1)
        .count();
    assert_eq!(
        normal_count, 1,
        "the frozen viewport drops NORMAL; the other viewport keeps it"
    );
    assert!(
        !plot
            .fragments
            .iter()
            .any(|fragment| fragment.source.entity.0 == 2),
        "a false viewport override never revives a globally off layer"
    );
}
