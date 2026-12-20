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
        off: false,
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

fn off_fixture() -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let mut off_viewport = viewport(Some(EntityId(103)), false);
    off_viewport.off = true;
    builder
        .insert_layout(Layout {
            id: LayoutId(3),
            name: "Off".into(),
            viewports: vec![off_viewport],
        })
        .unwrap();
    let mut off_hidden = viewport(Some(EntityId(104)), true);
    off_hidden.off = true;
    builder
        .insert_layout(Layout {
            id: LayoutId(4),
            name: "OffHidden".into(),
            viewports: vec![off_hidden],
        })
        .unwrap();
    builder
        .insert_entity(line(1, 0, SpaceId::Model, 1))
        .unwrap();
    builder.insert_entity(frame(103, 3)).unwrap();
    builder.insert_entity(frame(104, 4)).unwrap();
    builder.finish().unwrap()
}

fn viewport_at(frame: Option<EntityId>, min_x: f64) -> PaperViewport {
    let mut viewport = viewport(frame, false);
    viewport.clip = vec![
        paper(min_x, 0.0),
        paper(min_x + 40.0, 0.0),
        paper(min_x + 40.0, 40.0),
        paper(min_x, 40.0),
    ];
    viewport
}

fn cap_fixture(max: u16) -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(5),
            name: "Cap".into(),
            viewports: vec![
                viewport_at(Some(EntityId(104)), 0.0),
                viewport_at(Some(EntityId(105)), 40.0),
            ],
        })
        .unwrap();
    builder
        .insert_entity(line(1, 0, SpaceId::Model, 1))
        .unwrap();
    let mut second = line(6, 0, SpaceId::Model, 2);
    second.geometry = SemanticGeometry::Line {
        start: paper(45.0, 20.0),
        end: paper(75.0, 20.0),
    };
    builder.insert_entity(second).unwrap();
    builder.insert_entity(frame(104, 5)).unwrap();
    builder.insert_entity(frame(105, 5)).unwrap();
    builder.set_max_act_viewports(max).unwrap();
    builder.finish().unwrap()
}

#[test]
pub(crate) fn off_viewport_hides_model_content_in_display_and_plot_but_keeps_the_frame() {
    let database = off_fixture();
    let registry = crate::ProviderRegistry::with_default_provider();
    let context = context();
    let visible = |_: &DbEntity| true;

    let display =
        crate::build_paper_space(&registry, &database, LayoutId(3), &context, &visible).unwrap();
    let display_ids = plotted_ids(&display);
    assert!(
        !display_ids.contains(&1),
        "off hides the model content in the display: {display_ids:?}"
    );
    assert!(
        display_ids.contains(&103),
        "off keeps the viewport frame visible: {display_ids:?}"
    );
    let plot =
        crate::build_paper_space_plot(&registry, &database, LayoutId(3), &context, &visible)
            .unwrap();
    let plot_ids = plotted_ids(&plot);
    assert!(
        !plot_ids.contains(&1),
        "off hides the model content from the plot: {plot_ids:?}"
    );
    assert!(
        plot_ids.contains(&103),
        "off keeps the frame in the plot unless hide_plot removes it: {plot_ids:?}"
    );

    // off + hide_plot: display keeps the frame (hide_plot is a plot flag), while
    // the plot drops both the frame and the (already hidden) model content.
    let display_hidden =
        crate::build_paper_space(&registry, &database, LayoutId(4), &context, &visible).unwrap();
    assert!(plotted_ids(&display_hidden).contains(&104));
    assert!(!plotted_ids(&display_hidden).contains(&1));
    let plot_hidden =
        crate::build_paper_space_plot(&registry, &database, LayoutId(4), &context, &visible)
            .unwrap();
    assert!(
        plotted_ids(&plot_hidden).is_empty(),
        "hide_plot removes the frame too: {:?}",
        plotted_ids(&plot_hidden)
    );
}

#[test]
pub(crate) fn maxactvp_limits_display_active_viewports_but_never_the_plot() {
    let registry = crate::ProviderRegistry::with_default_provider();
    let context = context();
    let visible = |_: &DbEntity| true;

    let limited = cap_fixture(1);
    let display =
        crate::build_paper_space(&registry, &limited, LayoutId(5), &context, &visible).unwrap();
    let display_ids = plotted_ids(&display);
    assert!(
        display_ids.contains(&1),
        "the first on viewport shows model content: {display_ids:?}"
    );
    assert!(
        !display_ids.contains(&6),
        "the over-limit viewport contributes no model content: {display_ids:?}"
    );
    assert!(display_ids.contains(&104) && display_ids.contains(&105));
    assert!(
        display
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "representation.viewport_inactive_maxactvp"),
        "the display cap is reported by name: {:?}",
        display.diagnostics
    );

    let plot =
        crate::build_paper_space_plot(&registry, &limited, LayoutId(5), &context, &visible)
            .unwrap();
    let plot_ids = plotted_ids(&plot);
    assert!(
        plot_ids.contains(&1) && plot_ids.contains(&6),
        "plotting is not limited by MAXACTVP: {plot_ids:?}"
    );
    assert!(plot_ids.contains(&104) && plot_ids.contains(&105));
    assert!(
        !plot
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "representation.viewport_inactive_maxactvp"),
        "the plot does not apply the display cap diagnostic"
    );

    let roomy = cap_fixture(2);
    let display_all =
        crate::build_paper_space(&registry, &roomy, LayoutId(5), &context, &visible).unwrap();
    let all_ids = plotted_ids(&display_all);
    assert!(
        all_ids.contains(&1) && all_ids.contains(&6),
        "MAXACTVP 2 activates both viewports: {all_ids:?}"
    );
    assert!(!display_all
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "representation.viewport_inactive_maxactvp"));
}
