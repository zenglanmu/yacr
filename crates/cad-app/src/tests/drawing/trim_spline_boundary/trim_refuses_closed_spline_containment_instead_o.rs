#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn trim_refuses_closed_spline_containment_instead_of_deleting_the_target() {
    // A closed degree-1 spline ring around the target: the target has no cut and
    // looks "wholly inside", but TRIM treats a SPLINE boundary as an open sampled
    // curve with no boundary plane, so the delete rule cannot be soundly
    // evaluated. The combination is refused by name (`Unsupported`) — never
    // deleted, never a fabricated containment.
    let mut app = app_of(vec![
        line(1, point(2.0, 5.0), point(3.0, 5.0), 0),
        closed_ring_spline(
            2,
            &[
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, 10.0),
                point(0.0, 10.0),
            ],
            1,
        ),
    ]);
    let before = snapshot(&app);
    let err = trim(&mut app, 1, &[2], point(2.5, 5.0)).unwrap_err();
    assert!(matches!(err, CadError::Unsupported(_)), "{err:?}");
    assert!(
        err.to_string().contains("closed-SPLINE"),
        "the refusal names the unsupported rule: {err:?}"
    );
    assert_eq!(
        snapshot(&app),
        before,
        "a refused containment changes nothing"
    );
    assert_eq!(undo_depth(&app), 0);

    // The same ring *with* a cutting analytic boundary still trims normally: the
    // refusal is scoped to the containment question, not to every spline boundary.
    let mut app = app_of(vec![
        line(1, point(0.0, 5.0), point(10.0, 5.0), 0),
        closed_ring_spline(
            2,
            &[
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, 10.0),
                point(0.0, 10.0),
            ],
            1,
        ),
        line(3, point(2.0, 0.0), point(2.0, 10.0), 2),
    ]);
    let outcome = trim(&mut app, 1, &[2, 3], point(8.0, 5.0)).unwrap();
    let (start, end) = expect_line(&app, 1);
    assert!(near(start.x, 2.0), "{start:?}");
    assert!(near(end.x, 10.0), "{end:?}");
    // The ring is sampled too, but it only meets this target at the target's own
    // endpoints (x = 0 and x = 10), which are not interior cuts: the kept window is
    // driven by the analytic LINE boundary at x = 2 and no approximation note is
    // added. The refusal above is scoped to the containment question, not to every
    // spline boundary.
    assert_eq!(
        outcome.diagnostics.len(),
        1,
        "the spline adds no cut and therefore no note: {:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn spline_boundary_keeps_a_full_turn_arc_target_periodic_semantics() {
    // A CIRCLE (periodic) target cut by the same parabola twice, at the polar
    // angles θ and π - θ (θ ≈ 0.7434 rad). The pick at 0.3 rad lies below θ, so the
    // kept window runs from π - θ around through 2π/0 to θ: its sweep is π + 2θ.
    // The tolerance applies to that angle, not to an end point, and the seam is
    // folded instead of being treated as an end.
    let mut app = app_of(vec![
        ent(
            1,
            SemanticGeometry::Circle {
                center: point(0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 5.0,
            },
            0,
        ),
        quadratic_spline(2, point(-4.0, 4.0), point(0.0, -4.0), point(4.0, 4.0), 1),
    ]);
    let x = (4.0 * 29.0f64.sqrt() - 8.0).sqrt();
    let y = 29.0f64.sqrt() - 2.0;
    let theta = y.atan2(x);
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TrimEntity,
        CommandPayload::Trim {
            target: ref_of(1),
            boundary: vec![ref_of(2)],
            pick_point: point(5.0 * 0.3f64.cos(), 5.0 * 0.3f64.sin()),
        },
    )
    .unwrap();
    let (_, radius, start, sweep) = expect_arc(&app, 1);
    assert!((radius - 5.0).abs() <= 1e-9);
    let expected_sweep = PI + 2.0 * theta;
    assert!(
        (sweep - expected_sweep).abs() <= SAMPLE_TOL,
        "the picked window is [π-θ, θ] the long way round: sweep {sweep} vs {expected_sweep}"
    );
    let expected_start = PI - theta;
    assert!(
        (start - expected_start).abs() <= SAMPLE_TOL,
        "start {start} vs π-θ {expected_start}"
    );
    assert_eq!(outcome.diagnostics.len(), 2, "{:?}", outcome.diagnostics);
}
