//! `DETAILVIEW` projected non-XY body curves (r203): a body CIRCLE/ARC whose
//! normal is not ±Z is sampled in the right-handed `arbitrary_axis(normal)`
//! frame and projected onto the model XY plane; adjacent `(x, y)` samples are
//! clipped by the existing detail boundary into LINE copies and counted once
//! by `drawing.detail_approx` when at least one chord survives. A full circle
//! is the 64-chord closed loop (65 points, last point set exactly to the
//! first); an arc follows its signed sweep with `ceil(|sweep| / 2π * 64)`
//! chords clamped to `2..=256` (`2π` is the 64-chord closed loop). An edge-on
//! circle/arc projects to a line and is still sampled and counted; a projected
//! curve wholly outside contributes nothing (no write, no curve count). XY
//! body circles/arcs (±Z normal, −Z arc re-framed) keep the r200 exact paths;
//! non-finite projected samples and degenerate normals are skipped.

use super::view_body_edges_helpers::*;
use super::view_curves_helpers::*;
use super::*;
use cad_domain::{BrepCurve, SemanticGeometry};

const ONE_APPROX: &str = "DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE \
                          curve(s) as clipped line-segment approximations";

fn detail_circle(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    radius: f64,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [cx, cy],
            radius,
            scale: None,
        }),
    )
}

fn detail_layer(drawing: &cad_db::DrawingDatabase) -> LayerId {
    drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .id
}

fn layer_rows(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<DbEntity> {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .cloned()
        .collect()
}

fn detail_lines(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<DbEntity> {
    layer_rows(drawing, layer)
        .into_iter()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .collect()
}

/// `(center.x, center.y, normal.z, radius)` of every CIRCLE copy, sorted.
fn detail_circles(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<(f64, f64, f64, f64)> {
    let mut circles: Vec<(f64, f64, f64, f64)> = layer_rows(drawing, layer)
        .into_iter()
        .filter_map(|entity| match entity.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => Some((center.x, center.y, normal.z, radius)),
            _ => None,
        })
        .collect();
    circles.sort_by(|a, b| a.partial_cmp(b).unwrap());
    circles
}

fn approx_message(outcome: &CommandOutcome) -> Option<&str> {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.detail_approx")
        .map(|diagnostic| diagnostic.message.as_str())
}

fn xy_circle(cx: f64, cy: f64, radius: f64) -> BrepCurve {
    BrepCurve::Circle {
        center: point3(cx, cy, 0.0),
        normal: point3(0.0, 0.0, 1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius,
    }
}

/// Sum of the XY lengths of every copied LINE (edge-on projected chords sum
/// to the total XY path length).
fn total_line_length(rows: &[DbEntity]) -> f64 {
    rows.iter()
        .map(|row| {
            let ((ax, ay), (bx, by)) = sorted_segment(&row.geometry);
            (bx - ax).hypot(by - ay)
        })
        .sum()
}

#[test]
fn edge_on_non_xy_body_circle_projects_to_sixty_four_horizontal_chords() {
    // normal (0,1,0) → arbitrary_axis frame u=(-1,0,0), v=(0,0,1); the world
    // circle projects to the horizontal segment y=15, x in [15,25].
    let circle = BrepCurve::Circle {
        center: point3(20.0, 15.0, 0.0),
        normal: point3(0.0, 1.0, 0.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
    };
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![circle], None),
    )]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0)
        .expect("projected circle detail");
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(outcome.diagnostics[1].message, ONE_APPROX);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("detail view (66 rows)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.objects.len(),
        68,
        "64 chords + boundary circle + label + marker circle + marker label"
    );

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let lines = detail_lines(&d, layer);
    assert_eq!(lines.len(), 64, "one full projected circle = 64 chords");
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    for row in &lines {
        let ((ax, ay), (bx, by)) = sorted_segment(&row.geometry);
        assert!(close(ay, 15.0) && close(by, 15.0), "edge-on chord y=15");
        assert!(ax.is_finite() && bx.is_finite(), "finite chord");
        min_x = min_x.min(ax).min(bx);
        max_x = max_x.max(ax).max(bx);
    }
    assert!(close(min_x, 15.0), "min x {min_x}");
    assert!(close(max_x, 25.0), "max x {max_x}");
    assert!(
        (total_line_length(&lines) - 20.0).abs() < 1e-9,
        "the projected circle path is 15→25→15"
    );
    assert_eq!(
        detail_circles(&d, layer),
        vec![(20.0, 15.0, 1.0, 30.0)],
        "no exact CIRCLE copy for the projected circle; only the boundary"
    );
    assert_eq!(layer_rows(&d, layer).len(), 65, "64 chords + boundary circle");
}

#[test]
fn tilted_non_xy_body_circle_projects_to_sixty_four_elliptical_chords() {
    // normal (0, 1/√2, 1/√2) → u=(-1,0,0), v=(0,-1/√2,1/√2); the projection is
    // an ellipse x in [15,25], y in [15-5/√2, 15+5/√2].
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let circle = BrepCurve::Circle {
        center: point3(20.0, 15.0, 0.0),
        normal: point3(0.0, s, s),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
    };
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![circle], None),
    )]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0)
        .expect("tilted circle detail");
    assert_eq!(approx_message(&outcome), Some(ONE_APPROX));
    assert_eq!(outcome.diagnostics.len(), 2);

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let lines = detail_lines(&d, layer);
    assert_eq!(lines.len(), 64, "one full projected circle = 64 chords");
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for row in &lines {
        let ((ax, ay), (bx, by)) = sorted_segment(&row.geometry);
        min_x = min_x.min(ax).min(bx);
        max_x = max_x.max(ax).max(bx);
        min_y = min_y.min(ay).min(by);
        max_y = max_y.max(ay).max(by);
    }
    assert!(close(min_x, 15.0), "min x {min_x}");
    assert!(close(max_x, 25.0), "max x {max_x}");
    assert!(close(min_y, 15.0 - 5.0 * s), "min y {min_y}");
    assert!(close(max_y, 15.0 + 5.0 * s), "max y {max_y}");
    assert_eq!(detail_circles(&d, layer), vec![(20.0, 15.0, 1.0, 30.0)]);
}

#[test]
fn non_xy_half_arc_projects_to_thirty_two_chords() {
    // normal (1,0,0) → u=(0,1,0), v=(0,0,1); a half turn sweep=π projects to
    // vertical x=20, y 20→10 in ceil(π/2π*64)=32 chords.
    let arc = BrepCurve::Arc {
        center: point3(20.0, 15.0, 0.0),
        normal: point3(1.0, 0.0, 0.0),
        u_dir: point3(0.0, 1.0, 0.0),
        radius: 5.0,
        start: point3(20.0, 20.0, 0.0),
        end: point3(20.0, 10.0, 0.0),
    };
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![arc], None),
    )]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0).expect("arc detail");
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(outcome.diagnostics[1].message, ONE_APPROX);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("detail view (34 rows)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.objects.len(),
        36,
        "32 chords + boundary circle + label + marker circle + marker label"
    );

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let lines = detail_lines(&d, layer);
    assert_eq!(lines.len(), 32, "half-turn arc = 32 chords");
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for row in &lines {
        let ((ax, ay), (bx, by)) = sorted_segment(&row.geometry);
        assert!(close(ax, 20.0) && close(bx, 20.0), "edge-on arc x=20");
        min_y = min_y.min(ay).min(by);
        max_y = max_y.max(ay).max(by);
    }
    assert!(close(min_y, 10.0), "min y {min_y}");
    assert!(close(max_y, 20.0), "max y {max_y}");
    assert!(
        (total_line_length(&lines) - 10.0).abs() < 1e-9,
        "the projected half arc is 20→10"
    );
    let arcs = layer_rows(&d, layer)
        .into_iter()
        .filter(|row| matches!(row.geometry, SemanticGeometry::Arc { .. }))
        .count();
    assert_eq!(arcs, 0, "projected arc is approximate, not an exact copy");
    assert_eq!(detail_circles(&d, layer), vec![(20.0, 15.0, 1.0, 30.0)]);
}

#[test]
fn non_xy_circle_crossing_the_boundary_is_clipped_to_forty_four_chords() {
    // The projected circle is the horizontal segment x in [20,40], y=15; the
    // boundary disc (20,15) r=15 keeps x in [20,35]. The 20 chords entirely
    // right of x=35 are dropped; 42 fully inside chords and 2 clipped crossing
    // chords survive.
    let circle = BrepCurve::Circle {
        center: point3(30.0, 15.0, 0.0),
        normal: point3(0.0, 1.0, 0.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 10.0,
    };
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![circle], None),
    )]);
    make_sheet(&mut app, &mut session);
    let outcome =
        detail_circle(&mut app, &mut session, 20.0, 15.0, 15.0).expect("crossing detail");
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(outcome.diagnostics[1].message, ONE_APPROX);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("detail view (46 rows)"),
        "{}",
        outcome.diagnostics[0].message
    );

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let lines = detail_lines(&d, layer);
    assert_eq!(lines.len(), 44, "64 chords minus the 20 wholly outside");
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    for row in &lines {
        let ((ax, ay), (bx, by)) = sorted_segment(&row.geometry);
        for (x, y) in [(ax, ay), (bx, by)] {
            assert!(
                (x - 20.0).hypot(y - 15.0) <= 15.0 + 1e-6,
                "clipped chord point ({x}, {y}) outside the disc"
            );
        }
        min_x = min_x.min(ax).min(bx);
        max_x = max_x.max(ax).max(bx);
    }
    assert!(close(min_x, 20.0), "min x {min_x}");
    assert!(close(max_x, 35.0), "max x {max_x}");
    assert!(
        (total_line_length(&lines) - 30.0).abs() < 1e-6,
        "the clipped path is 20→35→20"
    );
    assert_eq!(
        detail_circles(&d, layer),
        vec![(20.0, 15.0, 1.0, 15.0)],
        "no exact CIRCLE copy for the projected circle; only the boundary"
    );
    assert_eq!(layer_rows(&d, layer).len(), 45, "44 chords + boundary circle");
}

#[test]
fn projected_body_curve_wholly_outside_the_boundary_is_empty() {
    let circle = BrepCurve::Circle {
        center: point3(100.0, 15.0, 0.0),
        normal: point3(0.0, 1.0, 0.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
    };
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![circle], None),
    )]);
    make_sheet(&mut app, &mut session);
    let before_rev = drawing(&app).revision();
    let before_entities = drawing(&app).entities().count();
    let error = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0)
        .expect_err("a projected curve wholly outside the boundary contributes nothing");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    let after = drawing(&app).clone();
    assert_eq!(after.revision(), before_rev, "no write on detail_empty");
    assert_eq!(after.entities().count(), before_entities);
    assert!(!after
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
    assert_eq!(after.layouts().next().expect("sheet").viewports.len(), 1);
}

#[test]
fn mixed_xy_exact_and_projected_body_curves_keep_counts_and_order() {
    let body = exact_body_entity(
        10,
        single_face_brep(
            vec![
                xy_circle(10.0, 10.0, 2.0),
                BrepCurve::Circle {
                    center: point3(20.0, 15.0, 0.0),
                    normal: point3(0.0, 1.0, 0.0),
                    u_dir: point3(1.0, 0.0, 0.0),
                    radius: 5.0,
                },
                line_curve((0.0, 0.0, 0.0), (5.0, 0.0, 0.0)),
            ],
            None,
        ),
    );
    let (mut app, mut session) = sheet_app(vec![body]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0).expect("mixed detail");
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(outcome.diagnostics[1].message, ONE_APPROX);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("detail view (69 rows)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.objects.len(),
        71,
        "65 lines + 3 circles + label + marker circle + marker label"
    );

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    let lines = detail_lines(&d, layer);
    assert_eq!(lines.len(), 65, "64 projected chords + the body LINE edge");
    assert_segment(
        &lines[64].geometry,
        ((0.0, 0.0), (5.0, 0.0)),
        "the body LINE edge follows the projected chords",
    );
    assert_eq!(
        detail_circles(&d, layer),
        vec![
            (10.0, 10.0, 1.0, 2.0),
            (20.0, 15.0, 1.0, 30.0),
        ],
        "the XY body circle stays exact; only the boundary circle is the other exact CIRCLE"
    );
}

#[test]
fn xy_body_circle_and_negative_z_arc_keep_existing_exact_copies() {
    let arc = BrepCurve::Arc {
        center: point3(20.0, 15.0, 0.0),
        normal: point3(0.0, 0.0, -1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
        start: point3(15.0, 15.0, 0.0),
        end: point3(20.0, 20.0, 0.0),
    };
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![xy_circle(20.0, 15.0, 3.0), arc], None),
    )]);
    make_sheet(&mut app, &mut session);
    let outcome = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0).expect("xy exact detail");
    assert_eq!(
        outcome.diagnostics.len(),
        1,
        "exact XY copies emit no drawing.detail_approx"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");

    let d = drawing(&app).clone();
    let layer = detail_layer(&d);
    assert!(detail_lines(&d, layer).is_empty());
    assert_eq!(
        detail_circles(&d, layer),
        vec![(20.0, 15.0, 1.0, 3.0), (20.0, 15.0, 1.0, 30.0)]
    );
    let arcs: Vec<DbEntity> = layer_rows(&d, layer)
        .into_iter()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Arc { .. }))
        .collect();
    assert_eq!(arcs.len(), 1);
    assert_eq!(arcs[0].object.type_key, "AcDbArc");
    match &arcs[0].geometry {
        SemanticGeometry::Arc {
            normal,
            start,
            sweep,
            ..
        } => {
            assert!(
                close(normal.x, 0.0) && close(normal.y, 0.0) && close(normal.z, 1.0),
                "normal {normal:?}"
            );
            assert!(close(*start, std::f64::consts::PI), "start {start}");
            assert!(
                close(*sweep, -std::f64::consts::FRAC_PI_2),
                "sweep {sweep}"
            );
        }
        other => panic!("expected an Arc, got {other:?}"),
    }
}

#[test]
fn non_finite_projected_body_curve_is_skipped() {
    // Finite inputs whose XY samples overflow to infinity: projected_x at
    // angle π is f64::MAX + f64::MAX = +∞ → the whole projected curve is
    // skipped (no partial copy, no curve count).
    let circle = BrepCurve::Circle {
        center: point3(f64::MAX, 15.0, 0.0),
        normal: point3(0.0, 1.0, 0.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: f64::MAX,
    };
    let (mut app, mut session) = sheet_app(vec![exact_body_entity(
        10,
        single_face_brep(vec![circle], None),
    )]);
    make_sheet(&mut app, &mut session);
    let before_rev = drawing(&app).revision();
    let error = detail_circle(&mut app, &mut session, 20.0, 15.0, 30.0)
        .expect_err("a non-finite projected curve is skipped");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    assert_eq!(drawing(&app).revision(), before_rev);
    assert!(!drawing(&app)
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}
