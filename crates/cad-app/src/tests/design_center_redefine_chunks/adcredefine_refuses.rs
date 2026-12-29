
#[test]
fn adcredefine_refuses_an_unsupported_source_member_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    // The source top block references an anonymous block `*U1`; the extractor
    // refuses anonymous blocks as unsupported before returning any rows.
    let error = run(
        &mut app,
        &mut session,
        "TITLE",
        true,
        source_with(source_dxf("TITLE", "*U1", 2.0, 3.0)),
    )
    .expect_err("unsupported source block must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    let title = db.block_by_name("TITLE").expect("target untouched");
    assert_eq!(title.entities, vec![EntityId(100)], "old members kept");
    assert_eq!(
        db.block_metadata(BlockId(2)).expect("metadata").base_point,
        point(5.0, 5.0)
    );
    assert!(db.block_by_name("*U1").is_none());
    assert!(db.style_by_name("NOTES").is_none());
}

#[test]
fn adcredefine_refuses_a_same_name_nested_block_without_writes() {
    let (mut app, mut session) = target_app();
    // Add a local INNER block to the target so the nested conflict is real.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    // Rebuild the same target rows plus a local INNER (id 4) with one member.
    builder
        .insert_entity(line_entity(
            100,
            (9.0, 9.0),
            (9.0, 10.0),
            LayerId(3),
            SpaceId::Block(BlockId(2)),
            5,
        ))
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "TITLE", point(5.0, 5.0))
        .unwrap();
    builder
        .insert_entity(insert_entity(200, BlockId(2), LayerId(0), 0))
        .unwrap();
    builder
        .insert_entity(line_entity(
            400,
            (4.0, 4.0),
            (4.0, 5.0),
            LayerId(3),
            SpaceId::Block(BlockId(4)),
            1,
        ))
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(4),
            entities: vec![EntityId(400)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(4), "INNER", point(0.0, 0.0))
        .unwrap();
    let drawing = builder.finish().expect("fixture with INNER");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);

    let before_revision = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        "Title",
        true,
        source_with(source_dxf("Title", "INNER", 2.0, 3.0)),
    )
    .expect_err("nested block conflict must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_exists"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    assert_eq!(
        db.block_metadata(BlockId(2)).expect("metadata").base_point,
        point(5.0, 5.0),
        "target untouched on nested conflict"
    );
    assert_eq!(
        db.block_by_name("TITLE").expect("TITLE").entities,
        vec![EntityId(100)]
    );
    assert_eq!(
        db.block_by_name("INNER").expect("INNER").entities,
        vec![EntityId(400)],
        "local nested block untouched"
    );
    assert!(db.style_by_name("NOTES").is_none());
}

#[test]
fn adcredefine_refuses_a_unknown_source_block_without_writes() {
    let (mut app, mut session) = target_app();
    // The target exists, but the source drawing has no block named `MISSING`.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "MISSING", point(0.0, 0.0))
        .unwrap();
    let drawing = builder.finish().expect("target fixture");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    let before_revision = revision(&app);

    let error = run(
        &mut app,
        &mut session,
        "MISSING",
        true,
        source_with(source_dxf("Title", "INNER", 0.0, 0.0)),
    )
    .expect_err("unknown source block must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_missing"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).block_by_name("INNER").is_none());
    assert!(db_of(&app).style_by_name("NOTES").is_none());
}

#[test]
fn adcredefine_without_file_source_refuses_by_name() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let error =
        run(&mut app, &mut session, "TITLE", true, None).expect_err("no file source must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.no-file-access"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    assert_eq!(
        db.block_by_name("TITLE").expect("TITLE").entities,
        vec![EntityId(100)]
    );
}

#[test]
fn adcinsert_same_name_still_refuses_and_keeps_the_target_unchanged() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        "TITLE",
        false,
        source_with(source_dxf("TITLE", "INNER", 2.0, 3.0)),
    )
    .expect_err("insert must not replace an existing block");
    let message = refusal_message(&error);
    assert!(message.starts_with("adcinsert.block_exists"), "{message}");
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    assert_eq!(
        db.block_by_name("TITLE").expect("TITLE").entities,
        vec![EntityId(100)]
    );
    assert_eq!(
        db.block_metadata(BlockId(2)).expect("metadata").base_point,
        point(5.0, 5.0)
    );
    assert!(db.block_by_name("INNER").is_none());
}

#[test]
fn adcredefine_refuses_an_unsupported_kind_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let mut payload = payload(
        "TITLE",
        true,
        source_with(source_dxf("TITLE", "INNER", 0.0, 0.0)),
    );
    if let CommandPayload::DesignCenterInsert(command) = &mut payload {
        command.kind = "DIMSTYLE".to_string();
    }
    let error = app
        .execute(
            &mut session,
            command(CommandId::Extended(ExtendedCommandId::AdcInsert), payload),
        )
        .expect_err("non-BLOCK kind must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.kind_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn adcredefine_refuses_unreadable_and_oversized_sources_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);

    struct Failing(&'static str);
    impl DesignCenterFileSource for Failing {
        fn read(
            &self,
            _path: &Path,
            _max_bytes: u64,
        ) -> Result<Option<Arc<[u8]>>, DesignCenterFileError> {
            match self.0 {
                "too_large" => Err(DesignCenterFileError::TooLarge {
                    size: 99,
                    limit: 16,
                }),
                "missing" => Err(DesignCenterFileError::Missing("no such file".into())),
                _ => Err(DesignCenterFileError::Unreadable(
                    "permission denied".into(),
                )),
            }
        }
    }

    for (case, code) in [
        ("too_large", "adcinsert.too_large"),
        ("missing", "adcinsert.path_missing"),
        ("unreadable", "adcinsert.unreadable"),
    ] {
        let source: Option<Arc<dyn DesignCenterFileSource>> = Some(Arc::new(Failing(case)));
        let error = run(&mut app, &mut session, "TITLE", true, source)
            .expect_err("failing source must refuse");
        let message = refusal_message(&error);
        assert!(message.starts_with(code), "{case}: {message}");
        assert_eq!(revision(&app).0, before_revision.0, "{case}: zero writes");
        assert_eq!(undo_depth(&app), 0, "{case}: no history");
    }
}
