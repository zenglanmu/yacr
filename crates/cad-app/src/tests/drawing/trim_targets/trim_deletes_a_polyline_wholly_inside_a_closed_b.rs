#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn trim_deletes_a_polyline_wholly_inside_a_closed_boundary() {
    // No cut and the polyline's midpoint is inside the closed outline: the whole
    // target is removed, exactly like a contained LINE.
    let mut app = app_of(vec![
        polyline(
            1,
            vec![point(2.0, 2.0), point(4.0, 2.0), point(4.0, 4.0)],
            vec![0.0, 0.0],
            false,
            0,
        ),
        polyline(
            2,
            vec![
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, 10.0),
                point(0.0, 10.0),
            ],
            vec![0.0; 4],
            true,
            1,
        ),
    ]);
    let outcome = trim(&mut app, 1, &[2], point(3.0, 2.0)).unwrap();
    assert_eq!(
        outcome.changes.as_ref().unwrap().changes,
        vec![cad_db::ObjectChange::Delete(ObjectId(1))],
        "one delete in one transaction"
    );
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .is_none(),
        "the contained polyline is removed"
    );
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn trim_refuses_a_polyline_pick_outside_its_own_ends() {
    // A click beyond the right end projects to a parameter above the polyline's
    // own span (1.0 for one segment): refused by name, never clamped onto the end.
    let mut app = app_of(vec![
        polyline(
            1,
            vec![point(0.0, 0.0), point(10.0, 0.0)],
            vec![0.0],
            false,
            0,
        ),
        line(2, point(5.0, -1.0), point(5.0, 1.0), 1),
    ]);
    let before = snapshot(&app);
    let error = trim(&mut app, 1, &[2], point(30.0, 5.0)).unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert!(
        error.to_string().contains("trim.polyline_pick_outside"),
        "{error:?}"
    );
    assert_eq!(snapshot(&app), before, "a refusal changes nothing");
    assert_eq!(undo_depth(&app), 0, "a refusal opens no transaction");
}
#[test]
pub(crate) fn trim_refuses_a_polyline_with_no_intersection() {
    let mut app = app_of(vec![
        polyline(
            1,
            vec![point(0.0, 0.0), point(10.0, 0.0)],
            vec![0.0],
            false,
            0,
        ),
        line(2, point(20.0, -5.0), point(20.0, 5.0), 1),
    ]);
    let before = snapshot(&app);
    let error = trim(&mut app, 1, &[2], point(2.0, 0.0)).unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert!(
        error.to_string().contains("trim.polyline_no_intersection"),
        "{error:?}"
    );
    assert_eq!(snapshot(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn trim_refuses_degenerate_polyline_geometry_by_name() {
    // Two coincident vertices: no measurable length to cut.
    let mut app = app_of(vec![
        polyline(
            1,
            vec![point(1.0, 1.0), point(1.0, 1.0)],
            vec![0.0],
            false,
            0,
        ),
        line(2, point(0.0, -1.0), point(0.0, 3.0), 1),
    ]);
    let before = snapshot(&app);
    let error = trim(&mut app, 1, &[2], point(1.0, 1.0)).unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert!(
        error.to_string().contains("trim.polyline_degenerate"),
        "{error:?}"
    );
    assert_eq!(snapshot(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn trim_refuses_a_nonplanar_bulged_polyline_by_name() {
    // A bulge is a circular arc in one plane; two vertices at different z have no
    // single in-plane centre, so the target is refused instead of guessing a plane.
    let mut app = app_of(vec![
        polyline(
            1,
            vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 3.0)],
            vec![1.0],
            false,
            0,
        ),
        line(2, point(2.0, -5.0), point(2.0, 5.0), 1),
    ]);
    let before = snapshot(&app);
    let error = trim(&mut app, 1, &[2], point(2.0, 0.0)).unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert!(
        error.to_string().contains("trim.polyline_nonplanar_bulge"),
        "{error:?}"
    );
    assert_eq!(snapshot(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn trim_refuses_a_closed_polyline_with_a_single_cut() {
    // One cut cannot separate a piece from a ring (the same rule a CIRCLE keeps).
    let mut app = app_of(vec![
        polyline(
            1,
            vec![
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, 10.0),
                point(0.0, 10.0),
            ],
            vec![0.0; 4],
            true,
            0,
        ),
        line(2, point(5.0, -1.0), point(5.0, 5.0), 1),
    ]);
    let before = snapshot(&app);
    let error = trim(&mut app, 1, &[2], point(2.5, 0.0)).unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert!(error.to_string().contains("at least two"), "{error:?}");
    assert_eq!(snapshot(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn extend_refuses_a_polyline_target_by_name() {
    let mut app = app_of(vec![
        ent(
            1,
            SemanticGeometry::Polyline {
                points: vec![point(0.0, 0.0), point(5.0, 0.0)],
                bulges: vec![0.0],
                closed: false,
                width: 0.0,
            },
            0,
        ),
        line(2, point(9.0, -2.0), point(9.0, 2.0), 1),
    ]);
    let before = snapshot(&app);
    let error = extend(&mut app, 1, &[2], point(5.0, 0.0)).unwrap_err();
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert!(
        error.to_string().contains("extend.target_polyline"),
        "{error:?}"
    );
    assert_eq!(snapshot(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn extend_refuses_a_hatch_target_by_name() {
    // EXTEND still has nothing to extend: a hatch loop is closed and its display
    // is derived from the loops, so there is no source curve with ends.
    // (TRIM cuts the loop instead — see `trim_hatch.rs`.)
    let mut app = app_of(vec![
        ent(1, solid_hatch(), 0),
        line(2, point(5.0, -2.0), point(5.0, 2.0), 1),
    ]);
    let before = snapshot(&app);
    let error = extend(&mut app, 1, &[2], point(4.0, 1.0)).unwrap_err();
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert!(
        error.to_string().contains("extend.target_hatch"),
        "the named target refusal: {error:?}"
    );
    assert_eq!(snapshot(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn trim_refuses_an_opaque_target_by_name() {
    let mut app = app_of(vec![
        ent(
            1,
            SemanticGeometry::Opaque {
                type_key: "ACAD_PROXY_ENTITY".into(),
                version: 1,
                payload: vec![1, 2, 3],
            },
            0,
        ),
        line(2, point(5.0, -2.0), point(5.0, 2.0), 1),
    ]);
    let before = snapshot(&app);
    let error = trim(&mut app, 1, &[2], point(2.0, 1.0)).unwrap_err();
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert!(
        error.to_string().contains("trim.target_opaque"),
        "{error:?}"
    );
    assert_eq!(snapshot(&app), before);
}
