#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn breakatpoint_splits_an_open_bulged_polyline_on_a_segment() {
    let arc_part = SemanticGeometry::Polyline {
        points: vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), p3(4.0, 4.0, 0.0)],
        bulges: vec![0.5, 0.0, 0.0],
        closed: false,
        width: 0.0,
    };
    let (mut app, mut session) = build(vec![ent(1, arc_part, 0)], AppMode::Work);
    // Resolve the first segment's arc midpoint exactly as the split does.
    let SemanticGeometry::Arc {
        center,
        normal,
        radius,
        start,
        sweep,
    } = bulge_arc_geometry(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), 0.5, p3(0.0, 0.0, 1.0))
        .expect("bulged segment")
    else {
        panic!("expected an arc");
    };
    let (ax, ay, _) = arbitrary_axis(normal);
    let angle = start + sweep * 0.5;
    let midpoint = Point3 {
        x: center.x + ax.x * radius * angle.cos() + ay.x * radius * angle.sin(),
        y: center.y + ax.y * radius * angle.cos() + ay.y * radius * angle.sin(),
        z: center.z + ax.z * radius * angle.cos() + ay.z * radius * angle.sin(),
    };
    break_at_point(&mut app, &mut session, 1, midpoint).unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.entity_count(), 2);
    let new_id = drawing
        .entities()
        .find(|entity| entity.id != EntityId(1))
        .expect("a second piece")
        .id;
    let SemanticGeometry::Polyline {
        points: first_points,
        bulges: first_bulges,
        closed: false,
        ..
    } = geometry(&app, 1)
    else {
        panic!("first piece is an open polyline");
    };
    let SemanticGeometry::Polyline {
        points: second_points,
        bulges: second_bulges,
        closed: false,
        ..
    } = geometry(&app, new_id.0)
    else {
        panic!("second piece is an open polyline");
    };
    assert_eq!(
        first_points.len(),
        2,
        "first piece: original start + break point"
    );
    assert_eq!(
        second_points.len(),
        3,
        "second piece: break point + two vertices"
    );
    assert_point_close(first_points[1], midpoint, "first piece end");
    assert_point_close(second_points[0], midpoint, "second piece start");
    // The split bulges are the two halves of the original arc (t = 0.5 each).
    assert!((first_bulges[0] - second_bulges[0]).abs() <= 1e-9);
    let half = (4.0 * 0.5_f64.atan() * 0.5 / 4.0).tan();
    assert!(
        (first_bulges[0] - half).abs() <= 1e-9,
        "split bulge {}",
        first_bulges[0]
    );
}
#[test]
pub(crate) fn breakatpoint_refuses_a_point_outside_an_open_span_and_non_addressable_refs() {
    let (mut app, mut session) = build(vec![ent(1, line(0.0, 0.0, 10.0, 0.0), 0)], AppMode::Work);
    let rev = revision(&app);
    let err = break_at_point(&mut app, &mut session, 1, p3(20.0, 0.0, 0.0)).unwrap_err();
    assert!(
        matches!(err, CadError::InvalidInput(ref reason) if reason.starts_with("breakatpoint.point_outside_span"))
    );
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(entity_count(&app), 1);

    let mut reference = ref_of(1);
    reference.instance = InstancePath(vec![EntityId(9)]);
    let err = app
        .execute(
            &mut session,
            command(
                CommandId::BreakAtPoint,
                CommandPayload::BreakAtPoint {
                    target: reference,
                    point: p3(5.0, 0.0, 0.0),
                },
            ),
        )
        .unwrap_err();
    assert!(
        matches!(err, CadError::InvalidInput(ref reason) if reason.starts_with("breakatpoint.not_addressable"))
    );
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn breakatpoint_is_refused_in_viewer_mode() {
    let (mut app, mut session) = build(vec![ent(1, line(0.0, 0.0, 10.0, 0.0), 0)], AppMode::Viewer);
    let rev = revision(&app);
    let err = break_at_point(&mut app, &mut session, 1, p3(5.0, 0.0, 0.0)).unwrap_err();
    assert_eq!(err, CadError::PermissionDenied);
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
}
