
fn base_builder() -> DrawingDatabaseBuilder {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b
}

fn model_circle(id: u128, cx: f64, cy: f64, radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: point(cx, cy),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        id as i64,
    )
}

fn model_arc(id: u128, cx: f64, cy: f64, radius: f64, start: f64, sweep: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Arc {
            center: point(cx, cy),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
            start,
            sweep,
        },
        id as i64,
    )
}

fn model_point(id: u128, x: f64, y: f64) -> DbEntity {
    ent(id, SemanticGeometry::Point(point(x, y)), id as i64)
}

fn model_line(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: point(a.0, a.1),
            end: point(b.0, b.1),
        },
        id as i64,
    )
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) {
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
    .expect("command");
}

fn detail_circle(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    radius: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Circle {
                center: [cx, cy],
                radius,
                scale: None,
            }),
        },
    )
}

fn detail_rect(
    app: &mut Application,
    session: &mut SessionState,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Rect {
                min: [x1, y1],
                max: [x2, y2],
                scale: None,
            }),
        },
    )
}

fn detail_poly(
    app: &mut Application,
    session: &mut SessionState,
    vertices: Vec<[f64; 2]>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Poly {
                vertices,
                scale: None,
            }),
        },
    )
}

fn detail_ellipse(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    angle_deg: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Ellipse {
                center: [cx, cy],
                rx,
                ry,
                angle_deg,
                scale: None,
            }),
        },
    )
}

fn sheet(app: &Application) -> LayoutId {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    drawing.layouts().next().expect("sheet").id
}

fn detail_layer(drawing: &cad_db::DrawingDatabase) -> LayerId {
    drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .id
}

fn detail_lines(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<(f64, f64, f64, f64)> {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((start.x, start.y, end.x, end.y)),
            _ => None,
        })
        .collect()
}

fn detail_points(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<(f64, f64)> {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Point(position) => Some((position.x, position.y)),
            _ => None,
        })
        .collect()
}

fn has_line(lines: &[(f64, f64, f64, f64)], a: (f64, f64), b: (f64, f64)) -> bool {
    lines.iter().any(|(x1, y1, x2, y2)| {
        ((*x1 - a.0).abs() < 1e-9
            && (*y1 - a.1).abs() < 1e-9
            && (*x2 - b.0).abs() < 1e-9
            && (*y2 - b.1).abs() < 1e-9)
            || ((*x1 - b.0).abs() < 1e-9
                && (*y1 - b.1).abs() < 1e-9
                && (*x2 - a.0).abs() < 1e-9
                && (*y2 - a.1).abs() < 1e-9)
    })
}

fn approx_message(outcome: &CommandOutcome) -> Option<&str> {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.detail_approx")
        .map(|diagnostic| diagnostic.message.as_str())
}

#[test]
fn circle_boundary_copies_a_wholly_inside_circle_exactly() {
    let mut b = base_builder();
    b.insert_entity(model_line(1, (-12.0, 0.0), (12.0, 0.0)))
        .unwrap();
    b.insert_entity(model_circle(2, 2.0, 3.0, 4.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("circle detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert_eq!(lines.len(), 1, "only the clipped line, no circle chords");
    assert!(has_line(&lines, (-10.0, 0.0), (10.0, 0.0)));
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .collect();
    let exact = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } if (*radius - 4.0).abs() < 1e-12 => Some((*entity, *center, *normal, *radius)),
            _ => None,
        })
        .expect("exact CIRCLE copy");
    assert_eq!(exact.0.object.type_key, "AcDbCircle");
    assert_eq!(exact.0.space, SpaceId::Model);
    assert_eq!(exact.0.layer, layer);
    assert_eq!(exact.0.draw_order, 8001);
    assert_eq!((exact.1.x, exact.1.y, exact.1.z), (2.0, 3.0, 0.0));
    assert_eq!((exact.2.x, exact.2.y, exact.2.z), (0.0, 0.0, 1.0));
    assert_eq!(exact.3, 4.0);
    let border = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { radius, .. } if (*radius - 10.0).abs() < 1e-12 => {
                Some(*entity)
            }
            _ => None,
        })
        .expect("boundary circle");
    assert_eq!(border.draw_order, 8002);
    let label = drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } if text == "DETAIL A" => Some(entity.draw_order),
            _ => None,
        })
        .expect("DETAIL A label");
    assert_eq!(label, 8003);
    // 1 clipped line + exact CIRCLE + boundary CIRCLE + DETAIL A.
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(outcome.diagnostics[0].message.contains("(4 rows)"));
    assert!(approx_message(&outcome).is_none());
}

#[test]
fn circle_boundary_copies_a_wholly_inside_arc_exactly() {
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 1.0, 2.0, 3.0, 0.5, 1.2))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("arc detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    assert!(
        detail_lines(&drawing, layer).is_empty(),
        "the exact ARC adds no sampled chords"
    );
    let exact = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => Some((entity.clone(), *center, *normal, *radius, *start, *sweep)),
            _ => None,
        })
        .expect("exact ARC copy");
    assert_eq!(exact.0.object.type_key, "AcDbArc");
    assert_eq!(exact.0.space, SpaceId::Model);
    assert_eq!(exact.0.layer, layer);
    assert_eq!(exact.0.draw_order, 8000);
    assert_eq!((exact.1.x, exact.1.y, exact.1.z), (1.0, 2.0, 0.0));
    assert_eq!((exact.2.x, exact.2.y, exact.2.z), (0.0, 0.0, 1.0));
    assert_eq!(exact.3, 3.0);
    assert_eq!(exact.4, 0.5);
    assert_eq!(exact.5, 1.2);
    // exact ARC + boundary CIRCLE + DETAIL A.
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
    assert!(approx_message(&outcome).is_none());
}

#[test]
fn circle_crossing_the_boundary_stays_a_line_approximation() {
    let mut b = base_builder();
    b.insert_entity(model_circle(1, 8.0, 0.0, 4.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("circle detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(
        !lines.is_empty(),
        "the crossing circle is clipped to chords"
    );
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                x * x + y * y <= 100.0 + 1e-6,
                "clipped chord endpoint outside the r=10 disc: ({x}, {y})"
            );
        }
    }
    let circles: Vec<(f64, f64, f64)> = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { center, radius, .. } => Some((center.x, center.y, *radius)),
            _ => None,
        })
        .collect();
    assert_eq!(
        circles,
        vec![(0.0, 0.0, 10.0)],
        "only the boundary CIRCLE; the crossing model circle is not copied exactly"
    );
    assert_eq!(
        approx_message(&outcome),
        Some("DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations")
    );
}

#[test]
fn circle_fully_outside_the_boundary_adds_no_copy() {
    let mut b = base_builder();
    b.insert_entity(model_circle(1, 30.0, 0.0, 2.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = sheet(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect_err("empty detail");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), before);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
}

#[test]
fn rect_boundary_copies_an_inside_circle_exactly_and_approximates_a_crossing_one() {
    let mut b = base_builder();
    b.insert_entity(model_circle(1, 0.0, 0.0, 4.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome =
        detail_rect(&mut app, &mut session, -10.0, -10.0, 10.0, 10.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert_eq!(lines.len(), 4, "four boundary edges only, no circle chords");
    let exact = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { center, radius, .. }
                if center.x.abs() < 1e-12
                    && center.y.abs() < 1e-12
                    && (*radius - 4.0).abs() < 1e-12 =>
            {
                Some(entity.clone())
            }
            _ => None,
        })
        .expect("exact CIRCLE copy inside the rectangle");
    assert_eq!(exact.object.type_key, "AcDbCircle");
    assert_eq!(exact.layer, layer);
    assert_eq!(exact.space, SpaceId::Model);
    assert_eq!(exact.draw_order, 8000);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(approx_message(&outcome).is_none());

    // Crossing circle: the same rectangle edge clips the sampled chords.
    let mut b = base_builder();
    b.insert_entity(model_circle(1, 8.0, 0.0, 4.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome =
        detail_rect(&mut app, &mut session, -10.0, -10.0, 10.0, 10.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(
        lines.len() > 4,
        "four boundary edges plus clipped circle chords, got {}",
        lines.len()
    );
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                (-10.0 - 1e-6..=10.0 + 1e-6).contains(&x)
                    && (-10.0 - 1e-6..=10.0 + 1e-6).contains(&y),
                "clipped chord endpoint outside the rectangle: ({x}, {y})"
            );
        }
    }
    assert!(
        drawing
            .entities()
            .filter(|entity| entity.layer == layer)
            .all(|entity| !matches!(entity.geometry, SemanticGeometry::Circle { .. })),
        "the crossing circle is not copied exactly"
    );
    assert_eq!(
        approx_message(&outcome),
        Some("DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations")
    );
}
