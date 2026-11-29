#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_elliptical_arc_target_keeps_the_two_complementary_arcs() {
    // A quarter ellipse from eccentric angle 0 to π/2 (major 5, ratio 0.5 ⇒
    // minor 2.5). The picks project to u = 1/3 and u = 1/2 of the arc's own
    // sweep, so the removed span is [1/3, 1/2] and the kept pieces are
    // [0, 1/3] (sweep π/6) and [1/2, 1] (start π/4, sweep π/4).
    let source = part(
        1,
        SemanticGeometry::Ellipse {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            major_axis: p3(5.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        },
        LayerId(0),
        SpaceId::Model,
        "AcDbEllipse",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let outcome = break_at(
        &mut app,
        &mut session,
        1,
        point(5.0 * (std::f64::consts::PI / 6.0).cos(), 2.5 * 0.5),
        point(
            5.0 * (std::f64::consts::PI / 4.0).cos(),
            2.5 * (std::f64::consts::PI / 4.0).sin(),
        ),
    )
    .expect("the elliptical arc breaks into two arcs");
    assert_eq!(outcome.objects.len(), 2, "two kept pieces");
    assert_eq!(
        outcome.objects[0],
        ObjectId(1),
        "the source stays the first piece"
    );
    assert_eq!(entity_count(&app), 2, "two elliptical arcs");

    let first = entity(&app, 1);
    assert_eq!(first.object.type_key, "AcDbEllipse");
    match &first.geometry {
        SemanticGeometry::Ellipse { start, sweep, .. } => {
            assert!(near(*start, 0.0), "first piece starts at the arc start");
            assert!(
                near(*sweep, std::f64::consts::FRAC_PI_2 / 3.0),
                "first piece keeps [0, 1/3], got {sweep}"
            );
        }
        other => panic!("expected the first kept elliptical arc, got {other:?}"),
    }

    let second = entity(&app, outcome.objects[1].0);
    assert_eq!(second.object.type_key, "AcDbEllipse");
    match &second.geometry {
        SemanticGeometry::Ellipse { start, sweep, .. } => {
            assert!(
                near(*start, std::f64::consts::FRAC_PI_4),
                "second piece starts at u2, got {start}"
            );
            assert!(
                near(*sweep, std::f64::consts::FRAC_PI_4),
                "second piece keeps [1/2, 1], got {sweep}"
            );
        }
        other => panic!("expected the second kept elliptical arc, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 1, "one undo step");
}
#[test]
pub(crate) fn an_elliptical_arc_pick_outside_its_sweep_is_refused_by_name() {
    let source = part(
        1,
        SemanticGeometry::Ellipse {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            major_axis: p3(5.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        },
        LayerId(0),
        SpaceId::Model,
        "AcDbEllipse",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let before_revision = revision(&app);
    // Eccentric angle π is u = 2, outside the quarter arc's own [0, 1] span.
    let error = break_at(&mut app, &mut session, 1, point(-5.0, 0.0), point(0.0, 2.5))
        .expect_err("a pick outside the elliptical arc's sweep is refused");
    assert!(
        refusal_message(error).contains("break.pick_outside_span"),
        "expected the named outside-span refusal"
    );
    assert_unchanged(&app, before_revision, 1);
}
#[test]
pub(crate) fn spline_break_leaves_two_splines_or_a_named_refusal_that_writes_nothing() {
    let fit = vec![
        point(0.0, 0.0),
        point(1.0, 2.0),
        point(2.5, 2.5),
        point(4.0, 1.0),
        point(5.5, -1.0),
    ];
    let (knots, control_points) =
        crate::draw_tool::spline_control_points(&fit).expect("a valid fit spline");
    let weights = vec![1.0; control_points.len()];
    let spline = SemanticGeometry::Spline {
        degree: cad_geometry::FIT_SPLINE_DEGREE,
        knots,
        control_points,
        weights,
        closed: false,
    };
    let source = spline_entity(1, spline, 0);
    let (mut app, mut session) = app_with(vec![source]);

    match break_at(&mut app, &mut session, 1, point(1.0, 2.0), point(4.0, 1.0)) {
        Ok(outcome) => {
            assert_eq!(outcome.objects.len(), 2, "two SPLINE pieces");
            match &entity(&app, 1).geometry {
                SemanticGeometry::Spline { degree, .. } => assert_eq!(*degree, 3),
                other => panic!("expected first SPLINE piece, got {other:?}"),
            }
            let second = entity(&app, outcome.objects[1].0);
            match &second.geometry {
                SemanticGeometry::Spline { degree, .. } => assert_eq!(*degree, 3),
                other => panic!("expected second SPLINE piece, got {other:?}"),
            }
            assert_eq!(undo_depth(&app), 1);
        }
        Err(error) => {
            let message = refusal_message(error);
            assert!(
                message.starts_with("break.degenerate_piece"),
                "only the documented with_span refusal is allowed, got {message}"
            );
            assert_eq!(undo_depth(&app), 0, "a refused break writes nothing");
            assert_eq!(entity_count(&app), 1);
        }
    }
}
#[test]
pub(crate) fn zero_span_is_a_named_refusal_that_writes_nothing() {
    let source = line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0);
    let (mut app, mut session) = app_with(vec![source]);
    let before_revision = revision(&app);
    let error = break_at(&mut app, &mut session, 1, point(5.0, 0.0), point(5.0, 0.0))
        .expect_err("same point twice is a zero span");
    assert_invalid(error, "break.zero_span");
    assert_unchanged(&app, before_revision, 1);
}
#[test]
pub(crate) fn whole_curve_is_a_named_refusal_that_writes_nothing() {
    let source = line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0);
    let (mut app, mut session) = app_with(vec![source]);
    let before_revision = revision(&app);
    let error = break_at(&mut app, &mut session, 1, point(0.0, 0.0), point(10.0, 0.0))
        .expect_err("the picks span the whole curve");
    assert_invalid(error, "break.whole_curve");
    assert_unchanged(&app, before_revision, 1);
}
#[test]
pub(crate) fn an_off_object_second_pick_is_projected_onto_the_curve() {
    // The second point (20, 0) lies beyond the line's end; AutoCAD projects it to
    // the nearest point of the curve, so it is the endpoint and the kept piece is
    // [0, 5].
    let source = line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0);
    let (mut app, mut session) = app_with(vec![source]);
    let outcome = break_at(&mut app, &mut session, 1, point(5.0, 0.0), point(20.0, 0.0))
        .expect("an off-object second pick is projected");
    assert_eq!(outcome.objects.len(), 1, "only the [0, 5] piece remains");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start.x, 0.0) && near(end.x, 5.0), "{start:?} {end:?}");
        }
        other => panic!("expected one LINE, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn an_off_object_first_pick_is_still_refused() {
    // The first pick is the entity pick: it must project inside an open target's
    // own span, so a click beyond the curve is a named refusal.
    let source = line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0);
    let (mut app, mut session) = app_with(vec![source]);
    let before_revision = revision(&app);
    let error = break_at(&mut app, &mut session, 1, point(20.0, 0.0), point(5.0, 0.0))
        .expect_err("the first pick is outside the line's own span");
    assert_invalid(error, "break.pick_outside_span");
    assert_unchanged(&app, before_revision, 1);
}
#[test]
pub(crate) fn break_f_first_point_override_uses_the_payload_first_point() {
    // The target ref and `first` are independent: this is the F override shape,
    // where the first break point is not the entity-pick point.
    let source = line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0);
    let (mut app, mut session) = app_with(vec![source]);
    let outcome = break_at(&mut app, &mut session, 1, point(2.0, 0.0), point(7.0, 0.0))
        .expect("the override first point drives the break");
    assert_eq!(outcome.objects.len(), 2);
    let first = entity(&app, 1);
    match &first.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start.x, 0.0) && near(end.x, 2.0), "{start:?} {end:?}");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    let second = entity(&app, EntityId(outcome.objects[1].0).0);
    match &second.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start.x, 7.0) && near(end.x, 10.0), "{start:?} {end:?}");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn open_polyline_break_keeps_the_two_complementary_chains() {
    let source = part(
        1,
        SemanticGeometry::Polyline {
            points: vec![
                point(0.0, 0.0),
                point(4.0, 0.0),
                point(4.0, 4.0),
                point(0.0, 4.0),
            ],
            bulges: vec![0.0; 3],
            closed: false,
            width: 0.0,
        },
        LayerId(0),
        SpaceId::Model,
        "AcDbPolyline",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let before_count = entity_count(&app);
    let before_revision = revision(&app);
    let outcome = break_at(&mut app, &mut session, 1, point(2.0, 0.0), point(4.0, 2.0))
        .expect("the open polyline breaks");
    assert_eq!(outcome.objects.len(), 2);
    let first = entity(&app, 1);
    match &first.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: false,
            ..
        } => {
            assert_eq!(points.len(), 2);
            assert!(near(points[0].x, 0.0) && near(points[1].x, 2.0));
            assert_eq!(bulges, &vec![0.0]);
        }
        other => panic!("expected the first polyline piece, got {other:?}"),
    }
    let second = entity(&app, EntityId(outcome.objects[1].0).0);
    match &second.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: false,
            ..
        } => {
            assert_eq!(points.len(), 3);
            assert!(near(points[0].x, 4.0) && near(points[0].y, 2.0));
            assert!(near(points[2].x, 0.0) && near(points[2].y, 4.0));
            assert_eq!(bulges, &vec![0.0, 0.0]);
        }
        other => panic!("expected the second polyline piece, got {other:?}"),
    }
    assert_eq!(first.object.type_key, "AcDbPolyline");
    assert_eq!(entity_count(&app), before_count + 1);
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("the polyline break is undoable");
    assert_eq!(entity_count(&app), before_count);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn polyline_break_splits_a_bulged_segment_and_keeps_both_bulges() {
    let source = part(
        1,
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 4.0)],
            bulges: vec![0.5, 0.0],
            closed: false,
            width: 0.0,
        },
        LayerId(0),
        SpaceId::Model,
        "AcDbPolyline",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    // The arc midpoint of the first (bulged) segment.
    let SemanticGeometry::Arc {
        center,
        normal,
        radius,
        start,
        sweep,
    } = cad_geometry::bulge_arc_geometry(point(0.0, 0.0), point(4.0, 0.0), 0.5, p3(0.0, 0.0, 1.0))
        .expect("the bulged segment resolves")
    else {
        panic!("expected an arc");
    };
    let (ax, ay, _) = cad_geometry::arbitrary_axis(normal);
    let angle = start + sweep * 0.5;
    let midpoint = Point3 {
        x: center.x + ax.x * radius * angle.cos() + ay.x * radius * angle.sin(),
        y: center.y + ax.y * radius * angle.cos() + ay.y * radius * angle.sin(),
        z: center.z + ax.z * radius * angle.cos() + ay.z * radius * angle.sin(),
    };
    let outcome = break_at(&mut app, &mut session, 1, midpoint, point(4.0, 2.0))
        .expect("the bulged polyline breaks");
    let first = entity(&app, 1);
    match &first.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: false,
            ..
        } => {
            assert_eq!(points.len(), 2);
            assert!(near(points[1].x, midpoint.x) && near(points[1].y, midpoint.y));
            let half = (4.0 * 0.5_f64.atan() * 0.5 / 4.0).tan();
            assert!((bulges[0] - half).abs() <= 1e-9, "{}", bulges[0]);
        }
        other => panic!("expected the first polyline piece, got {other:?}"),
    }
    let second = entity(&app, EntityId(outcome.objects[1].0).0);
    match &second.geometry {
        SemanticGeometry::Polyline { points, bulges, .. } => {
            assert_eq!(points.len(), 2);
            assert!(near(points[0].x, 4.0) && near(points[0].y, 2.0));
            assert_eq!(bulges, &vec![0.0]);
        }
        other => panic!("expected the second polyline piece, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn closed_polyline_break_becomes_one_open_polyline_starting_at_the_second_pick() {
    let source = part(
        1,
        SemanticGeometry::Polyline {
            points: vec![
                point(0.0, 0.0),
                point(4.0, 0.0),
                point(4.0, 4.0),
                point(0.0, 4.0),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
        LayerId(0),
        SpaceId::Model,
        "AcDbPolyline",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let before_count = entity_count(&app);
    let before_revision = revision(&app);
    let outcome = break_at(&mut app, &mut session, 1, point(4.0, 2.0), point(2.0, 0.0))
        .expect("the closed polyline breaks");
    assert_eq!(outcome.objects, vec![ObjectId(1)], "one open piece only");
    let source = entity(&app, 1);
    match &source.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: false,
            ..
        } => {
            assert_eq!(points.len(), 3, "(2,0) -> (4,0) -> (4,2)");
            assert!(near(points[0].x, 2.0) && near(points[0].y, 0.0));
            assert!(near(points[1].x, 4.0) && near(points[1].y, 0.0));
            assert!(near(points[2].x, 4.0) && near(points[2].y, 2.0));
            assert_eq!(bulges, &vec![0.0, 0.0]);
        }
        other => panic!("expected the kept open polyline, got {other:?}"),
    }
    assert_eq!(source.object.type_key, "AcDbPolyline");
    assert_eq!(entity_count(&app), before_count, "no second entity");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);
}
