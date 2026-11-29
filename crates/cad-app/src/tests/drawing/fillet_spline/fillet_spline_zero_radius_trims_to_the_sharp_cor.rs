#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn fillet_spline_zero_radius_trims_to_the_sharp_corner() {
    // The arch crosses y = 0.5 at x = 1 ± √0.5. The picks select the left
    // intersection (0.29289…, 0.5); R = 0 trims both objects there and creates no
    // ARC — the sharp corner.
    let (mut app, mut session) = curve_app(arch(), line(point(0.0, 0.5), point(2.0, 0.5)));
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, point(0.5, 0.75), point(0.5, 0.5)),
    )
    .expect("the R=0 sharp corner of a spline pair is supported");
    assert_eq!(
        outcome.objects.len(),
        2,
        "only the two trimmed objects, no joining ARC"
    );
    assert_eq!(revision(&app).0, rev.0 + 1);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let corner = point(1.0 - 0.5_f64.sqrt(), 0.5);
    // The spline keeps its pick side: [t_corner, domain end] starts at the corner.
    let (_, spline_start, spline_end) = spline_data(&app, 1);
    assert_point_near(spline_start, corner);
    assert_point_near(spline_end, point(2.0, 0.0));
    let SemanticGeometry::Line { start, end } = stored_geometry(&app, 2) else {
        panic!("expected the trimmed LINE");
    };
    assert_point_near(start, corner);
    assert_point_near(end, point(2.0, 0.5));
}
#[test]
pub(crate) fn fillet_spline_trim_off_leaves_both_objects_untouched() {
    let (mut app, mut session) = curve_app(arch(), line(point(-2.0, 3.0), point(4.0, 3.0)));
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    session.drafting_extras.corner_modes_mut().set_trim(false);
    let spline_before = db_entity(&app, 1);
    let line_before = db_entity(&app, 2);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, point(0.5, 0.75), point(3.0, 3.0)),
    )
    .expect("trim-off spline fillet is supported");
    assert_eq!(outcome.objects.len(), 1, "only the joining ARC is created");
    assert_eq!(db_entity(&app, 1).geometry, spline_before.geometry);
    assert_eq!(db_entity(&app, 2).geometry, line_before.geometry);
    assert_eq!(
        db_entity(&app, 1).object.revision,
        spline_before.object.revision
    );
    assert_eq!(
        db_entity(&app, 2).object.revision,
        line_before.object.revision
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
}
#[test]
pub(crate) fn fillet_spline_ellipse_trims_both_profiled_curves() {
    // The ellipse a = 1, b = 0.5 about (1, 4) reaches (1, 3.5) at its lowest
    // point. The radius-1.25 fillet centred (1, 2.25) is tangent to the arch apex
    // (1, 1) and to that ellipse point.
    let (mut app, mut session) = curve_app(
        arch(),
        SemanticGeometry::Ellipse {
            center: point(1.0, 4.0),
            normal: p3(0.0, 0.0, 1.0),
            major_axis: p3(1.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
    );
    set_number(&mut session, ToolParameter::FilletRadius, 1.25);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        // The ellipse pick is just off its lowest point along the sweep.
        fillet(1, 2, point(0.5, 0.75), point(1.2, 3.455)),
    )
    .expect("a spline↔ellipse fillet is supported");
    assert_eq!(outcome.objects.len(), 3, "both trims + the inserted ARC");
    assert_eq!(revision(&app).0, rev.0 + 1);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let (center, radius, start, sweep) = arc_data(&app, outcome.objects[2].0);
    assert_point_near(center, point(1.0, 2.25));
    assert!((radius - 1.25).abs() < 1e-9, "{radius}");
    assert_point_near(point_at(center, radius, start), point(1.0, 1.0));
    assert_point_near(point_at(center, radius, start + sweep), point(1.0, 3.5));

    let (_, _, spline_end) = spline_data(&app, 1);
    assert_point_near(spline_end, point(1.0, 1.0));
}
#[test]
pub(crate) fn fillet_two_splines_zero_radius_trims_both_to_their_intersection() {
    // A degree-1 spline is a straight segment, so this is the spline↔spline branch
    // of the sharp corner: the two splines cross at x = 1 ± √0.5 (numeric
    // intersection, accepted within the declared 1e-7 relative tolerance).
    let flat = SemanticGeometry::Spline {
        degree: 1,
        knots: Vec::new(),
        control_points: vec![p3(0.0, 0.5, 0.0), p3(2.0, 0.5, 0.0)],
        weights: Vec::new(),
        closed: false,
    };
    let (mut app, mut session) = curve_app(arch(), flat);
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, point(0.5, 0.75), point(0.5, 0.5)),
    )
    .expect("the R=0 sharp corner of two splines is supported");
    assert_eq!(outcome.objects.len(), 2, "only the two trimmed splines");
    assert_eq!(revision(&app).0, rev.0 + 1);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let corner = point(1.0 - 0.5_f64.sqrt(), 0.5);
    let (_, arch_start, arch_end) = spline_data(&app, 1);
    for (label, actual, expected) in [
        ("arch start", arch_start, corner),
        ("arch end", arch_end, point(2.0, 0.0)),
    ] {
        assert!(
            (actual.x - expected.x).abs() < 1e-6
                && (actual.y - expected.y).abs() < 1e-6
                && (actual.z - expected.z).abs() < 1e-6,
            "{label} ({}, {}) != ({}, {})",
            actual.x,
            actual.y,
            expected.x,
            expected.y
        );
    }
    let (degree, flat_start, flat_end) = spline_data(&app, 2);
    assert_eq!(degree, 1, "the sub-curve keeps the source degree");
    for (label, actual, expected) in [
        ("flat start", flat_start, corner),
        ("flat end", flat_end, point(2.0, 0.5)),
    ] {
        assert!(
            (actual.x - expected.x).abs() < 1e-6
                && (actual.y - expected.y).abs() < 1e-6
                && (actual.z - expected.z).abs() < 1e-6,
            "{label} ({}, {}) != ({}, {})",
            actual.x,
            actual.y,
            expected.x,
            expected.y
        );
    }
}
#[test]
pub(crate) fn fillet_spline_circle_zero_radius_trims_only_the_spline_to_the_intersection() {
    // Circle (1, 0.75) r = 1 crosses the arch at x = 1 ± √0.75 (y = 0.25). R = 0
    // trims to the left crossing and never trims the CIRCLE.
    let (mut app, mut session) = curve_app(arch(), circle(point(1.0, 0.75), 1.0));
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    let circle_before = db_entity(&app, 2);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, point(0.5, 0.75), point(0.0, 0.75)),
    )
    .expect("the R=0 sharp corner of a spline↔circle pair is supported");
    assert_eq!(outcome.objects.len(), 1, "only the spline is trimmed");
    assert_eq!(revision(&app).0, rev.0 + 1);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let circle_after = db_entity(&app, 2);
    assert_eq!(circle_after.geometry, circle_before.geometry);
    assert_eq!(circle_after.object.revision, circle_before.object.revision);

    let corner = point(1.0 - 0.75_f64.sqrt(), 0.25);
    let (_, spline_start, spline_end) = spline_data(&app, 1);
    for (label, actual, expected) in [
        ("spline start", spline_start, corner),
        ("spline end", spline_end, point(2.0, 0.0)),
    ] {
        assert!(
            (actual.x - expected.x).abs() < 1e-6
                && (actual.y - expected.y).abs() < 1e-6
                && (actual.z - expected.z).abs() < 1e-6,
            "{label} ({}, {}) != ({}, {})",
            actual.x,
            actual.y,
            expected.x,
            expected.y
        );
    }
}
#[test]
pub(crate) fn fillet_spline_ellipse_zero_radius_trims_both_to_the_intersection() {
    // The straight degree-1 spline y = 0.5 crosses the ellipse a = 1, b = 0.5 about
    // (1, 0.25) at x = 1 ± √0.75. R = 0 trims both (the ellipse keeps its pick side
    // [0, 150°]) and inserts nothing.
    let flat = SemanticGeometry::Spline {
        degree: 1,
        knots: Vec::new(),
        control_points: vec![p3(0.0, 0.5, 0.0), p3(2.0, 0.5, 0.0)],
        weights: Vec::new(),
        closed: false,
    };
    let (mut app, mut session) = curve_app(
        flat,
        SemanticGeometry::Ellipse {
            center: point(1.0, 0.25),
            normal: p3(0.0, 0.0, 1.0),
            major_axis: p3(1.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
    );
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, point(0.5, 0.5), point(0.5, 0.683_012_7)),
    )
    .expect("the R=0 sharp corner of a spline↔ellipse pair is supported");
    assert_eq!(outcome.objects.len(), 2, "both trims, no joining ARC");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let corner = point(1.0 - 0.75_f64.sqrt(), 0.5);
    let (_, spline_start, spline_end) = spline_data(&app, 1);
    assert!((spline_start.x - corner.x).abs() < 1e-6);
    assert!((spline_start.y - corner.y).abs() < 1e-6);
    assert_point_near(spline_end, point(2.0, 0.5));

    let SemanticGeometry::Ellipse { start, sweep, .. } = stored_geometry(&app, 2) else {
        panic!("expected the trimmed ELLIPSE");
    };
    assert_angle_near(start, 0.0);
    assert_angle_near(sweep, 5.0 * std::f64::consts::PI / 6.0);
}
#[test]
pub(crate) fn fillet_spline_refusals_are_named_and_write_nothing() {
    // A spline whose control polygon is not planar has no +Z construction.
    let non_planar = quadratic([p3(0.0, 0.0, 0.0), p3(1.0, 2.0, 0.5), p3(2.0, 0.0, 0.0)]);
    let (mut app, mut session) = curve_app(non_planar, line(point(-2.0, 3.0), point(4.0, 3.0)));
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    assert_unsupported(
        &mut app,
        &mut session,
        fillet(1, 2, point(0.5, 0.75), point(3.0, 3.0)),
        "FILLET.unsupported_plane",
    );

    // No radius of 0.1 can touch both: the arch's apex is 2 away from the line.
    let (mut app, mut session) = curve_app(arch(), line(point(-2.0, 3.0), point(4.0, 3.0)));
    set_number(&mut session, ToolParameter::FilletRadius, 0.1);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(0.5, 0.75), point(3.0, 3.0)),
        "FILLET.no_tangent_arc",
    );

    // A pick on the tangent point selects neither side of the spline trim.
    let (mut app, mut session) = curve_app(arch(), line(point(-2.0, 3.0), point(4.0, 3.0)));
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(1.0, 1.0), point(3.0, 3.0)),
        "FILLET.pick_at_tangent",
    );

    // R = 0 needs a real intersection: the arch (max y = 1) never meets this circle.
    let (mut app, mut session) = curve_app(arch(), circle(point(1.0, 4.0), 1.0));
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(0.5, 0.75), point(1.0, 3.0)),
        "FILLET.no_corner_intersection",
    );

    // R = 0 with trim off would create nothing, so it is refused by name.
    let (mut app, mut session) = curve_app(arch(), line(point(0.0, 0.5), point(2.0, 0.5)));
    set_number(&mut session, ToolParameter::FilletRadius, 0.0);
    session.drafting_extras.corner_modes_mut().set_trim(false);
    assert_refused(
        &mut app,
        &mut session,
        fillet(1, 2, point(0.5, 0.75), point(0.5, 0.5)),
        "FILLET.trim_off_no_arc",
    );

    // A participant that is not a curve at all still names the pair: a 2D
    // polyline is the separate FILLET POLYLINE command.
    let (mut app, mut session) = curve_app(
        arch(),
        SemanticGeometry::Polyline {
            points: vec![
                point(0.0, 0.0),
                point(2.0, 0.0),
                point(2.0, 2.0),
                point(0.0, 2.0),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
    );
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    assert_unsupported(
        &mut app,
        &mut session,
        fillet(1, 2, point(0.5, 0.75), point(2.0, 1.0)),
        "FILLET.unsupported_pair",
    );
}
