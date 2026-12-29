//! `DETAILVIEW RECT x1 y1 x2 y2`: an axis-aligned rectangular detail boundary
//! clips the top model geometry, writes a closed four-LINE border and a
//! parent-view rectangle marker, and adds the same paper viewport as the
//! circular form.

use super::*;
use crate::tests::inquiry::app_from_builder;

/// A 100x60 model with: a horizontal crossing line, a vertical crossing line,
/// a fully inside segment, a fully outside segment, a diagonal crossing line, a
/// polyline, and a point inside the rectangle (copied as a POINT).
fn rect_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (0.0, 25.0), (100.0, 25.0)),
        (2, (40.0, 0.0), (40.0, 60.0)),
        (3, (30.0, 15.0), (50.0, 20.0)),
        (4, (70.0, 50.0), (90.0, 55.0)),
        (5, (10.0, 5.0), (70.0, 45.0)),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(a.0, a.1),
                end: point(c.0, c.1),
            },
            id as i64,
        ))
        .unwrap();
    }
    b.insert_entity(ent(
        6,
        SemanticGeometry::Polyline {
            points: vec![
                point(15.0, 12.0),
                point(30.0, 12.0),
                point(30.0, 35.0),
                point(70.0, 35.0),
            ],
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        6,
    ))
    .unwrap();
    b.insert_entity(ent(7, SemanticGeometry::Point(point(40.0, 25.0)), 7))
        .unwrap();
    let (app, session, _) = app_from_builder(b);
    (app, session)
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

fn sheet(app: &Application) -> (LayoutId, usize) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layout = drawing.layouts().next().expect("sheet");
    (layout.id, layout.viewports.len())
}

fn clip_bounds(clip: &[Point3]) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in clip {
        min.0 = min.0.min(point.x);
        min.1 = min.1.min(point.y);
        max.0 = max.0.max(point.x);
        max.1 = max.1.max(point.y);
    }
    (min, max)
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

#[test]
fn rect_detail_clips_the_top_geometry_to_the_axis_aligned_boundary() {
    let (mut app, mut session) = rect_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "base + detail viewports");
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .clone();
    assert_eq!(detail_layer.name, format!("DETAIL_{}", detail_layer.id.0));
    let mark_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("marker layer");
    assert_eq!(mark_layer.name, format!("DETAILMARK_{}", mark_layer.id.0));
    let lines = detail_lines(&drawing, detail_layer.id);
    // 7 clipped copies (horizontal, vertical, inside, diagonal, 3 polyline
    // segments; the outside segment and the point are dropped) + 4 boundary
    // LINEs.
    assert_eq!(lines.len(), 11, "7 clipped copies + 4 boundary LINEs");
    // The completely inside segment is copied unchanged.
    assert!(has_line(&lines, (30.0, 15.0), (50.0, 20.0)));
    // The completely outside segment is dropped.
    assert!(!has_line(&lines, (70.0, 50.0), (90.0, 55.0)));
    // Horizontal and vertical crossings clip to the rectangle edges.
    assert!(has_line(&lines, (20.0, 25.0), (60.0, 25.0)));
    assert!(has_line(&lines, (40.0, 10.0), (40.0, 40.0)));
    // The diagonal (10,5)->(70,45) enters at x=20 and leaves at x=60.
    let diagonal = lines
        .iter()
        .find(|(_, y1, _, y2)| (*y1 - 35.0 / 3.0).abs() < 1e-9 && (*y2 - 115.0 / 3.0).abs() < 1e-9)
        .expect("clipped diagonal");
    assert!((diagonal.0 - 20.0).abs() < 1e-9, "{diagonal:?}");
    assert!((diagonal.2 - 60.0).abs() < 1e-9, "{diagonal:?}");
    // The polyline is clipped segment by segment.
    assert!(has_line(&lines, (20.0, 12.0), (30.0, 12.0)));
    assert!(has_line(&lines, (30.0, 12.0), (30.0, 35.0)));
    assert!(has_line(&lines, (30.0, 35.0), (60.0, 35.0)));
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                (20.0 - 1e-9..=60.0 + 1e-9).contains(&x)
                    && (10.0 - 1e-9..=40.0 + 1e-9).contains(&y),
                "clipped point outside the rectangle: ({x}, {y})"
            );
        }
    }
    // The point inside the rectangle is copied as one POINT at its model XY.
    let points: Vec<(f64, f64)> = drawing
        .entities()
        .filter(|entity| entity.layer == detail_layer.id)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Point(p) => Some((p.x, p.y)),
            _ => None,
        })
        .collect();
    assert_eq!(points, vec![(40.0, 25.0)]);
    // The four boundary LINEs close the rectangle on the detail layer (model
    // space, draw_order 8000 + index after the seven clipped copies and the
    // copied point at index 7).
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == detail_layer.id)
        .collect();
    let border = [
        ((20.0, 10.0), (60.0, 10.0)),
        ((60.0, 10.0), (60.0, 40.0)),
        ((60.0, 40.0), (20.0, 40.0)),
        ((20.0, 40.0), (20.0, 10.0)),
    ];
    for (index, (a, b)) in border.iter().enumerate() {
        let entity = rows
            .iter()
            .find(|entity| match &entity.geometry {
                SemanticGeometry::Line { start, end } => {
                    (start.x, start.y) == *a && (end.x, end.y) == *b
                }
                _ => false,
            })
            .unwrap_or_else(|| panic!("boundary edge {index} missing"));
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(entity.draw_order, 8000 + 8 + index as i64);
    }
    // The DETAIL A label keeps the circular form's fixed paper anchor and its
    // draw_order directly after the detail-layer rows.
    let label = drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } if text == "DETAIL A" => {
                Some((entity.clone(), *position))
            }
            _ => None,
        })
        .expect("DETAIL A label");
    assert_eq!(label.0.layer, LayerId(0));
    assert_eq!(label.0.space, SpaceId::Paper(layout_id));
    assert_eq!(label.0.draw_order, 8000 + 12);
    assert!(
        (label.1.x - 164.0).abs() < 1e-9 && (label.1.y - 52.0).abs() < 1e-9,
        "{:?}",
        label.1
    );
    // The paper viewport lands in the right band exactly like the circle form.
    assert_eq!(
        clip_bounds(&layout.viewports[1].clip),
        ((160.0, 60.0), (277.0, 190.0))
    );
    assert_eq!(
        layout.viewports[0].layer_overrides.get(&detail_layer.id),
        Some(&true)
    );
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&detail_layer.id),
        None
    );
    // The outcome lists every new entity (7 copies + 1 point + 4 border +
    // 1 label + 4 marker LINEs + 1 marker label).
    assert_eq!(outcome.objects.len(), 18);
    for entity in drawing
        .entities()
        .filter(|entity| entity.layer == detail_layer.id || entity.layer == mark_layer.id)
    {
        assert!(
            outcome.objects.iter().any(|id| id.0 == entity.id.0),
            "outcome lists new entity {}",
            entity.id.0
        );
    }
    assert_eq!(
        drawing.revision(),
        Revision(before.0 + 1),
        "one transaction"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.detail_created");
    assert!(
        diagnostic
            .message
            .starts_with("DETAILVIEW RECT: added a DETAIL_")
            && diagnostic.message.contains("projected into the rectangle")
            && diagnostic
                .message
                .contains("boundary rectangle and A label"),
        "{}",
        diagnostic.message
    );
    // One undo removes the whole rectangular detail.
    let entities_after = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_") || layer.name.starts_with("DETAILMARK_")));
    assert_eq!(drawing.entities().count(), entities_after - 18);
}

#[test]
fn rect_detail_marks_the_parent_view_with_a_rectangle_and_an_a_label() {
    let (mut app, mut session) = rect_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("detail marker layer")
        .clone();
    assert_eq!(mark.name, format!("DETAILMARK_{}", mark.id.0));
    let rows: Vec<DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .cloned()
        .collect();
    assert_eq!(rows.len(), 5, "four boundary LINEs + paper A label");
    let border = [
        ((20.0, 10.0), (60.0, 10.0)),
        ((60.0, 10.0), (60.0, 40.0)),
        ((60.0, 40.0), (20.0, 40.0)),
        ((20.0, 40.0), (20.0, 10.0)),
    ];
    for (index, (a, b)) in border.iter().enumerate() {
        let entity = rows
            .iter()
            .find(|entity| match &entity.geometry {
                SemanticGeometry::Line { start, end } => {
                    (start.x, start.y) == *a && (end.x, end.y) == *b
                }
                _ => false,
            })
            .unwrap_or_else(|| panic!("marker edge {index} missing"));
        assert_eq!(entity.space, SpaceId::Model);
        assert_eq!(entity.draw_order, 9600 + index as i64);
    }
    let label = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => {
                Some((entity.clone(), *position, text.clone()))
            }
            _ => None,
        })
        .expect("marker label");
    assert_eq!(label.2, "A");
    assert_eq!(label.0.space, SpaceId::Paper(layout_id));
    assert_eq!(label.0.layer, mark.id);
    assert_eq!(label.0.draw_order, 9610);
    // Parent viewport maps model bounds (0,0)-(100,60) into the left band
    // (30,60)-(150,190): paper = (90,125) + (model - (50,30)) * 1.08. The
    // rectangle's top-right corner (60,40) maps to (100.8, 135.8), then the A
    // label moves 2 mm out along the 45° diagonal.
    assert!(
        (label.1.x - 102.2142135623731).abs() < 1e-6
            && (label.1.y - 137.2142135623731).abs() < 1e-6,
        "{:?}",
        label.1
    );
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports[0].layer_overrides.get(&mark.id), None);
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&mark.id),
        Some(&true)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAILMARK_")));
}

#[test]
fn rect_detail_after_a_side_view_takes_the_right_bottom_band() {
    let (mut app, mut session) = rect_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::DrawView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DrawingView(crate::DrawingViewInput {
                direction: "FRONT".into(),
                scale: 1.0,
                rotate: None,
                hidden: false,
            }),
        },
    )
    .expect("side view");
    detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let (layout_id, _) = sheet(&app);
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 3, "base + side + detail viewports");
    assert!(layout.viewports[1]
        .clip
        .iter()
        .all(|point| point.y >= 128.0 - 1e-9));
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer");
    let mark_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("marker layer");
    assert_eq!(
        layout.viewports[2].layer_overrides.get(&detail_layer.id),
        None
    );
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&detail_layer.id),
        Some(&true)
    );
    assert_eq!(
        layout.viewports[0].layer_overrides.get(&mark_layer.id),
        None
    );
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&mark_layer.id),
        Some(&true)
    );
    assert_eq!(
        layout.viewports[2].layer_overrides.get(&mark_layer.id),
        Some(&true)
    );
    assert!(layout.viewports[2]
        .clip
        .iter()
        .all(|point| point.y <= 120.0 + 1e-9));
}

#[test]
fn rect_detail_refuses_degenerate_rectangles_and_empty_areas_without_writing() {
    let (mut app, mut session) = rect_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let entities_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    let layers_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .count();
    for (x1, y1, x2, y2) in [
        (60.0, 10.0, 20.0, 40.0),
        (20.0, 40.0, 60.0, 10.0),
        (20.0, 10.0, 20.0, 40.0),
        (20.0, 10.0, 60.0, 10.0),
        (20.0, 10.0, 20.0, 10.0),
        (f64::NAN, 10.0, 60.0, 40.0),
        (20.0, 10.0, f64::INFINITY, 40.0),
    ] {
        let error = detail_rect(&mut app, &mut session, x1, y1, x2, y2).expect_err("refused");
        assert!(
            format!("{error}").contains("drawing.detail_rect"),
            "{error}"
        );
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(
            drawing.revision(),
            before,
            "no write for ({x1}, {y1}, {x2}, {y2})"
        );
        assert_eq!(drawing.entities().count(), entities_before);
        assert_eq!(drawing.layers().count(), layers_before);
        assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    }
    let error = detail_rect(&mut app, &mut session, 200.0, 200.0, 300.0, 300.0)
        .expect_err("empty rectangle");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing.revision(),
        before,
        "an empty rectangle writes nothing"
    );
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}

#[test]
fn rect_detail_requires_an_active_paper_sheet() {
    let (mut app, mut session) = rect_app();
    let error = detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
}

#[test]
fn rect_and_circle_details_coexist_and_the_circle_message_is_unchanged() {
    let (mut app, mut session) = rect_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("circle detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("circle detail layer")
        .clone();
    let mark_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("circle marker layer")
        .clone();
    let detail_rows = drawing
        .entities()
        .filter(|entity| entity.layer == detail_layer.id)
        .count()
        + 1;
    let mark_rows = drawing
        .entities()
        .filter(|entity| entity.layer == mark_layer.id)
        .count();
    assert_eq!(
        outcome.diagnostics[0].message,
        format!(
            "DETAILVIEW: added a {} detail view ({} rows) from the top model projected into the \
             circle and a {} parent detail marker ({} rows: boundary circle and A label); \
             non-circular boundaries, side-view details and associative updates are NOT \
             IMPLEMENTED",
            detail_layer.name, detail_rows, mark_layer.name, mark_rows
        )
    );
    // A rectangular detail still fits as the third view; a further detail is
    // refused by the shared three-view limit.
    detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let (layout_id, _) = sheet(&app);
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 3);
    assert_eq!(
        drawing
            .layers()
            .filter(|layer| layer.name.starts_with("DETAIL_"))
            .count(),
        2
    );
    assert_eq!(
        drawing
            .layers()
            .filter(|layer| layer.name.starts_with("DETAILMARK_"))
            .count(),
        2
    );
    let error =
        detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect_err("fourth view");
    assert!(
        format!("{error}").contains("drawing.detail_limit"),
        "{error}"
    );
}
