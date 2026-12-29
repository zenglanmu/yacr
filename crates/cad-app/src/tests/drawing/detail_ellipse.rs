//! `DETAILVIEW ELLIPSE cx cy rx ry`: an axis-aligned elliptical detail boundary
//! (angle omitted / 0; the rotated form is covered in
//! `detail_ellipse_rotated`) clips the top model geometry, writes one exact
//! ELLIPSE border (and one on the parent marker layer), and adds the same
//! paper viewport / `DETAIL A` label as the circle, rectangle and polygon
//! forms.
//!
//! The fixture ellipse is centered at `(50, 30)` with `rx = 30`, `ry = 20` on a
//! 100x60 model: a horizontal crossing line, a vertical crossing line, a fully
//! inside segment, a fully outside segment, a diagonal crossing the center, a
//! polyline (two inside segments and one clipped segment), a point inside the
//! ellipse and a circle fully inside it: the point is copied as a POINT and the
//! circle wholly inside the ellipse is copied as an exact CIRCLE entity, so no
//! `drawing.detail_approx` diagnostic is emitted.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn ellipse_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (0.0, 30.0), (100.0, 30.0)),
        (2, (50.0, 0.0), (50.0, 60.0)),
        (3, (45.0, 28.0), (55.0, 32.0)),
        (4, (0.0, 0.0), (5.0, 5.0)),
        (5, (0.0, 5.0), (100.0, 55.0)),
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
                point(40.0, 30.0),
                point(60.0, 30.0),
                point(60.0, 45.0),
                point(75.0, 45.0),
            ],
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        6,
    ))
    .unwrap();
    b.insert_entity(ent(7, SemanticGeometry::Point(point(50.0, 30.0)), 7))
        .unwrap();
    b.insert_entity(ent(
        8,
        SemanticGeometry::Circle {
            center: point(50.0, 30.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 8.0,
        },
        8,
    ))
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

fn detail_ellipse(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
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
                angle_deg: 0.0,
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

fn detail_ellipse_entity(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> DbEntity {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Ellipse { .. }))
        .expect("ellipse border")
        .clone()
}

#[test]
fn ellipse_detail_clips_the_top_geometry_to_the_ellipse() {
    let (mut app, mut session) = ellipse_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome =
        detail_ellipse(&mut app, &mut session, 50.0, 30.0, 30.0, 20.0).expect("ellipse detail");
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
        .expect("marker layer")
        .clone();
    assert_eq!(mark_layer.name, format!("DETAILMARK_{}", mark_layer.id.0));
    let lines = detail_lines(&drawing, detail_layer.id);
    // 7 clipped line copies from the lines/polyline (the outside segment is
    // dropped); the model circle is an exact CIRCLE, not sampled chords. The
    // boundary ELLIPSE is not a LINE.
    assert_eq!(lines.len(), 7, "7 clipped copies");
    // Horizontal y = 30 crosses the ellipse x = 50 +/- 30 at (20, 30), (80, 30).
    assert!(has_line(&lines, (20.0, 30.0), (80.0, 30.0)));
    // Vertical x = 50 crosses the ellipse y = 30 +/- 20 at (50, 10), (50, 50).
    assert!(has_line(&lines, (50.0, 10.0), (50.0, 50.0)));
    // The completely inside segment is copied unchanged.
    assert!(has_line(&lines, (45.0, 28.0), (55.0, 32.0)));
    // The completely outside segment is dropped.
    assert!(!has_line(&lines, (0.0, 0.0), (5.0, 5.0)));
    // The diagonal y = x/2 + 5: (x-50)^2/900 + (x/2-25)^2/400 = 1 gives
    // (x-50)^2 = 576 -> (26, 18) and (74, 42).
    assert!(has_line(&lines, (26.0, 18.0), (74.0, 42.0)));
    // The polyline: two fully inside segments and one clipped at y = 45 on
    // x = 50 + 30*sqrt(1 - (15/20)^2).
    let x_exit = 50.0 + 30.0 * (0.4375_f64).sqrt();
    assert!(has_line(&lines, (40.0, 30.0), (60.0, 30.0)));
    assert!(has_line(&lines, (60.0, 30.0), (60.0, 45.0)));
    assert!(has_line(&lines, (60.0, 45.0), (x_exit, 45.0)));
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            let u = (x - 50.0) / 30.0;
            let v = (y - 30.0) / 20.0;
            assert!(
                u * u + v * v <= 1.0 + 1e-6,
                "clipped point outside the ellipse: ({x}, {y})"
            );
        }
    }
    // The point inside the ellipse is copied as one POINT; the model circle
    // wholly inside the ellipse is copied as one exact CIRCLE entity.
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == detail_layer.id)
        .collect();
    assert_eq!(
        rows.len(),
        10,
        "7 clipped copies + point + exact circle + ellipse border"
    );
    assert!(rows.iter().any(|entity| matches!(
        &entity.geometry,
        SemanticGeometry::Point(p) if (p.x - 50.0).abs() < 1e-9 && (p.y - 30.0).abs() < 1e-9
    )));
    let exact_circle = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } if (*radius - 8.0).abs() < 1e-12 => Some((entity, *center, *normal, *radius)),
            _ => None,
        })
        .expect("exact CIRCLE copy");
    assert_eq!(
        (exact_circle.1.x, exact_circle.1.y, exact_circle.1.z),
        (50.0, 30.0, 0.0)
    );
    assert_eq!(
        (exact_circle.2.x, exact_circle.2.y, exact_circle.2.z),
        (0.0, 0.0, 1.0)
    );
    assert_eq!(exact_circle.3, 8.0);
    assert_eq!(exact_circle.0.object.type_key, "AcDbCircle");
    assert_eq!(exact_circle.0.space, SpaceId::Model);
    assert_eq!(exact_circle.0.layer, detail_layer.id);
    // The boundary is one exact full ELLIPSE on the detail layer: center
    // (50, 30), normal +Z, major axis (30, 0, 0), ratio 20/30, sweep 2*pi.
    let border = detail_ellipse_entity(&drawing, detail_layer.id);
    match &border.geometry {
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            assert_eq!((center.x, center.y, center.z), (50.0, 30.0, 0.0));
            assert_eq!((normal.x, normal.y, normal.z), (0.0, 0.0, 1.0));
            assert_eq!((major_axis.x, major_axis.y, major_axis.z), (30.0, 0.0, 0.0));
            assert!((*ratio - 20.0 / 30.0).abs() < 1e-12);
            assert_eq!(*start, 0.0);
            assert_eq!(*sweep, std::f64::consts::TAU);
        }
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
    assert_eq!(border.space, SpaceId::Model);
    assert_eq!(
        border.draw_order, 8009,
        "7 line copies 8000..8006, point 8007, exact circle 8008, border 8009"
    );
    // The DETAIL A label keeps the fixed paper anchor and its draw_order
    // directly after the detail-layer rows.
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
    assert_eq!(label.0.draw_order, 8010);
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
    // The detail viewport fits the ellipse AABB (20, 10)-(80, 50) into the
    // right band with one uniform scale (min(117/60, 130/40) * 0.9 = 1.755):
    // paper = center + (model - (50, 30)) * 1.755, center = (218.5, 125).
    let to_paper = layout.viewports[1]
        .model_to_paper
        .inverse()
        .expect("invertible detail transform");
    let low = to_paper.apply_point(Point3 {
        x: 20.0,
        y: 10.0,
        z: 0.0,
    });
    let high = to_paper.apply_point(Point3 {
        x: 80.0,
        y: 50.0,
        z: 0.0,
    });
    assert!(
        (low.x - 165.85).abs() < 1e-9 && (low.y - 89.9).abs() < 1e-9,
        "{low:?}"
    );
    assert!(
        (high.x - 271.15).abs() < 1e-9 && (high.y - 160.1).abs() < 1e-9,
        "{high:?}"
    );
    // The detail transform is uniform, so the ELLIPSE border stays an exact
    // ellipse (not an affine skew) in paper space.
    let m = layout.viewports[1].model_to_paper.matrix;
    assert!((m[0][0] - m[1][1]).abs() < 1e-12, "{m:?}");
    // outcome lists every new entity (7 line copies + point + exact circle +
    // border + DETAIL A + marker ellipse + marker A).
    assert_eq!(outcome.objects.len(), 13);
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
    assert_eq!(
        diagnostic.message,
        format!(
            "DETAILVIEW ELLIPSE: added a {} detail view (11 rows) from the top model projected \
             into the ellipse and a {} parent detail marker (2 rows: boundary ellipse and A \
             label); side-view details and associative updates are NOT IMPLEMENTED",
            detail_layer.name, mark_layer.name
        )
    );
    assert_eq!(
        outcome.diagnostics.len(),
        1,
        "the exact circle copy emits no detail_approx diagnostic"
    );
    // One undo removes the whole elliptical detail.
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
    assert_eq!(drawing.entities().count(), entities_after - 13);
}

#[test]
fn ellipse_detail_marks_the_parent_view_with_the_ellipse_and_an_a_label() {
    let (mut app, mut session) = ellipse_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    detail_ellipse(&mut app, &mut session, 50.0, 30.0, 30.0, 20.0).expect("ellipse detail");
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
    assert_eq!(rows.len(), 2, "one boundary ELLIPSE + paper A label");
    let border = rows
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Ellipse { .. }))
        .expect("marker ellipse");
    match &border.geometry {
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            assert_eq!((center.x, center.y, center.z), (50.0, 30.0, 0.0));
            assert_eq!((normal.x, normal.y, normal.z), (0.0, 0.0, 1.0));
            assert_eq!((major_axis.x, major_axis.y, major_axis.z), (30.0, 0.0, 0.0));
            assert!((*ratio - 20.0 / 30.0).abs() < 1e-12);
            assert_eq!(*start, 0.0);
            assert_eq!(*sweep, std::f64::consts::TAU);
        }
        other => panic!("expected the marker ELLIPSE, got {other:?}"),
    }
    assert_eq!(border.space, SpaceId::Model);
    assert_eq!(border.draw_order, 9600);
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
    // ellipse's 45° rim point (50 + 30/sqrt(2), 30 + 20/sqrt(2)) maps to
    // (112.91026, 140.27351), then the A label moves 2 mm out along the 45°
    // diagonal.
    assert!(
        (label.1.x - 114.32447327281724).abs() < 1e-6
            && (label.1.y - 141.68772003600253).abs() < 1e-6,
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
fn ellipse_detail_after_a_side_view_takes_the_right_bottom_band() {
    let (mut app, mut session) = ellipse_app();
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
    detail_ellipse(&mut app, &mut session, 50.0, 30.0, 30.0, 20.0).expect("ellipse detail");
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
fn ellipse_detail_refuses_invalid_axes_and_empty_areas_without_writing() {
    let (mut app, mut session) = ellipse_app();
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
    let invalid = [
        (50.0, 30.0, 0.0, 20.0, "drawing.detail_ellipse"),
        (50.0, 30.0, 30.0, 0.0, "drawing.detail_ellipse"),
        (50.0, 30.0, -30.0, 20.0, "drawing.detail_ellipse"),
        (50.0, 30.0, 30.0, -20.0, "drawing.detail_ellipse"),
        (50.0, 30.0, f64::NAN, 20.0, "drawing.detail_ellipse"),
        (50.0, 30.0, 30.0, f64::INFINITY, "drawing.detail_ellipse"),
        (50.0, 30.0, 10_000.5, 20.0, "drawing.detail_ellipse"),
        (f64::NAN, 30.0, 30.0, 20.0, "drawing.detail_center"),
        (50.0, f64::INFINITY, 30.0, 20.0, "drawing.detail_center"),
    ];
    for (cx, cy, rx, ry, code) in invalid {
        let error = detail_ellipse(&mut app, &mut session, cx, cy, rx, ry)
            .expect_err("invalid ellipse refused");
        let text = format!("{error}");
        assert!(text.contains(code), "{text}");
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(
            drawing.revision(),
            before,
            "no write for {cx} {cy} {rx} {ry}"
        );
        assert_eq!(drawing.entities().count(), entities_before);
        assert_eq!(drawing.layers().count(), layers_before);
        assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    }
    // A valid ellipse that contains no model geometry is an empty area.
    let error =
        detail_ellipse(&mut app, &mut session, 500.0, 500.0, 5.0, 5.0).expect_err("empty ellipse");
    let text = format!("{error}");
    assert!(text.contains("drawing.detail_empty"), "{text}");
    assert!(
        text.contains(
            "the detail ellipse contains no model LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT geometry"
        ),
        "{text}"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing.revision(),
        before,
        "an empty ellipse writes nothing"
    );
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}

#[test]
fn ellipse_detail_requires_an_active_paper_sheet() {
    let (mut app, mut session) = ellipse_app();
    let error =
        detail_ellipse(&mut app, &mut session, 50.0, 30.0, 30.0, 20.0).expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
}

#[test]
fn ellipse_detail_takes_a_view_slot_and_keeps_the_shared_three_view_limit() {
    let (mut app, mut session) = ellipse_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    detail_ellipse(&mut app, &mut session, 50.0, 30.0, 30.0, 20.0).expect("ellipse detail");
    detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 3);
    let error = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect_err("fourth view");
    assert!(
        format!("{error}").contains("drawing.detail_limit"),
        "{error}"
    );
    // Undoing the two details returns to a single viewport and removes both
    // detail and marker layers.
    execute(&mut app, &mut session, CommandId::Undo);
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_") || layer.name.starts_with("DETAILMARK_")));
}
