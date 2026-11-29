#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn fillet_two_ellipses_trims_both_parametric_spans() {
    // Two full ellipses centred (0, 0) and (0, 9): the radius-3 fillet at
    // (0, 5.5) is tangent to the first's top (0, 2.5) and the second's bottom
    // (0, 8.5). Both ellipses are trimmed by rewriting `start`/`sweep`.
    let (mut app, mut session) = curve_app(
        ellipse(
            point(0.0, 0.0),
            p3(5.0, 0.0, 0.0),
            0.5,
            0.0,
            std::f64::consts::TAU,
        ),
        ellipse(
            point(0.0, 9.0),
            p3(1.0, 0.0, 0.0),
            0.5,
            0.0,
            std::f64::consts::TAU,
        ),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 3.0);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(
            1,
            2,
            ellipse_point(point(0.0, 0.0), 1.2),
            point(0.362_357_6, 8.533_978_5),
        ),
    )
    .expect("an ellipse/ellipse fillet is supported");
    assert_eq!(outcome.objects.len(), 3, "both trims + the inserted arc");
    assert_eq!(revision(&app).0, rev.0 + 1, "exactly one revision bump");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let (_, start, sweep) = ellipse_data(&app, 1);
    assert_angle_near(start, 0.0);
    assert_angle_near(sweep, std::f64::consts::FRAC_PI_2);

    // The second pick is after the bottom tangent along its sweep, so the kept
    // span runs from the bottom (3π/2) back to the start (2π).
    let (_, start, sweep) = ellipse_data(&app, 2);
    assert_angle_near(start, 3.0 * std::f64::consts::FRAC_PI_2);
    assert_angle_near(sweep, std::f64::consts::FRAC_PI_2);

    let (arc_center, radius, arc_start, arc_sweep) = arc_data(&app, outcome.objects[2].0);
    assert_point_near(arc_center, point(0.0, 5.5));
    assert!((radius - 3.0).abs() < 1e-9, "{radius}");
    assert_point_near(point_at(arc_center, radius, arc_start), point(0.0, 2.5));
    assert_point_near(
        point_at(arc_center, radius, arc_start + arc_sweep),
        point(0.0, 8.5),
    );
}
#[test]
pub(crate) fn fillet_ellipse_line_trim_off_leaves_both_objects_untouched() {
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
    session.drafting_extras.corner_modes_mut().set_trim(false);
    let ellipse_before = db_entity(&app, 1);
    let line_before = db_entity(&app, 2);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, ellipse_point(point(0.0, 0.0), 1.2), point(3.0, 4.0)),
    )
    .expect("trim-off ellipse fillet is supported");
    assert_eq!(outcome.objects.len(), 1, "only the joining ARC is created");
    assert_eq!(db_entity(&app, 1).geometry, ellipse_before.geometry);
    assert_eq!(db_entity(&app, 2).geometry, line_before.geometry);
    assert_eq!(
        db_entity(&app, 1).object.revision,
        ellipse_before.object.revision
    );
    assert_eq!(
        db_entity(&app, 2).object.revision,
        line_before.object.revision
    );
    let (arc_center, radius, _, _) = arc_data(&app, outcome.objects[0].0);
    assert_point_near(arc_center, point(0.0, 3.25));
    assert!((radius - 0.75).abs() < 1e-9);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
}
#[test]
pub(crate) fn fillet_ellipse_refusals_are_named_and_write_nothing() {
    // R = 0 with no meeting point: this ellipse tops out at y = 2.5 and the line
    // sits at y = 4, so the sharp corner has nothing to trim to (the R=0 pairs that
    // DO intersect are covered in `fillet_sharp_corner.rs`).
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
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, ellipse_point(point(0.0, 0.0), 1.2), point(3.0, 4.0)),
        "FILLET.no_corner_intersection",
    );

    // A tilted ellipse is not on the +Z work plane.
    let (mut app, mut session) = curve_app(
        SemanticGeometry::Ellipse {
            center: point(0.0, 0.0),
            normal: p3(0.0, 1.0, 0.0),
            major_axis: p3(5.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
        SemanticGeometry::Line {
            start: point(-10.0, 4.0),
            end: point(10.0, 4.0),
        },
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.75);
    assert_unsupported(
        &mut app,
        &mut session,
        fillet(1, 2, ellipse_point(point(0.0, 0.0), 1.2), point(3.0, 4.0)),
        "FILLET.unsupported_plane",
    );

    // The required tangency is at the ellipse top, outside a short elliptical
    // arc span: no candidate exists, so the named no-tangent refusal wins.
    let (mut app, mut session) = curve_app(
        ellipse(point(0.0, 0.0), p3(5.0, 0.0, 0.0), 0.5, 0.0, 0.6),
        SemanticGeometry::Line {
            start: point(-10.0, 4.0),
            end: point(10.0, 4.0),
        },
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.75);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, ellipse_point(point(0.0, 0.0), 0.3), point(3.0, 4.0)),
        "FILLET.no_tangent_arc",
    );
}
