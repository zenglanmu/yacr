#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn fillet_curve_refusals_are_named_and_write_nothing() {
    // Concentric circles: no tangent fillet circle exists.
    let (mut app, mut session) =
        curve_app(circle(point(0.0, 0.0), 5.0), circle(point(0.0, 0.0), 3.0));
    set_number(&mut session, ToolParameter::FilletRadius, 2.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(3.5, 3.5), point(2.1, 2.1)),
        "concentric_curves",
    );

    // A radius with no real tangency: r = 1 circles 10 apart cannot both be
    // touched by a fillet of R = 3 (needs 4 + 4 or 2 + 2 ≤ 10).
    let (mut app, mut session) =
        curve_app(circle(point(0.0, 0.0), 1.0), circle(point(10.0, 0.0), 1.0));
    set_number(&mut session, ToolParameter::FilletRadius, 3.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(0.7, 0.7), point(9.3, 0.7)),
        "no_tangent_arc",
    );

    // Non-coplanar curves.
    let (mut app, mut session) = curve_app(
        circle(p3(0.0, 0.0, 0.0), 5.0),
        circle(p3(10.0, 0.0, 5.0), 5.0),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 2.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(3.5, 3.5), point(6.5, 3.5)),
        "not_coplanar",
    );

    // R = 0 between two **tangent** circles: one crossing point means one cut, and a
    // closed circle cut once is still the whole circle — named refusal. (Two circles
    // with two crossings ARE cut into pick-side arcs; see `fillet_sharp_corner.rs`.)
    let (mut app, mut session) =
        curve_app(circle(point(0.0, 0.0), 5.0), circle(point(10.0, 0.0), 5.0));
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(3.5, 3.5), point(6.5, 3.5)),
        "FILLET.tangent_circles",
    );

    // A participant that is not a curve at all still names the pair: a 2D
    // polyline is the separate FILLET POLYLINE command (SPLINE is implemented and
    // has its own contracts in `fillet_spline.rs`).
    let (mut app, mut session) = curve_app(
        circle(point(0.0, 0.0), 5.0),
        SemanticGeometry::Polyline {
            points: vec![
                point(6.0, 0.0),
                point(8.0, 0.0),
                point(8.0, 2.0),
                point(6.0, 2.0),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
    );
    set_number(&mut session, ToolParameter::FilletRadius, 2.0);
    let rev = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, point(3.5, 3.5), point(6.5, 1.0)),
    )
    .unwrap_err();
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert!(
        error.to_string().contains("FILLET.unsupported_pair"),
        "{error} must name FILLET.unsupported_pair"
    );
    assert_eq!(revision(&app), rev);
    assert!(app
        .history
        .get(&DocumentId(1))
        .is_none_or(|h| h.undo_depth() == 0));
}
/// Run a FILLET payload that must be refused as an unsupported capability by name.
pub(crate) fn assert_unsupported(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    expected_code: &str,
) {
    let rev = revision(app);
    let error = execute(app, session, CommandId::FilletLines, payload).unwrap_err();
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert!(
        error.to_string().contains(expected_code),
        "{error} must name {expected_code}"
    );
    assert_eq!(revision(app), rev, "a refused edit changes nothing");
    assert!(
        app.history
            .get(&DocumentId(1))
            .is_none_or(|history| history.undo_depth() == 0),
        "a refused edit records no undo step"
    );
}
#[test]
pub(crate) fn fillet_circle_circle_internal_offsets_insert_one_tangent_arc() {
    // r = 1 about (0,0) and r = 10 about (6,0) with R = 5: only the **internal**
    // offset branch (`d₁ = r₁ − R = −4`, `d₂ = r₂ − R = 5`) has intersections — the
    // external `r + R` offsets (6 and 15) are 6 apart, i.e. 9 > 6, so no external
    // circle exists. The two fillet centres are (9/4, ±5√7/4); the picks select
    // the upper one.
    let (mut app, mut session) =
        curve_app(circle(point(0.0, 0.0), 1.0), circle(point(6.0, 0.0), 10.0));
    set_number(&mut session, ToolParameter::FilletRadius, 5.0);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, point(-0.5625, -0.8268), point(-1.5, 6.6144)),
    )
    .expect("the internal-tangency curve↔curve fillet is supported");
    assert_eq!(outcome.objects.len(), 1, "only the inserted ARC");
    assert_eq!(revision(&app).0, rev.0 + 1);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let (center, radius, start, sweep) = arc_data(&app, outcome.objects[0].0);
    assert!((radius - 5.0).abs() < 1e-9, "{radius}");
    // Exact declared tangency: the fillet encloses the small circle
    // (|centre − c₁| = R − r₁ = 4) and lies inside the large one
    // (|centre − c₂| = r₂ − R = 5).
    assert!(on_circle(center, point(0.0, 0.0), 4.0), "{center:?}");
    assert!(on_circle(center, point(6.0, 0.0), 5.0), "{center:?}");
    assert!(
        center.y > 0.0,
        "the picks select the upper solution: {center:?}"
    );

    // Both arc endpoints are the exact tangent points of the two circles.
    let tangent_first = point(-0.5625, -5.0 * 7.0f64.sqrt() / 16.0);
    let tangent_second = point(-1.5, 5.0 * 7.0f64.sqrt() / 2.0);
    let first = point_at(center, radius, start);
    let second = point_at(center, radius, start + sweep);
    assert_point_near(first, tangent_first);
    assert_point_near(second, tangent_second);
    assert!(on_circle(first, point(0.0, 0.0), 1.0), "{first:?}");
    assert!(on_circle(second, point(6.0, 0.0), 10.0), "{second:?}");
    assert!(
        sweep.abs() <= std::f64::consts::PI + 1e-12,
        "the inserted arc is the minor arc: {sweep}"
    );
}
#[test]
pub(crate) fn fillet_curve_refuses_a_non_positive_z_normal_by_name() {
    // A -Z ARC stores its angles in the -Z frame; reading them as +Z angles would
    // trim the wrong portion, so the pair is refused before any write.
    let mirrored_arc = SemanticGeometry::Arc {
        center: point(10.0, 0.0),
        normal: p3(0.0, 0.0, -1.0),
        radius: 5.0,
        start: std::f64::consts::FRAC_PI_2,
        sweep: std::f64::consts::FRAC_PI_2,
    };
    let (mut app, mut session) = curve_app(circle(point(0.0, 0.0), 5.0), mirrored_arc);
    set_number(&mut session, ToolParameter::FilletRadius, 2.0);
    assert_unsupported(
        &mut app,
        &mut session,
        fillet(
            1,
            2,
            point(
                5.0 / std::f64::consts::SQRT_2,
                5.0 / std::f64::consts::SQRT_2,
            ),
            point_at(point(10.0, 0.0), 5.0, 140.0f64.to_radians()),
        ),
        "FILLET.unsupported_plane",
    );

    // The same check closes the pre-existing line↔circle hole for a tilted normal.
    let tilted_circle = SemanticGeometry::Circle {
        center: point(5.0, 5.0),
        normal: p3(0.0, 0.1, 0.994_987_437_106_62),
        radius: 2.0,
    };
    let (mut app, mut session) = curve_app(
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        tilted_circle,
    );
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    assert_unsupported(
        &mut app,
        &mut session,
        fillet(1, 2, point(5.0, 0.0), point(5.0, 3.0)),
        "FILLET.unsupported_plane",
    );
}
#[test]
pub(crate) fn fillet_curve_trim_off_still_refuses_a_tangent_outside_the_picked_arc() {
    // The second participant is an ARC covering only 0°..90°, while the two
    // external fillet tangents on its supporting circle are at ~135.6° and
    // ~224.4°: no candidate is feasible. With trim off nothing is trimmed, but
    // committing the tangent on the supporting circle outside the arc is still
    // the wrong fillet, so the named refusal must win.
    let (mut app, mut session) = curve_app(
        circle(point(0.0, 0.0), 5.0),
        arc(point(10.0, 0.0), 5.0, 0.0, std::f64::consts::FRAC_PI_2),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 2.0);
    session.drafting_extras.corner_modes_mut().set_trim(false);
    assert_refused(
        &mut app,
        &mut session,
        fillet(
            1,
            2,
            point(25.0 / 7.0, -5.0 * (24.0f64).sqrt() / 7.0),
            point_at(point(10.0, 0.0), 5.0, 45.0f64.to_radians()),
        ),
        "FILLET.tangent_outside_arc",
    );
}
// ELLIPSE participants (numeric tangent search in `corner_ellipse.rs`).
pub(crate) fn ellipse(
    center: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> SemanticGeometry {
    SemanticGeometry::Ellipse {
        center,
        normal: p3(0.0, 0.0, 1.0),
        major_axis,
        ratio,
        start,
        sweep,
    }
}
/// `(center, start, sweep)` of a stored ELLIPSE.
pub(crate) fn ellipse_data(app: &Application, entity: u128) -> (Point3, f64, f64) {
    match stored_geometry(app, entity) {
        SemanticGeometry::Ellipse {
            center,
            start,
            sweep,
            ..
        } => (center, start, sweep),
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
}
/// The point at parametric angle `theta` of the test ellipse `a = 5`, `b = 2.5`.
pub(crate) fn ellipse_point(center: Point3, theta: f64) -> Point3 {
    point(center.x + 5.0 * theta.cos(), center.y + 2.5 * theta.sin())
}
#[test]
pub(crate) fn fillet_ellipse_line_trims_both_and_inserts_the_tangent_arc() {
    // Ellipse a = 5, b = 2.5 about the origin and the line y = 4. A radius
    // 0.75 fillet is tangent at the ellipse's top (0, 2.5) and at (0, 4): the
    // centre is (0, 3.25), 0.75 from both.
    let (mut app, mut session) = curve_app(
        ellipse(
            point(0.0, 0.0),
            p3(5.0, 0.0, 0.0),
            0.5,
            0.0,
            std::f64::consts::TAU,
        ),
        SemanticGeometry::Line {
            start: point(-10.0, 4.0),
            end: point(10.0, 4.0),
        },
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.75);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, ellipse_point(point(0.0, 0.0), 1.2), point(3.0, 4.0)),
    )
    .expect("an ellipse/line fillet is supported");
    assert_eq!(outcome.objects.len(), 3, "trimmed ellipse + line + new arc");
    assert_eq!(revision(&app).0, rev.0 + 1, "exactly one revision bump");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    // The elliptical arc is trimmed at its top (π/2), keeping the pick side
    // [0, π/2]; the stored axes are untouched.
    let (center, start, sweep) = ellipse_data(&app, 1);
    assert_point_near(center, point(0.0, 0.0));
    assert_angle_near(start, 0.0);
    assert_angle_near(sweep, std::f64::consts::FRAC_PI_2);

    // The line keeps its pick side (right) and is trimmed to the tangent point.
    let line = stored_geometry(&app, 2);
    let SemanticGeometry::Line { start, end } = line else {
        panic!("expected the trimmed LINE, got {line:?}");
    };
    assert_point_near(start, point(0.0, 4.0));
    assert_point_near(end, point(10.0, 4.0));

    // The inserted arc is the radius-0.75 circle about (0, 3.25).
    let (arc_center, radius, arc_start, arc_sweep) = arc_data(&app, outcome.objects[2].0);
    assert_point_near(arc_center, point(0.0, 3.25));
    assert!((radius - 0.75).abs() < 1e-9, "{radius}");
    assert_point_near(point_at(arc_center, radius, arc_start), point(0.0, 2.5));
    assert_point_near(
        point_at(arc_center, radius, arc_start + arc_sweep),
        point(0.0, 4.0),
    );

    // One undo restores the full ellipse and the untouched line.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (_, start, sweep) = ellipse_data(&app, 1);
    assert_angle_near(start, 0.0);
    assert_angle_near(sweep, std::f64::consts::TAU);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 0);
}
#[test]
pub(crate) fn fillet_ellipse_circle_keeps_the_circle_whole_and_trims_the_ellipse() {
    // The tangent construction is symmetric: the radius-3.25 fillet is centred
    // at (0, 5.75), tangent to the ellipse top (0, 2.5) and the circle bottom
    // (0, 9). A circle participant is never trimmed.
    let (mut app, mut session) = curve_app(
        ellipse(
            point(0.0, 0.0),
            p3(5.0, 0.0, 0.0),
            0.5,
            0.0,
            std::f64::consts::TAU,
        ),
        circle(point(0.0, 10.0), 1.0),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 3.25);
    let circle_before = db_entity(&app, 2);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, ellipse_point(point(0.0, 0.0), 1.2), point(0.0, 9.0)),
    )
    .expect("an ellipse/circle fillet is supported");
    assert_eq!(outcome.objects.len(), 2, "trimmed ellipse + new arc");
    assert_eq!(revision(&app).0, rev.0 + 1, "exactly one revision bump");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let circle_after = db_entity(&app, 2);
    assert_eq!(
        circle_after.geometry, circle_before.geometry,
        "a CIRCLE participant is never trimmed"
    );
    assert_eq!(circle_after.object.revision, circle_before.object.revision);

    let (_, start, sweep) = ellipse_data(&app, 1);
    assert_angle_near(start, 0.0);
    assert_angle_near(sweep, std::f64::consts::FRAC_PI_2);

    let (arc_center, radius, arc_start, arc_sweep) = arc_data(&app, outcome.objects[1].0);
    assert_point_near(arc_center, point(0.0, 5.75));
    assert!((radius - 3.25).abs() < 1e-9, "{radius}");
    assert_point_near(point_at(arc_center, radius, arc_start), point(0.0, 2.5));
    assert_point_near(
        point_at(arc_center, radius, arc_start + arc_sweep),
        point(0.0, 9.0),
    );
}
