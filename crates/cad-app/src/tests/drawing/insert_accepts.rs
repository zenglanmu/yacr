
#[test]
fn insert_accepts_a_block_whose_definition_contains_a_nested_insert() {
    // Block "A" contains a reference to block "Inner". Inserting "A" creates one
    // reference and composes at display time; nothing in either definition is
    // rewritten and no new block row appears.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(101)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(block_member(
        100,
        SemanticGeometry::Insert {
            block: BlockId(1),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        BlockId(0),
    ))
    .unwrap();
    b.insert_entity(block_member(
        101,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        BlockId(1),
    ))
    .unwrap();
    b.set_block_metadata(BlockId(0), "A", point(0.0, 0.0))
        .unwrap();
    b.set_block_metadata(BlockId(1), "Inner", point(0.0, 0.0))
        .unwrap();
    let nested = b.finish().unwrap();

    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(nested),
            identity: DocumentIdentity::Sha256([13u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let blocks_before = block_count(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::InsertBlock,
        insert(p3(4.0, 4.0, 0.0), "A"),
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 1);
    assert!(matches!(
        &drawing(&app)
            .entity(EntityId(outcome.objects[0].0))
            .unwrap()
            .geometry,
        SemanticGeometry::Insert { block, .. } if *block == BlockId(0)
    ));
    assert_eq!(block_count(&app), blocks_before, "no definition write");
}

#[test]
fn insert_is_work_only_and_viewer_refuses_before_any_write() {
    let (mut app, mut session) = insert_app();
    let rev = revision(&app);
    session.switch_mode(AppMode::Viewer).unwrap();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::InsertBlock,
        insert(p3(1.0, 2.0, 0.0), "B"),
    )
    .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
