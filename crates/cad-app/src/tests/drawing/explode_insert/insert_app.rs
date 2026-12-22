#![allow(unused_imports, unused_macros)]
use super::*;

/// A drawing with block 1 (one LINE member on layer 7) and a model INSERT (id 1)
/// with `transform`, on layer 0.
pub(crate) fn insert_app(transform: Transform3) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "MEMBERS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(1),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(part(
        100,
        line(0.0, 0.0, 1.0, 0.0),
        LayerId(7),
        SpaceId::Block(cad_domain::BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert(1, transform),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        1,
    ))
    .unwrap();
    app_from(b.finish().unwrap())
}
#[test]
pub(crate) fn explode_refuses_a_minsert_compound_by_name() {
    // A MINSERT imports as `Compound(Insert…)`; AutoCAD cannot explode a
    // MINSERT, so this is a named refusal (nothing written), not a fan-out into
    // block references.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(1),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(part(
        100,
        line(0.0, 0.0, 1.0, 0.0),
        LayerId(0),
        SpaceId::Block(cad_domain::BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    let minsert = SemanticGeometry::Compound(vec![
        insert(1, Transform3::translation(p3(10.0, 0.0, 0.0))),
        insert(1, Transform3::translation(p3(20.0, 0.0, 0.0))),
    ]);
    b.insert_entity(part(
        1,
        minsert,
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        1,
    ))
    .unwrap();
    let (mut app, mut session) = app_from(b.finish().unwrap());
    let before = revision(&app);
    select_one(&mut app, &mut session, 1);
    let error = explode(&mut app, &mut session).expect_err("a MINSERT is refused");
    match error {
        CadError::Unsupported(reason) => assert!(
            reason.contains("MINSERT"),
            "the refusal must name the MINSERT: {reason}"
        ),
        other => panic!("expected an Unsupported MINSERT refusal, got {other:?}"),
    }
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 2);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn explode_uniformly_scaled_insert_bakes_the_placement_and_keeps_member_layers() {
    // The member LINE is (0,0)-(1,0) on block layer 7; the INSERT scales it by 2
    // and translates by (10,0), so the exploded LINE is (10,0)-(12,0) on layer 7.
    let transform = Transform3::translation(p3(10.0, 0.0, 0.0)).matrix_mul(&Transform3::scale(2.0));
    let (mut app, mut session) = insert_app(transform);
    select_one(&mut app, &mut session, 1);
    explode(&mut app, &mut session).unwrap();

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let model = drawing.model_space();
    assert_eq!(model.len(), 1, "the INSERT becomes its one member");
    let member = model[0];
    assert_eq!(
        member.layer,
        LayerId(7),
        "members keep their own block-definition layer"
    );
    assert_eq!(member.space, SpaceId::Model);
    match &member.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                near(*start, p3(10.0, 0.0, 0.0)) && near(*end, p3(12.0, 0.0, 0.0)),
                "{start:?} .. {end:?}"
            );
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
}
#[test]
pub(crate) fn explode_non_uniform_insert_places_the_member_exactly() {
    // A non-uniform scale is the deterministic subset: a LINE has an exact
    // affine image, so it is placed instead of refusing the whole INSERT.
    let (mut app, mut session) = insert_app(non_uniform(2.0, 1.0));
    select_one(&mut app, &mut session, 1);
    explode(&mut app, &mut session).unwrap();
    let lines = model_lines(&app);
    assert_eq!(lines.len(), 1);
    assert!(
        near(lines[0].0, p3(0.0, 0.0, 0.0)) && near(lines[0].1, p3(2.0, 0.0, 0.0)),
        "{:?}",
        lines[0]
    );
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn explode_non_uniform_insert_turns_a_circle_member_into_an_exact_ellipse() {
    // A circle under (x×2, y×1) is the ellipse with major 2·r and ratio 1/2.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(1),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(part(
        100,
        SemanticGeometry::Circle {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 1.0,
        },
        LayerId(0),
        SpaceId::Block(cad_domain::BlockId(1)),
        "AcDbCircle",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert(1, non_uniform(2.0, 1.0)),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        1,
    ))
    .unwrap();
    let (mut app, mut session) = app_from(b.finish().unwrap());
    select_one(&mut app, &mut session, 1);
    explode(&mut app, &mut session).unwrap();
    let produced = model_geometry(&app);
    assert_eq!(produced.len(), 1);
    match &produced[0].1 {
        SemanticGeometry::Ellipse {
            major_axis,
            ratio,
            start,
            ..
        } => {
            assert!((cad_geometry::length(*major_axis) - 2.0).abs() < 1e-9);
            assert!((*ratio - 0.5).abs() < 1e-9);
            assert!(start.is_finite());
        }
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
}
#[test]
pub(crate) fn explode_non_uniform_insert_refuses_an_unrepresentable_member_by_name() {
    // A non-uniformly scaled TEXT has no exact flat-text representation (its
    // glyphs would be sheared), so the whole command refuses and names the
    // member.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(1),
        entities: vec![EntityId(101)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(part(
        101,
        text_geometry(),
        LayerId(0),
        SpaceId::Block(cad_domain::BlockId(1)),
        "AcDbText",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert(1, non_uniform(2.0, 1.0)),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        1,
    ))
    .unwrap();
    let (mut app, mut session) = app_from(b.finish().unwrap());
    let before = revision(&app);
    select_one(&mut app, &mut session, 1);
    let error = explode(&mut app, &mut session).expect_err("a sheared TEXT is refused");
    match error {
        CadError::Unsupported(reason) => {
            assert!(
                reason.contains("101"),
                "the refusal names the member: {reason}"
            );
            assert!(reason.contains("AcDbText"), "{reason}");
        }
        other => panic!("expected an Unsupported refusal, got {other:?}"),
    }
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(entity_count(&app), 2);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn explode_refuses_an_xref_block_reference_by_name() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(3),
        entities: Vec::new(),
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_external_reference(cad_db::ExternalReference {
        name: "XREF-A".into(),
        raw_path: r".\xref\base.dwg".into(),
        resolved_path: Some("/work/xref/base.dwg".into()),
        block: Some(cad_domain::BlockId(3)),
        overlay: false,
        depth: 0,
        status: cad_db::ExternalReferenceStatus::Loaded,
        reason: None,
        path_type: None,
    })
    .unwrap();
    b.insert_entity(part(
        1,
        insert(3, Transform3::identity()),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        0,
    ))
    .unwrap();
    let (mut app, mut session) = app_from(b.finish().unwrap());
    let before = revision(&app);
    select_one(&mut app, &mut session, 1);
    let error = explode(&mut app, &mut session).expect_err("an XREF is refused");
    match error {
        CadError::Unsupported(reason) => assert!(
            reason.contains("XREF"),
            "the refusal must name the XREF: {reason}"
        ),
        other => panic!("expected an Unsupported XREF refusal, got {other:?}"),
    }
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn explode_insert_with_a_text_member_still_fails_the_whole_command() {
    // Block 1 has a LINE member and a TEXT member. ADR 0019 decision B made Text
    // transformable, so the placement bakes fine; the EXPLODE of the member is
    // then refused by its **explicit** kind reason (`child_refusal`) instead of a
    // transform side effect. The behaviour is unchanged: the whole command fails
    // and nothing is written.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(1),
        entities: vec![EntityId(100), EntityId(101)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(part(
        100,
        line(0.0, 0.0, 1.0, 0.0),
        LayerId(0),
        SpaceId::Block(cad_domain::BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        101,
        text_geometry(),
        LayerId(0),
        SpaceId::Block(cad_domain::BlockId(1)),
        "AcDbText",
        1,
    ))
    .unwrap();
    b.insert_entity(part(
        1,
        insert(1, Transform3::translation(p3(5.0, 0.0, 0.0))),
        LayerId(0),
        SpaceId::Model,
        "AcDbBlockReference",
        2,
    ))
    .unwrap();
    let (mut app, mut session) = app_from(b.finish().unwrap());
    let before = revision(&app);
    select_one(&mut app, &mut session, 1);
    let error = explode(&mut app, &mut session).expect_err("an undecomposable member fails");
    match error {
        CadError::Unsupported(reason) => {
            assert!(
                reason.contains("EXPLODE does not decompose TEXT"),
                "the TEXT member is refused explicitly: {reason}"
            );
        }
        other => panic!("expected an Unsupported refusal, got {other:?}"),
    }
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(entity_count(&app), 3, "both members and the INSERT remain");
    assert_eq!(undo_depth(&app), 0);
}
