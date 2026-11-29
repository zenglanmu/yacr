#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn shp2blk_generated_names_do_not_overwrite_an_existing_block() {
    install_outline_engine();
    if !shape_font_available() {
        eprintln!(
            "shp2blk_generated_names_do_not_overwrite_an_existing_block: {}",
            crate::tests::font_fixture::missing_face_hint("complex.shx")
        );
        return;
    }
    let (mut app, mut session) = shape_app(Some("complex.shx"));
    // Pre-create the exact stem `SHP2BLK` would generate for complex.shx/65, so
    // the command must take the first free numeric suffix instead of a collision.
    {
        let document = app.workspace.documents.get(&DocumentId(1)).unwrap();
        let mut candidate = document.drawing.as_ref().clone();
        let transaction = crate::app_drawing::next_transaction_id();
        {
            let mut staged = candidate
                .begin_drawing_transaction("collision", transaction)
                .unwrap();
            staged
                .stage_create_block(BlockRow {
                    definition: BlockDefinition {
                        id: BlockId(99),
                        entities: Vec::new(),
                        dynamic_visibility: None,
                    },
                    metadata: Some(BlockMetadata {
                        name: "complex_SHAPE65".into(),
                        base_point: Point3::default(),
                    }),
                })
                .unwrap();
            staged.commit().unwrap();
        }
        app.workspace
            .documents
            .get_mut(&DocumentId(1))
            .unwrap()
            .drawing = Arc::new(candidate);
    }
    let id = insert_shape(
        &mut app,
        65,
        p3(10.0, 5.0, 0.0),
        2.0,
        0.0,
        Some("complex.shx"),
        SpaceId::Model,
    );
    select(&mut session, &[id]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Shp2Blk),
        CommandPayload::None,
    )
    .expect("a collision gets a suffix, not an overwrite");
    assert_eq!(drawing(&app).blocks().count(), 2, "the old block survived");
    assert!(
        drawing(&app).block_by_name("complex_SHAPE65_1").is_some(),
        "the generated name took the first free suffix"
    );
}
#[test]
pub(crate) fn shp2blk_refusals_write_nothing() {
    let (mut app, mut session) = shape_app(Some("complex.shx"));
    let expect_refusal =
        |app: &mut Application, session: &mut SessionState, payload: CommandPayload, code: &str| {
            let before = revision(app);
            let error = execute(
                app,
                session,
                CommandId::Extended(ExtendedCommandId::Shp2Blk),
                payload,
            )
            .expect_err("refused");
            assert!(error.to_string().contains(code), "{error}");
            assert_eq!(revision(app), before, "{code} writes nothing");
        };

    expect_refusal(
        &mut app,
        &mut session,
        CommandPayload::None,
        "shp2blk.no_selection",
    );

    // A non-shape row is refused by name.
    let line = {
        let document = app.workspace.documents.get_mut(&DocumentId(1)).unwrap();
        let mut candidate = document.drawing.as_ref().clone();
        let id = candidate.allocate_entity_id();
        let transaction = crate::app_drawing::next_transaction_id();
        {
            let mut staged = candidate
                .begin_drawing_transaction("fixture line", transaction)
                .unwrap();
            staged
                .insert_entity(DbEntity {
                    object: DbObject {
                        id: ObjectId(id.0),
                        type_key: "AcDbLine".into(),
                        revision: Revision(0),
                        source_handle: None,
                    },
                    id,
                    layer: LayerId(7),
                    space: SpaceId::Model,
                    geometry: SemanticGeometry::Line {
                        start: point(0.0, 0.0),
                        end: point(1.0, 0.0),
                    },
                    draw_order: 0,
                })
                .unwrap();
            staged.commit().unwrap();
        }
        document.drawing = Arc::new(candidate);
        id
    };
    select(&mut session, &[line]);
    expect_refusal(
        &mut app,
        &mut session,
        CommandPayload::None,
        "shp2blk.not_shape",
    );

    // A name-referenced shape cannot be outlined.
    let named = insert_shape(
        &mut app,
        0,
        p3(0.0, 0.0, 0.0),
        1.0,
        0.0,
        Some("complex.shx"),
        SpaceId::Model,
    );
    select(&mut session, &[named]);
    expect_refusal(
        &mut app,
        &mut session,
        CommandPayload::None,
        "shp2blk.shape_by_name",
    );

    // A shape without a font key is refused by name.
    let fontless = insert_shape(
        &mut app,
        65,
        p3(0.0, 0.0, 0.0),
        1.0,
        0.0,
        None,
        SpaceId::Model,
    );
    select(&mut session, &[fontless]);
    expect_refusal(
        &mut app,
        &mut session,
        CommandPayload::None,
        "shp2blk.font_missing",
    );

    // A payload is refused before anything else.
    expect_refusal(
        &mut app,
        &mut session,
        CommandPayload::Mode(AppMode::Work),
        "shp2blk.payload",
    );

    // A block-member shape is refused by name (it cannot become a model INSERT).
    let member = {
        let document = app.workspace.documents.get_mut(&DocumentId(1)).unwrap();
        let mut candidate = document.drawing.as_ref().clone();
        let block = candidate.allocate_block_id();
        let id = candidate.allocate_entity_id();
        let transaction = crate::app_drawing::next_transaction_id();
        {
            let mut staged = candidate
                .begin_drawing_transaction("fixture member shape", transaction)
                .unwrap();
            staged
                .stage_create_block(BlockRow {
                    definition: BlockDefinition {
                        id: block,
                        entities: vec![id],
                        dynamic_visibility: None,
                    },
                    metadata: Some(BlockMetadata {
                        name: "MEMBER".into(),
                        base_point: Point3::default(),
                    }),
                })
                .unwrap();
            staged
                .insert_entity(DbEntity {
                    object: DbObject {
                        id: ObjectId(id.0),
                        type_key: "AcDbShape".into(),
                        revision: Revision(0),
                        source_handle: None,
                    },
                    id,
                    layer: LayerId(7),
                    space: SpaceId::Block(block),
                    geometry: SemanticGeometry::Shape {
                        shape_name: String::new(),
                        code: 65,
                        position: p3(0.0, 0.0, 0.0),
                        size: 1.0,
                        rotation: 0.0,
                        font: Some("complex.shx".into()),
                    },
                    draw_order: 0,
                })
                .unwrap();
            staged.commit().unwrap();
        }
        document.drawing = Arc::new(candidate);
        id
    };
    select(&mut session, &[member]);
    expect_refusal(
        &mut app,
        &mut session,
        CommandPayload::None,
        "shp2blk.not_model_space",
    );
}
