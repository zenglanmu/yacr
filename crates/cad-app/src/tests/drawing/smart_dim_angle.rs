//! `DRAWSMARTDIM` on two selected model LINEs: acute angle dimension
//! (one paper ARC centered at the line intersection plus the angle TEXT).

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
/// and paper coordinates coincide and an out-of-view endpoint is easy to name.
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

/// Assert the two entities of an angle dimension: `outcome.objects` is
/// `[arc id, text id]`, the arc is centered at the paper line intersection with
/// radius 12 mm and draw order 100, the text sits 15 mm from the center along
/// the arc mid angle at height 3.5 with draw order 101.
fn assert_angle_outcome(
    app: &Application,
    outcome: &CommandOutcome,
    layout: LayoutId,
    center: (f64, f64),
    start: f64,
    sweep: f64,
    expected_text: &str,
) {
    assert_eq!(outcome.objects.len(), 2, "angle arc and angle text");
    let arc_entity = entity_object(app, outcome.objects[0].0);
    match &arc_entity.geometry {
        SemanticGeometry::Arc {
            center: c,
            normal,
            radius,
            start: s,
            sweep: sw,
        } => {
            close(c.x, center.0, "arc center x");
            close(c.y, center.1, "arc center y");
            close(c.z, 0.0, "arc center z");
            close(normal.x, 0.0, "arc normal x");
            close(normal.y, 0.0, "arc normal y");
            close(normal.z, 1.0, "arc normal z");
            close(*radius, 12.0, "arc radius");
            close(*s, start, "arc start");
            close(*sw, sweep, "arc sweep");
        }
        _ => panic!("first outcome object must be the angle ARC"),
    }
    assert_eq!(arc_entity.draw_order, 100);
    assert_eq!(arc_entity.layer, LayerId(0));
    assert_eq!(arc_entity.space, SpaceId::Paper(layout));

    let text_entity = entity_object(app, outcome.objects[1].0);
    match &text_entity.geometry {
        SemanticGeometry::Text {
            text,
            position,
            height,
            ..
        } => {
            assert_eq!(text, expected_text);
            close(*height, 3.5, "text height");
            let mid = start + sweep / 2.0;
            close(position.x, center.0 + 15.0 * mid.cos(), "text x");
            close(position.y, center.1 + 15.0 * mid.sin(), "text y");
            close(position.z, 0.0, "text z");
        }
        _ => panic!("second outcome object must be the angle TEXT"),
    }
    assert_eq!(text_entity.draw_order, 101);
    assert_eq!(text_entity.layer, LayerId(0));
    assert_eq!(text_entity.space, SpaceId::Paper(layout));

    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
}

#[test]
fn smart_dim_angle_writes_a_right_angle_arc_and_text_and_undoes() {
    let (mut app, mut session) = app_with(rectangle(10));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    // Rectangle line 10 runs along +X from (0,0) to (100,0); line 11 runs along
    // +Y from (100,0) to (100,60). They meet at the shared model endpoint.
    select_refs(&mut session, &[10, 11]);
    let pivot = viewport.model_to_paper(p3(100.0, 0.0, 0.0));
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    assert_angle_outcome(
        &app,
        &outcome,
        layout,
        (pivot.x, pivot.y),
        0.0,
        std::f64::consts::FRAC_PI_2,
        "90.00°",
    );
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 90.00 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert!(paper_texts(&app).iter().any(|text| text == "90.00°"));

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "90.00°"));
}

/// Two crossing lines: a horizontal line and a line through (40,10) at
/// `degrees`, both directions starting from the first line's +X direction.
fn crossing_lines(degrees: f64) -> Vec<DbEntity> {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    let direction = (degrees.to_radians().cos(), degrees.to_radians().sin());
    let pivot = (40.0, 10.0);
    let a = (pivot.0 - 10.0 * direction.0, pivot.1 - 10.0 * direction.1);
    let b = (pivot.0 + 10.0 * direction.0, pivot.1 + 10.0 * direction.1);
    entities.push(model_line(31, a, b));
    entities
}

#[test]
fn smart_dim_angle_writes_thirty_degrees_for_crossing_lines() {
    let (mut app, mut session) = app_with(crossing_lines(30.0));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    select_refs(&mut session, &[30, 31]);
    let pivot = viewport.model_to_paper(p3(40.0, 10.0, 0.0));
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_angle_outcome(
        &app,
        &outcome,
        layout,
        (pivot.x, pivot.y),
        0.0,
        std::f64::consts::FRAC_PI_6,
        "30.00°",
    );
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 30.00 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "30.00°"));
}

#[test]
fn smart_dim_angle_takes_the_acute_sector_when_the_line_directions_are_obtuse() {
    // The second line points at 150° from the first line's +X direction; the
    // raw dot product is negative, so the second ray is flipped and the arc
    // sweeps the 30° acute sector below the horizontal line.
    let (mut app, mut session) = app_with(crossing_lines(150.0));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    select_refs(&mut session, &[30, 31]);
    let pivot = viewport.model_to_paper(p3(40.0, 10.0, 0.0));
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_angle_outcome(
        &app,
        &outcome,
        layout,
        (pivot.x, pivot.y),
        0.0,
        -std::f64::consts::FRAC_PI_6,
        "30.00°",
    );
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 30.00 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "30.00°"));
}

#[test]
fn smart_dim_angle_refuses_collinear_lines() {
    // Offset parallel lines now take the distance path (see
    // `smart_dim_parallel.rs`); collinear lines still refuse with zero writes.
    let cases: [(DbEntity, DbEntity); 2] = [
        // Overlapping collinear lines in the same direction.
        (
            model_line(30, (10.0, 10.0), (70.0, 10.0)),
            model_line(31, (20.0, 10.0), (80.0, 10.0)),
        ),
        // Reversed collinear lines: |dot| = 1 as well.
        (
            model_line(30, (10.0, 10.0), (70.0, 10.0)),
            model_line(31, (70.0, 10.0), (10.0, 10.0)),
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
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("collinear lines have zero distance to dimension");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "case {index}: {error}"
        );
        assert!(
            format!("{error}").contains("collinear"),
            "case {index}: {error}"
        );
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
    }
}

#[test]
fn smart_dim_angle_refuses_a_zero_length_or_out_of_view_line() {
    // A zero-length model line projects inside the view but has paper length 0.
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (50.0, 30.0), (50.0, 30.0)));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select_refs(&mut session, &[30, 31]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a zero-length line is degenerate");
    assert!(
        format!("{error}").contains("drawsmartdim.degenerate"),
        "{error}"
    );

    // Identity viewport with clip 0..100: the second line ends at x = 150.
    let (mut app, mut session) = app_with_identity_view(vec![
        model_line(30, (10.0, 10.0), (70.0, 10.0)),
        model_line(31, (10.0, 10.0), (150.0, 10.0)),
    ]);
    select_refs(&mut session, &[30, 31]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an endpoint outside the view is refused");
    assert!(
        format!("{error}").contains("drawsmartdim.outside_view"),
        "{error}"
    );
}

#[test]
fn smart_dim_angle_refuses_lines_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer() {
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
    let mut hidden = model_line(31, (10.0, 10.0), (40.0, 25.0));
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
    entities.push(model_line(31, (10.0, 10.0), (40.0, 25.0)));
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
    assert_eq!(outcome.objects.len(), 2, "angle arc and text");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 26.57 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert!(paper_texts(&app).iter().any(|text| text == "26.57°"));
}

#[test]
fn smart_dim_angle_needs_two_model_lines() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(circle(20, (60.0, 35.0), (0.0, 0.0, 1.0), 20.0));
    entities.push(arc(
        21,
        (60.0, 35.0),
        (0.0, 0.0, 1.0),
        20.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    ));
    entities.push(circle(22, (60.0, 35.0), (0.0, 0.0, 1.0), 10.0));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let cases: [(&[u128], &str); 4] = [
        (&[30, 20], "a LINE plus a CIRCLE"),
        (&[30, 21], "a LINE plus an ARC"),
        (&[20, 22], "two CIRCLEs"),
        (&[21, 22], "an ARC plus a CIRCLE"),
    ];
    for (refs, label) in cases {
        select_refs(&mut session, refs);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("an angle dimension needs two model LINEs");
        assert!(
            format!("{error}").contains("drawsmartdim.angle_lines"),
            "{label}: {error}"
        );
    }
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
fn smart_dim_angle_keeps_selection_and_space_refusals() {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (10.0, 10.0), (40.0, 25.0)));
    let (mut app, mut session) = app_with(entities);
    let sheet = execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let paper_entity = sheet.objects[0].0;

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

    // Block-member instance path on the second row.
    let mut with_instance = select_ref(DocumentId(1), 31);
    with_instance.instance = InstancePath(vec![EntityId(1)]);
    session
        .selection
        .replace(vec![select_ref(DocumentId(1), 30), with_instance]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("instance");
    assert!(
        format!("{error}").contains("drawsmartdim.not_addressable"),
        "{error}"
    );

    // Missing row.
    session.selection.replace(vec![
        select_ref(DocumentId(1), 30),
        select_ref(DocumentId(1), 999),
    ]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("missing");
    assert!(
        format!("{error}").contains("drawsmartdim.missing"),
        "{error}"
    );

    // A paper-space row is not a model row.
    session.selection.replace(vec![
        select_ref(DocumentId(1), 30),
        select_ref(DocumentId(1), paper_entity),
    ]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("not model");
    assert!(
        format!("{error}").contains("drawsmartdim.not_model"),
        "{error}"
    );
}

#[test]
fn smart_dim_angle_refuses_without_a_sheet_and_more_than_two_selections() {
    // No sheet: the default session space is model space.
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    entities.push(model_line(31, (10.0, 10.0), (40.0, 25.0)));
    let (mut app, mut session) = app_with(entities);
    select_refs(&mut session, &[30, 31]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");

    // Three selections keep the existing one-entity refusal (with the updated
    // message that names the two-line angle form).
    let (mut app, mut session) = app_with(rectangle(10));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    select_refs(&mut session, &[10, 11, 12]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect_err("three rows");
    let message = format!("{error}");
    assert!(message.contains("drawsmartdim.one_entity"), "{message}");
    assert!(
        message.contains("two model LINEs for an angle"),
        "{message}"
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
