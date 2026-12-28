//! `DRAWSMARTDIM` on two selected parallel model LINEs: perpendicular distance
//! written as a linear dimension (dimension line, end ticks, value text).
//! Collinear pairs are refused with zero writes.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};

fn rectangle(id: u128) -> Vec<DbEntity> {
    let p = |x: f64, y: f64| p3(x, y, 0.0);
    vec![
        ent(
            id,
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(100.0, 0.0),
            },
            id as i64,
        ),
        ent(
            id + 1,
            SemanticGeometry::Line {
                start: p(100.0, 0.0),
                end: p(100.0, 60.0),
            },
            id as i64 + 1,
        ),
        ent(
            id + 2,
            SemanticGeometry::Line {
                start: p(100.0, 60.0),
                end: p(0.0, 60.0),
            },
            id as i64 + 2,
        ),
        ent(
            id + 3,
            SemanticGeometry::Line {
                start: p(0.0, 60.0),
                end: p(0.0, 0.0),
            },
            id as i64 + 3,
        ),
    ]
}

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

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

/// A sheet with one identity-transform viewport whose clip is 0..100, so model
/// and paper coordinates coincide and an out-of-view foot is easy to name.
fn app_with_identity_view(entities: Vec<DbEntity>) -> (Application, SessionState) {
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
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: vec![PaperViewport {
                clip: vec![
                    p3(0.0, 0.0, 0.0),
                    p3(100.0, 0.0, 0.0),
                    p3(100.0, 100.0, 0.0),
                    p3(0.0, 100.0, 0.0),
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
        builder.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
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

fn execute_with(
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

fn select_ref(document: DocumentId, entity: u128) -> SelectionRef {
    SelectionRef {
        document,
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select_refs(session: &mut SessionState, entities: &[u128]) {
    session.selection.replace(
        entities
            .iter()
            .map(|entity| select_ref(DocumentId(1), *entity))
            .collect::<Vec<_>>(),
    );
}

fn active_layout(session: &SessionState) -> LayoutId {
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

fn paper_viewport(
    app: &Application,
    session: &SessionState,
) -> cad_representation::layout::ViewportTransform {
    let layout = active_layout(session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let row = drawing.layout(layout).expect("layout");
    let viewport = row.viewports.first().expect("viewport");
    match cad_representation::layout::viewport_transform(viewport) {
        cad_representation::layout::ViewportState::Supported(transform) => *transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("the fixture view must be supported: {}", reason.message)
        }
    }
}

fn entity_object(app: &Application, id: u128) -> &DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .find(|entity| entity.id.0 == id)
        .expect("outcome entity must exist in the drawing")
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{what}: {actual} vs {expected}"
    );
}

fn paper(viewport: &cad_representation::layout::ViewportTransform, x: f64, y: f64) -> (f64, f64) {
    let point = viewport.model_to_paper(p3(x, y, 0.0));
    (point.x, point.y)
}

/// Assert the four entities one linear dimension writes (same sequence as
/// `linear_dimension_entities`): dimension line `a -> b` (draw order 100), one
/// end tick per endpoint (draw order 101/102), and the value TEXT at the
/// midpoint shifted +3 mm in paper Y (draw order 103). All on layer 0 in paper
/// space, with the `drawing.smart_dimension` diagnostic naming the distance.
fn assert_linear_dimension(
    app: &Application,
    outcome: &CommandOutcome,
    layout: LayoutId,
    a: (f64, f64),
    b: (f64, f64),
    expected_text: &str,
) {
    assert_eq!(
        outcome.objects.len(),
        4,
        "dimension line, two ticks, value text"
    );

    match &entity_object(app, outcome.objects[0].0).geometry {
        SemanticGeometry::Line { start, end } => {
            close(start.x, a.0, "dimension line start x");
            close(start.y, a.1, "dimension line start y");
            close(end.x, b.0, "dimension line end x");
            close(end.y, b.1, "dimension line end y");
        }
        _ => panic!("first outcome object must be the dimension line"),
    }

    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let length = dx.hypot(dy);
    assert!(length.is_finite() && length > 1e-9, "paper foot pair");
    let (nx, ny) = (-dy / length * 2.0, dx / length * 2.0);
    for (index, (px, py)) in [(1usize, a), (2usize, b)] {
        match &entity_object(app, outcome.objects[index].0).geometry {
            SemanticGeometry::Line { start, end } => {
                close(start.x, px - nx * 0.5, "tick start x");
                close(start.y, py - ny * 0.5, "tick start y");
                close(end.x, px + nx * 0.5, "tick end x");
                close(end.y, py + ny * 0.5, "tick end y");
            }
            _ => panic!("outcome object {index} must be an end-tick LINE"),
        }
    }

    match &entity_object(app, outcome.objects[3].0).geometry {
        SemanticGeometry::Text {
            text,
            position,
            height,
            ..
        } => {
            assert_eq!(text, expected_text);
            close(*height, 3.5, "value text height");
            close(position.x, (a.0 + b.0) * 0.5, "value text x");
            close(position.y, (a.1 + b.1) * 0.5 + 3.0, "value text y");
            close(position.z, 0.0, "value text z");
        }
        _ => panic!("fourth outcome object must be the value TEXT"),
    }

    for (index, order) in [100, 101, 102, 103].into_iter().enumerate() {
        let row = entity_object(app, outcome.objects[index].0);
        assert_eq!(row.draw_order, order, "outcome object {index} draw order");
        assert_eq!(row.layer, LayerId(0), "outcome object {index} layer");
        assert_eq!(
            row.space,
            SpaceId::Paper(layout),
            "outcome object {index} space"
        );
    }

    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic
            .message
            .contains(&format!("distance {expected_text}")),
        "{}",
        diagnostic.message
    );
}

#[test]
fn smart_dim_parallel_writes_a_distance_dimension_for_horizontal_lines_and_undoes() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 30.0), (60.0, 30.0)));
    entities.push(model_line(31, (10.0, 42.0), (60.0, 42.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    select_refs(&mut session, &[30, 31]);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    // Line 1 starts at (10,30); the perpendicular foot on y=42 is (10,42).
    let a = paper(&viewport, 10.0, 30.0);
    let b = paper(&viewport, 10.0, 42.0);
    assert_linear_dimension(&app, &outcome, layout, a, b, "12.00");
    assert!(paper_texts(&app).iter().any(|text| text == "12.00"));

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "12.00"));
}

#[test]
fn smart_dim_parallel_writes_a_distance_dimension_for_vertical_lines() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (10.0, 50.0)));
    entities.push(model_line(31, (30.0, 10.0), (30.0, 50.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    select_refs(&mut session, &[30, 31]);

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    // Line 1 starts at (10,10); the perpendicular foot on x=30 is (30,10).
    let a = paper(&viewport, 10.0, 10.0);
    let b = paper(&viewport, 30.0, 10.0);
    assert_linear_dimension(&app, &outcome, layout, a, b, "20.00");
    assert!(paper_texts(&app).iter().any(|text| text == "20.00"));
}

#[test]
fn smart_dim_parallel_measures_the_perpendicular_distance_of_skew_lines() {
    // Direction u = (3,4)/5 and perpendicular n = (-4,3)/5. Line 2 starts at
    // a1 + along*u + d*n, so the foot of a1 on line 2 is a1 + d*n: the foot
    // alone (not line 2's endpoint) encodes the perpendicular distance d.
    for (along, d) in [(5.0, 3.0), (5.0, 6.0)] {
        let ux = 0.6;
        let uy = 0.8;
        let nx = -0.8;
        let ny = 0.6;
        let a1 = (10.0, 10.0);
        let b1 = (40.0, 50.0);
        let a2 = (a1.0 + along * ux + d * nx, a1.1 + along * uy + d * ny);
        let b2 = (a2.0 + 30.0, a2.1 + 40.0);
        let foot = (a1.0 + d * nx, a1.1 + d * ny);

        let mut entities = rectangle(10);
        entities.push(model_line(30, a1, b1));
        entities.push(model_line(31, a2, b2));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        let viewport = paper_viewport(&app, &session);
        let layout = active_layout(&session);
        select_refs(&mut session, &[30, 31]);

        let outcome =
            execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
        let a = paper(&viewport, a1.0, a1.1);
        let b = paper(&viewport, foot.0, foot.1);
        let expected = format!("{d:.2}");
        assert_linear_dimension(&app, &outcome, layout, a, b, &expected);
        assert!(paper_texts(&app).iter().any(|text| text == &expected));
    }
}

#[test]
fn smart_dim_parallel_measures_reversed_parallel_lines() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (60.0, 10.0)));
    // Line 2 points back along -X; the distance is the same 20 model units.
    entities.push(model_line(31, (60.0, 30.0), (10.0, 30.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    select_refs(&mut session, &[30, 31]);

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    // Line 1 starts at (10,10); the foot on the reversed line is (10,30).
    let a = paper(&viewport, 10.0, 10.0);
    let b = paper(&viewport, 10.0, 30.0);
    assert_linear_dimension(&app, &outcome, layout, a, b, "20.00");
}

#[test]
fn smart_dim_parallel_refuses_collinear_lines_with_zero_writes() {
    let cases: [(DbEntity, DbEntity); 3] = [
        // Same direction, overlapping collinear segments.
        (
            model_line(30, (10.0, 10.0), (70.0, 10.0)),
            model_line(31, (20.0, 10.0), (80.0, 10.0)),
        ),
        // Reversed collinear lines.
        (
            model_line(30, (10.0, 10.0), (70.0, 10.0)),
            model_line(31, (70.0, 10.0), (10.0, 10.0)),
        ),
        // Two rows with identical geometry.
        (
            model_line(30, (10.0, 10.0), (70.0, 10.0)),
            model_line(31, (10.0, 10.0), (70.0, 10.0)),
        ),
    ];
    for (index, (first, second)) in cases.into_iter().enumerate() {
        let mut entities = rectangle(10);
        entities.push(first);
        entities.push(second);
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select_refs(&mut session, &[30, 31]);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let before_texts = paper_texts(&app);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("collinear lines have zero distance");
        let message = format!("{error}");
        assert!(
            message.contains("drawsmartdim.degenerate"),
            "case {index}: {message}"
        );
        assert!(message.contains("collinear"), "case {index}: {message}");
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before_revision,
            "case {index}: a refusal must not write"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity_count(),
            before_entities,
            "case {index}: a refusal must not add entities"
        );
        assert_eq!(paper_texts(&app), before_texts, "case {index}");
    }
}

#[test]
fn smart_dim_parallel_leaves_non_parallel_pairs_on_the_angle_path() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    // Line 31 rises at 45 degrees from (40,10), so it crosses line 30 there.
    entities.push(model_line(31, (40.0, 10.0), (54.0, 24.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select_refs(&mut session, &[30, 31]);

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(outcome.objects.len(), 2, "angle arc and angle text");
    let arc = entity_object(&app, outcome.objects[0].0);
    assert!(matches!(&arc.geometry, SemanticGeometry::Arc { .. }));
    let text = entity_object(&app, outcome.objects[1].0);
    match &text.geometry {
        SemanticGeometry::Text { text, .. } => assert_eq!(text, "45.00°"),
        _ => panic!("second outcome object must be the angle TEXT"),
    }
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 45.00 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );
}

#[test]
fn smart_dim_parallel_refuses_a_perpendicular_foot_outside_the_view() {
    // Both segments lie inside the 0..100 identity view, but the foot of
    // (10,10) on the parallel line through (90,20) at 45 degrees is (45,-25).
    let (mut app, mut session) = app_with_identity_view(vec![
        model_line(30, (10.0, 10.0), (20.0, 20.0)),
        model_line(31, (90.0, 20.0), (95.0, 25.0)),
    ]);
    select_refs(&mut session, &[30, 31]);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("the perpendicular foot projects outside the view");
    assert!(
        format!("{error}").contains("drawsmartdim.outside_view"),
        "{error}"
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
fn smart_dim_parallel_refuses_lines_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer() {
    // Globally hidden layer.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "HIDDEN".into(),
            visible: false,
        })
        .unwrap();
    for entity in rectangle(10) {
        builder.insert_entity(entity).unwrap();
    }
    builder
        .insert_entity(model_line(30, (10.0, 10.0), (70.0, 10.0)))
        .unwrap();
    let mut hidden = model_line(31, (10.0, 20.0), (70.0, 20.0));
    hidden.layer = LayerId(1);
    builder.insert_entity(hidden).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select_refs(&mut session, &[30, 31]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a line on a hidden layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );

    // Viewport-frozen layer.
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (10.0, 20.0), (70.0, 20.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_with(
        &mut app,
        &mut session,
        CommandId::LayVpi,
        CommandPayload::Layout(Box::new(crate::LayoutPayload::FreezeViewportLayersIn {
            layers: vec!["0".into()],
            viewport: 0,
        })),
    )
    .expect("LAYVPI freezes the viewport layer");
    select_refs(&mut session, &[30, 31]);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("model lines on a viewport-frozen layer are still dimensioned");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    let a = paper(&viewport, 10.0, 10.0);
    let b = paper(&viewport, 10.0, 20.0);
    assert_linear_dimension(&app, &outcome, layout, a, b, "10.00");
    assert!(paper_texts(&app).iter().any(|text| text == "10.00"));
}

#[test]
fn smart_dim_parallel_keeps_the_selection_refusals() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (10.0, 20.0), (70.0, 20.0)));
    entities.push(model_line(32, (10.0, 30.0), (70.0, 30.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    // Three rows still take the one-entity refusal.
    select_refs(&mut session, &[30, 31, 32]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("three rows");
    assert!(
        format!("{error}").contains("drawsmartdim.one_entity"),
        "{error}"
    );

    // Sub-element on the second row.
    let mut with_sub_element = select_ref(DocumentId(1), 31);
    with_sub_element.sub_element = Some(cad_domain::SubElementId {
        source_key: "edge:0".into(),
        topology_revision: Revision(0),
    });
    session
        .selection
        .replace(vec![select_ref(DocumentId(1), 30), with_sub_element]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("sub-element");
    assert!(
        format!("{error}").contains("drawsmartdim.not_addressable"),
        "{error}"
    );

    // Foreign document on the second row.
    session.selection.replace(vec![
        select_ref(DocumentId(1), 30),
        select_ref(DocumentId(2), 31),
    ]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("foreign");
    assert!(
        format!("{error}").contains("drawsmartdim.foreign_document"),
        "{error}"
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
