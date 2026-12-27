//! `DRAWMODELITEMS` source-layer filtering: model geometry on the
//! application-owned drawing-copy layers (`VIEW_*`, `SECTION_*`, `DETAIL_*`,
//! `DETAILMARK_*`, `CUTMARK_*`, ASCII case-insensitive) is not a top-model
//! source, and ordinary user layers keep working. Curve dimension paper
//! entities that fall outside the sheet are skipped as a whole.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};

const TAU: f64 = std::f64::consts::TAU;

fn line(id: u128, start: (f64, f64), end: (f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(start.0, start.1, 0.0),
            end: p3(end.0, end.1, 0.0),
        },
        id as i64,
    )
}

fn circle(id: u128, center: (f64, f64), normal: (f64, f64, f64), radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: p3(center.0, center.1, 0.0),
            normal: p3(normal.0, normal.1, normal.2),
            radius,
        },
        id as i64,
    )
}

fn arc(
    id: u128,
    center: (f64, f64),
    normal: (f64, f64, f64),
    radius: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Arc {
            center: p3(center.0, center.1, 0.0),
            normal: p3(normal.0, normal.1, normal.2),
            radius,
            start,
            sweep,
        },
        id as i64,
    )
}

fn ellipse(
    id: u128,
    center: (f64, f64),
    normal: (f64, f64, f64),
    major_axis: (f64, f64, f64),
    ratio: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Ellipse {
            center: p3(center.0, center.1, 0.0),
            normal: p3(normal.0, normal.1, normal.2),
            major_axis: p3(major_axis.0, major_axis.1, major_axis.2),
            ratio,
            start,
            sweep,
        },
        id as i64,
    )
}

fn on_layer(mut entity: DbEntity, layer: LayerId) -> DbEntity {
    entity.layer = layer;
    entity
}

/// Fixed 0..300 × 0..300 paper viewport with the identity model-to-paper
/// transform on a frame-less sheet whose `sheet_size` falls back to
/// `(297, 210)`. The viewport has no layer overrides, so copy-layer model
/// entities are neither hidden nor viewport-frozen: only the source-layer
/// filter can exclude them.
fn manual_app(layers: &[(LayerId, &str)], entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in layers {
        b.insert_layer(Layer {
            id: *id,
            name: (*name).into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: vec![PaperViewport {
            clip: vec![
                p3(0.0, 0.0, 0.0),
                p3(300.0, 0.0, 0.0),
                p3(300.0, 300.0, 0.0),
                p3(0.0, 300.0, 0.0),
            ],
            model_to_paper: Transform3::identity(),
            completeness: Completeness::Complete,
            layer_overrides: std::collections::BTreeMap::new(),
            frame: None,
            source_handle: None,
            locked: false,
            hide_plot: false,
            off: false,
        }],
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
}

fn paper_texts(app: &Application) -> Vec<String> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn model_items_dimensions_only_top_level_model_sources_and_skips_copy_layers() {
    let layers = [
        (LayerId(0), "0"),
        (LayerId(1), "VIEW_TOP"),
        (LayerId(2), "SECTION_1"),
        (LayerId(3), "DETAIL_1"),
        (LayerId(4), "DETAILMARK_1"),
        (LayerId(5), "CUTMARK_1"),
        (LayerId(6), "view_lower"),
    ];
    let entities = vec![
        line(10, (10.0, 10.0), (30.0, 10.0)),
        on_layer(line(11, (10.0, 40.0), (40.0, 40.0)), LayerId(1)),
        on_layer(line(12, (10.0, 60.0), (70.0, 60.0)), LayerId(2)),
        on_layer(line(13, (10.0, 80.0), (90.0, 80.0)), LayerId(3)),
        on_layer(line(14, (10.0, 100.0), (110.0, 100.0)), LayerId(4)),
        on_layer(line(15, (10.0, 120.0), (130.0, 120.0)), LayerId(5)),
        on_layer(line(16, (10.0, 140.0), (150.0, 140.0)), LayerId(6)),
    ];
    let (mut app, mut session) = manual_app(&layers, entities);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("top-level line");
    assert_eq!(
        outcome.objects.len(),
        4,
        "one linear dimension for the top-level line only"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 4,
        "copy-layer model lines are not annotated and stay in the model"
    );
    assert_eq!(paper_texts(&app), vec!["20.00".to_string()]);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    for id in 11..=16u128 {
        let row = drawing
            .entity(EntityId(id))
            .expect("the copy-layer model geometry still exists");
        assert!(matches!(row.space, SpaceId::Model));
        assert_ne!(row.layer, LayerId(0));
    }
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 linear dimension(s)"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn model_items_refuses_when_only_copy_layer_geometry_is_visible() {
    let layers = [
        (LayerId(0), "0"),
        (LayerId(1), "VIEW_TOP"),
        (LayerId(2), "SECTION_1"),
    ];
    let entities = vec![
        on_layer(line(10, (10.0, 10.0), (80.0, 10.0)), LayerId(1)),
        on_layer(circle(11, (50.0, 40.0), (0.0, 0.0, 1.0), 5.0), LayerId(2)),
    ];
    let (mut app, mut session) = manual_app(&layers, entities);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("copy-layer geometry is not a model source");
    let text = format!("{error}");
    assert!(text.contains("drawitem.nothing"), "{text}");
    assert!(
        text.contains("no visible model lines to dimension"),
        "the filtered copy-layer circle must not trigger curve wording: {text}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn model_items_ignores_copy_layer_curves_in_the_pure_line_message() {
    let layers = [(LayerId(0), "0"), (LayerId(1), "VIEW_TOP")];
    let entities = vec![
        line(10, (0.0, 0.0), (100.0, 0.0)),
        on_layer(circle(11, (50.0, 30.0), (0.0, 0.0, 1.0), 5.0), LayerId(1)),
    ];
    let (mut app, mut session) = manual_app(&layers, entities);
    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("only the top-level line is dimensioned");
    assert_eq!(outcome.objects.len(), 4, "one linear dimension");
    assert_eq!(paper_texts(&app), vec!["100.00".to_string()]);
    let SpaceId::Paper(layout) = session.active_space else {
        panic!("the fixture activates a paper sheet");
    };
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert_eq!(
        diagnostic.message,
        format!(
            "DRAWMODELITEMS: wrote 1 linear dimension(s) on layout {} from the visible model \
             lines (static annotations; associative model items are NOT IMPLEMENTED)",
            layout.0
        )
    );
}

#[test]
fn model_items_keeps_ordinary_user_layer_circles() {
    let layers = [(LayerId(0), "0"), (LayerId(1), "MY_NOTES")];
    let entities = vec![on_layer(
        circle(10, (50.0, 40.0), (0.0, 0.0, 1.0), 5.0),
        LayerId(1),
    )];
    let (mut app, mut session) = manual_app(&layers, entities);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("an ordinary user layer is a model source");
    assert_eq!(outcome.objects.len(), 2, "leader line and value text");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 2
    );
    assert_eq!(paper_texts(&app), vec!["Ø10.00".to_string()]);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model geometry"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn model_items_treats_user_layers_with_copy_prefixes_as_copy_layers() {
    let layers = [(LayerId(0), "0"), (LayerId(1), "VIEW_CUSTOM")];
    let entities = vec![on_layer(
        circle(10, (50.0, 40.0), (0.0, 0.0, 1.0), 5.0),
        LayerId(1),
    )];
    let (mut app, mut session) = manual_app(&layers, entities);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("a user layer named VIEW_CUSTOM is still a copy layer");
    let text = format!("{error}");
    assert!(text.contains("drawitem.nothing"), "{text}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn model_items_skips_a_circle_whose_dimension_paper_entities_fall_off_the_sheet() {
    // The view clip is 0..300 but the frame-less sheet is 297 x 210: centre
    // (100, 205) with radius 5 projects inside both, the leader rim lands at
    // y = 208.54, and the value text anchor at y = 212.54 is above the sheet.
    let layers = [(LayerId(0), "0")];
    let entities = vec![circle(10, (100.0, 205.0), (0.0, 0.0, 1.0), 5.0)];
    let (mut app, mut session) = manual_app(&layers, entities);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("off-sheet curve paper entities leave nothing to write");
    let text = format!("{error}");
    assert!(text.contains("drawitem.nothing"), "{text}");
    assert!(
        text.contains("no visible model geometry could be placed on the sheet"),
        "{text}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn model_items_skips_arc_and_ellipse_curve_dimensions_that_fall_off_the_sheet() {
    let layers = [(LayerId(0), "0")];
    let entities = vec![
        // Arc midpoint lands at (100, 207) inside the sheet; its text anchor
        // (104, 211) is above the sheet top.
        arc(
            10,
            (100.0, 202.0),
            (0.0, 0.0, 1.0),
            5.0,
            std::f64::consts::FRAC_PI_4,
            std::f64::consts::FRAC_PI_2,
        ),
        // Major-axis endpoint at (100, 207), anchor at (100, 211).
        ellipse(
            11,
            (100.0, 202.0),
            (0.0, 0.0, 1.0),
            (0.0, 5.0, 0.0),
            0.5,
            0.0,
            TAU,
        ),
    ];
    let (mut app, mut session) = manual_app(&layers, entities);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("off-sheet arc and ellipse dimensions are skipped");
    let text = format!("{error}");
    assert!(text.contains("drawitem.nothing"), "{text}");
    assert!(
        text.contains("no visible model geometry could be placed on the sheet"),
        "{text}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn model_items_writes_only_in_sheet_curve_items_when_another_curve_falls_off_the_sheet() {
    let layers = [(LayerId(0), "0")];
    let entities = vec![
        circle(10, (50.0, 40.0), (0.0, 0.0, 1.0), 5.0),
        circle(11, (100.0, 205.0), (0.0, 0.0, 1.0), 5.0),
    ];
    let (mut app, mut session) = manual_app(&layers, entities);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("the in-sheet circle is still dimensioned");
    assert_eq!(outcome.objects.len(), 2, "only the in-sheet circle");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 2
    );
    assert_eq!(paper_texts(&app), vec!["Ø10.00".to_string()]);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 dimension(s)"),
        "{}",
        diagnostic.message
    );
}
