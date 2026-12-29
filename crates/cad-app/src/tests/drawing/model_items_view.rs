//! `DRAWMODELITEMS` with a projected-view copy layer selected: the selected
//! `VIEW_*` layer picks that view's viewport (transform and clip) and its
//! `DRAWVIEW` projection rotation for the projected model items. Model
//! geometry, mixed layers, block members, foreign documents and unmapped
//! `VIEW_*` layers all fall back to the first supported viewport with the
//! identity rotation.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

/// Rotate a model point into a `DRAWVIEW` direction's paper frame and drop the
/// depth, the same flattening the projected copy on `VIEW_<direction>` has.
fn view_point(direction: &str, point: Point3) -> Point3 {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    let rotated = rotation.apply_point(point);
    Point3 {
        x: rotated.x,
        y: rotated.y,
        z: 0.0,
    }
}

fn rectangle(id: u128, x0: f64, x1: f64, y0: f64, y1: f64) -> Vec<DbEntity> {
    vec![
        ent(
            id,
            SemanticGeometry::Line {
                start: p(x0, y0),
                end: p(x1, y0),
            },
            id as i64,
        ),
        ent(
            id + 1,
            SemanticGeometry::Line {
                start: p(x1, y0),
                end: p(x1, y1),
            },
            id as i64 + 1,
        ),
        ent(
            id + 2,
            SemanticGeometry::Line {
                start: p(x1, y1),
                end: p(x0, y1),
            },
            id as i64 + 2,
        ),
        ent(
            id + 3,
            SemanticGeometry::Line {
                start: p(x0, y1),
                end: p(x0, y0),
            },
            id as i64 + 3,
        ),
    ]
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

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    run(app, session, id, CommandPayload::None)
}

fn drawview(app: &mut Application, session: &mut SessionState, direction: &str) {
    run(
        app,
        session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: direction.into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    )
    .unwrap_or_else(|error| panic!("DRAWVIEW {direction}: {error}"));
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(session: &mut SessionState, entities: &[u128]) {
    session
        .selection
        .replace(entities.iter().map(|id| ref_of(*id)).collect::<Vec<_>>());
}

fn select_refs(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection.replace(refs);
}

fn active_layout(session: &SessionState) -> cad_domain::LayoutId {
    match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
    }
}

fn annotation_texts(app: &Application) -> Vec<String> {
    let mut texts: Vec<String> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)) && entity.draw_order >= 100)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    texts.sort();
    texts
}

fn paper_rows(app: &Application) -> Vec<String> {
    let mut rows: Vec<String> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .map(|entity| format!("{}:{:?}", entity.layer.0, entity.geometry))
        .collect();
    rows.sort();
    rows
}

fn copy_ids(app: &Application, layer_name: &str) -> Vec<u128> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name == layer_name)
        .unwrap_or_else(|| panic!("missing layer {layer_name}"))
        .id;
    drawing
        .entities()
        .filter(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .map(|entity| entity.id.0)
        .collect()
}

fn copy_id(app: &Application, layer_name: &str) -> u128 {
    copy_ids(app, layer_name)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("missing {layer_name} copy entity"))
}

fn active_transform(
    app: &Application,
    session: &SessionState,
    index: usize,
) -> cad_representation::layout::ViewportTransform {
    let layout = active_layout(session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let row = drawing.layout(layout).expect("layout");
    match cad_representation::layout::viewport_transform(&row.viewports[index]) {
        cad_representation::layout::ViewportState::Supported(transform) => *transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("viewport {index} must be supported: {}", reason.message)
        }
    }
}

fn written_entities(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    outcome
        .objects
        .iter()
        .map(|object| {
            drawing
                .entity(EntityId(object.0))
                .expect("written entity exists")
                .clone()
        })
        .collect()
}

fn written_points(entities: &[DbEntity]) -> Vec<(f64, f64)> {
    entities
        .iter()
        .flat_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                vec![(start.x, start.y), (end.x, end.y)]
            }
            SemanticGeometry::Text { position, .. } => vec![(position.x, position.y)],
            other => panic!("unexpected written geometry: {other:?}"),
        })
        .collect()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6
}

fn line_matches(entity: &DbEntity, a: (f64, f64), b: (f64, f64)) -> bool {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        return false;
    };
    let forward =
        close(start.x, a.0) && close(start.y, a.1) && close(end.x, b.0) && close(end.y, b.1);
    let reverse =
        close(start.x, b.0) && close(start.y, b.1) && close(end.x, a.0) && close(end.y, a.1);
    forward || reverse
}

fn assert_dimension_line(entities: &[DbEntity], a: (f64, f64), b: (f64, f64), context: &str) {
    assert!(
        entities.iter().any(|entity| line_matches(entity, a, b)),
        "{context}: expected dimension line ({a:?})-({b:?})"
    );
}

fn run_front_items(entities: Vec<DbEntity>, selected: &[u128]) -> (Application, CommandOutcome) {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    select(&mut session, selected);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    (app, outcome)
}

fn run_front_items_with_refs(
    entities: Vec<DbEntity>,
    build_refs: impl FnOnce(&Application) -> Vec<SelectionRef>,
) -> (Application, CommandOutcome) {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let refs = build_refs(&app);
    select_refs(&mut session, refs);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    (app, outcome)
}

fn wide_rectangle() -> Vec<DbEntity> {
    rectangle(10, -50.0, 50.0, -30.0, 30.0)
}

#[test]
fn model_items_with_a_selected_front_view_copy_use_the_right_band_viewport() {
    let entities = wide_rectangle();
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities.clone());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let layout = active_layout(&session);
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let row = drawing.layout(layout).expect("layout");
        assert_eq!(row.viewports.len(), 2, "DRAWVIEW FRONT adds the side view");
        assert_eq!(
            row.viewports[0].layer_overrides.get(&LayerId(0)),
            Some(&true),
            "precondition: the top viewport still freezes the model layer"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&LayerId(0)),
            Some(&true),
            "precondition: the front viewport also freezes the model layer"
        );
    }
    let front_copy = copy_id(&app, "VIEW_FRONT");
    select(&mut session, &[front_copy]);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "under the front rotation the planar rectangle's vertical edges collapse \
         and the two horizontal edges overlap, leaving one linear dimension"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 4
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1),
        "one transaction"
    );

    let written = written_entities(&app, &outcome);
    let points = written_points(&written);
    let front = active_transform(&app, &session, 1);
    let ([rx0, ry0], [rx1, ry1]) = front.paper_bounds();
    for (x, y) in &points {
        assert!(
            *x >= rx0 - 1e-6 && *x <= rx1 + 1e-6 && *y >= ry0 - 1e-6 && *y <= ry1 + 1e-6,
            "written point ({x}, {y}) must stay inside the front viewport clip"
        );
    }
    let left = active_transform(&app, &session, 0).paper_bounds();
    for (x, _) in &points {
        assert!(
            *x > left.1[0],
            "written x {x} must be right of the first view's clip"
        );
    }

    // The first model LINE is (-50,-30)->(50,-30) in the model XY plane; the
    // FRONT rotation maps it to the XZ view plane at model y = 0 and the
    // dimension line sits 6 mm above it in the selected viewport's paper frame.
    let a = front.model_to_paper(view_point("FRONT", p(-50.0, -30.0)));
    let b = front.model_to_paper(view_point("FRONT", p(50.0, -30.0)));
    assert_dimension_line(
        &written,
        (a.x, a.y + 6.0),
        (b.x, b.y + 6.0),
        "front viewport projection",
    );

    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 linear dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model lines"),
        "{}",
        diagnostic.message
    );

    // The unselected fallback keeps the top view's identity projection: all
    // four rectangle lines survive there, so only the selected front view
    // collapses to one line.
    let (baseline_app, baseline_outcome) = run_front_items(entities, &[]);
    assert_eq!(baseline_outcome.objects.len(), 16);
    assert_eq!(
        annotation_texts(&app),
        vec!["100.00".to_string()],
        "the front view writes only the surviving horizontal edge's true model length"
    );
    assert_eq!(
        annotation_texts(&baseline_app),
        vec![
            "100.00".to_string(),
            "100.00".to_string(),
            "60.00".to_string(),
            "60.00".to_string()
        ]
    );
    assert!(
        baseline_outcome.diagnostics[0]
            .message
            .contains("wrote 4 linear dimension(s)"),
        "{}",
        baseline_outcome.diagnostics[0].message
    );
}

#[test]
fn top_view_model_and_mixed_view_layer_selections_fall_back_to_the_first_view() {
    let baseline_entities = wide_rectangle();
    let (baseline_app, baseline_outcome) = run_front_items(baseline_entities.clone(), &[]);
    let baseline_rows = paper_rows(&baseline_app);
    let top_copy = copy_id(&baseline_app, "VIEW_TOP");
    let front_copy = copy_id(&baseline_app, "VIEW_FRONT");

    // A copy on the top view's own layer maps to the first viewport, so the
    // result is identical to no selection.
    let (top_app, top_outcome) = run_front_items(baseline_entities.clone(), &[top_copy]);
    assert_eq!(paper_rows(&top_app), baseline_rows);
    assert_eq!(top_outcome.objects.len(), baseline_outcome.objects.len());
    assert_eq!(
        top_outcome.diagnostics[0].message,
        baseline_outcome.diagnostics[0].message
    );

    // Selecting a top-level model entity (layer 0) is not a view copy layer.
    let (model_app, model_outcome) = run_front_items(baseline_entities.clone(), &[10]);
    assert_eq!(paper_rows(&model_app), baseline_rows);
    assert_eq!(model_outcome.objects.len(), baseline_outcome.objects.len());
    assert_eq!(
        model_outcome.diagnostics[0].message,
        baseline_outcome.diagnostics[0].message
    );

    // Two different VIEW_* layers in one selection decline.
    let (mixed_app, mixed_outcome) =
        run_front_items(baseline_entities.clone(), &[top_copy, front_copy]);
    assert_eq!(paper_rows(&mixed_app), baseline_rows);
    assert_eq!(mixed_outcome.objects.len(), baseline_outcome.objects.len());
    assert_eq!(
        mixed_outcome.diagnostics[0].message,
        baseline_outcome.diagnostics[0].message
    );

    // A block-member instance path is not a whole entity reference.
    let (instance_app, instance_outcome) = run_front_items_with_refs(baseline_entities, |app| {
        let mut reference = ref_of(copy_id(app, "VIEW_FRONT"));
        reference.instance = InstancePath(vec![EntityId(10)]);
        vec![reference]
    });
    assert_eq!(paper_rows(&instance_app), baseline_rows);
    assert_eq!(
        instance_outcome.objects.len(),
        baseline_outcome.objects.len()
    );
    assert_eq!(
        instance_outcome.diagnostics[0].message,
        baseline_outcome.diagnostics[0].message
    );
}

#[test]
fn two_copies_on_the_same_view_layer_still_use_that_view_viewport() {
    let entities = wide_rectangle();
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let front_copies = copy_ids(&app, "VIEW_FRONT");
    assert!(
        front_copies.len() >= 2,
        "the front view has several projected line copies"
    );
    select(&mut session, &front_copies[..2]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "the planar rectangle collapses to one front-projected line"
    );
    let written = written_entities(&app, &outcome);
    let points = written_points(&written);
    let front = active_transform(&app, &session, 1);
    let ([rx0, ry0], [rx1, ry1]) = front.paper_bounds();
    for (x, y) in &points {
        assert!(
            *x >= rx0 - 1e-6 && *x <= rx1 + 1e-6 && *y >= ry0 - 1e-6 && *y <= ry1 + 1e-6,
            "written point ({x}, {y}) must stay inside the front viewport clip"
        );
    }
}

#[test]
fn view_layers_without_a_matching_viewport_fall_back_to_the_first_view() {
    // A manual VIEW_* layer on the default MAKEDRAWING sheet: its entity is not
    // a top-level model source and the default viewport freezes VIEW_* layers.
    let mut manual_entities = wide_rectangle();
    let mut manual_copy = ent(
        20,
        SemanticGeometry::Line {
            start: p(0.0, 0.0),
            end: p(10.0, 0.0),
        },
        20,
    );
    manual_copy.layer = LayerId(1);
    manual_entities.push(manual_copy);
    let layers = [(LayerId(0), "0", true), (LayerId(1), "VIEW_CUSTOM", true)];
    let (mut app, mut session) = app_with(&layers, manual_entities.clone());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let layout = active_layout(&session);
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let row = drawing.layout(layout).expect("layout");
        assert_eq!(row.viewports.len(), 1);
        assert_eq!(
            row.viewports[0].layer_overrides.get(&LayerId(1)),
            Some(&true),
            "precondition: MAKEDRAWING freezes the existing VIEW_* layer"
        );
    }
    select(&mut session, &[20]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 16, "only the layer-0 rectangle");

    let (mut baseline_app, mut baseline_session) = app_with(&layers, manual_entities);
    execute(
        &mut baseline_app,
        &mut baseline_session,
        CommandId::MakeDrawing,
    )
    .expect("MAKEDRAWING");
    select(&mut baseline_session, &[]);
    let baseline = execute(
        &mut baseline_app,
        &mut baseline_session,
        CommandId::DrawModelItems,
    )
    .expect("DRAWMODELITEMS");
    assert_eq!(paper_rows(&app), paper_rows(&baseline_app));
    assert_eq!(
        outcome.diagnostics[0].message,
        baseline.diagnostics[0].message
    );

    // A VIEW_* copy from another sheet: its creating sheet's viewport is not
    // in the active layout, and the new sheet's default viewport freezes it.
    let (mut cross_app, mut cross_session) = app_with(&[(LayerId(0), "0", true)], wide_rectangle());
    execute(&mut cross_app, &mut cross_session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut cross_app, &mut cross_session, "FRONT");
    let sheet_one_top = copy_id(&cross_app, "VIEW_TOP");
    execute(&mut cross_app, &mut cross_session, CommandId::NewSheet).expect("NEWSHEET");
    let second_layout = active_layout(&cross_session);
    let row = cross_app.workspace.documents[&DocumentId(1)]
        .drawing
        .layout(second_layout)
        .expect("second layout");
    assert_eq!(row.viewports.len(), 1, "NEWSHEET has one default viewport");
    assert_eq!(
        row.viewports[0].layer_overrides.get(
            &cross_app.workspace.documents[&DocumentId(1)]
                .drawing
                .layers()
                .find(|layer| layer.name == "VIEW_TOP")
                .expect("VIEW_TOP layer")
                .id
        ),
        Some(&true),
        "precondition: the new sheet freezes existing VIEW_* layers"
    );
    select(&mut cross_session, &[sheet_one_top]);
    let cross_outcome = execute(
        &mut cross_app,
        &mut cross_session,
        CommandId::DrawModelItems,
    )
    .expect("DRAWMODELITEMS falls back to the active sheet's first view");
    assert_eq!(cross_outcome.objects.len(), 16);
    let written = written_entities(&cross_app, &cross_outcome);
    let points = written_points(&written);
    let view = active_transform(&cross_app, &cross_session, 0);
    let ([vx0, vy0], [vx1, vy1]) = view.paper_bounds();
    for (x, y) in &points {
        assert!(
            *x >= vx0 - 1e-6 && *x <= vx1 + 1e-6 && *y >= vy0 - 1e-6 && *y <= vy1 + 1e-6,
            "written point ({x}, {y}) must stay inside the second sheet's viewport"
        );
    }
    assert!(
        cross_outcome.diagnostics[0]
            .message
            .contains(&format!("on layout {}", second_layout.0)),
        "{}",
        cross_outcome.diagnostics[0].message
    );
}

#[test]
fn standard_front_selection_uses_the_second_viewport() {
    let entities = rectangle(10, -50.0, 50.0, -10.0, 10.0);
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "STANDARD");
    let layout = active_layout(&session);
    let row = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layout(layout)
        .expect("layout");
    assert_eq!(row.viewports.len(), 3, "STANDARD has three viewports");
    let front_copy = copy_id(&app, "VIEW_FRONT");
    select(&mut session, &[front_copy]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "the planar rectangle's vertical edges collapse in the standard front view"
    );
    assert_eq!(
        annotation_texts(&app),
        vec!["100.00".to_string()],
        "the standard front view writes the surviving edge's true model length"
    );
    let written = written_entities(&app, &outcome);
    let points = written_points(&written);
    let front = active_transform(&app, &session, 1).paper_bounds();
    let top = active_transform(&app, &session, 0).paper_bounds();
    let right = active_transform(&app, &session, 2).paper_bounds();
    for (x, y) in &points {
        assert!(
            *x <= front.1[0] + 2.0,
            "front-view item x {x} must stay in the lower-left band, not the side band"
        );
        assert!(
            *x < right.0[0],
            "front-view item x {x} must not reach the right viewport"
        );
        assert!(
            *y <= front.1[1] + 2.0 && *y < top.0[1],
            "front-view item y {y} must stay out of the upper-left top viewport"
        );
        assert!(
            *y >= front.0[1] - 2.0,
            "front-view item y {y} must stay in the lower-left band"
        );
    }
    let transform = active_transform(&app, &session, 1);
    let a = transform.model_to_paper(view_point("FRONT", p(-50.0, -10.0)));
    let b = transform.model_to_paper(view_point("FRONT", p(50.0, -10.0)));
    assert_dimension_line(
        &written,
        (a.x, a.y + 6.0),
        (b.x, b.y + 6.0),
        "standard front viewport projection",
    );
}

#[test]
fn standard_right_selection_uses_the_third_viewport() {
    let entities = rectangle(10, -10.0, 10.0, -30.0, 30.0);
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "STANDARD");
    let right_copy = copy_id(&app, "VIEW_RIGHT");
    select(&mut session, &[right_copy]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "the planar rectangle's horizontal edges collapse and the vertical edges \
         overlap in the standard right view"
    );
    assert_eq!(
        annotation_texts(&app),
        vec!["60.00".to_string()],
        "the surviving right-projected edge keeps its true model length"
    );
    let written = written_entities(&app, &outcome);
    let points = written_points(&written);
    let right = active_transform(&app, &session, 2);
    let ([rx0, ry0], [rx1, ry1]) = right.paper_bounds();
    for (x, y) in &points {
        assert!(
            *x >= rx0 - 1e-6 && *x <= rx1 + 1e-6 && *y >= ry0 - 1e-6 && *y <= ry1 + 1e-6,
            "written point ({x}, {y}) must stay inside the right viewport clip"
        );
    }
    let a = right.model_to_paper(view_point("RIGHT", p(10.0, -30.0)));
    let b = right.model_to_paper(view_point("RIGHT", p(10.0, 30.0)));
    assert_dimension_line(
        &written,
        (a.x, a.y + 6.0),
        (b.x, b.y + 6.0),
        "standard right viewport projection",
    );
}
