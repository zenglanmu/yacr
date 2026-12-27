//! `DRAWVIEW` / `DRAWVIEW STANDARD` / `DETAILVIEW` diagnostics for exact
//! `Body3d` sources that could not be projected: `drawing.view_body_unavailable`
//! (a `Body3d` whose `exact` is not `BodyExact::Exact`, counted once per body)
//! and `drawing.view_body_edges_skipped` (one count per exact B-rep edge whose
//! conversion returned `None`). No display mesh/edge fallback is introduced,
//! and a clean exact model keeps the old diagnostic list unchanged.

use super::view_body_edges_helpers::*;
use super::view_curves_helpers::*;
use super::*;
use crate::app_drawing_view_body::{expand_source_with_stats, SourceExpansionStats};
use cad_domain::{BodyExact, BodyKind, BrepCurve};

const ONE_APPROX: &str = "DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE \
                          curve(s) as clipped line-segment approximations";

fn unavailable_message(command: &str) -> String {
    format!(
        "{command}: 1 body(ies) without exact B-rep edges were not projected; the view does \
         not fall back to display mesh geometry"
    )
}

fn skipped_message(command: &str) -> String {
    format!(
        "{command}: 1 exact B-rep edge(s) were skipped \
         (unsupported curve or degenerate after placement)"
    )
}

/// One exact body with a single valid model-XY LINE edge.
fn exact_line_body(id: u128) -> DbEntity {
    exact_body_entity(
        id,
        single_face_brep(vec![line_curve((0.0, 0.0, 0.0), (20.0, 0.0, 0.0))], None),
    )
}

/// An exact body with one valid LINE edge plus one `Unsupported` edge.
fn skipped_edge_body(id: u128) -> DbEntity {
    exact_body_entity(
        id,
        single_face_brep(
            vec![
                line_curve((0.0, 0.0, 0.0), (20.0, 0.0, 0.0)),
                BrepCurve::Unsupported {
                    type_key: "INTVCURVE".into(),
                },
            ],
            None,
        ),
    )
}

/// An exact body with a diagonal LINE (non-degenerate in top/front/right) plus
/// one `Unsupported` edge, for `DRAWVIEW STANDARD`.
fn skipped_diagonal_body(id: u128) -> DbEntity {
    exact_body_entity(
        id,
        single_face_brep(
            vec![
                line_curve((0.0, 0.0, 0.0), (20.0, 10.0, 5.0)),
                BrepCurve::Unsupported {
                    type_key: "INTVCURVE".into(),
                },
            ],
            None,
        ),
    )
}

/// A display-only body (no exact B-rep) with a display edge and mesh.
fn unavailable_body(id: u128) -> DbEntity {
    body_entity(
        id,
        BodyKind::Unknown,
        BodyExact::Unavailable {
            reason: "display-only diagnostic fixture".into(),
        },
        vec![vec![point3(0.0, 0.0, 0.0), point3(0.0, 30.0, 0.0)]],
    )
}

fn xy_circle(cx: f64, cy: f64, radius: f64) -> BrepCurve {
    BrepCurve::Circle {
        center: point3(cx, cy, 0.0),
        normal: point3(0.0, 0.0, 1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius,
    }
}

#[test]
fn expand_stats_count_unavailable_bodies_and_skipped_edges_without_dedupe_noise() {
    let states: Vec<(DbEntity, SourceExpansionStats, usize)> = vec![
        (
            unavailable_body(10),
            SourceExpansionStats {
                unavailable_bodies: 1,
                skipped_edges: 0,
            },
            0,
        ),
        (exact_line_body(11), SourceExpansionStats::default(), 1),
        (
            skipped_edge_body(12),
            SourceExpansionStats {
                unavailable_bodies: 0,
                skipped_edges: 1,
            },
            1,
        ),
        (
            exact_body_entity(
                13,
                single_face_brep(
                    vec![
                        line_curve((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
                        line_curve((10.0, 0.0, 0.0), (0.0, 0.0, 0.0)),
                    ],
                    None,
                ),
            ),
            SourceExpansionStats::default(),
            1,
        ),
    ];
    for (entity, want_stats, want_rows) in states {
        let (rows, stats) = expand_source_with_stats(&entity);
        assert_eq!(rows.len(), want_rows);
        assert_eq!(stats, want_stats);
    }
}

#[test]
fn drawview_reports_a_mixed_unavailable_body_and_projects_only_the_exact_body() {
    let (mut app, mut session) = sheet_app(vec![exact_line_body(10), unavailable_body(20)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("mixed DRAWVIEW");

    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert_eq!(outcome.diagnostics[1].code, "drawing.view_body_unavailable");
    assert_eq!(
        outcome.diagnostics[1].message,
        unavailable_message("DRAWVIEW")
    );
    assert!(outcome.diagnostics[1].object.is_none());
    assert_eq!(outcome.objects.len(), 2, "one exact LINE in top and front");

    let drawing_ref = drawing(&app);
    for layer in ["VIEW_TOP", "VIEW_FRONT"] {
        let rows = layer_entities(drawing_ref, layer);
        assert_eq!(
            rows.len(),
            1,
            "{layer}: only the exact body LINE, never the display edge"
        );
        assert_segment(&rows[0].geometry, ((0.0, 0.0), (20.0, 0.0)), layer);
    }
}

#[test]
fn drawview_reports_skipped_exact_edges_and_keeps_the_valid_edge() {
    let (mut app, mut session) = sheet_app(vec![skipped_edge_body(10)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("skipped-edge DRAWVIEW");

    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert_eq!(
        outcome.diagnostics[1].code,
        "drawing.view_body_edges_skipped"
    );
    assert_eq!(outcome.diagnostics[1].message, skipped_message("DRAWVIEW"));
    assert_eq!(outcome.objects.len(), 2, "the valid LINE in top and front");
    for layer in ["VIEW_TOP", "VIEW_FRONT"] {
        let rows = layer_entities(drawing(&app), layer);
        assert_eq!(rows.len(), 1, "{layer}: the valid LINE edge only");
    }
}

#[test]
fn drawview_reports_unavailable_bodies_before_skipped_edges() {
    let (mut app, mut session) = sheet_app(vec![skipped_edge_body(10), unavailable_body(20)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("both-skips DRAWVIEW");

    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        [
            "drawing.view_created",
            "drawing.view_body_unavailable",
            "drawing.view_body_edges_skipped"
        ]
    );
    assert_eq!(
        outcome.diagnostics[1].message,
        unavailable_message("DRAWVIEW")
    );
    assert_eq!(outcome.diagnostics[2].message, skipped_message("DRAWVIEW"));
}

#[test]
fn drawview_clean_exact_model_keeps_the_old_single_diagnostic() {
    let (mut app, mut session) = sheet_app(vec![exact_line_body(10)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("clean DRAWVIEW");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
}

#[test]
fn drawview_standard_reports_each_skip_once_per_command_not_per_view() {
    let (mut app, mut session) = sheet_app(vec![skipped_diagonal_body(10), unavailable_body(20)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("STANDARD"),
    )
    .expect("STANDARD DRAWVIEW");

    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        [
            "drawing.view_created",
            "drawing.view_body_unavailable",
            "drawing.view_body_edges_skipped"
        ],
        "each skip is reported once for the whole command, not three times"
    );
    assert_eq!(
        outcome.diagnostics[1].message,
        unavailable_message("DRAWVIEW STANDARD")
    );
    assert_eq!(
        outcome.diagnostics[2].message,
        skipped_message("DRAWVIEW STANDARD")
    );
    assert_eq!(outcome.objects.len(), 3, "three views × one valid LINE");
    for layer in ["VIEW_TOP", "VIEW_FRONT", "VIEW_RIGHT"] {
        assert_eq!(layer_entities(drawing(&app), layer).len(), 1, "{layer}");
    }
}

fn detail_rect() -> crate::DetailViewInput {
    crate::DetailViewInput::Rect {
        min: [-5.0, -5.0],
        max: [45.0, 35.0],
        scale: None,
    }
}

fn detail_circle() -> crate::DetailViewInput {
    crate::DetailViewInput::Circle {
        center: [20.0, 15.0],
        radius: 30.0,
        scale: None,
    }
}

fn detail_poly() -> crate::DetailViewInput {
    crate::DetailViewInput::Poly {
        vertices: vec![[-5.0, -5.0], [45.0, -5.0], [45.0, 35.0], [-5.0, 35.0]],
        scale: None,
    }
}

fn detail_outcome(entities: Vec<DbEntity>, input: crate::DetailViewInput) -> CommandOutcome {
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DetailView,
        CommandPayload::DetailView(input),
    )
    .expect("DETAILVIEW")
}

#[test]
fn detailview_rect_poly_and_circle_report_an_unavailable_body_after_detail_created() {
    for (name, input) in [
        ("RECT", detail_rect()),
        ("POLY", detail_poly()),
        ("CIRCLE", detail_circle()),
    ] {
        let outcome = detail_outcome(vec![exact_line_body(10), unavailable_body(20)], input);
        assert_eq!(outcome.diagnostics.len(), 2, "{name}");
        assert_eq!(
            outcome.diagnostics[0].code, "drawing.detail_created",
            "{name}"
        );
        assert_eq!(
            outcome.diagnostics[1].code, "drawing.view_body_unavailable",
            "{name}"
        );
        assert_eq!(
            outcome.diagnostics[1].message,
            unavailable_message("DETAILVIEW"),
            "{name}"
        );
        assert!(outcome.diagnostics[1].object.is_none(), "{name}");
    }
}

#[test]
fn detailview_reports_skipped_exact_edges_with_the_detailview_prefix() {
    let outcome = detail_outcome(vec![skipped_edge_body(10)], detail_rect());
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert_eq!(
        outcome.diagnostics[1].code,
        "drawing.view_body_edges_skipped"
    );
    assert_eq!(
        outcome.diagnostics[1].message,
        skipped_message("DETAILVIEW")
    );
}

#[test]
fn detailview_orders_approx_then_unavailable_then_skipped() {
    let body = exact_body_entity(
        10,
        single_face_brep(
            vec![
                xy_circle(20.0, 15.0, 10.0),
                BrepCurve::Unsupported {
                    type_key: "INTVCURVE".into(),
                },
            ],
            None,
        ),
    );
    let outcome = detail_outcome(
        vec![body, unavailable_body(20)],
        crate::DetailViewInput::Circle {
            center: [30.0, 15.0],
            radius: 15.0,
            scale: None,
        },
    );
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        [
            "drawing.detail_created",
            "drawing.detail_approx",
            "drawing.view_body_unavailable",
            "drawing.view_body_edges_skipped"
        ]
    );
    assert_eq!(outcome.diagnostics[1].message, ONE_APPROX);
    assert_eq!(
        outcome.diagnostics[2].message,
        unavailable_message("DETAILVIEW")
    );
    assert_eq!(
        outcome.diagnostics[3].message,
        skipped_message("DETAILVIEW")
    );
}

#[test]
fn unavailable_body_only_still_refuses_as_empty_without_writing() {
    let (mut app, mut session) = sheet_app(vec![unavailable_body(10)]);
    make_sheet(&mut app, &mut session);
    let before_revision = drawing(&app).revision();
    let before_entities = drawing(&app).entities().count();
    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect_err("an Unavailable body-only model still has no drawable source");
    assert!(format!("{error}").contains("drawing.view_empty"), "{error}");
    let after = drawing(&app);
    assert_eq!(after.revision(), before_revision);
    assert_eq!(after.entities().count(), before_entities);
    assert!(!after.layers().any(|layer| layer.name.starts_with("VIEW_")));

    let error = run(
        &mut app,
        &mut session,
        CommandId::DetailView,
        CommandPayload::DetailView(detail_circle()),
    )
    .expect_err("an Unavailable body-only model still has no detail source");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    let after = drawing(&app);
    assert_eq!(after.revision(), before_revision);
    assert_eq!(after.entities().count(), before_entities);
    assert!(!after
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}
