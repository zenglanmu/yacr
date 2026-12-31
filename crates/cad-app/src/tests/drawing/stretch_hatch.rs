//! HATCH partial STRETCH contract tests (declared rule).
//!
//! A crossing window that partially encloses a hatch moves only its boundary
//! vertices inside the window (straight/`LWPOLYLINE` loops), moves a full-circle
//! loop as a whole only when its centre is inside, refuses analytic source-edge
//! boundaries other than LINE by name, and never double-moves an associative
//! hatch whose source boundary is stretched in the same command (the R56 source
//! rebuild owns that update). A full enclosure still moves the whole hatch.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch::{circle, hatch_app, run, square};
use super::stretch::{build, near, stretch, undo_depth, window};
use cad_db::DbEntity;

fn edge_line(id: u128, x0: f64, y0: f64, x1: f64, y1: f64) -> (u128, SemanticGeometry) {
    (
        id,
        SemanticGeometry::Line {
            start: p3(x0, y0, 0.0),
            end: p3(x1, y1, 0.0),
        },
    )
}

fn stored_entity(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .expect("entity exists")
}

fn stored_hatch(app: &Application, id: u128) -> HatchGeometry {
    match &stored_entity(app, id).geometry {
        SemanticGeometry::Hatch(hatch) => (**hatch).clone(),
        other => panic!("expected a hatch, got {other:?}"),
    }
}

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code.as_str() == code)
}

fn corner_window() -> [[f64; 2]; 2] {
    window(point(-1.0, -1.0), point(1.0, 1.0))
}

fn four_line_rectangle() -> Vec<(u128, SemanticGeometry)> {
    vec![
        edge_line(1, 0.0, 0.0, 10.0, 0.0),
        edge_line(2, 10.0, 0.0, 10.0, 10.0),
        edge_line(3, 10.0, 10.0, 0.0, 10.0),
        edge_line(4, 0.0, 10.0, 0.0, 0.0),
    ]
}

#[test]
fn stretch_four_line_rectangle_non_associative_hatch_moves_only_its_corner_and_undoes_in_one_step()
{
    let (mut app, mut session) = hatch_app(four_line_rectangle());
    session.set_hatch_assoc(false);
    let hatch_id = run(&mut app, &mut session, &[1, 2, 3, 4])
        .expect("HATCH over a four-LINE rectangle")
        .objects[0]
        .0;
    let before_hatch = stored_hatch(&app, hatch_id);
    let before_entity = stored_entity(&app, hatch_id);
    assert!(
        before_hatch.assoc().is_none(),
        "HPASSOC 0 records no association"
    );
    assert_eq!(
        before_hatch.loops()[0].points,
        vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]
    );
    let undo_before = undo_depth(&app);
    let revision_before = revision(&app);

    let outcome = stretch(
        &mut app,
        &mut session,
        corner_window(),
        point(0.0, 0.0),
        p3(3.0, 2.0, 0.0),
    )
    .expect("STRETCH over the hatch corner");

    // The source lines with an endpoint in the window moved; the other two did not.
    let line1 = stored_entity(&app, 1);
    let SemanticGeometry::Line { start, .. } = line1.geometry else {
        panic!("line 1");
    };
    assert!(near(start, p3(3.0, 2.0, 0.0)), "{start:?}");
    let line4 = stored_entity(&app, 4);
    let SemanticGeometry::Line { end, .. } = line4.geometry else {
        panic!("line 4");
    };
    assert!(near(end, p3(3.0, 2.0, 0.0)), "{end:?}");
    assert_eq!(
        stored_entity(&app, 2).geometry,
        edge_line(2, 10.0, 0.0, 10.0, 10.0).1,
        "line 2 does not touch the window"
    );

    // The non-associative hatch stretches its own stored loop: only the corner
    // vertex in the window moves (not the whole hatch, and not a second time).
    let after_hatch = stored_hatch(&app, hatch_id);
    assert_eq!(
        after_hatch.loops()[0].points,
        vec![[3.0, 2.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]
    );
    assert_ne!(
        after_hatch.display(),
        before_hatch.display(),
        "the derived boundary/fill display was rebuilt"
    );
    let SemanticGeometry::Polyline { points, .. } = &after_hatch.display()[0] else {
        panic!("the first display child is the boundary loop");
    };
    assert!(
        near(points[0], p3(3.0, 2.0, 0.0)),
        "the boundary display follows the moved vertex: {points:?}"
    );
    let after_entity = stored_entity(&app, hatch_id);
    assert_eq!(after_entity.id, before_entity.id, "entity id preserved");
    assert_eq!(after_entity.layer, before_entity.layer, "layer preserved");
    assert_eq!(
        after_entity.draw_order, before_entity.draw_order,
        "draw order preserved"
    );
    assert_eq!(
        after_entity.object.type_key, before_entity.object.type_key,
        "type key preserved"
    );
    assert_eq!(
        revision(&app).0,
        revision_before.0 + 1,
        "one revision / one transaction"
    );
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        3,
        "two stretched LINEs and the stretched hatch share one transaction"
    );
    assert!(
        !has_diagnostic(&outcome, "hatch.rebuilt"),
        "a non-associative hatch is not source-rebuilt"
    );
    assert!(
        !has_diagnostic(&outcome, "drawing.stretch.hatch_associated"),
        "the hatch itself stretched: {:?}",
        outcome.diagnostics
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_hatch(&app, hatch_id), before_hatch);
    let restored_line = stored_entity(&app, 1);
    let SemanticGeometry::Line { start, .. } = restored_line.geometry else {
        panic!("line 1");
    };
    assert!(
        near(start, p3(0.0, 0.0, 0.0)),
        "the line is restored: {start:?}"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, hatch_id), after_hatch);
}

#[test]
fn stretch_four_line_rectangle_associative_hatch_follows_the_source_rebuild_without_a_double_move()
{
    let (mut app, mut session) = hatch_app(four_line_rectangle());
    let hatch_id = run(&mut app, &mut session, &[1, 2, 3, 4])
        .expect("HATCH over a four-LINE rectangle")
        .objects[0]
        .0;
    let before_hatch = stored_hatch(&app, hatch_id);
    assert!(
        before_hatch.assoc().is_some(),
        "default HPASSOC 1 records the four LINE sources"
    );
    let undo_before = undo_depth(&app);

    let outcome = stretch(
        &mut app,
        &mut session,
        corner_window(),
        point(0.0, 0.0),
        p3(3.0, 2.0, 0.0),
    )
    .expect("STRETCH over the associative hatch corner");

    let after_hatch = stored_hatch(&app, hatch_id);
    assert_eq!(
        after_hatch.loops()[0].points,
        vec![[3.0, 2.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
        "the R56 source rebuild moves the corner exactly once (never 6,4)"
    );
    assert_eq!(
        after_hatch.assoc(),
        before_hatch.assoc(),
        "the association is kept"
    );
    assert_ne!(after_hatch.display(), before_hatch.display());
    assert!(
        has_diagnostic(&outcome, "hatch.rebuilt"),
        "the source-driven rebuild is reported: {:?}",
        outcome.diagnostics
    );
    assert!(
        !has_diagnostic(&outcome, "hatch.association_lost"),
        "the boundary still closes"
    );
    assert!(
        !has_diagnostic(&outcome, "drawing.stretch.hatch_associated"),
        "the source changed, so the hatch is not left intact: {:?}",
        outcome.diagnostics
    );
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert_eq!(
        outcome.changes.as_ref().expect("change set").changes.len(),
        3,
        "two stretched LINEs + the rebuilt hatch in one transaction"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_hatch(&app, hatch_id), before_hatch);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(stored_hatch(&app, hatch_id), after_hatch);
}

#[test]
fn stretch_closed_lwpolyline_boundary_hatch_moves_one_stored_vertex_and_keeps_the_others() {
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    session.set_hatch_assoc(false);
    let hatch_id = run(&mut app, &mut session, &[1])
        .expect("HATCH over a closed LWPOLYLINE")
        .objects[0]
        .0;
    let before_hatch = stored_hatch(&app, hatch_id);
    let undo_before = undo_depth(&app);

    stretch(
        &mut app,
        &mut session,
        corner_window(),
        point(0.0, 0.0),
        p3(3.0, 2.0, 0.0),
    )
    .expect("STRETCH over the closed LWPOLYLINE corner");

    let after_hatch = stored_hatch(&app, hatch_id);
    assert_eq!(
        after_hatch.loops()[0].points,
        vec![[3.0, 2.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
        "only the in-window polyline-boundary vertex moved"
    );
    assert_eq!(
        after_hatch.loops()[0].bulges,
        before_hatch.loops()[0].bulges,
        "bulges are preserved verbatim"
    );
    assert_ne!(after_hatch.display(), before_hatch.display());
    let boundary = stored_entity(&app, 1);
    let SemanticGeometry::Polyline { points, .. } = boundary.geometry else {
        panic!("the boundary polyline");
    };
    assert!(
        near(points[0], p3(3.0, 2.0, 0.0)),
        "the source closed polyline moved the same vertex: {points:?}"
    );
    assert_eq!(undo_depth(&app), undo_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_hatch(&app, hatch_id), before_hatch);
}

#[test]
fn stretch_full_circle_hatch_moves_as_a_whole_only_when_its_centre_is_inside() {
    // (a) Centre outside a window that crosses the circle edge: nothing moves.
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session.set_hatch_assoc(false);
    let hatch_id = run(&mut app, &mut session, &[1])
        .expect("HATCH over a CIRCLE")
        .objects[0]
        .0;
    let before_hatch = stored_hatch(&app, hatch_id);
    let before_circle = stored_entity(&app, 1).geometry;
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(3.5, -1.0), point(6.0, 1.0)),
        point(0.0, 0.0),
        p3(7.0, -2.0, 0.0),
    )
    .expect("STRETCH across the circle edge");
    assert!(
        outcome.changes.is_none(),
        "the centre is outside: neither the circle nor the hatch moves"
    );
    assert_eq!(stored_entity(&app, 1).geometry, before_circle);
    assert_eq!(stored_hatch(&app, hatch_id), before_hatch);
    assert!(
        has_diagnostic(&outcome, "drawing.stretch.hatch_circle_center_outside"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(
        has_diagnostic(&outcome, "drawing.stretch.circle_center_outside"),
        "the CIRCLE entity follows its own centre rule: {:?}",
        outcome.diagnostics
    );

    // (b) Centre inside a window that does not enclose the circle: the full
    // circle boundary moves as a whole (all four arc vertices translate together).
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session.set_hatch_assoc(false);
    let hatch_id = run(&mut app, &mut session, &[1])
        .expect("HATCH over a CIRCLE")
        .objects[0]
        .0;
    let before_hatch = stored_hatch(&app, hatch_id);
    let undo_before = undo_depth(&app);
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -1.0), point(6.0, 1.0)),
        point(0.0, 0.0),
        p3(7.0, -2.0, 0.0),
    )
    .expect("STRETCH with the circle centre inside");
    let after_hatch = stored_hatch(&app, hatch_id);
    assert_eq!(
        after_hatch.loops()[0].points.len(),
        before_hatch.loops()[0].points.len(),
        "the full-circle boundary keeps its arc vertex count"
    );
    for (before, after) in before_hatch.loops()[0]
        .points
        .iter()
        .zip(&after_hatch.loops()[0].points)
    {
        assert!(
            near(
                p3(after[0], after[1], 0.0),
                p3(before[0] + 7.0, before[1] - 2.0, 0.0)
            ),
            "the whole circle boundary translates: {before:?} -> {after:?}"
        );
    }
    assert_eq!(
        after_hatch.loops()[0].bulges,
        before_hatch.loops()[0].bulges,
        "the quarter-arc bulges are preserved"
    );
    let circle_entity = stored_entity(&app, 1);
    let SemanticGeometry::Circle { center, radius, .. } = circle_entity.geometry else {
        panic!("the circle");
    };
    assert!(
        near(center, p3(7.0, -2.0, 0.0)) && (radius - 5.0).abs() < 1e-12,
        "the CIRCLE entity also moved whole: {center:?} r={radius}"
    );
    assert!(outcome.changes.is_some());
    assert_eq!(undo_depth(&app), undo_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(stored_hatch(&app, hatch_id), before_hatch);
}

fn hatch_with_source_edges(edges: Vec<BoundaryEdge>) -> SemanticGeometry {
    let mut loop_ = HatchLoop::new(
        vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
        vec![0.0; 4],
        HatchLoopFlags::default(),
    );
    loop_.source_edges = Some(edges);
    let hatch = HatchGeometry::new(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::UserDefined,
    )
    .expect("valid hatch");
    SemanticGeometry::Hatch(Box::new(hatch))
}

#[test]
fn stretch_hatch_with_non_line_analytic_source_edges_is_refused_by_name() {
    let spline = BoundaryEdge::Spline {
        degree: 3,
        rational: false,
        periodic: false,
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        control_points: vec![
            [0.0, 0.0, 1.0],
            [1.0, 2.0, 1.0],
            [3.0, 2.0, 1.0],
            [4.0, 0.0, 1.0],
        ],
        fit_points: Vec::new(),
        start_tangent: [1.0, 0.0],
        end_tangent: [1.0, 0.0],
    };
    let elliptic = BoundaryEdge::EllipticArc {
        center: [2.0, 2.0],
        major_axis: [2.0, 0.0],
        ratio: 0.5,
        start_angle: 0.0,
        end_angle: std::f64::consts::TAU,
        ccw: true,
    };
    for (label, edge) in [("spline", spline), ("elliptic", elliptic)] {
        let geometry = hatch_with_source_edges(vec![edge]);
        let (mut app, mut session) = build(vec![ent(1, geometry.clone(), 0)], Vec::new());
        let outcome = stretch(
            &mut app,
            &mut session,
            window(point(3.0, 3.0), point(6.0, 6.0)),
            point(0.0, 0.0),
            p3(10.0, 10.0, 0.0),
        )
        .expect("an unsupported analytic boundary is a named refusal, not a command failure");
        assert!(
            outcome.changes.is_none(),
            "{label}: nothing is written for an unsupported boundary"
        );
        assert_eq!(
            super::stretch::geometry_of(&app, 1),
            geometry,
            "{label}: the hatch is bit-identically unchanged"
        );
        assert_eq!(
            outcome
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code == "drawing.stretch.hatch_unsupported")
                .count(),
            1,
            "{label}: exactly one named diagnostic: {:?}",
            outcome.diagnostics
        );
    }
}

#[test]
fn stretch_hatch_whose_moved_boundary_no_longer_validates_is_refused_by_name() {
    let loop_ = HatchLoop::new(
        vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
        vec![0.0; 4],
        HatchLoopFlags::default(),
    );
    let hatch = HatchGeometry::new(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::UserDefined,
    )
    .expect("valid hatch");
    let geometry = SemanticGeometry::Hatch(Box::new(hatch));
    let (mut app, mut session) = build(vec![ent(1, geometry.clone(), 0)], Vec::new());
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(3.0, 3.0), point(6.0, 6.0)),
        point(0.0, 0.0),
        p3(0.0, -14.0, 0.0),
    )
    .expect("an invalid rebuilt boundary is a named refusal, not a command failure");
    assert!(outcome.changes.is_none(), "nothing is written");
    assert_eq!(super::stretch::geometry_of(&app, 1), geometry);
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "drawing.stretch.hatch_rebuild_failed")
            .count(),
        1,
        "{:?}",
        outcome.diagnostics
    );
}

#[test]
fn stretch_associative_hatch_with_unchanged_source_is_left_intact_with_a_named_reason() {
    // The window crosses the bottom edge of the square (no vertex inside): the
    // source polyline cannot move a vertex, so the associative hatch follows the
    // unchanged source and is left intact with `hatch_associated`.
    let (mut app, mut session) = hatch_app(vec![square(1, 0.0, 10.0, 0.0)]);
    let hatch_id = run(&mut app, &mut session, &[1])
        .expect("HATCH over a closed LWPOLYLINE")
        .objects[0]
        .0;
    let before_hatch = stored_hatch(&app, hatch_id);
    let before_entity = stored_entity(&app, 1);
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(4.0, -1.0), point(6.0, 1.0)),
        point(0.0, 0.0),
        p3(0.0, 5.0, 0.0),
    )
    .expect("STRETCH crossing a boundary edge with no vertex inside");
    assert!(outcome.changes.is_none(), "nothing changed");
    assert_eq!(stored_entity(&app, 1), before_entity);
    assert_eq!(stored_hatch(&app, hatch_id), before_hatch);
    assert!(
        has_diagnostic(&outcome, "drawing.stretch.hatch_associated"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(
        !has_diagnostic(&outcome, "hatch.rebuilt"),
        "no source boundary changed, so no rebuild is reported"
    );
    assert!(
        has_diagnostic(&outcome, "drawing.stretch.no_vertex"),
        "the source polyline reports its own no-vertex reason: {:?}",
        outcome.diagnostics
    );
}
