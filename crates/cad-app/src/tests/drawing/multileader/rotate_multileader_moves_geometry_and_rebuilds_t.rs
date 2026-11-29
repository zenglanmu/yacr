#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn rotate_multileader_moves_geometry_and_rebuilds_the_display() {
    let (mut app, mut session) = app_with(
        vec![ent_with(
            1,
            SpaceId::Model,
            multileader(),
            "AcDbMultiLeader",
            0,
        )],
        Vec::new(),
    );
    execute(
        &mut app,
        &mut session,
        CommandId::RotateEntities,
        CommandPayload::Rotate {
            refs: vec![ref_of(1)],
            base: point(0.0, 0.0),
            angle: std::f64::consts::FRAC_PI_2,
        },
    )
    .expect("a rigid rotation is accepted");
    let geometry = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .unwrap()
        .geometry
        .clone();
    let SemanticGeometry::MultiLeader(multileader) = geometry else {
        panic!("expected the multileader variant");
    };
    assert!(near(multileader.lines()[0].points[1], point(0.0, 5.0)));
    // The display was rebuilt from the transformed definition.
    match &multileader.display()[0] {
        SemanticGeometry::Polyline { points, .. } => {
            assert!(near(points[1], point(0.0, 5.0)), "{points:?}");
        }
        other => panic!("expected the rotated polyline, got {other:?}"),
    }
}
#[test]
pub(crate) fn scale_multileader_is_refused_without_change() {
    let (mut app, mut session) = app_with(
        vec![ent_with(
            1,
            SpaceId::Model,
            multileader(),
            "AcDbMultiLeader",
            0,
        )],
        Vec::new(),
    );
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ScaleEntities,
        CommandPayload::Scale {
            refs: vec![ref_of(1)],
            base: point(0.0, 0.0),
            factor: 2.0,
        },
    )
    .expect_err("SCALE refuses a multileader");
    match error {
        CadError::Unsupported(reason) => {
            assert!(reason.contains("multileader"), "{reason}");
        }
        other => panic!("expected an Unsupported refusal, got {other:?}"),
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn mirror_multileader_is_refused_and_adds_no_copy() {
    let (mut app, mut session) = app_with(
        vec![ent_with(
            1,
            SpaceId::Model,
            multileader(),
            "AcDbMultiLeader",
            0,
        )],
        Vec::new(),
    );
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::MirrorEntities,
        CommandPayload::Mirror {
            refs: vec![ref_of(1)],
            axis_start: point(0.0, 0.0),
            axis_end: point(1.0, 1.0),
        },
    )
    .expect_err("MIRROR refuses a multileader");
    match error {
        CadError::Unsupported(reason) => {
            assert!(reason.contains("multileader"), "{reason}");
        }
        other => panic!("expected an Unsupported refusal, got {other:?}"),
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 0);
}
