#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    DbEntity, DbObject, DrawingDatabaseBuilder, Layer, LayerAttributes, Layout, PaperViewport,
};
use cad_domain::{DatabaseId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId, Transform3};

fn line(id: u128, layer: u128, space: SpaceId, order: i64) -> DbEntity {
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
            start: paper(5.0, 20.0),
            end: paper(35.0, 20.0),
        },
        draw_order: order,
    }
}

fn frame(id: u128, layout: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbViewport".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Paper(LayoutId(layout)),
        geometry: SemanticGeometry::Polyline {
            points: vec![
                paper(0.0, 0.0),
                paper(40.0, 0.0),
                paper(40.0, 40.0),
                paper(0.0, 40.0),
            ],
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        },
        draw_order: 200,
    }
}

fn viewport(frame: Option<EntityId>, hide_plot: bool) -> PaperViewport {
    PaperViewport {
        clip: vec![
            paper(0.0, 0.0),
            paper(40.0, 0.0),
            paper(40.0, 40.0),
            paper(0.0, 40.0),
        ],
        model_to_paper: Transform3::identity(),
        completeness: Completeness::Complete,
        layer_overrides: std::collections::BTreeMap::new(),
        frame,
        source_handle: None,
        locked: false,
        hide_plot,
    }
}

fn fixture() -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "NO_PLOT")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .set_layer_attributes(
            LayerId(1),
            LayerAttributes {
                plottable: false,
                ..LayerAttributes::default()
            },
        )
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Plot".into(),
            viewports: vec![viewport(Some(EntityId(101)), false)],
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(2),
            name: "Hidden".into(),
            viewports: vec![viewport(Some(EntityId(102)), true)],
        })
        .unwrap();
    // Model: id 1 on NO_PLOT (hidden in plot), id 2 on layer 0 (plots).
    builder
        .insert_entity(line(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_entity(line(2, 0, SpaceId::Model, 2))
        .unwrap();
    // Paper: id 3 on NO_PLOT (paper is out of the narrow rule, so it plots),
    // id 4 on layer 0 in the hidden-plot layout (still plots).
    builder
        .insert_entity(line(3, 1, SpaceId::Paper(LayoutId(1)), 3))
        .unwrap();
    builder
        .insert_entity(line(4, 0, SpaceId::Paper(LayoutId(2)), 4))
        .unwrap();
    builder.insert_entity(frame(101, 1)).unwrap();
    builder.insert_entity(frame(102, 2)).unwrap();
    builder.finish().unwrap()
}

fn context() -> crate::RepresentationContext {
    crate::RepresentationContext::new(
        DocumentId(1),
        cad_domain::TolerancePolicy::default(),
        cad_domain::TaskStamp::new(DocumentId(1), 0),
    )
}

fn plotted_ids(rep: &crate::DisplayRepresentation) -> std::collections::BTreeSet<u128> {
    rep.fragments
        .iter()
        .map(|fragment| fragment.source.entity.0)
        .collect()
}

fn svg_paths(rep: &crate::DisplayRepresentation) -> (usize, String) {
    let page = a4(PlotRotation::None);
    let planned = crate::plan_plot_for_record(&page, PlotTarget::Dpi(96.0)).unwrap();
    let document = build_vector_document(rep, &planned).unwrap();
    let count = document.paths.len();
    let svg = String::from_utf8(render_svg(&document).unwrap()).unwrap();
    (count, svg)
}

#[test]
pub(crate) fn plot_applies_layer_plot_and_hide_plot_only_inside_viewport_frames() {
    let database = fixture();
    let registry = crate::ProviderRegistry::with_default_provider();
    let context = context();
    let visible = |_: &DbEntity| true;

    // Display stays unchanged: the NO_PLOT model line is still drawn.
    let display =
        crate::build_paper_space(&registry, &database, LayoutId(1), &context, &visible).unwrap();
    let display_ids = plotted_ids(&display);
    assert!(
        display_ids.contains(&1),
        "display ignores the layer Plot column"
    );

    // Plot of layout 1: model NO_PLOT layer is gone; paper entity on the same
    // layer stays (the rule is frame-scoped, not whole-sheet).
    let plot1 =
        crate::build_paper_space_plot(&registry, &database, LayoutId(1), &context, &visible)
            .unwrap();
    let ids1 = plotted_ids(&plot1);
    assert!(
        !ids1.contains(&1),
        "NO_PLOT model line is omitted: {ids1:?}"
    );
    assert!(ids1.contains(&2), "plottable model line stays");
    assert!(
        ids1.contains(&3),
        "paper entity on NO_PLOT layer still plots"
    );
    assert!(ids1.contains(&101), "the viewport frame plots");
    let (count1, svg1) = svg_paths(&plot1);
    assert_eq!(count1, 3, "model 2 + paper 3 + frame 101");
    assert!(svg1.contains("<polyline"), "SVG geometry emitted");

    // hide_plot viewport: neither its model content nor its frame is plotted;
    // the sheet's own paper entity remains.
    let plot2 =
        crate::build_paper_space_plot(&registry, &database, LayoutId(2), &context, &visible)
            .unwrap();
    let ids2 = plotted_ids(&plot2);
    assert_eq!(
        ids2,
        std::collections::BTreeSet::from([4]),
        "only the paper entity of the hidden-plot sheet remains"
    );
    let (count2, svg2) = svg_paths(&plot2);
    assert_eq!(count2, 1, "hide-plot drops the frame and viewport content");
    assert!(svg2.contains("<polyline"), "the paper line is emitted");
}
