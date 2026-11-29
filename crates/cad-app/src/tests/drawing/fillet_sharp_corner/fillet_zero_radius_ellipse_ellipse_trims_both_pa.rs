#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn fillet_zero_radius_ellipse_ellipse_trims_both_parametric_spans() {
    // Two a = 5, b = 2.5 ellipses centred (0,0) and (6,0) cross at (3, ±2); the
    // picks select (3, 2).
    let (mut app, mut session) = curve_app(
        ellipse(point(0.0, 0.0), 5.0, 0.5, 0.0, std::f64::consts::TAU),
        ellipse(point(6.0, 0.0), 5.0, 0.5, 0.0, std::f64::consts::TAU),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    let outcome = run_fillet(
        &mut app,
        &mut session,
        fillet(1, 2, point(2.5, 2.165_063_8), point(3.5, 2.165_063_8)),
    );
    assert_eq!(outcome.objects.len(), 2, "both ellipses are trimmed");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    // First ellipse: pick at 60° is after the corner (53.13°), so the kept span is
    // [corner, start + 2π].
    let (start, sweep) = ellipse_span(&app, 1);
    assert_angle_near(start, (0.8_f64).atan2(0.6));
    assert_angle_near(sweep, std::f64::consts::TAU - (0.8_f64).atan2(0.6));

    // Second ellipse: the corner is at 126.87°; the pick at 120° is before it, so
    // the kept span is [0, corner].
    let (start, sweep) = ellipse_span(&app, 2);
    assert_angle_near(start, 0.0);
    assert_close(sweep, std::f64::consts::PI - (0.8_f64).atan2(0.6));
}
#[test]
pub(crate) fn fillet_zero_radius_circle_ellipse_trims_the_ellipse_and_keeps_the_circle() {
    // Ellipse a = 5, b = 2.5 about the origin and circle (7, 0) r = 2.5 meet at
    // x = 5 (the ellipse's right vertex, theta = 0).
    let (mut app, mut session) = curve_app(
        ellipse(point(0.0, 0.0), 5.0, 0.5, 0.0, std::f64::consts::TAU),
        circle(point(7.0, 0.0), 2.5),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    let circle_before = db_entity(&app, 2);
    let outcome = run_fillet(
        &mut app,
        &mut session,
        // The ELLIPSE drives the scan; its pick at 30° is *after* the corner, so
        // the kept span runs from the corner round to the stored start.
        fillet(1, 2, point(4.330_127, 1.25), point(5.0, 2.5)),
    );
    assert_eq!(outcome.objects.len(), 1, "only the ELLIPSE is trimmed");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    let circle_after = db_entity(&app, 2);
    assert_eq!(
        circle_after.geometry, circle_before.geometry,
        "a CIRCLE is never trimmed"
    );

    // The ellipse and the circle meet at x = 14/3, y = ±√(6.25 − 49/9); the corner
    // is the upper one, at eccentric angle atan2(y/2.5, (14/3)/5).
    let corner_y = (6.25_f64 - (14.0_f64 / 3.0 - 7.0).powi(2)).sqrt();
    let corner_theta = (corner_y / 2.5).atan2((14.0_f64 / 3.0) / 5.0);
    let (start, sweep) = ellipse_span(&app, 1);
    assert_close(start, corner_theta);
    assert_close(sweep, std::f64::consts::TAU - corner_theta);
}
#[test]
pub(crate) fn fillet_zero_radius_arc_ellipse_trims_both() {
    // Ellipse a = 5, b = 2.5 about the origin and the left-half arc centred (6, 0)
    // with r = 4 meet at x = 2·(8 − √31)/… — solved here as 0.75x² − 12x + 26.25 = 0,
    // i.e. x = (16 − √116)/2 ≈ 2.615 with y = ±2.131. Both crossings are on the
    // picked 90°..270° span; the picks select the upper one.
    let (mut app, mut session) = curve_app(
        arc(
            point(6.0, 0.0),
            4.0,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
        ),
        ellipse(point(0.0, 0.0), 5.0, 0.5, 0.0, std::f64::consts::TAU),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    let outcome = run_fillet(
        &mut app,
        &mut session,
        fillet(
            1,
            2,
            point_at(point(6.0, 0.0), 4.0, 8.0 * std::f64::consts::PI / 9.0),
            point(4.330_127, 1.25),
        ),
    );
    assert_eq!(outcome.objects.len(), 2, "both objects are trimmed");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    // The corner: x = 8 − √29 (the root of 0.75x² − 12x + 26.25 = 0), y = +2.131…
    let corner_x = 8.0 - 29.0_f64.sqrt();
    let corner_y = (6.25 - 0.25 * corner_x * corner_x).sqrt();
    let corner = point(corner_x, corner_y);
    let corner_theta = (corner_y / 2.5).atan2(corner_x / 5.0);

    // The ellipse pick (30°) is before the corner, so the kept span is [0, corner].
    let (start, sweep) = ellipse_span(&app, 2);
    assert_angle_near(start, 0.0);
    assert_close(sweep, corner_theta);

    // The arc pick (160°) is past the corner, so the kept span is [corner, 270°].
    let (center, radius, arc_start, arc_sweep) = arc_data(&app, 1);
    assert_point_near(center, point(6.0, 0.0));
    assert!((radius - 4.0).abs() < 1e-9);
    assert_point_near(point_at(center, radius, arc_start), corner);
    assert_angle_near(arc_start + arc_sweep, 1.5 * std::f64::consts::PI);
}
#[test]
pub(crate) fn fillet_zero_radius_circle_circle_cuts_both_into_pick_side_arcs() {
    // Circles (0,0) r=5 and (6,0) r=5 cross at (3, ±4). Two crossings per circle is
    // the two-cut case TRIM resolves for a CIRCLE target, so R = 0 rewrites **both**
    // circles as the pick-side arc between those crossings — in place, one
    // transaction, nothing inserted.
    let (mut app, mut session) =
        curve_app(circle(point(0.0, 0.0), 5.0), circle(point(6.0, 0.0), 5.0));
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    let first_before = db_entity(&app, 1);
    let second_before = db_entity(&app, 2);
    let rev = revision(&app);
    // Pick A on its right side (36.9°), pick B on its left side (143.1°).
    let outcome = run_fillet(
        &mut app,
        &mut session,
        fillet(1, 2, point(4.0, 3.0), point(2.0, 3.0)),
    );
    assert_eq!(
        outcome.objects.len(),
        2,
        "both circles are cut, nothing inserted"
    );
    assert_eq!(
        outcome.changes.as_ref().unwrap().changes.len(),
        2,
        "two updates, no insert"
    );
    assert_eq!(revision(&app).0, rev.0 + 1, "exactly one revision bump");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    // Arc A: centre (0,0), radius 5, from (3,−4) through (5,0) to (3,4).
    let (center, radius, start, sweep) = arc_data(&app, 1);
    assert_point_near(center, point(0.0, 0.0));
    assert!((radius - 5.0).abs() < 1e-9);
    assert_point_near(point_at(center, radius, start), point(3.0, -4.0));
    assert_point_near(point_at(center, radius, start + sweep), point(3.0, 4.0));
    assert_close(sweep, 2.0 * (4.0_f64).atan2(3.0));

    // Arc B: centre (6,0), radius 5, from (3,4) through (1,0) to (3,−4).
    let (center, radius, start, sweep) = arc_data(&app, 2);
    assert_point_near(center, point(6.0, 0.0));
    assert!((radius - 5.0).abs() < 1e-9);
    assert_point_near(point_at(center, radius, start), point(3.0, 4.0));
    assert_point_near(point_at(center, radius, start + sweep), point(3.0, -4.0));
    assert_close(sweep, 2.0 * (4.0_f64).atan2(3.0));

    // The kind change is in place: identity, layer, space, draw order and the
    // source type key are all the CIRCLE's own (exactly what TRIM keeps).
    for (id, before) in [(1u128, &first_before), (2u128, &second_before)] {
        let after = db_entity(&app, id);
        assert_eq!(after.id, before.id, "same entity id");
        assert_eq!(after.layer, before.layer, "same layer");
        assert_eq!(after.space, before.space, "same space");
        assert_eq!(after.draw_order, before.draw_order, "same draw order");
        assert_eq!(
            after.object.type_key, before.object.type_key,
            "the imported/source type key is kept, like TRIM"
        );
    }

    // One undo restores both CIRCLEs; REDO returns both ARCs.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_geometry(&app, 1), first_before.geometry);
    assert_eq!(stored_geometry(&app, 2), second_before.geometry);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 0);

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    let (center, radius, start, sweep) = arc_data(&app, 1);
    assert_point_near(center, point(0.0, 0.0));
    assert!((radius - 5.0).abs() < 1e-9);
    assert_point_near(point_at(center, radius, start), point(3.0, -4.0));
    assert_point_near(point_at(center, radius, start + sweep), point(3.0, 4.0));
    let (center, radius, start, sweep) = arc_data(&app, 2);
    assert_point_near(center, point(6.0, 0.0));
    assert!((radius - 5.0).abs() < 1e-9);
    assert_point_near(point_at(center, radius, start), point(3.0, 4.0));
    assert_point_near(point_at(center, radius, start + sweep), point(3.0, -4.0));
}
#[test]
pub(crate) fn fillet_zero_radius_refusals_are_named_and_write_nothing() {
    // Tangent circles: exactly one crossing, so one cut point leaves both closed
    // circles whole and there is no corner to write — a named refusal that says so.
    let (mut app, mut session) =
        curve_app(circle(point(0.0, 0.0), 5.0), circle(point(10.0, 0.0), 5.0));
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(3.5, 3.5), point(6.5, 3.5)),
        "FILLET.tangent_circles",
    );

    // Disjoint circles: no crossing at all.
    let (mut app, mut session) =
        curve_app(circle(point(0.0, 0.0), 5.0), circle(point(20.0, 0.0), 5.0));
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(3.5, 3.5), point(16.5, 3.5)),
        "FILLET.no_corner_intersection",
    );

    // No intersection at all: the line y = 10 misses the radius-5 circle.
    let (mut app, mut session) = curve_app(
        line(point(-10.0, 10.0), point(10.0, 10.0)),
        circle(point(0.0, 0.0), 5.0),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(5.0, 10.0), point(3.5, 3.5)),
        "FILLET.no_corner_intersection",
    );

    // The carriers cross at (0, ±√5), but outside the picked arc spans: the outer
    // halves (left half of the first arc, right half of the second) never meet, so
    // there is no corner on the picked objects.
    let (mut app, mut session) = curve_app(
        arc(
            point(-2.0, 0.0),
            3.0,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
        ),
        arc(
            point(2.0, 0.0),
            3.0,
            -std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
        ),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(
            1,
            2,
            point_at(point(-2.0, 0.0), 3.0, 1.2 * std::f64::consts::PI),
            point_at(point(2.0, 0.0), 3.0, 0.4 * std::f64::consts::PI),
        ),
        "FILLET.no_corner_intersection",
    );

    // A pick exactly on the corner selects no side of the line.
    let (mut app, mut session) = curve_app(
        line(point(-8.0, 0.0), point(8.0, 0.0)),
        circle(point(0.0, 0.0), 5.0),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(5.0, 0.0), point(3.5, 3.5)),
        "FILLET.pick_at_tangent",
    );

    // R = 0 with trim off would create nothing.
    let (mut app, mut session) = curve_app(
        line(point(-8.0, 0.0), point(8.0, 0.0)),
        circle(point(0.0, 0.0), 5.0),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    session.drafting_extras.corner_modes_mut().set_trim(false);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(8.0, 0.0), point(3.5, 3.5)),
        "FILLET.trim_off_no_arc",
    );
}
