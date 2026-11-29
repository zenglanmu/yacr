#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn polyline_fillet_closes_an_open_polyline_at_its_start_and_end_segments() {
    // The last segment ends short of the corner the two end segments' lines
    // define, and the radius fits, so the polyline closes with 4 corners.
    let (mut app, mut session) = polyline_app(
        vec![
            point(0.0, 0.0),
            point(20.0, 0.0),
            point(20.0, 20.0),
            point(0.0, 20.0),
            point(0.0, 3.0),
        ],
        vec![0.0; 5],
        false,
    );
    set_number(&mut session, ToolParameter::FilletRadius, 5.0);
    select(&mut app, &mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        CommandPayload::None,
    )
    .expect("the start/end segments are filleted and the polyline closes");
    let (points, bulges, closed) = stored_polyline(&app, 1);
    assert!(
        closed,
        "the open polyline is closed by the start/end corner"
    );
    assert_eq!(points.len(), 8);
    assert_eq!(bulges.len(), points.len());
    assert_points(
        &points,
        &[
            point(5.0, 0.0),
            point(15.0, 0.0),
            point(20.0, 5.0),
            point(20.0, 15.0),
            point(15.0, 20.0),
            point(5.0, 20.0),
            point(0.0, 15.0),
            point(0.0, 5.0),
        ],
    );
    // The closing segment is an arc, not a straight line.
    assert!(bulges[7].abs() > 0.0, "the closing corner is a fillet arc");
}
#[test]
pub(crate) fn polyline_fillet_removes_a_single_intervening_arc_segment() {
    // Segments: straight → arc → straight. The arc's two vertices are replaced
    // by the corner of the two straight lines.
    let (mut app, mut session) = polyline_app(
        vec![
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(10.0, -5.0),
            point(10.0, 20.0),
        ],
        vec![0.0, 0.8, 0.0, -0.5],
        false,
    );
    set_number(&mut session, ToolParameter::ChamferDistanceA, 2.0);
    set_number(&mut session, ToolParameter::ChamferDistanceB, 2.0);
    select(&mut app, &mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::ChamferPolyline,
        CommandPayload::None,
    )
    .expect("the intervening arc is replaced by the two straight lines' corner");
    let (points, bulges, closed) = stored_polyline(&app, 1);
    assert!(!closed);
    assert_points(
        &points,
        &[
            point(0.0, 0.0),
            point(8.0, 0.0),
            point(10.0, 2.0),
            point(10.0, 20.0),
        ],
    );
    assert_eq!(bulges, vec![0.0; 4], "the removed arc leaves no bulge");
}
#[test]
pub(crate) fn polyline_zero_radius_and_zero_distances_are_the_intersect_only_form() {
    // FILLET R=0: trim/extend the straight segments to their corner, remove the
    // intervening arc, create no joining segment.
    for (id, radius, a, b) in [
        (CommandId::FilletPolyline, 0.0, 0.0, 0.0),
        (CommandId::ChamferPolyline, 0.0, 0.0, 0.0),
    ] {
        let (mut app, mut session) = polyline_app(
            vec![
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, -5.0),
                point(10.0, 20.0),
            ],
            vec![0.0, 0.8, 0.0, -0.5],
            false,
        );
        set_number(&mut session, ToolParameter::FilletRadius, radius);
        set_number(&mut session, ToolParameter::ChamferDistanceA, a);
        set_number(&mut session, ToolParameter::ChamferDistanceB, b);
        select(&mut app, &mut session, &[1]);
        execute(&mut app, &mut session, id, CommandPayload::None)
            .unwrap_or_else(|error| panic!("{id:?}: {error}"));
        let (points, bulges, closed) = stored_polyline(&app, 1);
        assert!(!closed);
        assert_points(
            &points,
            &[point(0.0, 0.0), point(10.0, 0.0), point(10.0, 20.0)],
        );
        assert_eq!(bulges, vec![0.0; 3], "no joining segment is created");
    }
}
#[test]
pub(crate) fn polyline_fillet_skips_a_corner_that_does_not_fit_its_segment() {
    // Segment 1 is 3 long; two R=2 corners would need 4. The greedy first
    // corner wins and the second junction is left unmodified (no refusal).
    let (mut app, mut session) = polyline_app(
        vec![
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(10.0, 3.0),
            point(30.0, 3.0),
        ],
        vec![0.0; 4],
        false,
    );
    set_number(&mut session, ToolParameter::FilletRadius, 2.0);
    select(&mut app, &mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        CommandPayload::None,
    )
    .expect("a too-short segment is skipped, not refused");
    assert!(
        outcome.diagnostics[0].message.contains("1 skipped"),
        "{}",
        outcome.diagnostics[0].message
    );
    let (points, bulges, _) = stored_polyline(&app, 1);
    assert_points(
        &points,
        &[
            point(0.0, 0.0),
            point(8.0, 0.0),
            point(10.0, 2.0),
            point(10.0, 3.0),
            point(30.0, 3.0),
        ],
    );
    assert!(bulges[1].abs() > 0.0, "the fitted corner is an arc");
    assert_eq!(
        bulges[2], 0.0,
        "the skipped corner keeps its straight vertex"
    );
}
#[test]
pub(crate) fn polyline_trim_off_inserts_joining_entities_and_leaves_the_polyline() {
    let (mut app, mut session) = l_polyline_app();
    set_number(&mut session, ToolParameter::FilletRadius, 5.0);
    session.drafting_extras.corner_modes_mut().set_trim(false);
    let before = stored_entity(&app, 1);
    select(&mut app, &mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        CommandPayload::None,
    )
    .expect("No Trim inserts the two fillet arcs");
    assert_eq!(
        stored_entity(&app, 1).geometry,
        before.geometry,
        "the polyline is not trimmed"
    );
    assert_eq!(outcome.objects.len(), 2, "one arc per interior corner");
    assert_eq!(outcome.changes.as_ref().unwrap().changes.len(), 2);
    assert_eq!(undo_depth(&app), 1);
    for object in &outcome.objects {
        let entity = stored_entity(&app, object.0);
        assert!(matches!(entity.geometry, SemanticGeometry::Arc { .. }));
        assert_eq!(entity.space, SpaceId::Model);
    }
}
#[test]
pub(crate) fn polyline_chamfer_angle_method_derives_the_outgoing_distance_per_vertex() {
    let (mut app, mut session) = l_polyline_app();
    session
        .drafting_extras
        .corner_modes_mut()
        .set_chamfer_method(crate::session_state::ChamferMethod::Angle);
    session
        .drafting_extras
        .corner_modes_mut()
        .set_chamfer_angle_degrees(30.0)
        .unwrap();
    set_number(&mut session, ToolParameter::ChamferDistanceA, 2.0);
    select(&mut app, &mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::ChamferPolyline,
        CommandPayload::None,
    )
    .expect("the angle method applies per vertex");
    let (points, _, _) = stored_polyline(&app, 1);
    let b = 2.0 * (30.0f64).to_radians().tan(); // 90° corners: b = 2·tan(30°)
    assert_points(
        &points,
        &[
            point(0.0, 0.0),
            point(18.0, 0.0),
            point(20.0, b),
            point(20.0, 20.0 - 2.0),
            point(20.0 + b, 20.0),
            point(40.0, 20.0),
        ],
    );
}
#[test]
pub(crate) fn polyline_fillet_and_chamfer_refuse_every_named_boundary() {
    // Not an LWPOLYLINE (the fixture's LINE, entity 2).
    let (mut app, mut session) = l_polyline_app();
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    select(&mut app, &mut session, &[2]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_not_polyline",
        true,
    );

    // Two consecutive arc segments.
    let (mut app, mut session) = polyline_app(
        vec![
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(10.0, 10.0),
            point(20.0, 10.0),
        ],
        vec![0.0, 0.5, 0.5, 0.0],
        false,
    );
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    select(&mut app, &mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_arc_chain",
        true,
    );

    // A 3D (non-`+Z` planar) polyline.
    let (mut app, mut session) = polyline_app(
        vec![
            point(0.0, 0.0),
            point(20.0, 0.0),
            Point3 {
                x: 20.0,
                y: 20.0,
                z: 5.0,
            },
        ],
        vec![0.0; 3],
        false,
    );
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    select(&mut app, &mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_not_planar",
        true,
    );

    // Fewer than three vertices.
    let (mut app, mut session) =
        polyline_app(vec![point(0.0, 0.0), point(20.0, 0.0)], vec![0.0; 2], false);
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    select(&mut app, &mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_too_few_vertices",
        false,
    );

    // Duplicate consecutive vertices.
    let (mut app, mut session) = polyline_app(
        vec![
            point(0.0, 0.0),
            point(20.0, 0.0),
            point(20.0, 0.0),
            point(20.0, 20.0),
        ],
        vec![0.0; 4],
        false,
    );
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    select(&mut app, &mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_degenerate",
        false,
    );

    // Negative radius / distance (the typed channel refuses them on write, so
    // the test-only unvalidated setter is the only way to reach the guard).
    let (mut app, mut session) = l_polyline_app();
    session.force_tool_parameter(ToolParameter::FilletRadius, ToolValue::Number(-1.0));
    select(&mut app, &mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_radius_negative",
        false,
    );
    let (mut app, mut session) = l_polyline_app();
    session.force_tool_parameter(ToolParameter::ChamferDistanceA, ToolValue::Number(-1.0));
    select(&mut app, &mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::ChamferPolyline,
        "chamfer.polyline_distance_negative",
        false,
    );

    // A parameter that holds no finite number.
    let (mut app, mut session) = l_polyline_app();
    session.force_tool_parameter(ToolParameter::FilletRadius, ToolValue::Flag(true));
    select(&mut app, &mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_parameter_missing",
        false,
    );

    // Nothing to modify: every junction is collinear or parallel.
    let (mut app, mut session) = polyline_app(
        vec![point(0.0, 0.0), point(10.0, 0.0), point(20.0, 0.0)],
        vec![0.0; 3],
        false,
    );
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    select(&mut app, &mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_nothing_to_modify",
        false,
    );
    // Both polyline commands are Work-only.
    assert!(CommandId::FilletPolyline.requires_work_mode());
    assert!(CommandId::ChamferPolyline.requires_work_mode());
}
