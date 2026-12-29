
#[test]
fn unload_refuses_unknown_nested_locked_already_ambiguous_and_viewer_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);

    // Unknown name.
    let error = unload(&mut app, &mut session, &["NOPE"]).expect_err("unknown");
    assert!(
        format!("{error:?}").contains("xref.unload_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // A refused second name in the same line rolls back the first (zero write).
    let error =
        unload(&mut app, &mut session, &["XREF-A", "NOPE"]).expect_err("one bad name refuses all");
    assert!(
        format!("{error:?}").contains("xref.unload_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(
        db_of(&app).external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );
    assert!(!db_of(&app).entity_hidden(EntityId(1)));

    // Unloading again after a successful unload refuses by name and writes
    // nothing.
    unload(&mut app, &mut session, &["XREF-A"]).expect("first unload");
    let after_first = revision(&app);
    let depth = undo_depth(&app);
    let error = unload(&mut app, &mut session, &["XREF-A"]).expect_err("already unloaded");
    assert!(
        format!("{error:?}").contains("xref.unload_already"),
        "{error:?}"
    );
    assert_eq!(revision(&app), after_first);
    assert_eq!(undo_depth(&app), depth);

    // Nested reference (depth > 0) refuses.
    let (mut app2, mut session2) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 2, "NESTED|WALLS", true, false);
    block(&mut builder, 1, "NESTED", &[10]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("NESTED", Some(1), 1))
        .unwrap();
    publish(&mut app2, builder);
    let before2 = revision(&app2);
    let error = unload(&mut app2, &mut session2, &["NESTED"]).expect_err("nested depth");
    assert!(
        format!("{error:?}").contains("xref.unload_nested"),
        "{error:?}"
    );
    assert_eq!(revision(&app2), before2);
    assert_eq!(
        db_of(&app2).external_reference("NESTED").unwrap().status,
        ExternalReferenceStatus::Loaded
    );

    // A reference inserted inside a host block definition is nested too.
    let (mut app3, mut session3) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 2, "INBLOCK|WALLS", true, false);
    block(&mut builder, 1, "INBLOCK", &[10]);
    block(&mut builder, 3, "HOST-BLOCK", &[5]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(5, 1, SpaceId::Block(BlockId(3)), 1))
        .unwrap();
    builder
        .insert_entity(insert(6, 3, SpaceId::Model, 2))
        .unwrap();
    builder
        .insert_external_reference(reference("INBLOCK", Some(1), 0))
        .unwrap();
    publish(&mut app3, builder);
    let before3 = revision(&app3);
    let error = unload(&mut app3, &mut session3, &["INBLOCK"]).expect_err("insert in block");
    assert!(
        format!("{error:?}").contains("xref.unload_nested"),
        "{error:?}"
    );
    assert_eq!(revision(&app3), before3);
    assert_eq!(undo_depth(&app3), 0);
    assert!(!db_of(&app3).entity_hidden(EntityId(5)));

    // A locked xref-dependent layer refuses the whole unload.
    let (mut app4, mut session4) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 2, "LOCKED-A|WALLS", true, true);
    block(&mut builder, 1, "LOCKED-A", &[10]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("LOCKED-A", Some(1), 0))
        .unwrap();
    publish(&mut app4, builder);
    let before4 = revision(&app4);
    let error = unload(&mut app4, &mut session4, &["LOCKED-A"]).expect_err("locked");
    assert!(
        format!("{error:?}").contains("xref.unload_locked"),
        "{error:?}"
    );
    assert_eq!(revision(&app4), before4);
    assert_eq!(undo_depth(&app4), 0);
    assert_eq!(
        db_of(&app4).external_reference("LOCKED-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );
    assert!(!db_of(&app4).entity_hidden(EntityId(1)));

    // Two references whose names differ only by case: spelling the shared
    // case-insensitive form is ambiguous.
    let (mut app5, mut session5) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    builder
        .insert_external_reference(reference("Site", None, 0))
        .unwrap();
    builder
        .insert_external_reference(reference("site", None, 0))
        .unwrap();
    publish(&mut app5, builder);
    let before5 = revision(&app5);
    let error = unload(&mut app5, &mut session5, &["SITE"]).expect_err("ambiguous");
    assert!(
        format!("{error:?}").contains("xref.unload_ambiguous"),
        "{error:?}"
    );
    assert_eq!(revision(&app5), before5);
    assert_eq!(db_of(&app5).external_references().count(), 2);

    // Viewer mode refuses with a permission error and no write.
    let (mut app6, mut session6) = fixture();
    let before6 = revision(&app6);
    session6.switch_mode(AppMode::Viewer).expect("Viewer");
    let error = unload(&mut app6, &mut session6, &["XREF-A"]).expect_err("Viewer refuses");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app6), before6);
    assert_eq!(
        db_of(&app6).external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );
}

#[test]
fn unload_clears_stale_session_selection_references() {
    let (mut app, mut session) = fixture();
    let selected = cad_domain::SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: cad_domain::InstancePath::default(),
        sub_element: None,
    };
    session.selection.insert(selected.clone());
    session.hidden_entities.insert(selected);
    unload(&mut app, &mut session, &["XREF-A"]).expect("unload");
    assert!(
        session.selection.refs().is_empty(),
        "the hidden instance is dropped from the selection"
    );
    assert!(
        session.hidden_entities.is_empty(),
        "a stale session-hidden reference to the instance is dropped too"
    );
}
