#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_bulged_polyline_is_divided_by_its_exact_arc_length() {
    // First segment: chord 4 with bulge 0.5 (arc length r·θ). Second: straight 4.
    // The half-total mark therefore lies on the first arc, not on the vertex.
    let source = curve_entity(
        1,
        LayerId(0),
        polyline_geometry(
            vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 4.0)],
            vec![0.5, 0.0],
            false,
        ),
        "AcDbPolyline",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_segments(&mut session, 2.0);
    divide(&mut app, &mut session, vec![ref_of(1)]).expect("the bulged polyline divides");

    let marks = point_positions(&app);
    assert_eq!(marks.len(), 1);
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
    let arc_length = radius * sweep.abs();
    let total = arc_length + 4.0;
    let fraction = (total * 0.5) / arc_length;
    let (ax, ay, _) = cad_geometry::arbitrary_axis(normal);
    let angle = start + sweep * fraction;
    let expected = Point3 {
        x: center.x + ax.x * radius * angle.cos() + ay.x * radius * angle.sin(),
        y: center.y + ax.y * radius * angle.cos() + ay.y * radius * angle.sin(),
        z: center.z + ax.z * radius * angle.cos() + ay.z * radius * angle.sin(),
    };
    assert!(
        near_point(marks[0], expected),
        "mark {:?} != {expected:?} (arc length {arc_length}, total {total})",
        marks[0]
    );
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn a_degenerate_polyline_is_refused_by_name() {
    for (label, points) in [
        ("one vertex", vec![point(0.0, 0.0)]),
        (
            "all vertices coincide",
            vec![point(1.0, 1.0), point(1.0, 1.0)],
        ),
        (
            "non-finite vertex",
            vec![
                point(0.0, 0.0),
                Point3 {
                    x: f64::NAN,
                    y: 0.0,
                    z: 0.0,
                },
            ],
        ),
    ] {
        let source = curve_entity(
            1,
            LayerId(0),
            polyline_geometry(points.clone(), vec![0.0; points.len()], false),
            "AcDbPolyline",
            0,
        );
        let (mut app, mut session) = app_with(vec![source]);
        set_segments(&mut session, 2.0);
        let error = divide(&mut app, &mut session, vec![ref_of(1)])
            .expect_err("a degenerate polyline is refused");
        assert_invalid(error, "divide.degenerate");
        assert_eq!(entity_count(&app), 1, "{label}: nothing written");
        assert_eq!(undo_depth(&app), 0, "{label}: no transaction");
    }
}
#[test]
pub(crate) fn an_out_of_range_segment_count_is_refused_defensively() {
    for segments in [1.0, 1025.0, 2.5, f64::NAN] {
        let source = curve_entity(
            1,
            LayerId(0),
            line_geometry(0.0, 0.0, 9.0, 0.0),
            "AcDbLine",
            0,
        );
        let (mut app, mut session) = app_with(vec![source]);
        // Injected past the typed channel, exactly like the HATCH parameter tests.
        session.force_tool_parameter(ToolParameter::DivideSegments, ToolValue::Number(segments));
        let error = divide(&mut app, &mut session, vec![ref_of(1)])
            .expect_err("an invalid segment count is refused");
        assert_invalid(error, "divide.invalid_segments");
        assert_eq!(entity_count(&app), 1, "{segments}: nothing written");
        assert_eq!(undo_depth(&app), 0, "{segments}: no transaction");
        // The typed channel refuses the same value.
        assert!(
            session
                .set_tool_parameter(ToolParameter::DivideSegments, ToolValue::Number(segments))
                .is_err(),
            "{segments}: the channel must refuse it"
        );
    }
}
#[test]
pub(crate) fn divide_needs_exactly_one_selected_curve() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_segments(&mut session, 3.0);
    for refs in [Vec::new(), vec![ref_of(1), ref_of(1)]] {
        let count = refs.len();
        let error = divide(&mut app, &mut session, refs).expect_err("exactly one ref is required");
        assert_invalid(error, "divide.needs_one");
        assert_eq!(entity_count(&app), 1, "{count} refs: nothing written");
        assert_eq!(undo_depth(&app), 0, "{count} refs: no transaction");
    }
}
#[test]
pub(crate) fn a_linear_spline_is_divided_by_arc_length_not_by_raw_parameter() {
    // A degree-1 clamped spline with two control points is the straight segment
    // (0,0)-(9,0); its equal arc-length marks are therefore 3 and 6.
    let spline = SemanticGeometry::Spline {
        degree: 1,
        knots: vec![0.0, 0.0, 1.0, 1.0],
        control_points: vec![point(0.0, 0.0), point(9.0, 0.0)],
        weights: vec![1.0, 1.0],
        closed: false,
    };
    let source = curve_entity(1, LayerId(0), spline, "AcDbSpline", 0);
    let (mut app, mut session) = app_with(vec![source]);
    set_segments(&mut session, 3.0);
    divide(&mut app, &mut session, vec![ref_of(1)]).expect("the spline divides");
    let marks = point_positions(&app);
    assert_eq!(marks.len(), 2);
    assert!(near_point(marks[0], point(3.0, 0.0)), "{:?}", marks[0]);
    assert!(near_point(marks[1], point(6.0, 0.0)), "{:?}", marks[1]);
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn a_curved_spline_is_accepted_and_places_points_on_the_curve() {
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
    let source = curve_entity(1, LayerId(0), spline, "AcDbSpline", 0);
    let (mut app, mut session) = app_with(vec![source]);
    set_segments(&mut session, 4.0);
    divide(&mut app, &mut session, vec![ref_of(1)]).expect("the spline divides");
    let marks = point_positions(&app);
    assert_eq!(marks.len(), 3, "an open spline places N - 1 marks");
    for (index, mark) in marks.iter().enumerate() {
        assert!(
            mark.x.is_finite() && mark.y.is_finite() && mark.z.is_finite(),
            "mark {index}: {mark:?}"
        );
    }
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn a_full_ellipse_divides_into_equal_arc_length_quadrants() {
    let ellipse = curve_entity(
        1,
        LayerId(0),
        SemanticGeometry::Ellipse {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            major_axis: p3(5.0, 0.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: TAU,
        },
        "AcDbEllipse",
        0,
    );
    let (mut app, mut session) = app_with(vec![ellipse]);
    set_segments(&mut session, 4.0);
    let outcome = divide(&mut app, &mut session, vec![ref_of(1)]).expect("the ellipse divides");
    assert_eq!(outcome.objects.len(), 4, "a periodic curve places N marks");
    let marks = point_positions(&app);
    for (index, expected) in [
        point(5.0, 0.0),
        point(0.0, 2.5),
        point(-5.0, 0.0),
        point(0.0, -2.5),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(
            (marks[index].x - expected.x).abs() < 1e-4
                && (marks[index].y - expected.y).abs() < 1e-4,
            "mark {index}: {:?} != {expected:?}",
            marks[index]
        );
    }
    assert!(matches!(
        entity(&app, 1).geometry,
        SemanticGeometry::Ellipse { .. }
    ));
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn divide_is_one_undo_step_and_undo_removes_the_marks() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_segments(&mut session, 3.0);
    let before_count = entity_count(&app);

    divide(&mut app, &mut session, vec![ref_of(1)]).expect("the line divides");
    assert_eq!(entity_count(&app), before_count + 2);
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("the division is undoable");
    assert_eq!(entity_count(&app), before_count, "both marks removed");
    assert!(point_positions(&app).is_empty(), "no POINT mark survives");
    assert_eq!(undo_depth(&app), 0);
    assert!(matches!(
        entity(&app, 1).geometry,
        SemanticGeometry::Line { .. }
    ));
}
#[test]
pub(crate) fn viewer_mode_refuses_divide() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = viewer_app_with(vec![source]);
    let before_revision = revision(&app);
    let error = divide(&mut app, &mut session, vec![ref_of(1)]).expect_err("DIVIDE is Work-only");
    assert!(
        matches!(error, CadError::PermissionDenied),
        "expected PermissionDenied, got {error:?}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn the_block_align_option_rotates_each_block_to_the_curve_tangent() {
    // A vertical line (0,0)-(0,9) has a +90° tangent at every point, so with
    // Align=Yes each block's local +X direction turns onto +Y.
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 0.0, 9.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = build_with_block(vec![source], "MARK", point(0.0, 0.0));
    set_segments(&mut session, 3.0);
    session
        .set_tool_parameter(ToolParameter::DivideAlignBlock, ToolValue::Flag(true))
        .unwrap();
    session.selection.replace([ref_of(1)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Divide,
        CommandPayload::InsertBlock {
            insertion: point(0.0, 0.0),
            name: "MARK".into(),
            scale: [1.0, 1.0, 1.0],
            rotation_deg: 0.0,
        },
    )
    .expect("the aligned block option divides");
    assert_eq!(outcome.objects.len(), 2);
    let inserts: Vec<DbEntity> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Insert { .. }))
        .map(|entity| DbEntity::clone(entity))
        .collect();
    assert_eq!(inserts.len(), 2);
    for (index, expected) in [point(0.0, 3.0), point(0.0, 6.0)].into_iter().enumerate() {
        let SemanticGeometry::Insert { transform, .. } = &inserts[index].geometry else {
            panic!("expected an INSERT");
        };
        assert!(
            near_point(transform.apply_point(point(0.0, 0.0)), expected),
            "insert {index} lands at {:?}",
            transform.apply_point(point(0.0, 0.0))
        );
        assert!(
            near_point(transform.apply_vector(point(1.0, 0.0)), point(0.0, 1.0)),
            "insert {index} is rotated to the tangent: {:?}",
            transform.apply_vector(point(1.0, 0.0))
        );
        assert!(
            near_point(transform.apply_vector(point(0.0, 1.0)), point(-1.0, 0.0)),
            "uniform scale stays 1 (only rotated)"
        );
    }
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn a_missing_target_is_refused_by_name() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let error = divide(&mut app, &mut session, vec![ref_of(99)]).expect_err("99 does not exist");
    assert_invalid(error, "divide.target_missing");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_sub_element_reference_is_not_addressable() {
    let source = curve_entity(
        1,
        LayerId(0),
        line_geometry(0.0, 0.0, 9.0, 0.0),
        "AcDbLine",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let mut reference = ref_of(1);
    reference.sub_element = Some(cad_domain::SubElementId {
        source_key: "edge".into(),
        topology_revision: Revision(0),
    });
    let error = divide(&mut app, &mut session, vec![reference])
        .expect_err("a sub-element is not addressable");
    assert_invalid(error, "divide.not_addressable");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_non_planar_bulged_polyline_is_refused_by_name() {
    let source = curve_entity(
        1,
        LayerId(0),
        polyline_geometry(
            vec![point(0.0, 0.0), point(4.0, 0.0), p3(4.0, 4.0, 1.0)],
            vec![0.5, 0.0],
            false,
        ),
        "AcDbPolyline",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_segments(&mut session, 2.0);
    let before = revision(&app);
    let error = divide(&mut app, &mut session, vec![ref_of(1)])
        .expect_err("a non-planar bulge has no circular arc");
    assert_unsupported(error, "divide.bulged_segment");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
