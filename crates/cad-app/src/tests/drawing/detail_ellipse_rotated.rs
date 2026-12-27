//! `DETAILVIEW ELLIPSE cx cy rx ry [angle-deg]` with a rotation angle: the
//! clipped copies, the exact ELLIPSE border (major axis rotated by the angle),
//! the rotated AABB fitted into the detail viewport, and the parent-view `A`
//! label anchored at the rotated parametric 45° point.
//!
//! The fixture model is centered at the origin with crossing lines: `y = 0`
//! and `x = 0` (`-20..20`), the diagonal `y = x`, a short fully inside segment
//! `(0,0)-(1,1)` and the polyline `(-20,5)-(20,5)-(20,15)` (its second segment
//! lies outside every rotated ellipse of this fixture).

use super::*;
use crate::tests::inquiry::app_from_builder;

fn rotated_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (-20.0, 0.0), (20.0, 0.0)),
        (2, (0.0, -20.0), (0.0, 20.0)),
        (3, (-20.0, -20.0), (20.0, 20.0)),
        (4, (0.0, 0.0), (1.0, 1.0)),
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
        5,
        SemanticGeometry::Polyline {
            points: vec![point(-20.0, 5.0), point(20.0, 5.0), point(20.0, 15.0)],
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        5,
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

fn detail_ellipse_rotated(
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

fn sheet(app: &Application) -> (LayoutId, usize) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layout = drawing.layouts().next().expect("sheet");
    (layout.id, layout.viewports.len())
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

/// The inverse-rotated, scaled point lies inside the unit disc: the implicit
/// equation `((dx cos θ + dy sin θ)/rx)^2 + ((-dx sin θ + dy cos θ)/ry)^2 <= 1`.
fn inside_rotated_ellipse(
    x: f64,
    y: f64,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    angle_deg: f64,
) -> bool {
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    let dx = x - cx;
    let dy = y - cy;
    let u = (dx * cos + dy * sin) / rx;
    let v = (-dx * sin + dy * cos) / ry;
    u * u + v * v <= 1.0 + 1e-6
}

#[test]
fn ellipse_detail_rotated_ninety_degrees_clips_and_writes_the_rotated_border() {
    let (mut app, mut session) = rotated_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = detail_ellipse_rotated(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, 90.0)
        .expect("rotated ellipse detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "base + detail viewports");
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .clone();
    let mark_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("marker layer")
        .clone();
    let lines = detail_lines(&drawing, detail_layer.id);
    // 5 copies: y = 0, x = 0, y = x, the inside segment and the y = 5
    // polyline segment; the polyline's outside vertical segment is dropped.
    assert_eq!(lines.len(), 5, "5 clipped copies");
    // 90°: x^2/5^2 + y^2/10^2 = 1.
    assert!(has_line(&lines, (-5.0, 0.0), (5.0, 0.0)));
    assert!(has_line(&lines, (0.0, -10.0), (0.0, 10.0)));
    let diagonal = 2.0 * 5f64.sqrt();
    assert!(has_line(
        &lines,
        (-diagonal, -diagonal),
        (diagonal, diagonal)
    ));
    assert!(has_line(&lines, (0.0, 0.0), (1.0, 1.0)));
    let exit = 5.0 * 0.75_f64.sqrt();
    assert!(has_line(&lines, (-exit, 5.0), (exit, 5.0)));
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            // Inverse rotation by -90°: q = (y, -x) -> q/r = (y/10, -x/5).
            let u = y / 10.0;
            let v = -x / 5.0;
            assert!(
                u * u + v * v <= 1.0 + 1e-6,
                "clipped point outside the 90 degree ellipse: ({x}, {y})"
            );
        }
    }
    // The border is one exact ELLIPSE with major axis (rx cos 90, rx sin 90) =
    // (0, 10), ratio ry/rx = 0.5, full sweep.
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
            assert_eq!((center.x, center.y, center.z), (0.0, 0.0, 0.0));
            assert_eq!((normal.x, normal.y, normal.z), (0.0, 0.0, 1.0));
            assert!(major_axis.x.abs() < 1e-9, "{major_axis:?}");
            assert!((major_axis.y - 10.0).abs() < 1e-9, "{major_axis:?}");
            assert_eq!(major_axis.z, 0.0);
            assert!((*ratio - 0.5).abs() < 1e-12);
            assert_eq!(*start, 0.0);
            assert_eq!(*sweep, std::f64::consts::TAU);
        }
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
    assert_eq!(border.space, SpaceId::Model);
    assert_eq!(border.draw_order, 8005, "copies 8000..8004, border 8005");
    // The rotated AABB of rx=10, ry=5 at 90° is (-5,-10)-(5,10).
    let ((min_x, min_y), (max_x, max_y)) = crate::app_drawing_detail_ellipse::ellipse_bounds(
        (0.0, 0.0),
        10.0,
        5.0,
        90.0_f64.to_radians(),
    );
    assert!((min_x + 5.0).abs() < 1e-9, "{min_x}");
    assert!((min_y + 10.0).abs() < 1e-9, "{min_y}");
    assert!((max_x - 5.0).abs() < 1e-9, "{max_x}");
    assert!((max_y - 10.0).abs() < 1e-9, "{max_y}");
    // The detail viewport fits that AABB into the right band (160,60)-(277,190):
    // scale = min(117/10, 130/20) * 0.9 = 5.85, center = (218.5, 125).
    let to_paper = layout.viewports[1]
        .model_to_paper
        .inverse()
        .expect("invertible detail transform");
    let low = to_paper.apply_point(Point3 {
        x: -5.0,
        y: -10.0,
        z: 0.0,
    });
    let high = to_paper.apply_point(Point3 {
        x: 5.0,
        y: 10.0,
        z: 0.0,
    });
    assert!(
        (low.x - 189.25).abs() < 1e-9 && (low.y - 66.5).abs() < 1e-9,
        "{low:?}"
    );
    assert!(
        (high.x - 247.75).abs() < 1e-9 && (high.y - 183.5).abs() < 1e-9,
        "{high:?}"
    );
    // The DETAIL A label keeps the fixed paper anchor after the border.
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
    assert_eq!(label.0.draw_order, 8006);
    assert!(
        (label.1.x - 164.0).abs() < 1e-9 && (label.1.y - 52.0).abs() < 1e-9,
        "{:?}",
        label.1
    );
    // Parent marker: the same rotated ELLIPSE at draw_order 9600 and the A
    // label at draw_order 9610.
    let mark_rows: Vec<DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == mark_layer.id)
        .cloned()
        .collect();
    assert_eq!(mark_rows.len(), 2, "marker ellipse + A label");
    let mark_border = mark_rows
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Ellipse { .. }))
        .expect("marker ellipse");
    match &mark_border.geometry {
        SemanticGeometry::Ellipse {
            major_axis, ratio, ..
        } => {
            assert!(major_axis.x.abs() < 1e-9, "{major_axis:?}");
            assert!((major_axis.y - 10.0).abs() < 1e-9, "{major_axis:?}");
            assert!((*ratio - 0.5).abs() < 1e-12);
        }
        other => panic!("expected the marker ELLIPSE, got {other:?}"),
    }
    assert_eq!(mark_border.draw_order, 9600);
    let mark_label = mark_rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => {
                Some((entity.clone(), *position, text.clone()))
            }
            _ => None,
        })
        .expect("marker label");
    assert_eq!(mark_label.2, "A");
    assert_eq!(mark_label.0.layer, mark_layer.id);
    assert_eq!(mark_label.0.space, SpaceId::Paper(layout_id));
    assert_eq!(mark_label.0.draw_order, 9610);
    // Parent viewport maps model bounds (-20,-20)-(20,20) into the left band
    // (30,60)-(150,190): paper = (90,125) + model * 2.7. The rotated 45°
    // parameter point is R(90°)·(10/√2, 5/√2) = (-5/√2, 10/√2), then the A
    // label moves 2 mm out along the 45° diagonal.
    let anchor_x = -(5.0 / 2f64.sqrt());
    let anchor_y = 10.0 / 2f64.sqrt();
    let offset = 2.0 * std::f64::consts::FRAC_1_SQRT_2;
    let expected = (
        90.0 + anchor_x * 2.7 + offset,
        125.0 + anchor_y * 2.7 + offset,
    );
    assert!(
        (mark_label.1.x - expected.0).abs() < 1e-6 && (mark_label.1.y - expected.1).abs() < 1e-6,
        "{:?} vs {expected:?}",
        mark_label.1
    );
    // One undo removes the whole rotated detail.
    assert_eq!(
        outcome.objects.len(),
        9,
        "5 copies + border + DETAIL A + marker ellipse + marker A"
    );
    assert_eq!(
        drawing.revision(),
        Revision(before.0 + 1),
        "one transaction"
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert!(!drawing.layers().any(|layer| {
        layer.name.starts_with("DETAIL_") || layer.name.starts_with("DETAILMARK_")
    }));
}

#[test]
fn ellipse_detail_rotated_forty_five_degrees_uses_the_full_rotation_formulas() {
    let (mut app, mut session) = rotated_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    detail_ellipse_rotated(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, 45.0)
        .expect("rotated ellipse detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet");
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .clone();
    let lines = detail_lines(&drawing, detail_layer.id);
    assert_eq!(lines.len(), 5, "5 clipped copies");
    // y = 0: 10 cos t sin 45 + 5 sin t cos 45 = 0 => tan t = -2, and both the
    // y = 0 and x = 0 lines cut the 45° ellipse at 2*sqrt(10) from the center.
    let intercept = 2.0 * 10f64.sqrt();
    assert!(has_line(&lines, (-intercept, 0.0), (intercept, 0.0)));
    assert!(has_line(&lines, (0.0, -intercept), (0.0, intercept)));
    // y = x is the major-axis direction at 45°: the endpoints are ±10/√2.
    let major = 10.0 / 2f64.sqrt();
    assert!(has_line(&lines, (-major, -major), (major, major)));
    assert!(has_line(&lines, (0.0, 0.0), (1.0, 1.0)));
    // y = 5: (x+5)^2/200 + (5-x)^2/50 = 1 => x^2 - 6x - 15 = 0 => 3 ± 2√6.
    let root = 6f64.sqrt();
    let (x1, x2) = (3.0 - 2.0 * root, 3.0 + 2.0 * root);
    assert!(has_line(&lines, (x1, 5.0), (x2, 5.0)));
    for (ax, ay, bx, by) in &lines {
        for (x, y) in [(*ax, *ay), (*bx, *by)] {
            assert!(
                inside_rotated_ellipse(x, y, 0.0, 0.0, 10.0, 5.0, 45.0),
                "clipped point outside the 45 degree ellipse: ({x}, {y})"
            );
        }
    }
    // Border: major_axis = (10 cos 45, 10 sin 45, 0), ratio 0.5.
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
            assert_eq!((center.x, center.y, center.z), (0.0, 0.0, 0.0));
            assert_eq!((normal.x, normal.y, normal.z), (0.0, 0.0, 1.0));
            let expected = 10.0 * std::f64::consts::FRAC_1_SQRT_2;
            assert!((major_axis.x - expected).abs() < 1e-9, "{major_axis:?}");
            assert!((major_axis.y - expected).abs() < 1e-9, "{major_axis:?}");
            assert_eq!(major_axis.z, 0.0);
            assert!((*ratio - 0.5).abs() < 1e-12);
            assert_eq!(*start, 0.0);
            assert_eq!(*sweep, std::f64::consts::TAU);
        }
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
    // AABB half extent = sqrt((10/√2)^2 + (5/√2)^2) = sqrt(62.5).
    let half = 62.5_f64.sqrt();
    let ((min_x, min_y), (max_x, max_y)) = crate::app_drawing_detail_ellipse::ellipse_bounds(
        (0.0, 0.0),
        10.0,
        5.0,
        45.0_f64.to_radians(),
    );
    assert!((min_x + half).abs() < 1e-9, "{min_x}");
    assert!((min_y + half).abs() < 1e-9, "{min_y}");
    assert!((max_x - half).abs() < 1e-9, "{max_x}");
    assert!((max_y - half).abs() < 1e-9, "{max_y}");
    let to_paper = layout.viewports[1]
        .model_to_paper
        .inverse()
        .expect("invertible detail transform");
    let center_paper = to_paper.apply_point(Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    });
    assert!(
        (center_paper.x - 218.5).abs() < 1e-9 && (center_paper.y - 125.0).abs() < 1e-9,
        "{center_paper:?}"
    );
    let scale = (117.0 / (2.0 * half)).min(130.0 / (2.0 * half)) * 0.9;
    let low = to_paper.apply_point(Point3 {
        x: -half,
        y: -half,
        z: 0.0,
    });
    let high = to_paper.apply_point(Point3 {
        x: half,
        y: half,
        z: 0.0,
    });
    assert!(
        (low.x - (218.5 - half * scale)).abs() < 1e-9
            && (low.y - (125.0 - half * scale)).abs() < 1e-9,
        "{low:?}"
    );
    assert!(
        (high.x - (218.5 + half * scale)).abs() < 1e-9
            && (high.y - (125.0 + half * scale)).abs() < 1e-9,
        "{high:?}"
    );
    // Parent marker anchor at t = 45° rotated by 45°:
    // R(45°)·(10/√2, 5/√2) = ((rx - ry)/2, (rx + ry)/2) = (2.5, 7.5).
    // Parent paper = (90,125) + model * 2.7, then 2 mm along the 45° diagonal.
    let mark_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("marker layer")
        .clone();
    let mark_label = drawing
        .entities()
        .filter(|entity| entity.layer == mark_layer.id)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => Some((text.clone(), *position)),
            _ => None,
        })
        .expect("marker label");
    assert_eq!(mark_label.0, "A");
    let offset = 2.0 * std::f64::consts::FRAC_1_SQRT_2;
    let expected = (90.0 + 2.5 * 2.7 + offset, 125.0 + 7.5 * 2.7 + offset);
    assert!(
        (mark_label.1.x - expected.0).abs() < 1e-6 && (mark_label.1.y - expected.1).abs() < 1e-6,
        "{:?} vs {expected:?}",
        mark_label.1
    );
    // The marker ELLIPSE carries the same rotated axes.
    let mark_border = drawing
        .entities()
        .filter(|entity| entity.layer == mark_layer.id)
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Ellipse { .. }))
        .expect("marker ellipse");
    match &mark_border.geometry {
        SemanticGeometry::Ellipse {
            major_axis, ratio, ..
        } => {
            let expected = 10.0 * std::f64::consts::FRAC_1_SQRT_2;
            assert!((major_axis.x - expected).abs() < 1e-9, "{major_axis:?}");
            assert!((major_axis.y - expected).abs() < 1e-9, "{major_axis:?}");
            assert!((*ratio - 0.5).abs() < 1e-12);
        }
        other => panic!("expected the marker ELLIPSE, got {other:?}"),
    }
    assert_eq!(mark_border.draw_order, 9600);
}

fn rotated_detail_border_axis(angle_deg: f64) -> (f64, f64, f64, f64, f64) {
    let (mut app, mut session) = rotated_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    detail_ellipse_rotated(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, angle_deg)
        .expect("ellipse detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .clone();
    match &detail_ellipse_entity(&drawing, detail_layer.id).geometry {
        SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            ..
        } => (center.x, center.y, major_axis.x, major_axis.y, *ratio),
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
}

#[test]
fn ellipse_detail_normalises_the_rotation_angle() {
    // 360° is one full turn: exactly the axis-aligned ellipse of r159.
    let zero = rotated_detail_border_axis(0.0);
    let full_turn = rotated_detail_border_axis(360.0);
    assert_eq!(full_turn, zero);
    assert_eq!(full_turn.2, 10.0);
    assert_eq!(full_turn.3, 0.0);
    // Negative angles wrap into the same turn as their positive complement.
    assert_eq!(
        rotated_detail_border_axis(-30.0),
        rotated_detail_border_axis(330.0)
    );
    // 30°: major_axis = (10 cos 30, 10 sin 30) = (5√3, 5).
    let thirty = rotated_detail_border_axis(30.0);
    assert!((thirty.2 - 5.0 * 3f64.sqrt()).abs() < 1e-12, "{thirty:?}");
    assert!((thirty.3 - 5.0).abs() < 1e-12, "{thirty:?}");
    // Any finite angle is accepted, including a huge one; the axis length
    // stays rx and the ratio stays ry / rx.
    let huge = rotated_detail_border_axis(1_000_000.0);
    assert!((huge.2.hypot(huge.3) - 10.0).abs() < 1e-9, "{huge:?}");
    assert!((huge.4 - 0.5).abs() < 1e-12, "{huge:?}");
}

#[test]
fn ellipse_detail_refuses_non_finite_rotation_angles_without_writing() {
    for angle_deg in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let (mut app, mut session) = rotated_app();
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
        let error = detail_ellipse_rotated(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, angle_deg)
            .expect_err("non-finite angle refused");
        let text = format!("{error}");
        assert!(text.contains("drawing.detail_ellipse"), "{text}");
        assert!(text.contains("finite rotation angle in degrees"), "{text}");
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(drawing.revision(), before);
        assert_eq!(drawing.entities().count(), entities_before);
        assert_eq!(drawing.layers().count(), layers_before);
        assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    }
    // The semi-axis gate keeps its existing code and wording when an angle is
    // present.
    let (mut app, mut session) = rotated_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let error = detail_ellipse_rotated(&mut app, &mut session, 0.0, 0.0, 0.0, 5.0, 45.0)
        .expect_err("zero semi-axis refused");
    let text = format!("{error}");
    assert!(text.contains("drawing.detail_ellipse"), "{text}");
    assert!(text.contains("positive semi-axes"), "{text}");
}
