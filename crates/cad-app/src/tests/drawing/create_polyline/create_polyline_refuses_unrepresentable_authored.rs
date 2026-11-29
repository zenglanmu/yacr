#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn create_polyline_refuses_unrepresentable_authored_polylines_without_change() {
    // Every authored refusal is named `pline.<reason>` and writes nothing.
    let cases: &[AuthoredPolylineCase] = &[
        (
            "one vertex",
            "pline.too_few_points",
            vec![point(0.0, 0.0)],
            vec![0.0],
            false,
            false,
        ),
        (
            "non-finite vertex",
            "pline.invalid_point",
            vec![point(0.0, 0.0), point(f64::NAN, 1.0)],
            vec![0.0, 0.0],
            false,
            false,
        ),
        (
            "non-finite bulge",
            "pline.non_finite_bulge",
            vec![point(0.0, 0.0), point(2.0, 0.0)],
            vec![f64::INFINITY, 0.0],
            false,
            false,
        ),
        (
            "closed ring with two vertices",
            "pline.closed_too_few_vertices",
            vec![point(0.0, 0.0), point(2.0, 0.0)],
            vec![0.0, 0.0],
            true,
            false,
        ),
        (
            "bulge list of the wrong length",
            "pline.bulge_count",
            vec![point(0.0, 0.0), point(2.0, 0.0), point(2.0, 1.0)],
            vec![0.0],
            false,
            false,
        ),
        (
            "all vertices coincide",
            "pline.degenerate",
            vec![point(4.0, 4.0), point(4.0, 4.0)],
            vec![0.0, 0.0],
            false,
            false,
        ),
        (
            "bulge on a zero-length chord",
            "pline.degenerate_bulge",
            vec![point(0.0, 0.0), point(0.0, 0.0), point(2.0, 0.0)],
            vec![0.5, 0.0, 0.0],
            false,
            false,
        ),
        (
            "bulged polyline off the +Z plane",
            "pline.bulged_non_planar",
            vec![point(0.0, 0.0), point(2.0, 0.0), p3(2.0, 1.0, 3.0)],
            vec![0.5, 0.0, 0.0],
            false,
            true,
        ),
    ];
    for (label, code, points, bulges, closed, unsupported) in cases {
        let (mut app, mut session) = drawing_app();
        let rev = revision(&app);
        let err = execute(
            &mut app,
            &mut session,
            CommandId::CreatePolyline,
            CommandPayload::Geometry(Box::new(SemanticGeometry::Polyline {
                points: points.clone(),
                bulges: bulges.clone(),
                closed: *closed,
                width: 0.0,
            })),
        )
        .unwrap_err();
        if *unsupported {
            match &err {
                CadError::Unsupported(message) => assert!(
                    message.starts_with(code),
                    "{label}: expected {code}, got {message}"
                ),
                other => panic!("{label}: expected an Unsupported refusal, got {other:?}"),
            }
        } else {
            match &err {
                CadError::InvalidInput(message) => assert!(
                    message.starts_with(code),
                    "{label}: expected {code}, got {message}"
                ),
                other => panic!("{label}: expected an InvalidInput refusal, got {other:?}"),
            }
        }
        assert_eq!(revision(&app), rev, "{label}: refusal must not write");
        assert!(!app.can_undo(&DocumentId(1)), "{label}");
    }
}
#[test]
pub(crate) fn create_polyline_straight_geometry_payload_still_authors_the_click_shape() {
    // The pre-existing programmatic shape (an open straight polyline) is unchanged by
    // the authored arm: one zero bulge per vertex.
    let (mut app, mut session) = drawing_app();
    let points = vec![point(0.0, 0.0), point(1.0, 0.0), point(1.0, 1.0)];
    let (stored_points, stored_bulges, closed) = execute_polyline_geometry(
        &mut app,
        &mut session,
        points.clone(),
        vec![0.0; points.len()],
        false,
    )
    .unwrap();
    assert_eq!(stored_points, points);
    assert_eq!(stored_bulges, vec![0.0; points.len()]);
    assert!(!closed);
}
#[test]
pub(crate) fn create_polyline_reads_the_polyline_width_tool_parameter() {
    let (mut app, mut session) = drawing_app();
    session
        .set_tool_parameter(ToolParameter::PolylineWidth, ToolValue::Number(1.5))
        .expect("1.5 is a valid uniform width");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreatePolyline,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap();
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("new entity");
    match &entity.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => {
            assert_eq!(width, &1.5, "the captured PLINE stores the parameter width");
            assert_eq!(points.len(), 3);
            assert_eq!(bulges.len(), 3);
            assert!(!closed);
        }
        other => panic!("expected a polyline, got {other:?}"),
    }

    // A zero parameter is the hairline default and stays exactly that.
    session
        .set_tool_parameter(ToolParameter::PolylineWidth, ToolValue::Number(0.0))
        .unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreatePolyline,
        CommandPayload::Points(vec![point(0.0, 0.0), point(2.0, 0.0)]),
    )
    .unwrap();
    let SemanticGeometry::Polyline { width, .. } = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("new entity")
        .geometry
        .clone()
    else {
        panic!("expected a polyline");
    };
    assert_eq!(width, 0.0);
}
#[test]
pub(crate) fn create_polyline_programmatic_payload_carries_its_uniform_width() {
    let (mut app, mut session) = drawing_app();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreatePolyline,
        CommandPayload::Geometry(Box::new(SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(4.0, 0.0)],
            bulges: vec![0.0, 0.0],
            closed: false,
            width: 2.25,
        })),
    )
    .unwrap();
    let SemanticGeometry::Polyline { width, .. } = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("new entity")
        .geometry
        .clone()
    else {
        panic!("expected a polyline");
    };
    assert_eq!(width, 2.25, "the Geometry payload width is preserved");

    // A negative payload width is refused by the authored-polyline validator.
    let rev = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::CreatePolyline,
        CommandPayload::Geometry(Box::new(SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(4.0, 0.0)],
            bulges: vec![0.0, 0.0],
            closed: false,
            width: -1.0,
        })),
    )
    .unwrap_err();
    assert!(error.to_string().contains("pline.width_invalid"), "{error}");
    assert_eq!(revision(&app), rev);
}
