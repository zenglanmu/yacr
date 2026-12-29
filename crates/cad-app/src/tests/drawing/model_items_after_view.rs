//! `DRAWMODELITEMS` / `DRAWSMARTDIM` after an extra projected view:
//! `DRAWVIEW` freezes every non-`VIEW_TOP` layer in the first viewport so the
//! sheet only shows the top-view copies. That freeze is sheet display only;
//! model-source visibility is the layer table plus `is_model_source_layer`, so
//! a model layer frozen by the viewport still yields dimensions and smart
//! dimensions, while hidden layers and drawing-copy layers stay excluded.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn model_line(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(a.0, a.1, 0.0),
            end: p3(b.0, b.1, 0.0),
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

fn app_with(
    layers: &[(LayerId, &str, bool)],
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in layers {
        b.insert_layer(Layer {
            id: *id,
            name: (*name).into(),
            visible: *visible,
        })
        .unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    run(app, session, id, CommandPayload::None)
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn select(session: &mut SessionState, entities: &[u128]) {
    session.selection.replace(
        entities
            .iter()
            .map(|entity| SelectionRef {
                document: DocumentId(1),
                entity: EntityId(*entity),
                instance: InstancePath::default(),
                sub_element: None,
            })
            .collect::<Vec<_>>(),
    );
}

fn active_layout(session: &SessionState) -> cad_domain::LayoutId {
    match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
    }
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

fn drawview_front(app: &mut Application, session: &mut SessionState) {
    run(
        app,
        session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "FRONT".into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    )
    .expect("DRAWVIEW FRONT");
}

fn assert_drawview_froze_model_layer(app: &Application, layout: cad_domain::LayoutId) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let row = drawing.layout(layout).expect("layout");
    assert_eq!(row.viewports.len(), 2, "DRAWVIEW adds the projected view");
    assert_eq!(
        row.viewports[0].layer_overrides.get(&LayerId(0)),
        Some(&true),
        "precondition: the DRAWVIEW top viewport freezes the model layer"
    );
    assert!(
        drawing.layer(LayerId(0)).expect("layer 0").visible,
        "the layer table still reports layer 0 visible"
    );
}

#[test]
fn model_items_and_smart_dim_after_drawview_front_keep_frozen_model_layer_sources() {
    let entities = vec![
        model_line(10, (0.0, 0.0), (100.0, 0.0)),
        model_line(11, (0.0, 0.0), (100.0, 60.0)),
        circle(12, (50.0, 30.0), (0.0, 0.0, 1.0), 5.0),
        arc(
            13,
            (20.0, 50.0),
            (0.0, 0.0, 1.0),
            8.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
    ];
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let layout = active_layout(&session);
    drawview_front(&mut app, &mut session);
    assert_drawview_froze_model_layer(&app, layout);

    let before_items = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("DRAWMODELITEMS after DRAWVIEW FRONT");
    assert_eq!(
        outcome.objects.len(),
        12,
        "line 10 (4) + line 11 (4) + circle (2) + arc (2)"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_items + 12
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1),
        "one transaction"
    );
    let texts = paper_texts(&app);
    for expected in ["100.00", "116.62", "Ø10.00", "R8.00"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "missing {expected}: {texts:?}"
        );
    }
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 4 dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model geometry"),
        "{}",
        diagnostic.message
    );

    // Linear dimension on a frozen-by-viewport model LINE.
    select(&mut session, &[10]);
    let before_line = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("DRAWSMARTDIM on a model LINE after DRAWVIEW FRONT");
    assert_eq!(
        outcome.objects.len(),
        4,
        "dimension line, two ticks, value text"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_line + 4
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.smart_dimension");
    assert!(outcome.diagnostics[0].message.contains("measured 100.00"));

    // Diameter dimension on a frozen-by-viewport model CIRCLE.
    select(&mut session, &[12]);
    let before_circle = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("DRAWSMARTDIM on a model CIRCLE after DRAWVIEW FRONT");
    assert_eq!(outcome.objects.len(), 2, "leader line and diameter text");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_circle + 2
    );
    assert!(
        outcome.diagnostics[0].message.contains("diameter 10.00"),
        "{}",
        outcome.diagnostics[0].message
    );

    // Radius dimension on a frozen-by-viewport model ARC.
    select(&mut session, &[13]);
    let before_arc = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("DRAWSMARTDIM on a model ARC after DRAWVIEW FRONT");
    assert_eq!(outcome.objects.len(), 2, "leader line and radius text");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_arc + 2
    );
    assert!(
        outcome.diagnostics[0].message.contains("radius 8.00"),
        "{}",
        outcome.diagnostics[0].message
    );

    // Two-line angle path on frozen-by-viewport model LINEs.
    select(&mut session, &[10, 11]);
    let before_angle = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("DRAWSMARTDIM angle after DRAWVIEW FRONT");
    assert_eq!(outcome.objects.len(), 2, "angle arc and text");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_angle + 2
    );
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 30.96 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "Ø10.00"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "R8.00"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "30.96°"), "{texts:?}");
}

#[test]
fn model_items_and_smart_dim_after_drawview_keep_hidden_and_copy_layers_excluded() {
    let mut hidden_circle = circle(20, (50.0, 30.0), (0.0, 0.0, 1.0), 5.0);
    hidden_circle.layer = LayerId(1);
    let entities = vec![model_line(10, (0.0, 0.0), (100.0, 0.0)), hidden_circle];
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true), (LayerId(1), "HIDDEN", false)],
        entities,
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let layout = active_layout(&session);
    drawview_front(&mut app, &mut session);
    assert_drawview_froze_model_layer(&app, layout);

    // A hidden layer stays excluded even though its viewport freeze is no
    // longer consulted.
    let before_items = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("only the visible layer-0 line is dimensioned");
    assert_eq!(outcome.objects.len(), 4, "one linear dimension");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_items + 4
    );
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "100.00"), "{texts:?}");
    assert!(!texts.iter().any(|text| text == "Ø10.00"), "{texts:?}");

    select(&mut session, &[20]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a model circle on a globally hidden layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );

    // Drawing-copy geometry is Model-space and on a visible layer: the copy
    // belongs to a viewport, so `DRAWSMARTDIM` dimensions the displayed copy
    // through that viewport.
    let copy_line = {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let view_top = drawing
            .layers()
            .find(|layer| layer.name == "VIEW_TOP")
            .expect("VIEW_TOP layer")
            .id;
        drawing
            .entities()
            .find(|entity| {
                entity.layer == view_top
                    && matches!(&entity.geometry, SemanticGeometry::Line { .. })
            })
            .map(|entity| entity.id.0)
            .expect("VIEW_TOP copy line")
    };
    select(&mut session, &[copy_line]);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("the VIEW_TOP copy is dimensioned through its viewport");
    assert_eq!(outcome.objects.len(), 4, "one linear copy dimension");
    assert!(
        outcome.diagnostics[0].message.contains("measured 100.00"),
        "{}",
        outcome.diagnostics[0].message
    );
}
