#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_block_member_or_sub_element_target_is_not_addressable() {
    let source = line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0);
    let (mut app, mut session) = app_with(vec![source]);
    let before_revision = revision(&app);

    for target in [
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(1),
            instance: InstancePath(vec![EntityId(1)]),
            sub_element: None,
        },
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(1),
            instance: InstancePath::default(),
            sub_element: Some(SubElementId {
                source_key: "edge".into(),
                topology_revision: Revision(0),
            }),
        },
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Break,
            CommandPayload::Break {
                target,
                first: point(2.0, 0.0),
                second: point(8.0, 0.0),
            },
        )
        .expect_err("a block member / sub-element is not addressable");
        assert_invalid(error, "break.not_addressable");
    }
    assert_unchanged(&app, before_revision, 1);
}
#[test]
pub(crate) fn a_missing_target_is_a_named_refusal() {
    let source = line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0);
    let (mut app, mut session) = app_with(vec![source]);
    let before_revision = revision(&app);
    let error = break_at(&mut app, &mut session, 99, point(2.0, 0.0), point(8.0, 0.0))
        .expect_err("the target id does not exist");
    assert_invalid(error, "break.target_missing");
    assert_unchanged(&app, before_revision, 1);
}
#[test]
pub(crate) fn a_non_finite_break_point_is_a_named_refusal() {
    let source = line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0);
    let (mut app, mut session) = app_with(vec![source]);
    let before_revision = revision(&app);
    let error = break_at(
        &mut app,
        &mut session,
        1,
        Point3 {
            x: f64::NAN,
            y: 0.0,
            z: 0.0,
        },
        point(8.0, 0.0),
    )
    .expect_err("NaN is not a finite break point");
    assert_invalid(error, "break.invalid_point");
    assert_unchanged(&app, before_revision, 1);
}
#[test]
pub(crate) fn viewer_mode_refuses_break() {
    let source = line_entity(1, LayerId(0), line_geometry(0.0, 0.0, 10.0, 0.0), 0);
    let (mut app, mut session) = viewer_app_with(vec![source]);
    let before_revision = revision(&app);
    let error = break_at(&mut app, &mut session, 1, point(2.0, 0.0), point(8.0, 0.0))
        .expect_err("BREAK is Work-only");
    assert!(
        matches!(error, CadError::PermissionDenied),
        "expected PermissionDenied, got {error:?}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_non_planar_bulged_polyline_break_is_refused_by_name() {
    let source = part(
        1,
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(4.0, 0.0), p3(4.0, 4.0, 1.0)],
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
    let before_revision = revision(&app);
    let error = break_at(&mut app, &mut session, 1, point(2.0, 0.0), point(4.0, 2.0))
        .expect_err("a non-planar bulge has no circular arc");
    assert_unsupported(error, "break.bulged_segment");
    assert_unchanged(&app, before_revision, 1);
}
