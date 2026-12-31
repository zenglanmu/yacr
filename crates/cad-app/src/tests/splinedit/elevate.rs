//! `SPLINEDIT ELEVATE` contracts (Round 59): exact NURBS degree elevation of
//! the single selected model-space SPLINE.
//!
//! The elevated frame must be the same curve at the higher degree: the degree
//! rises to the target (or by one when bare), the knot vector stays clamped,
//! every internal knot multiplicity grows by the elevation count (continuity is
//! unchanged; a full break keeps its break), the control-point count is
//! `n + t * (distinct_knots - 1)`, the weights stay paired and positive, and
//! the curve re-evaluates point for point within the 1e-9 evaluation tolerance
//! used by the `cad-app` NURBS tests. Every successful elevation is one
//! transaction / one undo step preserving id/layer/space/draw order/type key;
//! every refusal and the already-maximal case write nothing.

use super::*;

/// The worst per-component distance between the two curves over 101 samples of
/// the shared parameter domain. `NurbsCurve::new` validates both frames, so a
/// malformed elevated knot/weight pairing fails here too.
fn sampled_error(source: &StoredSpline, elevated: &StoredSpline) -> f64 {
    let (degree, knots, points, weights, _) = source;
    let old = NurbsCurve::new(
        *degree as usize,
        points.clone(),
        materialized_knots(knots, points.len(), *degree as usize),
        materialized_weights(weights, points.len()),
    )
    .expect("the source is a valid NURBS");
    let (new_degree, new_knots, new_points, new_weights, _) = elevated;
    let new = NurbsCurve::new(
        *new_degree as usize,
        new_points.clone(),
        new_knots.clone(),
        materialized_weights(new_weights, new_points.len()),
    )
    .expect("the elevated frame is a valid NURBS");
    let (low, high) = old.domain();
    assert_eq!(
        new.domain(),
        (low, high),
        "the elevated curve keeps the source parameter domain"
    );
    let mut worst = 0.0f64;
    for step in 0..=100 {
        let parameter = low + (high - low) * step as f64 / 100.0;
        let before = old.evaluate(parameter);
        let after = new.evaluate(parameter);
        let error = (before.x - after.x)
            .abs()
            .max((before.y - after.y).abs())
            .max((before.z - after.z).abs());
        worst = worst.max(error);
    }
    worst
}

/// A stored frame is structurally valid: `n + degree + 1` finite
/// non-decreasing knots, one finite positive weight per control point when the
/// weights are explicit.
fn assert_valid_frame(frame: &StoredSpline, label: &str) {
    let (degree, knots, points, weights, _) = frame;
    assert!(
        !knots.is_empty(),
        "{label}: ELEVATE always writes an explicit knot vector"
    );
    assert_eq!(
        knots.len(),
        points.len() + *degree as usize + 1,
        "{label}: knot count must be n + degree + 1"
    );
    assert!(
        knots.windows(2).all(|pair| pair[0] <= pair[1]),
        "{label}: knots must be non-decreasing"
    );
    assert!(
        knots.iter().all(|knot| knot.is_finite()),
        "{label}: knots must be finite"
    );
    assert!(
        points
            .iter()
            .all(|point| point.x.is_finite() && point.y.is_finite() && point.z.is_finite()),
        "{label}: control points must be finite"
    );
    if !weights.is_empty() {
        assert_eq!(
            weights.len(),
            points.len(),
            "{label}: one weight per control point"
        );
        assert!(
            weights
                .iter()
                .all(|weight| weight.is_finite() && *weight > 0.0),
            "{label}: weights must be finite and positive"
        );
    }
}

/// The model-space fixture entities that exercise the elevation edge cases:
///
/// * 70 — degree-2 rational spline with a full break (internal knot 0.5 at
///   multiplicity 3, two disjoint quadratic pieces, non-zero z);
/// * 71 — degree-2 rational spline with mixed internal multiplicities (1, 3, 2)
///   and non-zero z;
/// * 72 — degree-2 spline with a non-clamped knot vector;
/// * 73 — degree-8 clamped spline at the build's degree cap;
/// * 74 — degree-1 spline with 1024 control points (the elevated frame would
///   exceed the control-point budget);
/// * 75 — degree-2 spline whose internal knot repeats 4 times (> degree + 1);
/// * 76 — degree-2 spline whose stored weight list has the wrong length.
/// * 77 — paper-space spline (selection-space refusal);
/// * 78 — model-space LINE (not-a-spline refusal).
fn elevation_fixture() -> cad_db::DrawingDatabase {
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

    let break_points = vec![
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 0.5,
        },
        Point3 {
            x: 2.0,
            y: -1.0,
            z: 1.0,
        },
        Point3 {
            x: 3.0,
            y: 2.0,
            z: -0.5,
        },
        Point3 {
            x: 4.0,
            y: -1.0,
            z: 0.25,
        },
        Point3 {
            x: 5.0,
            y: 0.0,
            z: 0.0,
        },
    ];
    b.insert_entity(spline_entity(
        70,
        LayerId(3),
        SpaceId::Model,
        1,
        2,
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 1.0, 1.0, 1.0],
        break_points,
        vec![1.0, 2.0, 0.5, 1.5, 1.0, 3.0],
        false,
    ))
    .unwrap();

    let mixed_points: Vec<Point3> = (0..9)
        .map(|index| Point3 {
            x: index as f64,
            y: (index % 3) as f64 - 1.0,
            z: 0.1 * index as f64,
        })
        .collect();
    b.insert_entity(spline_entity(
        71,
        LayerId(0),
        SpaceId::Model,
        2,
        2,
        vec![0.0, 0.0, 0.0, 0.2, 0.5, 0.5, 0.5, 0.8, 0.8, 1.0, 1.0, 1.0],
        mixed_points,
        vec![1.0, 2.0, 0.5, 1.5, 1.0, 3.0, 0.75, 1.25, 2.5],
        false,
    ))
    .unwrap();

    b.insert_entity(spline_entity(
        72,
        LayerId(0),
        SpaceId::Model,
        3,
        2,
        vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0],
        vec![
            p(0.0, 0.0),
            p(1.0, 1.0),
            p(2.0, 0.0),
            p(3.0, 1.0),
            p(4.0, 0.0),
        ],
        Vec::new(),
        false,
    ))
    .unwrap();

    let degree_eight_points: Vec<Point3> = (0..9)
        .map(|index| p(index as f64, (index % 2) as f64))
        .collect();
    b.insert_entity(spline_entity(
        73,
        LayerId(0),
        SpaceId::Model,
        4,
        8,
        {
            let mut knots = vec![0.0; 9];
            knots.extend(std::iter::repeat_n(1.0, 9));
            knots
        },
        degree_eight_points,
        Vec::new(),
        false,
    ))
    .unwrap();

    let budget_points: Vec<Point3> = (0..1024)
        .map(|index| p(index as f64, (index % 7) as f64 * 0.5))
        .collect();
    b.insert_entity(spline_entity(
        74,
        LayerId(0),
        SpaceId::Model,
        5,
        1,
        cad_geometry::clamped_uniform_knots(1024, 1),
        budget_points,
        Vec::new(),
        false,
    ))
    .unwrap();

    b.insert_entity(spline_entity(
        75,
        LayerId(0),
        SpaceId::Model,
        6,
        2,
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 0.5, 1.0, 1.0, 1.0],
        (0..7)
            .map(|index| p(index as f64, (index % 2) as f64))
            .collect(),
        Vec::new(),
        false,
    ))
    .unwrap();

    b.insert_entity(spline_entity(
        76,
        LayerId(0),
        SpaceId::Model,
        7,
        2,
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        vec![p(0.0, 0.0), p(1.0, 1.0), p(2.0, 0.0)],
        vec![1.0, 2.0],
        false,
    ))
    .unwrap();

    b.insert_entity(spline_entity(
        77,
        LayerId(0),
        SpaceId::Paper(LayoutId(1)),
        0,
        2,
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        vec![p(0.0, 0.0), p(1.0, 1.0), p(2.0, 0.0)],
        Vec::new(),
        false,
    ))
    .unwrap();
    b.insert_entity(line_entity(78, LayerId(0), SpaceId::Model, 9))
        .unwrap();
    b.finish().unwrap()
}

fn app_with_elevation_fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(elevation_fixture());
    (app, session)
}

// ---------------------------------------------------------------------------
// Bare ELEVATE: degree + 1
// ---------------------------------------------------------------------------

#[test]
fn splinedit_elevate_raises_the_order_exactly_with_one_transaction_undo_and_redo() {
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
        SplineEditCommand::Elevate { degree: None },
    );
    assert_eq!(outcome.objects, vec![ObjectId(50)]);
    assert!(
        outcome.changes.is_some(),
        "an ELEVATE reports its ChangeSet"
    );
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|d| d.code == "splinedit.applied")
            .count(),
        1
    );

    let elevated = spline_of(&app, 50);
    assert_eq!(elevated.0, 4, "bare ELEVATE raises degree 3 by one");
    assert_eq!(
        elevated.1,
        vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0],
        "the clamped ends grow to degree + 1 = 5 and the 0.5 knot becomes a \
         multiplicity-2 knot (continuity 3 - 1 = 2 is preserved)"
    );
    assert_eq!(
        elevated.2.len(),
        7,
        "n + t * (distinct_knots - 1) = 5 + 1 * 2"
    );
    assert!(
        elevated.3.is_empty(),
        "an all-ones shorthand stays the empty weight shorthand"
    );
    assert!(!elevated.4, "closed flag unchanged");
    assert_valid_frame(&elevated, "fixture degree 3 -> 4");
    assert_eq!(
        elevated.2[0], original.2[0],
        "the first control point is the source's exactly"
    );
    assert_eq!(
        elevated.2[6], original.2[4],
        "the last control point is the source's exactly"
    );
    let worst = sampled_error(&original, &elevated);
    assert!(
        worst < 1e-9,
        "elevated curve drifts from the source by {worst:e} (tolerance 1e-9)"
    );
    assert!(
        worst < 1e-12,
        "the fixture's measured drift is {worst:e}; elevation must be algebraically exact"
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
    assert_eq!(spline_of(&app, 50), elevated, "redo is symmetric");
}

// ---------------------------------------------------------------------------
// Explicit target degree
// ---------------------------------------------------------------------------

#[test]
fn splinedit_elevate_writes_the_typed_degree_and_keeps_rational_weights_paired() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 54);
    let source = spline_of(&app, 54);
    assert!(
        !source.3.is_empty(),
        "fixture 54 stores explicit weights [1, 2, 1, 1, 1]"
    );
    let before_revision = revision(&app);

    let outcome = run(
        &mut app,
        &mut session,
        SplineEditCommand::Elevate { degree: Some(5) },
    );
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));

    let elevated = spline_of(&app, 54);
    assert_eq!(elevated.0, 5, "the typed target degree is written");
    assert_eq!(
        elevated.1,
        vec![
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, // clamped start at degree + 1 = 6
            0.25, 0.25, 0.25, // 1 + 2
            1.0, 1.0, 1.0, 1.0, 1.0, 1.0 // clamped end
        ],
        "the 0.25 internal knot grows from multiplicity 1 to 1 + t = 3"
    );
    assert_eq!(
        elevated.2.len(),
        9,
        "n + t * (distinct_knots - 1) = 5 + 2 * 2"
    );
    assert_eq!(
        elevated.3.len(),
        9,
        "explicit weights are written one per elevated control point"
    );
    assert!(
        elevated
            .3
            .iter()
            .all(|weight| weight.is_finite() && *weight > 0.0),
        "elevated weights stay positive and finite"
    );
    assert!(!elevated.4, "closed flag unchanged");
    assert_valid_frame(&elevated, "rational degree 3 -> 5");
    assert_eq!(
        elevated.2[0], source.2[0],
        "the rational frame's first control point is unchanged"
    );
    assert_eq!(
        elevated.2[8], source.2[4],
        "the rational frame's last control point is unchanged"
    );
    let worst = sampled_error(&source, &elevated);
    assert!(
        worst < 1e-9,
        "the rational elevated curve drifts by {worst:e} (tolerance 1e-9)"
    );

    // Another explicit elevation keeps the same curve at degree 8 (the cap).
    let _ = run(
        &mut app,
        &mut session,
        SplineEditCommand::Elevate { degree: Some(8) },
    );
    let cap = spline_of(&app, 54);
    assert_eq!(cap.0, 8);
    assert_eq!(cap.1.len(), cap.2.len() + 8 + 1);
    assert_eq!(
        cap.1.iter().filter(|knot| **knot == 0.25).count(),
        6,
        "multiplicity 1 + t = 6 at degree 8"
    );
    assert_valid_frame(&cap, "rational degree 5 -> 8");
    assert!(
        sampled_error(&source, &cap) < 1e-9,
        "the degree-8 frame is still the source curve"
    );
}

// ---------------------------------------------------------------------------
// Empty-vector shorthands
// ---------------------------------------------------------------------------

#[test]
fn splinedit_elevate_materialises_the_clamped_uniform_shorthand_and_keeps_weights_empty() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 56);
    let source = spline_of(&app, 56);
    let materialised = cad_geometry::clamped_uniform_knots(4, 2);
    assert_eq!(
        materialised,
        vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
        "the fixture really uses the empty-knots shorthand"
    );
    let before_revision = revision(&app);

    let outcome = run(
        &mut app,
        &mut session,
        SplineEditCommand::Elevate { degree: None },
    );
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));

    let elevated = spline_of(&app, 56);
    assert_eq!(elevated.0, 3);
    assert_eq!(
        elevated.1,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0],
        "the clamped-uniform shorthand is materialised and elevated"
    );
    assert_eq!(elevated.2.len(), 6, "n + t * (K - 1) = 4 + 1 * 2");
    assert!(
        elevated.3.is_empty(),
        "the all-ones weight shorthand stays the empty shorthand"
    );
    assert!(!elevated.4);
    assert_valid_frame(&elevated, "shorthand degree 2 -> 3");
    let worst = sampled_error(&source, &elevated);
    assert!(worst < 1e-9, "shorthand curve drift {worst:e}");
}

// ---------------------------------------------------------------------------
// Closed splines
// ---------------------------------------------------------------------------

#[test]
fn splinedit_elevate_keeps_a_closed_loop_closed_and_coincident() {
    let (mut app, mut session) = app_with_spline_fixture();
    select_one(&mut session, 50);
    let _ = run(&mut app, &mut session, SplineEditCommand::Close);
    let closed_source = spline_of(&app, 50);
    assert!(closed_source.4, "the source is closed");
    assert_eq!(
        closed_source.2[0], closed_source.2[4],
        "the closed frame repeats its start point"
    );

    let outcome = run(
        &mut app,
        &mut session,
        SplineEditCommand::Elevate { degree: None },
    );
    assert!(outcome.changes.is_some());
    let elevated = spline_of(&app, 50);
    assert_eq!(elevated.0, 4);
    assert!(elevated.4, "the closed flag is preserved");
    assert_eq!(
        elevated.2[0],
        *elevated.2.last().expect("non-empty control polygon"),
        "the coincident end points stay coincident"
    );
    assert_eq!(elevated.2[0], closed_source.2[0]);
    assert_valid_frame(&elevated, "closed degree 3 -> 4");
    let worst = sampled_error(&closed_source, &elevated);
    assert!(worst < 1e-9, "the closed elevated loop drifts by {worst:e}");

    // The elevated closed frame still opens by trimming its closing span: the
    // coincident end point is the last control point, and the kept spans are
    // the same curve.
    let opened = run(&mut app, &mut session, SplineEditCommand::Open);
    assert!(opened.changes.is_some());
    let opened_frame = spline_of(&app, 50);
    assert_eq!(opened_frame.0, 4);
    assert!(!opened_frame.4);
    assert_eq!(
        opened_frame.2.len(),
        6,
        "OPEN drops the repeated-start control point of the elevated frame"
    );
    assert_valid_frame(&opened_frame, "opened elevated frame");
}

// ---------------------------------------------------------------------------
// Full breaks and mixed internal multiplicities
// ---------------------------------------------------------------------------

#[test]
fn splinedit_elevate_preserves_full_breaks_mixed_multiplicities_and_z() {
    let (mut app, mut session) = app_with_elevation_fixture();
    select_one(&mut session, 70);
    let source = spline_of(&app, 70);
    let _ = run(
        &mut app,
        &mut session,
        SplineEditCommand::Elevate { degree: None },
    );
    let break_elevated = spline_of(&app, 70);
    assert_eq!(break_elevated.0, 3);
    assert_eq!(
        break_elevated.1,
        vec![
            0.0, 0.0, 0.0, 0.0, // clamped start
            0.5, 0.5, 0.5, 0.5, // full break stays a full break: 3 + 1 = 4
            1.0, 1.0, 1.0, 1.0 // clamped end
        ],
        "a full break keeps multiplicity degree + 1 at the elevated degree"
    );
    assert_eq!(break_elevated.2.len(), 8, "n + t * (K - 1) = 6 + 1 * 2");
    assert_eq!(break_elevated.3.len(), 8);
    assert_valid_frame(&break_elevated, "break degree 2 -> 3");
    let break_worst = sampled_error(&source, &break_elevated);
    assert!(break_worst < 1e-9, "break curve drift {break_worst:e}");
    // z is not flattened by the elevation.
    assert!(
        break_elevated.2.iter().any(|point| point.z.abs() > 1e-3),
        "the elevated frame keeps its non-zero z control points"
    );

    select_one(&mut session, 71);
    let mixed_source = spline_of(&app, 71);
    let _ = run(
        &mut app,
        &mut session,
        SplineEditCommand::Elevate { degree: Some(4) },
    );
    let mixed = spline_of(&app, 71);
    assert_eq!(mixed.0, 4);
    assert_eq!(
        mixed.1.len(),
        mixed.2.len() + 4 + 1,
        "knot count = n + degree + 1"
    );
    assert_eq!(
        mixed.2.len(),
        17,
        "n + t * (distinct_knots - 1) = 9 + 2 * 4"
    );
    let count_of =
        |frame: &StoredSpline, value: f64| frame.1.iter().filter(|knot| **knot == value).count();
    assert_eq!(count_of(&mixed, 0.2), 3, "1 + t = 3");
    assert_eq!(
        count_of(&mixed, 0.5),
        5,
        "3 + t = 5 (break becomes degree + 1)"
    );
    assert_eq!(count_of(&mixed, 0.8), 4, "2 + t = 4");
    assert_eq!(
        count_of(&mixed, 0.0),
        5,
        "clamped start multiplicity degree + 1"
    );
    assert_eq!(
        count_of(&mixed, 1.0),
        5,
        "clamped end multiplicity degree + 1"
    );
    assert_valid_frame(&mixed, "mixed multiplicities degree 2 -> 4");
    let mixed_worst = sampled_error(&mixed_source, &mixed);
    assert!(
        mixed_worst < 1e-9,
        "mixed-multiplicity drift {mixed_worst:e}"
    );
}

// ---------------------------------------------------------------------------
// Refusals: degree bounds, budgets and malformed frames
// ---------------------------------------------------------------------------

#[test]
fn splinedit_elevate_refuses_bad_degrees_unclamped_frames_and_budgets_without_writing() {
    let (mut app, mut session) = app_with_elevation_fixture();

    // Non-increasing targets: any degree <= the current one is `splinedit.degree`.
    select_one(&mut session, 70);
    for target in [0u32, 1, 2] {
        assert_refused(
            &mut app,
            &mut session,
            splinedit_payload(SplineEditCommand::Elevate {
                degree: Some(target),
            }),
            "splinedit.degree",
        );
    }
    // Above the build cap: `splinedit.max_degree`.
    for target in [9u32, 64] {
        assert_refused(
            &mut app,
            &mut session,
            splinedit_payload(SplineEditCommand::Elevate {
                degree: Some(target),
            }),
            "splinedit.max_degree",
        );
    }
    // A spline already at the cap cannot be elevated further by the bare form.
    select_one(&mut session, 73);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Elevate { degree: None }),
        "splinedit.max_degree",
    );
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Elevate { degree: Some(8) }),
        "splinedit.degree",
    );

    // Non-clamped source: `splinedit.not_clamped`.
    select_one(&mut session, 72);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Elevate { degree: None }),
        "splinedit.not_clamped",
    );

    // Control-point budget: 1024 degree-1 points over 1023 spans would need
    // 2047 control points after one elevation.
    select_one(&mut session, 74);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Elevate { degree: None }),
        "splinedit.point_budget",
    );

    // A stored frames whose internal knot repeats more than degree + 1 times.
    select_one(&mut session, 75);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Elevate { degree: None }),
        "splinedit.invalid_definition",
    );

    // A stored weight list of the wrong length is malformed even for ELEVATE.
    select_one(&mut session, 76);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Elevate { degree: None }),
        "splinedit.invalid_definition",
    );

    // The selection rules are the shared SPLINEDIT rules.
    session.selection.replace(Vec::new());
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Elevate { degree: None }),
        "splinedit.selection",
    );
    select_one(&mut session, 78);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Elevate { degree: None }),
        "splinedit.not_spline",
    );
    select_one(&mut session, 77);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Elevate { degree: None }),
        "splinedit.selection_space",
    );

    // FIT DATA is still the named unsupported option; ELEVATE is not.
    select_one(&mut session, 70);
    assert_refused(
        &mut app,
        &mut session,
        splinedit_payload(SplineEditCommand::Unsupported { option: "FIT" }),
        "splinedit.unsupported",
    );
}
