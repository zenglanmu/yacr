#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn closed_objects_are_refused_and_open_curves_are_supported() {
    // Circles and full ellipses have no ends, so LENGTHEN refuses them by name.
    let circle = curve_entity(
        1,
        LayerId(0),
        SemanticGeometry::Circle {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 3.0,
        },
        "AcDbCircle",
        0,
    );
    let (mut app, mut session) = app_with(vec![circle]);
    set_mode_value(&mut session, DELTA, 1.0);
    let error = lengthen(&mut app, &mut session, vec![ref_of(1)]).expect_err("CIRCLE is refused");
    assert_invalid(error, "lengthen.closed");
    assert_eq!(undo_depth(&app), 0);

    let closed_polyline = curve_entity(
        1,
        LayerId(0),
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 4.0)],
            bulges: vec![0.0; 3],
            closed: true,
            width: 0.0,
        },
        "AcDbPolyline",
        0,
    );
    let (mut app, mut session) = app_with(vec![closed_polyline]);
    set_mode_value(&mut session, DELTA, 1.0);
    let error = lengthen(&mut app, &mut session, vec![ref_of(1)])
        .expect_err("a closed polyline is refused");
    assert_invalid(error, "lengthen.closed");
    assert_eq!(undo_depth(&app), 0);

    let full_ellipse = curve_entity(
        1,
        LayerId(0),
        SemanticGeometry::Ellipse {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            major_axis: p3(4.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: TAU,
        },
        "AcDbEllipse",
        0,
    );
    let (mut app, mut session) = app_with(vec![full_ellipse]);
    set_mode_value(&mut session, DELTA, 1.0);
    let error =
        lengthen(&mut app, &mut session, vec![ref_of(1)]).expect_err("a full ellipse is refused");
    assert_invalid(error, "lengthen.closed");
    assert_eq!(undo_depth(&app), 0);

    // An open polyline is supported: delta +1 extends the end by one unit.
    let open_polyline = curve_entity(
        1,
        LayerId(0),
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(4.0, 0.0)],
            bulges: vec![0.0],
            closed: false,
            width: 0.0,
        },
        "AcDbPolyline",
        0,
    );
    let (mut app, mut session) = app_with(vec![open_polyline]);
    set_mode_value(&mut session, DELTA, 1.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("an open polyline lengthens");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Polyline { points, .. } => {
            assert!(near(points.last().unwrap().x, 5.0), "{:?}", points);
        }
        other => panic!("expected a Polyline, got {other:?}"),
    }

    // An open spline is supported in both directions now: growing appends one
    // straight tangent span (the policy and its geometry are pinned by `mod
    // spline`, lengthen_spline.rs), shrinking keeps the exact sub-curve.
    let fit = vec![
        point(0.0, 0.0),
        point(1.0, 2.0),
        point(2.5, 2.5),
        point(4.0, 1.0),
        point(5.5, -1.0),
    ];
    let (knots, control_points) =
        crate::draw_tool::spline_control_points(&fit).expect("a valid fit spline");
    let spline = SemanticGeometry::Spline {
        degree: cad_geometry::FIT_SPLINE_DEGREE,
        knots,
        control_points,
        weights: vec![1.0; fit.len()],
        closed: false,
    };
    let (mut app, mut session) =
        app_with(vec![curve_entity(1, LayerId(0), spline, "AcDbSpline", 0)]);
    set_mode_value(&mut session, DELTA, 1.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("the open spline extends");
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn spline_trim_keeps_an_exact_sub_curve() {
    let fit = vec![
        point(0.0, 0.0),
        point(1.0, 2.0),
        point(2.5, 2.5),
        point(4.0, 1.0),
        point(5.5, -1.0),
    ];
    let (knots, control_points) =
        crate::draw_tool::spline_control_points(&fit).expect("a valid fit spline");
    let spline = SemanticGeometry::Spline {
        degree: cad_geometry::FIT_SPLINE_DEGREE,
        knots,
        control_points,
        weights: vec![1.0; fit.len()],
        closed: false,
    };
    let (mut app, mut session) =
        app_with(vec![curve_entity(1, LayerId(0), spline, "AcDbSpline", 0)]);
    set_mode_value(&mut session, PERCENT, 50.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("50% of the spline is kept");
    assert!(matches!(
        entity(&app, 1).geometry,
        SemanticGeometry::Spline { .. }
    ));
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn lengthen_needs_exactly_one_selected_curve() {
    let (mut app, mut session) = app_with(vec![line_source()]);
    set_mode_value(&mut session, DELTA, 1.0);
    for refs in [Vec::new(), vec![ref_of(1), ref_of(1)]] {
        let count = refs.len();
        let error = lengthen(&mut app, &mut session, refs).expect_err("exactly one ref is needed");
        assert_invalid(error, "lengthen.needs_one");
        assert_eq!(undo_depth(&app), 0, "{count} refs: no transaction");
    }
}
#[test]
pub(crate) fn an_invalid_mode_or_amount_is_refused_defensively() {
    let cases: Vec<(&str, Option<f64>, Option<f64>)> = vec![
        ("fractional mode", Some(0.5), Some(1.0)),
        ("NaN mode", Some(f64::NAN), Some(1.0)),
        ("zero amount", Some(DELTA), Some(0.0)),
        ("NaN amount", Some(DELTA), Some(f64::NAN)),
        ("negative percent", Some(PERCENT), Some(-50.0)),
        ("zero total", Some(TOTAL), Some(0.0)),
    ];
    for (label, mode, value) in cases {
        let (mut app, mut session) = app_with(vec![line_source()]);
        if let Some(mode) = mode {
            session.force_tool_parameter(ToolParameter::LengthenMode, ToolValue::Number(mode));
        }
        if let Some(value) = value {
            session.force_tool_parameter(ToolParameter::LengthenValue, ToolValue::Number(value));
        }
        let error =
            lengthen(&mut app, &mut session, vec![ref_of(1)]).expect_err("invalid settings refuse");
        assert_invalid(error, "lengthen.invalid_value");
        assert_eq!(undo_depth(&app), 0, "{label}: no transaction");
        assert_eq!(entity_count(&app), 1, "{label}: nothing written");
    }
    // Mode 3 (Dynamic) is a valid channel value, but the static `Lengthen`
    // payload has no points to project; it is a named payload refusal.
    let (mut app, mut session) = app_with(vec![line_source()]);
    session.force_tool_parameter(ToolParameter::LengthenMode, ToolValue::Number(3.0));
    let error = lengthen(&mut app, &mut session, vec![ref_of(1)])
        .expect_err("the static payload cannot resolve the dynamic mode");
    assert_invalid(error, "lengthen.invalid_payload");
    assert_eq!(
        undo_depth(&app),
        0,
        "dynamic static payload: no transaction"
    );

    // The typed channel itself refuses the remaining invalid values.
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    assert!(session
        .set_tool_parameter(ToolParameter::LengthenMode, ToolValue::Number(4.0))
        .is_err());
    assert!(session
        .set_tool_parameter(ToolParameter::LengthenValue, ToolValue::Number(0.0))
        .is_err());
}
#[test]
pub(crate) fn lengthen_is_one_undo_step_and_undo_restores_the_original_geometry() {
    let (mut app, mut session) = app_with(vec![line_source()]);
    set_mode_value(&mut session, DELTA, 1.0);
    let before_count = entity_count(&app);

    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("the line lengthens");
    assert!(near(geometry_length(&entity(&app, 1).geometry), 6.0));
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("the lengthen is undoable");
    assert_eq!(entity_count(&app), before_count);
    assert_eq!(undo_depth(&app), 0);
    match &entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                near(start.x, 0.0) && near(end.x, 5.0),
                "original line restored"
            );
        }
        other => panic!("expected the original LINE, got {other:?}"),
    }
}
#[test]
pub(crate) fn viewer_mode_refuses_lengthen() {
    let (mut app, mut session) = viewer_app_with(vec![line_source()]);
    let before_revision = revision(&app);
    let error =
        lengthen(&mut app, &mut session, vec![ref_of(1)]).expect_err("LENGTHEN is Work-only");
    assert!(
        matches!(error, CadError::PermissionDenied),
        "expected PermissionDenied, got {error:?}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_missing_target_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![line_source()]);
    set_mode_value(&mut session, DELTA, 1.0);
    let error = lengthen(&mut app, &mut session, vec![ref_of(99)]).expect_err("99 does not exist");
    assert_invalid(error, "lengthen.target_missing");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_sub_element_reference_is_not_addressable() {
    let (mut app, mut session) = app_with(vec![line_source()]);
    set_mode_value(&mut session, DELTA, 1.0);
    let mut reference = ref_of(1);
    reference.sub_element = Some(cad_domain::SubElementId {
        source_key: "edge".into(),
        topology_revision: Revision(0),
    });
    let error = lengthen(&mut app, &mut session, vec![reference])
        .expect_err("a sub-element is not addressable");
    assert_invalid(error, "lengthen.not_addressable");
    assert_eq!(undo_depth(&app), 0);
}
pub(crate) fn select_one(session: &mut SessionState, entity: u128) {
    session.selection.replace([ref_of(entity)]);
}
pub(crate) fn lengthen_dynamic(
    app: &mut Application,
    session: &mut SessionState,
    entity: u128,
    pick: Point3,
    new_end: Point3,
) -> CadResult<CommandOutcome> {
    select_one(session, entity);
    execute(
        app,
        session,
        CommandId::Lengthen,
        CommandPayload::Points(vec![pick, new_end]),
    )
}
/// The static DE/PER/TOT shape: one pick selects the end that moves.
pub(crate) fn lengthen_static_pick(
    app: &mut Application,
    session: &mut SessionState,
    entity: u128,
    pick: Point3,
) -> CadResult<CommandOutcome> {
    select_one(session, entity);
    execute(
        app,
        session,
        CommandId::Lengthen,
        CommandPayload::Points(vec![pick]),
    )
}
#[test]
pub(crate) fn a_static_pick_moves_the_endpoint_nearest_it() {
    // Pick near the START: the start moves and the end stays at x = 5.
    let (mut app, mut session) = app_with(vec![line_source()]);
    set_mode_value(&mut session, DELTA, 2.0);
    lengthen_static_pick(&mut app, &mut session, 1, point(1.0, 0.0))
        .expect("delta from the nearest endpoint");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start.x, -2.0), "start moved: {start:?}");
            assert!(near(end.x, 5.0), "end kept: {end:?}");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    assert!(near(geometry_length(&entity(&app, 1).geometry), 7.0));

    // Pick near the END: the end moves, the start stays.
    let (mut app, mut session) = app_with(vec![line_source()]);
    set_mode_value(&mut session, PERCENT, 50.0);
    lengthen_static_pick(&mut app, &mut session, 1, point(4.0, 0.0))
        .expect("percent from the nearest endpoint");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start.x, 0.0), "start kept: {start:?}");
            assert!(near(end.x, 2.5), "end shortened to half: {end:?}");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
}
#[test]
pub(crate) fn total_on_an_arc_measured_from_the_nearest_pick_keeps_the_far_end() {
    let source = curve_entity(
        1,
        LayerId(0),
        arc_geometry(point(0.0, 0.0), 5.0, 0.0, std::f64::consts::FRAC_PI_2),
        "AcDbArc",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_mode_value(&mut session, TOTAL, 45.0);
    // The pick is at the start (5, 0), so the start moves back from the end.
    lengthen_static_pick(&mut app, &mut session, 1, point(5.0, 0.0))
        .expect("total angle from the nearest endpoint");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Arc { start, sweep, .. } => {
            assert!(near(*sweep, std::f64::consts::FRAC_PI_4), "{sweep}");
            assert!(near(*start, std::f64::consts::FRAC_PI_4), "{start}");
        }
        other => panic!("expected an ARC, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_static_polyline_pick_trims_the_near_end_and_keeps_the_far_length() {
    let source = curve_entity(
        1,
        LayerId(0),
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 4.0)],
            bulges: vec![0.0, 0.0],
            closed: false,
            width: 0.0,
        },
        "AcDbPolyline",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_mode_value(&mut session, DELTA, -3.0);
    lengthen_static_pick(&mut app, &mut session, 1, point(0.0, 0.0))
        .expect("trim from the nearest end");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Polyline { points, .. } => {
            assert!(
                near(points[0].x, 3.0) && near(points[0].y, 0.0),
                "{:?}",
                points[0]
            );
            assert!(
                near(points[1].x, 4.0) && near(points[1].y, 0.0),
                "{:?}",
                points[1]
            );
            assert!(near(points[2].y, 4.0), "{:?}", points[2]);
        }
        other => panic!("expected a Polyline, got {other:?}"),
    }
}
#[test]
pub(crate) fn an_elliptical_arc_static_pick_moves_the_nearest_end() {
    let source = curve_entity(
        1,
        LayerId(0),
        SemanticGeometry::Ellipse {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            major_axis: p3(5.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        },
        "AcDbEllipse",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_mode_value(&mut session, DELTA, 1.0);
    lengthen_static_pick(&mut app, &mut session, 1, point(5.0, 0.0))
        .expect("delta from the nearest ellipse end");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Ellipse { start, sweep, .. } => {
            assert!(*sweep > std::f64::consts::FRAC_PI_2, "{sweep}");
            assert!(*start < 0.0, "the start moved back: {start}");
        }
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 1);
}
