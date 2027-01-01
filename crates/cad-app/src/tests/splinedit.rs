//! `SPLINEDIT` typed NURBS-edit contracts (Round 58; `ELEVATE` in Round 59).
//!
//! `SPLINEDIT` replaces its Wave 4 named refusal (`splinedit.unsupported: this
//! build has no NURBS edit surface`) with a bounded typed command over the one
//! selected model-space `SPLINE`. These tests exercise the real command path:
//! `MOVE`/`ADD`/`DELETE`/`CLOSE`/`OPEN`/`REVERSE`/`WEIGHT` produce valid NURBS
//! (knot count `n + degree + 1`, non-decreasing knots, one weight per control
//! point), keep the entity row (id/layer/space/draw order), write one
//! transaction / one undo step with a symmetric redo, and every refusal and
//! no-op writes nothing. `ELEVATE` is the exact degree elevation of
//! [`elevate`]: its contracts (degree/knot/weight/closed/curve, bounds and
//! refusals) live in `tests::splinedit::elevate`. `FIT` stays a named refusal.

use std::sync::Arc;

use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, InstancePath, LayerId, LayoutId, ObjectId, Point3, Revision,
    SelectionRef, SemanticGeometry, SpaceId,
};
use cad_geometry::NurbsCurve;

use crate::{ExtendedCommandId, SplineEditCommand};

use super::*;

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn spline_entity(
    id: u128,
    layer: LayerId,
    space: SpaceId,
    draw_order: i64,
    degree: u32,
    knots: Vec<f64>,
    control_points: Vec<Point3>,
    weights: Vec<f64>,
    closed: bool,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbSpline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        },
        draw_order,
    }
}

fn line_entity(id: u128, layer: LayerId, space: SpaceId, draw_order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0),
            end: p(10.0, 0.0),
        },
        draw_order,
    }
}

/// A model-space open cubic SPLINE (entity 50), a paper-space one (51), a
/// non-uniform rational open one for REVERSE (54), a 4-point cubic for the
/// DELETE minimum (55), a shorthand (empty knots/weights) quadratic (56) and a
/// model-space LINE (60).
fn spline_fixture() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Layout1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_entity(spline_entity(
        50,
        LayerId(3),
        SpaceId::Model,
        7,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        vec![
            p(0.0, 0.0),
            p(1.0, 3.0),
            p(3.0, 3.0),
            p(5.0, 1.0),
            p(6.0, 0.0),
        ],
        Vec::new(),
        false,
    ))
    .unwrap();
    b.insert_entity(spline_entity(
        51,
        LayerId(0),
        SpaceId::Paper(LayoutId(1)),
        0,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        vec![
            p(0.0, 0.0),
            p(1.0, 1.0),
            p(2.0, 1.0),
            p(3.0, 0.0),
            p(4.0, 0.0),
        ],
        Vec::new(),
        false,
    ))
    .unwrap();
    b.insert_entity(spline_entity(
        54,
        LayerId(0),
        SpaceId::Model,
        2,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 0.25, 1.0, 1.0, 1.0, 1.0],
        vec![
            p(0.0, 0.0),
            p(1.0, 2.0),
            p(2.0, -1.0),
            p(4.0, 3.0),
            p(5.0, 0.0),
        ],
        vec![1.0, 2.0, 1.0, 1.0, 1.0],
        false,
    ))
    .unwrap();
    b.insert_entity(spline_entity(
        55,
        LayerId(0),
        SpaceId::Model,
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![p(0.0, 0.0), p(1.0, 3.0), p(3.0, 3.0), p(4.0, 0.0)],
        Vec::new(),
        false,
    ))
    .unwrap();
    b.insert_entity(spline_entity(
        56,
        LayerId(0),
        SpaceId::Model,
        4,
        2,
        Vec::new(),
        vec![p(0.0, 0.0), p(1.0, 2.0), p(3.0, 2.0), p(4.0, 0.0)],
        Vec::new(),
        false,
    ))
    .unwrap();
    b.insert_entity(line_entity(60, LayerId(0), SpaceId::Model, 1))
        .unwrap();
    b.finish().unwrap()
}

fn app_with_spline_fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(spline_fixture());
    (app, session)
}

fn model_ref(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select_one(session: &mut SessionState, entity: u128) {
    session.selection.replace(vec![model_ref(entity)]);
}

fn splinedit_payload(option: SplineEditCommand) -> CommandPayload {
    CommandPayload::SplineEdit(option)
}

fn splinedit_command(option: SplineEditCommand) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::SplineEdit),
        splinedit_payload(option),
    )
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn entity_of(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("entity exists")
        .clone()
}

type StoredSpline = (u32, Vec<f64>, Vec<Point3>, Vec<f64>, bool);

fn spline_of(app: &Application, id: u128) -> StoredSpline {
    match entity_of(app, id).geometry {
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } => (degree, knots, control_points, weights, closed),
        other => panic!("entity {id} is not a SPLINE: {other:?}"),
    }
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    option: SplineEditCommand,
) -> CommandOutcome {
    app.execute(session, splinedit_command(option))
        .expect("the SPLINEDIT option succeeds")
}

fn assert_close(actual: Point3, expected: Point3, tolerance: f64, label: &str) {
    let error = (actual.x - expected.x)
        .abs()
        .max((actual.y - expected.y).abs())
        .max((actual.z - expected.z).abs());
    assert!(
        error <= tolerance,
        "{label}: expected {expected:?}, got {actual:?} (max component error {error:e})"
    );
}

fn materialized_knots(knots: &[f64], n: usize, p: usize) -> Vec<f64> {
    if knots.is_empty() {
        cad_geometry::clamped_uniform_knots(n, p)
    } else {
        knots.to_vec()
    }
}

fn materialized_weights(weights: &[f64], n: usize) -> Vec<f64> {
    if weights.is_empty() {
        vec![1.0; n]
    } else {
        weights.to_vec()
    }
}

fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    expected: &str,
) {
    let before_revision = revision(app);
    let before_drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let before_undo = app.can_undo(&DocumentId(1));
    let error = app
        .execute(
            session,
            command(CommandId::Extended(ExtendedCommandId::SplineEdit), payload),
        )
        .expect_err("the request is refused");
    let text = format!("{error:?}");
    assert!(text.contains(expected), "expected {expected} in: {text}");
    assert_eq!(
        revision(app),
        before_revision,
        "a refusal bumps no revision"
    );
    assert_eq!(
        app.can_undo(&DocumentId(1)),
        before_undo,
        "a refusal records no history"
    );
    assert!(
        Arc::ptr_eq(
            &before_drawing,
            &app.workspace.documents[&DocumentId(1)].drawing
        ),
        "a refusal leaves the drawing Arc untouched"
    );
}

// ---------------------------------------------------------------------------
// MOVE
// ---------------------------------------------------------------------------

#[test]
fn splinedit_move_updates_one_control_point_with_one_transaction_undo_and_redo() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 50);
    let original = spline_of(&app, 50);
    let before = entity_of(&app, 50);
    let other_spline = entity_of(&app, 54);
    let other_line = entity_of(&app, 60);
    let entity_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let before_revision = revision(&app);

    let outcome = run(
        &mut app,
        &mut session,
        SplineEditCommand::Move {
            index: 2,
            point: p(4.0, 2.5),
        },
    );
    assert_eq!(outcome.objects, vec![ObjectId(50)]);
    assert!(outcome.changes.is_some(), "a MOVE reports its ChangeSet");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|d| d.code == "splinedit.applied")
            .count(),
        1
    );
    let edited = spline_of(&app, 50);
    assert_eq!(edited.0, 3, "degree unchanged");
    assert_eq!(
        edited.1,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        "knots unchanged"
    );
    assert!(edited.3.is_empty(), "empty weights stay empty");
    assert!(!edited.4, "closed flag unchanged");
    assert_eq!(
        edited.2,
        vec![
            p(0.0, 0.0),
            p(1.0, 3.0),
            p(4.0, 2.5),
            p(5.0, 1.0),
            p(6.0, 0.0)
        ]
    );

    let after = entity_of(&app, 50);
    assert_eq!(after.id, before.id, "entity id preserved");
    assert_eq!(after.layer, before.layer, "layer preserved");
    assert_eq!(after.space, before.space, "space preserved");
    assert_eq!(after.draw_order, before.draw_order, "draw order preserved");
    assert_eq!(after.object.type_key, "AcDbSpline");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        entity_count,
        "no entity added or removed"
    );
    assert_eq!(entity_of(&app, 54), other_spline, "other SPLINE untouched");
    assert_eq!(entity_of(&app, 60), other_line, "LINE untouched");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one transaction / one revision"
    );

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(spline_of(&app, 50), original, "undo restores the frame");
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert_eq!(spline_of(&app, 50), edited, "redo is symmetric");
}

// ---------------------------------------------------------------------------
// ADD
// ---------------------------------------------------------------------------

#[test]
fn splinedit_add_without_coordinates_inserts_a_control_point_and_keeps_the_curve_exact() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 50);
    let (degree, old_knots, old_points, old_weights, _old_closed) = spline_of(&app, 50);
    let old_curve = NurbsCurve::new(
        degree as usize,
        old_points.clone(),
        old_knots.clone(),
        materialized_weights(&old_weights, old_points.len()),
    )
    .expect("the source is a valid NURBS");
    let before_revision = revision(&app);

    let outcome = run(
        &mut app,
        &mut session,
        SplineEditCommand::Add {
            index: 1,
            point: None,
        },
    );
    assert_eq!(outcome.objects, vec![ObjectId(50)]);
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));

    let (degree, knots, points, weights, closed) = spline_of(&app, 50);
    assert_eq!(degree, 3);
    assert_eq!(
        knots,
        vec![0.0, 0.0, 0.0, 0.0, 0.25, 0.5, 1.0, 1.0, 1.0, 1.0],
        "one knot inserted at the 0.25 midpoint of span [0, 0.5]"
    );
    assert_eq!(knots.len(), points.len() + degree as usize + 1);
    assert!(weights.is_empty(), "all-ones shorthand stays shorthand");
    assert!(!closed);
    // Boehm insertion at t = 0.25, degree 3: the new point at index 1 and the
    // two following points are the homogeneous combinations of the old frame.
    let expected = vec![
        p(0.0, 0.0),
        p(0.5, 1.5),
        p(1.5, 3.0),
        p(3.5, 2.5),
        p(5.0, 1.0),
        p(6.0, 0.0),
    ];
    for (index, (actual, wanted)) in points.iter().zip(&expected).enumerate() {
        assert_close(*actual, *wanted, 1e-12, &format!("inserted point {index}"));
    }

    let new_curve = NurbsCurve::new(
        degree as usize,
        points,
        knots,
        materialized_weights(&weights, expected.len()),
    )
    .expect("the inserted spline is a valid NURBS");
    for step in 0..=40 {
        let parameter = step as f64 / 40.0;
        assert_close(
            new_curve.evaluate(parameter),
            old_curve.evaluate(parameter),
            1e-12,
            &format!("curve at t = {parameter}"),
        );
    }
}

#[test]
fn splinedit_add_with_coordinates_places_the_inserted_control_point() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 50);
    let before_revision = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        SplineEditCommand::Add {
            index: 1,
            point: Some(p(2.0, 4.0)),
        },
    );
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let (degree, knots, points, weights, closed) = spline_of(&app, 50);
    assert_eq!(degree, 3);
    assert_eq!(
        knots,
        vec![0.0, 0.0, 0.0, 0.0, 0.25, 0.5, 1.0, 1.0, 1.0, 1.0]
    );
    assert_eq!(points.len(), 6);
    assert_eq!(
        points[1],
        p(2.0, 4.0),
        "the inserted point is the typed one"
    );
    assert_eq!(points[0], p(0.0, 0.0));
    assert_eq!(points[5], p(6.0, 0.0));
    assert!(weights.is_empty());
    assert!(!closed);
    assert_eq!(knots.len(), points.len() + degree as usize + 1);
}

// ---------------------------------------------------------------------------
// DELETE
// ---------------------------------------------------------------------------

#[test]
fn splinedit_delete_removes_the_control_point_and_its_paired_knot() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 50);
    let before_revision = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        SplineEditCommand::Delete { index: 2 },
    );
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let (degree, knots, points, weights, closed) = spline_of(&app, 50);
    assert_eq!(degree, 3);
    assert_eq!(
        knots,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
        "knot 2 + degree + 1 = 6 (value 1.0) is the paired knot"
    );
    assert_eq!(
        points,
        vec![p(0.0, 0.0), p(1.0, 3.0), p(5.0, 1.0), p(6.0, 0.0)]
    );
    assert!(weights.is_empty());
    assert!(!closed);
    assert_eq!(knots.len(), points.len() + degree as usize + 1);
    let entity = entity_of(&app, 50);
    assert_eq!(entity.layer, LayerId(3));
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.draw_order, 7);
}

// ---------------------------------------------------------------------------
// CLOSE / OPEN
// ---------------------------------------------------------------------------

#[test]
fn splinedit_close_coincides_the_end_points_and_open_trims_the_closing_span() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 50);
    let before = entity_of(&app, 50);
    let before_revision = revision(&app);

    let closed_outcome = run(&mut app, &mut session, SplineEditCommand::Close);
    assert!(closed_outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let closed = spline_of(&app, 50);
    assert_eq!(closed.0, 3);
    assert_eq!(
        closed.1,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        "CLOSE keeps the knot vector"
    );
    assert!(closed.3.is_empty());
    assert!(closed.4, "the closed flag is set");
    assert_eq!(
        closed.2,
        vec![
            p(0.0, 0.0),
            p(1.0, 3.0),
            p(3.0, 3.0),
            p(5.0, 1.0),
            p(0.0, 0.0)
        ],
        "the last control point is moved onto the first"
    );
    let after_close = entity_of(&app, 50);
    assert_eq!(after_close.id, before.id);
    assert_eq!(after_close.layer, before.layer);
    assert_eq!(after_close.space, before.space);
    assert_eq!(after_close.draw_order, before.draw_order);

    let closed_curve = NurbsCurve::new(
        3,
        closed.2.clone(),
        closed.1.clone(),
        materialized_weights(&closed.3, closed.2.len()),
    )
    .expect("the closed spline is a valid NURBS");

    let open_outcome = run(&mut app, &mut session, SplineEditCommand::Open);
    assert!(open_outcome.changes.is_some());
    let opened = spline_of(&app, 50);
    assert_eq!(opened.0, 3);
    assert_eq!(
        opened.1,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
        "OPEN drops the last knot"
    );
    assert_eq!(
        opened.2,
        vec![p(0.0, 0.0), p(1.0, 3.0), p(3.0, 3.0), p(5.0, 1.0)],
        "OPEN drops the repeated-start control point"
    );
    assert!(opened.3.is_empty());
    assert!(!opened.4, "the closed flag is cleared");
    assert_eq!(opened.1.len(), opened.2.len() + opened.0 as usize + 1);

    // The opened curve is exactly the closed curve on the kept parameter domain
    // [0, 0.5]: the trimmed closing span is gone, the kept spans are the source.
    let open_curve = NurbsCurve::new(
        3,
        opened.2.clone(),
        opened.1.clone(),
        materialized_weights(&opened.3, opened.2.len()),
    )
    .expect("the opened spline is a valid NURBS");
    for step in 0..=20 {
        let parameter = 0.5 * step as f64 / 20.0;
        assert_close(
            open_curve.evaluate(parameter),
            closed_curve.evaluate(parameter),
            1e-12,
            &format!("kept span at t = {parameter}"),
        );
    }
}

// ---------------------------------------------------------------------------
// REVERSE
// ---------------------------------------------------------------------------

#[test]
fn splinedit_reverse_keeps_the_same_curve_in_the_opposite_direction() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 54);
    let (degree, old_knots, old_points, old_weights, _) = spline_of(&app, 54);
    let old_curve = NurbsCurve::new(
        degree as usize,
        old_points.clone(),
        old_knots.clone(),
        old_weights.clone(),
    )
    .expect("the source is a valid rational NURBS");
    let before = entity_of(&app, 54);
    let before_revision = revision(&app);

    let outcome = run(&mut app, &mut session, SplineEditCommand::Reverse);
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let (degree, knots, points, weights, closed) = spline_of(&app, 54);
    assert_eq!(degree, 3);
    assert_eq!(
        knots,
        vec![0.0, 0.0, 0.0, 0.0, 0.75, 1.0, 1.0, 1.0, 1.0],
        "k' = k_min + k_max - k reversed: the 0.25 interior knot mirrors to 0.75"
    );
    assert_eq!(
        points,
        vec![
            p(5.0, 0.0),
            p(4.0, 3.0),
            p(2.0, -1.0),
            p(1.0, 2.0),
            p(0.0, 0.0)
        ]
    );
    assert_eq!(weights, vec![1.0, 1.0, 1.0, 2.0, 1.0], "weights reversed");
    assert!(!closed);
    let after = entity_of(&app, 54);
    assert_eq!(after.id, before.id);
    assert_eq!(after.layer, before.layer);
    assert_eq!(after.space, before.space);
    assert_eq!(after.draw_order, before.draw_order);
    assert_eq!(knots.len(), points.len() + degree as usize + 1);

    let new_curve = NurbsCurve::new(degree as usize, points, knots, weights)
        .expect("the reversed spline is a valid NURBS");
    for step in 0..=40 {
        let parameter = step as f64 / 40.0;
        assert_close(
            new_curve.evaluate(parameter),
            old_curve.evaluate(1.0 - parameter),
            1e-12,
            &format!("reversed direction at t = {parameter}"),
        );
    }

    // Reversing again restores the stored frame exactly.
    let _ = run(&mut app, &mut session, SplineEditCommand::Reverse);
    let (_, knots, points, weights, closed) = spline_of(&app, 54);
    assert_eq!(knots, old_knots);
    assert_eq!(points, old_points);
    assert_eq!(weights, old_weights);
    assert!(!closed);
}

// ---------------------------------------------------------------------------
// WEIGHT
// ---------------------------------------------------------------------------

#[test]
fn splinedit_weight_writes_a_positive_weight_and_the_same_weight_is_a_named_noop() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 50);
    let before_revision = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        SplineEditCommand::Weight {
            index: 2,
            weight: 2.5,
        },
    );
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let (degree, knots, points, weights, closed) = spline_of(&app, 50);
    assert_eq!(degree, 3);
    assert_eq!(
        knots,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        "WEIGHT keeps the knot vector"
    );
    assert_eq!(
        points,
        vec![
            p(0.0, 0.0),
            p(1.0, 3.0),
            p(3.0, 3.0),
            p(5.0, 1.0),
            p(6.0, 0.0)
        ]
    );
    assert_eq!(
        weights,
        vec![1.0, 1.0, 2.5, 1.0, 1.0],
        "the all-ones shorthand becomes explicit"
    );
    assert!(!closed);

    // Setting the same weight again is a named no-op: no transaction, no
    // revision bump and no extra undo step.
    let noop_revision = revision(&app);
    let noop = run(
        &mut app,
        &mut session,
        SplineEditCommand::Weight {
            index: 2,
            weight: 2.5,
        },
    );
    assert!(noop.changes.is_none());
    assert_eq!(
        noop.diagnostics
            .iter()
            .filter(|d| d.code == "splinedit.unchanged")
            .count(),
        1
    );
    assert_eq!(revision(&app), noop_revision);
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let (_, _, _, weights, _) = spline_of(&app, 50);
    assert!(weights.is_empty(), "undo returns to the stored shorthand");
}

// ---------------------------------------------------------------------------
// Empty-vector shorthands
// ---------------------------------------------------------------------------

#[test]
fn splinedit_keeps_empty_knot_and_weight_shorthands_until_an_option_needs_them() {
    // MOVE and REVERSE keep both shorthands verbatim.
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 56);
    let _ = run(
        &mut app,
        &mut session,
        SplineEditCommand::Move {
            index: 1,
            point: p(2.0, 3.0),
        },
    );
    let (degree, knots, points, weights, closed) = spline_of(&app, 56);
    assert_eq!(degree, 2);
    assert!(knots.is_empty(), "MOVE keeps empty knots");
    assert!(weights.is_empty(), "MOVE keeps empty weights");
    assert!(!closed);
    assert_eq!(
        points,
        vec![p(0.0, 0.0), p(2.0, 3.0), p(3.0, 2.0), p(4.0, 0.0)]
    );
    let _ = run(&mut app, &mut session, SplineEditCommand::Reverse);
    let (_, knots, points, weights, _) = spline_of(&app, 56);
    assert!(knots.is_empty(), "REVERSE keeps empty knots");
    assert!(weights.is_empty(), "REVERSE keeps empty weights");
    assert_eq!(
        points,
        vec![p(4.0, 0.0), p(3.0, 2.0), p(2.0, 3.0), p(0.0, 0.0)]
    );

    // ADD materialises the clamped-uniform shorthand (the same curve the
    // tessellator already reads) and inserts its midpoint knot.
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 56);
    let materialized = cad_geometry::clamped_uniform_knots(4, 2);
    assert_eq!(materialized, vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0]);
    let old_curve = NurbsCurve::new(
        2,
        vec![p(0.0, 0.0), p(1.0, 2.0), p(3.0, 2.0), p(4.0, 0.0)],
        materialized,
        vec![1.0; 4],
    )
    .expect("the shorthand curve is valid");
    let _ = run(
        &mut app,
        &mut session,
        SplineEditCommand::Add {
            index: 1,
            point: None,
        },
    );
    let (degree, knots, points, weights, closed) = spline_of(&app, 56);
    assert_eq!(degree, 2);
    assert_eq!(
        knots,
        vec![0.0, 0.0, 0.0, 0.25, 0.5, 1.0, 1.0, 1.0],
        "the clamped-uniform knots gain the span [0, 0.5] midpoint"
    );
    assert!(weights.is_empty(), "all-ones stays the empty shorthand");
    assert!(!closed);
    assert_eq!(
        points,
        vec![
            p(0.0, 0.0),
            p(0.5, 1.0),
            p(1.5, 2.0),
            p(3.0, 2.0),
            p(4.0, 0.0)
        ]
    );
    assert_eq!(knots.len(), points.len() + degree as usize + 1);
    let new_curve = NurbsCurve::new(2, points, knots, vec![1.0; 5])
        .expect("the inserted shorthand curve is valid");
    for step in 0..=40 {
        let parameter = step as f64 / 40.0;
        assert_close(
            new_curve.evaluate(parameter),
            old_curve.evaluate(parameter),
            1e-12,
            &format!("shorthand curve at t = {parameter}"),
        );
    }
}

mod elevate;
mod refusals;
