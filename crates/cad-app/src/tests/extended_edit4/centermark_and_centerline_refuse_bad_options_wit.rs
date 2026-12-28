#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn centermark_and_centerline_refuse_bad_options_without_writing() {
    let (mut app, mut session) = build(
        vec![part(
            1,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 10.0,
            },
            LayerId(0),
            SpaceId::Model,
            "AcDbCircle",
            0,
        )],
        Vec::new(),
    );
    let before = revision(&app);
    select(&mut session, &[1]);
    let error = run_payload(
        &mut app,
        &mut session,
        ExtendedCommandId::CenterMark,
        CommandPayload::Center(crate::CenterEditPayload::Mark(crate::CenterMarkCommand {
            arm: Some(crate::CenterArm::Absolute(0.0)),
            slot: None,
        })),
    )
    .unwrap_err();
    assert!(error.to_string().contains("centermark.invalid_arm"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // A CENTERLINE payload on CENTERMARK is refused by name.
    let error = run_payload(
        &mut app,
        &mut session,
        ExtendedCommandId::CenterMark,
        CommandPayload::Center(crate::CenterEditPayload::Line(crate::CenterLineCommand {
            extension: 1.0,
            gap: 0.0,
        })),
    )
    .unwrap_err();
    assert!(error.to_string().contains("centermark.payload"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // A gap larger than the maintained span is degenerate.
    let (mut app, mut session) = build(
        vec![
            part(
                1,
                line(p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                0,
            ),
            part(
                2,
                line(p3(2.0, 4.0, 0.0), p3(8.0, 4.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                1,
            ),
        ],
        Vec::new(),
    );
    let before = revision(&app);
    select(&mut session, &[1, 2]);
    let error = run_payload(
        &mut app,
        &mut session,
        ExtendedCommandId::CenterLine,
        CommandPayload::Center(crate::CenterEditPayload::Line(crate::CenterLineCommand {
            extension: 0.0,
            gap: 5.0,
        })),
    )
    .unwrap_err();
    assert!(error.to_string().contains("centerline.degenerate"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
/// Block 1 has one LINE member (0,0)-(1,0) and entity 1 is an INSERT of it.
pub(crate) fn block_app(transform: Transform3) -> (Application, SessionState) {
    build(
        vec![
            part(
                100,
                line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
                LayerId(0),
                SpaceId::Block(BlockId(1)),
                "AcDbLine",
                0,
            ),
            part(
                1,
                insert(1, transform),
                LayerId(0),
                SpaceId::Model,
                "AcDbBlockReference",
                1,
            ),
        ],
        vec![BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        }],
    )
}
#[test]
pub(crate) fn ncopy_copies_member_geometry_at_the_world_transform_and_keeps_the_source() {
    let (mut app, mut session) = block_app(Transform3::translation(p3(5.0, 5.0, 0.0)));
    select(&mut session, &[1]);
    let outcome = run(&mut app, &mut session, ExtendedCommandId::NCopy).unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(model_count(&app), 2, "the source INSERT stays");
    let created = drawing_of(&app)
        .entity(EntityId(outcome.objects[0].0))
        .unwrap();
    assert_eq!(created.geometry, line(p3(5.0, 5.0, 0.0), p3(6.0, 5.0, 0.0)));
}
#[test]
pub(crate) fn ncopy_refuses_a_non_insert_selection_by_name() {
    let (mut app, mut session) = build(
        vec![part(
            1,
            line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            LayerId(0),
            SpaceId::Model,
            "AcDbLine",
            0,
        )],
        Vec::new(),
    );
    select(&mut session, &[1]);
    let error = run(&mut app, &mut session, ExtendedCommandId::NCopy).unwrap_err();
    assert!(error.to_string().contains("ncopy.unsupported"));
}
#[test]
pub(crate) fn copytolayer_copies_the_rest_onto_the_first_entity_layer_without_touching_originals() {
    let (mut app, mut session) = build(
        vec![
            part(
                1,
                line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
                LayerId(3),
                SpaceId::Model,
                "AcDbLine",
                0,
            ),
            part(
                2,
                line(p3(0.0, 1.0, 0.0), p3(1.0, 1.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                1,
            ),
            part(
                3,
                line(p3(0.0, 2.0, 0.0), p3(1.0, 2.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                2,
            ),
        ],
        Vec::new(),
    );
    select(&mut session, &[1, 2, 3]);
    let outcome = run(&mut app, &mut session, ExtendedCommandId::CopyToLayer).unwrap();
    assert_eq!(outcome.objects.len(), 2, "the source entity is not copied");
    assert_eq!(model_count(&app), 5);
    assert_eq!(undo_depth(&app), 1);
    for id in [2u128, 3] {
        assert_eq!(
            drawing_of(&app).entity(EntityId(id)).unwrap().layer,
            LayerId(0),
            "original {id} keeps its layer"
        );
    }
    for object in &outcome.objects {
        let created = drawing_of(&app).entity(EntityId(object.0)).unwrap();
        assert_eq!(created.layer, LayerId(3));
    }
}
#[test]
pub(crate) fn dash_copytolayer_is_the_same_behaviour() {
    let (mut app, mut session) = build(
        vec![
            part(
                1,
                line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
                LayerId(3),
                SpaceId::Model,
                "AcDbLine",
                0,
            ),
            part(
                2,
                line(p3(0.0, 1.0, 0.0), p3(1.0, 1.0, 0.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                1,
            ),
        ],
        Vec::new(),
    );
    select(&mut session, &[1, 2]);
    let outcome = run(&mut app, &mut session, ExtendedCommandId::DashCopyToLayer).unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(
        drawing_of(&app)
            .entity(EntityId(outcome.objects[0].0))
            .unwrap()
            .layer,
        LayerId(3)
    );
}
#[test]
pub(crate) fn cdorder_rewrites_draw_order_by_colour_index_in_one_step() {
    let (mut app, mut session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // Red is drawn last, green first; CDORDER must put red first.
    for (id, rgb, order) in [
        (1u128, [255u8, 0, 0], 2i64),
        (2, [255, 255, 0], 1),
        (3, [0, 255, 0], 0),
    ] {
        b.insert_entity(part(
            id,
            line(p3(id as f64, 0.0, 0.0), p3(id as f64, 1.0, 0.0)),
            LayerId(0),
            SpaceId::Model,
            "AcDbLine",
            order,
        ))
        .unwrap();
        b.set_entity_render_attributes(
            EntityId(id),
            EntityRenderAttributes {
                clip: None,
                color: EntityColor::Explicit(rgb),
                ..EntityRenderAttributes::default()
            },
        )
        .unwrap();
    }
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().unwrap());
    session.selection.clear();

    run(&mut app, &mut session, ExtendedCommandId::CDOrder).unwrap();
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(drawing_of(&app).entity(EntityId(1)).unwrap().draw_order, 0);
    assert_eq!(drawing_of(&app).entity(EntityId(2)).unwrap().draw_order, 1);
    assert_eq!(drawing_of(&app).entity(EntityId(3)).unwrap().draw_order, 2);
}
#[test]
pub(crate) fn flatten_sets_z_to_zero_and_refuses_mesh_by_name() {
    let (mut app, mut session) = build(
        vec![
            part(
                1,
                line(p3(0.0, 0.0, 5.0), p3(1.0, 0.0, 7.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbLine",
                0,
            ),
            part(
                2,
                SemanticGeometry::Point(p3(2.0, 2.0, 9.0)),
                LayerId(0),
                SpaceId::Model,
                "AcDbPoint",
                1,
            ),
        ],
        Vec::new(),
    );
    select(&mut session, &[1, 2]);
    run(&mut app, &mut session, ExtendedCommandId::Flatten).unwrap();
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(
        drawing_of(&app).entity(EntityId(1)).unwrap().geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );
    assert_eq!(
        drawing_of(&app).entity(EntityId(2)).unwrap().geometry,
        SemanticGeometry::Point(p3(2.0, 2.0, 0.0))
    );

    // A MESH is refused by name and writes nothing.
    let mesh = SemanticGeometry::Mesh(cad_domain::Mesh {
        vertices: vec![p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), p3(0.0, 1.0, 0.0)],
        triangles: vec![[0, 1, 2]],
        ..Default::default()
    });
    let (mut app, mut session) = build(
        vec![part(1, mesh, LayerId(0), SpaceId::Model, "AcDbSubDMesh", 0)],
        Vec::new(),
    );
    let before = revision(&app);
    select(&mut session, &[1]);
    let error = run(&mut app, &mut session, ExtendedCommandId::Flatten).unwrap_err();
    assert!(error.to_string().contains("flatten.unsupported"));
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn xplode_reuses_explode_and_reports_the_decomposition() {
    let (mut app, mut session) = block_app(Transform3::identity());
    select(&mut session, &[1]);
    let outcome = run(&mut app, &mut session, ExtendedCommandId::XPlode).unwrap();
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "xplode.decomposed"),
        "the decomposition must be reported"
    );
    assert_eq!(undo_depth(&app), 1);
    assert!(
        drawing_of(&app).entity(EntityId(1)).is_none(),
        "source deleted"
    );
    assert_eq!(model_count(&app), 1, "one produced LINE");
}
/// Block 1 has one vertical LINE boundary at `x`.
pub(crate) fn boundary_app(x: f64, target: SemanticGeometry) -> (Application, SessionState) {
    build(
        vec![
            part(
                100,
                line(p3(x, -10.0, 0.0), p3(x, 10.0, 0.0)),
                LayerId(0),
                SpaceId::Block(BlockId(1)),
                "AcDbLine",
                0,
            ),
            part(
                1,
                insert(1, Transform3::identity()),
                LayerId(0),
                SpaceId::Model,
                "AcDbBlockReference",
                1,
            ),
            part(2, target, LayerId(0), SpaceId::Model, "AcDbLine", 2),
        ],
        vec![BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        }],
    )
}
#[test]
pub(crate) fn btrim_trims_against_the_selected_insert_members() {
    let (mut app, mut session) = boundary_app(2.0, line(p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)));
    select(&mut session, &[1, 2]);
    run(&mut app, &mut session, ExtendedCommandId::BTrim).unwrap();
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(
        drawing_of(&app).entity(EntityId(2)).unwrap().geometry,
        line(p3(2.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        "the piece before the boundary is cut away"
    );
}
#[test]
pub(crate) fn bextend_extends_to_the_selected_insert_members() {
    let (mut app, mut session) = boundary_app(10.0, line(p3(3.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)));
    select(&mut session, &[1, 2]);
    run(&mut app, &mut session, ExtendedCommandId::BExtend).unwrap();
    assert_eq!(undo_depth(&app), 1);
    let extended = drawing_of(&app)
        .entity(EntityId(2))
        .unwrap()
        .geometry
        .clone();
    let (start, end) = match extended {
        SemanticGeometry::Line { start, end } => (start, end),
        other => panic!("expected a LINE, got {other:?}"),
    };
    assert!((start.x - 3.0).abs() < 1e-9 && start.y.abs() < 1e-9);
    assert!((end.x - 10.0).abs() < 1e-9 && end.y.abs() < 1e-9);
}
