
#[test]
fn insert_reuses_same_name_local_layer_and_block_without_incrementing_and_adopts_them() {
    let (mut app, mut session) = conflict_fixture();
    let before = revision(&app);
    let outcome = insert_xref(&mut app, &mut session, &["XREF-A"]).expect("insert");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let drawing = db_of(&app);

    // Local layer `WALLS` wins: its id and properties stay, the owned layer
    // row is gone, and every entity on the owned layer points at the local id.
    assert_eq!(layer_name(drawing, 1), "WALLS");
    let local_layer = drawing
        .layers()
        .find(|layer| layer.id == LayerId(1))
        .expect("local layer kept");
    assert!(!local_layer.visible, "the local layer keeps its properties");
    assert!(
        drawing.layers().all(|layer| layer.id != LayerId(2)),
        "the merged xref layer row is removed"
    );
    assert!(
        drawing.layers().all(|layer| !layer.name.contains('|')),
        "no `|` residue survives"
    );
    assert_eq!(drawing.entity(EntityId(10)).unwrap().layer, LayerId(1));
    assert_eq!(drawing.entity(EntityId(40)).unwrap().layer, LayerId(1));

    // Local block `NESTED` wins (no `$1$` increment): its row stays, the owned
    // block row and its member entity are gone, and the nested INSERT now
    // points at the local block id.
    assert_eq!(drawing.block_name(BlockId(3)), Some("NESTED"));
    assert!(
        drawing.block_name(BlockId(2)).is_none(),
        "the merged xref block row is removed"
    );
    assert!(
        drawing
            .block_metadata_entries()
            .all(|(_, metadata)| metadata.name != "XREF-A$0$NESTED"
                && !metadata.name.contains("$1$")),
        "no incremented or namespaced duplicate block name is invented"
    );
    assert!(
        drawing.entity(EntityId(12)).is_none(),
        "the merged block's member entity is dropped with the row"
    );
    let SemanticGeometry::Insert { block, .. } = &drawing.entity(EntityId(13)).unwrap().geometry
    else {
        panic!("entity 13 stays an INSERT");
    };
    assert_eq!(
        *block,
        BlockId(3),
        "the nested INSERT is retargeted to the local block"
    );
    assert!(drawing.external_reference("XREF-A").is_none());

    let inserted = outcome
        .diagnostics
        .iter()
        .find(|entry| entry.code == "xref.inserted")
        .expect("inserted diagnostic");
    assert!(
        inserted
            .message
            .contains("1 merged into existing local block"),
        "{}",
        inserted.message
    );
    assert!(
        inserted
            .message
            .contains("1 merged into existing local layer"),
        "{}",
        inserted.message
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.insert_shared_layers"));

    // Undo restores the owned rows, the dropped member entity and every
    // retargeted reference in one step.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    assert!(restored.external_reference("XREF-A").is_some());
    assert_eq!(restored.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert!(restored.entity(EntityId(12)).is_some());
    assert_eq!(layer_name(restored, 2), "XREF-A|WALLS");
    assert!(restored.layer_attributes(LayerId(2)).xref_dependent);
    assert_eq!(restored.entity(EntityId(10)).unwrap().layer, LayerId(2));
    assert_eq!(restored.entity(EntityId(40)).unwrap().layer, LayerId(2));
    assert_eq!(restored.entity(EntityId(12)).unwrap().layer, LayerId(2));
    let SemanticGeometry::Insert { block, .. } = &restored.entity(EntityId(13)).unwrap().geometry
    else {
        panic!("entity 13 stays an INSERT");
    };
    assert_eq!(*block, BlockId(2));
    assert!(
        !restored
            .layers()
            .find(|layer| layer.id == LayerId(1))
            .unwrap()
            .visible,
        "undo leaves the local layer untouched"
    );
    assert_eq!(revision(&app), Revision(before.0 + 2));
}

#[test]
fn insert_two_references_in_one_undo_step_reuses_the_earlier_local_objects_and_duplicates_apply_once(
) {
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-A|PART", true, false);
    layer(&mut builder, 2, "XREF-B|PART", true, false);
    block(&mut builder, 1, "XREF-A", &[10]);
    block(&mut builder, 2, "XREF-A$0$PART", &[11]);
    block(&mut builder, 3, "XREF-B", &[20]);
    block(&mut builder, 4, "XREF-B$0$PART", &[21]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(11, 1, SpaceId::Block(BlockId(2)), 1))
        .unwrap();
    builder
        .insert_entity(line(20, 2, SpaceId::Block(BlockId(3)), 2))
        .unwrap();
    builder
        .insert_entity(line(21, 2, SpaceId::Block(BlockId(4)), 3))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 4))
        .unwrap();
    builder
        .insert_entity(insert(2, 3, SpaceId::Model, 5))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(1), 0))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-B", Some(3), 0))
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    let outcome =
        insert_xref(&mut app, &mut session, &["XREF-A", "XREF-A", "XREF-B"]).expect("insert");
    assert_eq!(revision(&app), Revision(before.0 + 1), "still one revision");
    assert_eq!(undo_depth(&app), 1, "still one undo step");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|entry| entry.code == "xref.inserted")
            .count(),
        2,
        "a duplicate name applies once"
    );
    assert!(outcome.diagnostics.iter().any(|entry| {
        entry.code == "xref.inserted"
            && entry.message.contains("1 merged into existing local block")
            && entry.message.contains("1 merged into existing local layer")
    }));
    let drawing = db_of(&app);
    assert_eq!(drawing.external_references().count(), 0);
    assert_eq!(drawing.block_name(BlockId(1)), Some("XREF-A"));
    assert_eq!(drawing.block_name(BlockId(2)), Some("PART"));
    assert_eq!(drawing.block_name(BlockId(3)), Some("XREF-B"));
    assert!(
        drawing.block_name(BlockId(4)).is_none(),
        "the second reference's same-name block merges into the first local block"
    );
    assert!(
        drawing.layers().all(|layer| layer.id != LayerId(2)),
        "the second reference's same-name layer merges into the first local layer"
    );
    assert_eq!(layer_name(drawing, 1), "PART");
    assert!(drawing.layers().all(|layer| !layer.name.contains('|')));
    assert!(
        drawing
            .block_metadata_entries()
            .all(|(_, metadata)| metadata.name != "XREF-B$0$PART"
                && !metadata.name.contains("$0$PART_1")),
        "no incremented duplicate block name"
    );
    assert!(drawing.entity(EntityId(21)).is_none());
    assert_eq!(drawing.entity(EntityId(20)).unwrap().layer, LayerId(1));
    assert!(drawing.entity(EntityId(10)).is_some());
    assert!(drawing.entity(EntityId(11)).is_some());
    let SemanticGeometry::Insert { block, .. } = &drawing.entity(EntityId(2)).unwrap().geometry
    else {
        panic!("placement stays an INSERT");
    };
    assert_eq!(*block, BlockId(3));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    assert_eq!(restored.external_references().count(), 2);
    assert_eq!(restored.block_name(BlockId(2)), Some("XREF-A$0$PART"));
    assert_eq!(restored.block_name(BlockId(4)), Some("XREF-B$0$PART"));
    assert_eq!(layer_name(restored, 1), "XREF-A|PART");
    assert_eq!(layer_name(restored, 2), "XREF-B|PART");
    assert!(restored.entity(EntityId(21)).is_some());
    assert_eq!(restored.entity(EntityId(20)).unwrap().layer, LayerId(2));
}

#[test]
fn bind_on_the_same_fixture_keeps_the_namespace_names() {
    let (mut app, mut session) = fixture();
    let outcome = bind_xref(&mut app, &mut session, &["XREF-A"]).expect("bind");
    let drawing = db_of(&app);
    assert_eq!(drawing.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(layer_name(drawing, 2), "XREF-A$0$WALLS");
    assert_eq!(layer_name(drawing, 3), "XREF-A$0$SHARED");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.bound"));
    assert!(drawing.external_reference("XREF-A").is_none());
}
