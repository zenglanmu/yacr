#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn multiple_mode_refuses_a_gap_in_a_mixed_weld() {
    let (mut app, mut session) = app_with(vec![
        line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 4.0, 0.0), 0),
        part(
            2,
            spline_geometry(
                vec![
                    point(5.0, 0.0),
                    point(6.0, 2.0),
                    point(8.0, 2.0),
                    point(9.0, 0.0),
                ],
                3,
            ),
            LayerId(0),
            SpaceId::Model,
            "AcDbSpline",
            1,
        ),
    ]);
    let before_revision = revision(&app);
    select(&mut app, &mut session, &[1, 2]);
    let error = join_with(&mut app, &mut session, false, JoinMode::Multiple).unwrap_err();
    assert!(
        format!("{error:?}").contains("join.not_contiguous"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), 2);
    assert_eq!(undo_depth(&app), 0);
}

// --- closed / construction / non-coplanar refusals ---------------------------
#[test]
pub(crate) fn a_circle_is_a_named_closed_object_refusal() {
    let (mut app, mut session) = app_with(vec![
        part(
            1,
            SemanticGeometry::Circle {
                center: point(0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 5.0,
            },
            LayerId(0),
            SpaceId::Model,
            "AcDbCircle",
            0,
        ),
        arc_entity(
            2,
            LayerId(0),
            arc_geometry(point(0.0, 0.0), 5.0, 0.0, 0.5),
            1,
        ),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    let before = revision(&app);
    let error = join(&mut app, &mut session).unwrap_err();
    assert!(
        format!("{error:?}").contains("join.closed_object"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 2);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_construction_line_type_key_is_refused_even_though_it_is_line_geometry() {
    let (mut app, mut session) = app_with(vec![
        part(
            1,
            line_geometry(0.0, 0.0, 10.0, 0.0),
            LayerId(0),
            SpaceId::Model,
            "AcDbXline",
            0,
        ),
        line_entity(2, LayerId(0), line_geometry(10.0, 0.0, 20.0, 0.0), 1),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    let before = revision(&app);
    let error = join(&mut app, &mut session).unwrap_err();
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert!(
        format!("{error:?}").contains("join.construction_line"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 2);
}
#[test]
pub(crate) fn a_non_coplanar_polyline_source_is_an_unsupported_3d_boundary() {
    let (mut app, mut session) = app_with(vec![
        part(
            1,
            polyline_geometry(vec![p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 3.0)], vec![0.0], false),
            LayerId(0),
            SpaceId::Model,
            "AcDbPolyline",
            0,
        ),
        line_entity(2, LayerId(0), line_geometry(4.0, 0.0, 9.0, 0.0), 1),
    ]);
    select(&mut app, &mut session, &[1, 2]);
    let before = revision(&app);
    let error = join(&mut app, &mut session).unwrap_err();
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert!(
        format!("{error:?}").contains("join.noncoplanar"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
