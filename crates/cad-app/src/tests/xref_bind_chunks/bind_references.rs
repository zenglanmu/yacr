
#[test]
fn bind_two_references_in_one_undo_step_and_duplicates_apply_once() {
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
    let outcome = bind(&mut app, &mut session, &["XREF-A", "XREF-A", "XREF-B"]).expect("bind");
    assert_eq!(revision(&app), Revision(before.0 + 1), "still one revision");
    assert_eq!(undo_depth(&app), 1, "still one undo step");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|entry| entry.code == "xref.bound")
            .count(),
        2,
        "a duplicate name applies once"
    );
    let drawing = db_of(&app);
    assert_eq!(drawing.external_references().count(), 0);
    assert_eq!(drawing.block_name(BlockId(2)), Some("XREF-A$0$PART"));
    assert_eq!(drawing.block_name(BlockId(4)), Some("XREF-B$0$PART"));
    assert_eq!(layer_name(drawing, 1), "XREF-A$0$PART");
    assert_eq!(layer_name(drawing, 2), "XREF-B$0$PART");
    for layer in drawing.layers() {
        assert!(!layer.name.contains('|'), "no | residue: {}", layer.name);
    }
    for (_, metadata) in drawing.block_metadata_entries() {
        assert!(
            metadata.name.contains("$0$") || metadata.name == "XREF-A" || metadata.name == "XREF-B",
            "BIND keeps the namespace on blocks: {}",
            metadata.name
        );
    }
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(db_of(&app).external_references().count(), 2);
    assert_eq!(db_of(&app).block_name(BlockId(2)), Some("XREF-A$0$PART"));
    assert_eq!(layer_name(db_of(&app), 2), "XREF-B|PART");
}

#[test]
fn bind_refuses_unknown_scoped_cases_with_zero_writes() {
    // Unknown / empty / ambiguous names.
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    for (name, code) in [("NOPE", "xref.bind_unknown"), ("", "xref.bind_name_empty")] {
        let error = bind(&mut app, &mut session, &[name]).expect_err("refused");
        assert!(format!("{error:?}").contains(code), "{name}: {error:?}");
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), 0);
        assert_eq!(db_of(&app).external_references().count(), 2);
    }

    // Two case variants resolve ambiguously.
    let (mut app_amb, mut session_amb) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    builder
        .insert_external_reference(reference("Site", None, 0))
        .unwrap();
    builder
        .insert_external_reference(reference("site", None, 0))
        .unwrap();
    publish(&mut app_amb, builder);
    let error = bind(&mut app_amb, &mut session_amb, &["SITE"]).expect_err("ambiguous");
    assert!(
        format!("{error:?}").contains("xref.bind_ambiguous"),
        "{error:?}"
    );
    assert_eq!(db_of(&app_amb).external_references().count(), 2);

    // Nested reference (depth > 0).
    let (mut app_nested, mut session_nested) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "NESTED|WALLS", true, false);
    block(&mut builder, 1, "NESTED", &[10]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("NESTED", Some(1), 1))
        .unwrap();
    publish(&mut app_nested, builder);
    let error = bind(&mut app_nested, &mut session_nested, &["NESTED"]).expect_err("nested");
    assert!(
        format!("{error:?}").contains("xref.bind_nested"),
        "{error:?}"
    );
    assert_eq!(db_of(&app_nested).external_references().count(), 1);
    assert_eq!(layer_name(db_of(&app_nested), 1), "NESTED|WALLS");

    // Unloaded reference.
    let (mut app_un, mut session_un) = fixture();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-U|WALLS", true, false);
    block(&mut builder, 1, "XREF-U", &[10]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    let mut row = reference("XREF-U", Some(1), 0);
    row.status = ExternalReferenceStatus::Unloaded;
    builder.insert_external_reference(row).unwrap();
    publish(&mut app_un, builder);
    let before_un = revision(&app_un);
    let error = bind(&mut app_un, &mut session_un, &["XREF-U"]).expect_err("unloaded");
    assert!(
        format!("{error:?}").contains("xref.bind_not_loaded"),
        "{error:?}"
    );
    assert_eq!(revision(&app_un), before_un);
    assert!(db_of(&app_un).external_reference("XREF-U").is_some());
    assert_eq!(layer_name(db_of(&app_un), 1), "XREF-U|WALLS");
}

#[test]
fn bind_refuses_dynamic_opaque_locked_and_unresolved_symbols_with_zero_writes() {
    // Dynamic block descriptor on an owned namespaced block.
    let (mut app_dyn, mut session_dyn) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-D|WALLS", true, false);
    block(&mut builder, 1, "XREF-D", &[10]);
    block(&mut builder, 2, "XREF-D$0$DYN", &[11]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(11, 1, SpaceId::Block(BlockId(2)), 1))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 2))
        .unwrap();
    builder
        .set_block_dynamic_visibility(
            BlockId(2),
            DynamicBlockVisibility {
                member_entities: Vec::new(),
                states: Vec::new(),
                active_state: None,
            },
        )
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-D", Some(1), 0))
        .unwrap();
    publish(&mut app_dyn, builder);
    let before = revision(&app_dyn);
    let error = bind(&mut app_dyn, &mut session_dyn, &["XREF-D"]).expect_err("dynamic");
    assert!(
        format!("{error:?}").contains("xref.bind_dynamic_block"),
        "{error:?}"
    );
    assert_eq!(revision(&app_dyn), before);
    assert_eq!(layer_name(db_of(&app_dyn), 1), "XREF-D|WALLS");

    // Opaque/proxy member entity.
    let (mut app_op, mut session_op) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-O|WALLS", true, false);
    block(&mut builder, 1, "XREF-O", &[10]);
    let mut opaque = line(10, 1, SpaceId::Block(BlockId(1)), 0);
    opaque.object.type_key = "AcDbOpaque".into();
    opaque.geometry = SemanticGeometry::Opaque {
        type_key: "AcDbOpaque".into(),
        version: 1,
        payload: vec![1, 2, 3],
    };
    builder.insert_entity(opaque).unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-O", Some(1), 0))
        .unwrap();
    publish(&mut app_op, builder);
    let before = revision(&app_op);
    let error = bind(&mut app_op, &mut session_op, &["XREF-O"]).expect_err("opaque");
    assert!(
        format!("{error:?}").contains("xref.bind_opaque"),
        "{error:?}"
    );
    assert_eq!(revision(&app_op), before);
    assert!(db_of(&app_op).external_reference("XREF-O").is_some());

    // Locked xref-dependent layer.
    let (mut app_lock, mut session_lock) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-L|WALLS", true, true);
    block(&mut builder, 1, "XREF-L", &[10]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-L", Some(1), 0))
        .unwrap();
    publish(&mut app_lock, builder);
    let before = revision(&app_lock);
    let error = bind(&mut app_lock, &mut session_lock, &["XREF-L"]).expect_err("locked");
    assert!(
        format!("{error:?}").contains("xref.bind_locked"),
        "{error:?}"
    );
    assert_eq!(revision(&app_lock), before);
    assert_eq!(layer_name(db_of(&app_lock), 1), "XREF-L|WALLS");

    // Unresolved text style on a member entity.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-S|TEXT", true, false);
    block(&mut builder, 1, "XREF-S", &[10]);
    let mut text = line(10, 1, SpaceId::Block(BlockId(1)), 0);
    text.object.type_key = "AcDbText".into();
    text.geometry = SemanticGeometry::Text {
        text: "XREF TEXT".into(),
        position: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        style: cad_domain::StyleId(7),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: cad_domain::TextAlignH::Left,
        v_align: cad_domain::TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    };
    builder.insert_entity(text).unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-S", Some(1), 0))
        .unwrap();
    publish(&mut app_lock, builder);
    let before = revision(&app_lock);
    let error = bind(&mut app_lock, &mut session_lock, &["XREF-S"]).expect_err("style");
    assert!(
        format!("{error:?}").contains("xref.bind_unresolved_style"),
        "{error:?}"
    );
    assert_eq!(revision(&app_lock), before);
    assert!(db_of(&app_lock).external_reference("XREF-S").is_some());

    // The same text member binds once the style row resolves in the host
    // drawing; the style row itself is shared, not renamed (reported).
    let (mut app_ok, mut session_ok) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-S|TEXT", true, false);
    block(&mut builder, 1, "XREF-S", &[10]);
    let mut text = line(10, 1, SpaceId::Block(BlockId(1)), 0);
    text.object.type_key = "AcDbText".into();
    text.geometry = SemanticGeometry::Text {
        text: "XREF TEXT".into(),
        position: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        style: cad_domain::StyleId(7),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: cad_domain::TextAlignH::Left,
        v_align: cad_domain::TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    };
    builder.insert_entity(text).unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_style(Style {
            id: cad_domain::StyleId(7),
            name: "HOST-STYLE".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-S", Some(1), 0))
        .unwrap();
    publish(&mut app_ok, builder);
    let outcome = bind(&mut app_ok, &mut session_ok, &["XREF-S"]).expect("resolved style");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.bind_tables_not_bound"));
    assert_eq!(layer_name(db_of(&app_ok), 1), "XREF-S$0$TEXT");
    assert_eq!(
        db_of(&app_ok).styles().count(),
        1,
        "the shared host style row is neither renamed nor duplicated"
    );

    // Unresolved linetype on an owned xref layer.
    let (mut app_lt, mut session_lt) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-T|WALLS", true, false);
    let mut attributes = LayerAttributes::default();
    attributes.xref_dependent = true;
    attributes.linetype = "MISSING-DASH".into();
    builder
        .set_layer_attributes(LayerId(1), attributes)
        .unwrap();
    block(&mut builder, 1, "XREF-T", &[10]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-T", Some(1), 0))
        .unwrap();
    publish(&mut app_lt, builder);
    let before = revision(&app_lt);
    let error = bind(&mut app_lt, &mut session_lt, &["XREF-T"]).expect_err("linetype");
    assert!(
        format!("{error:?}").contains("xref.bind_unresolved_linetype"),
        "{error:?}"
    );
    assert_eq!(revision(&app_lt), before);
    assert_eq!(layer_name(db_of(&app_lt), 1), "XREF-T|WALLS");
}

#[test]
fn bind_rolls_back_the_whole_line_when_a_later_name_is_refused_and_refuses_viewer() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let error = bind(&mut app, &mut session, &["XREF-A", "NOPE"]).expect_err("refused");
    assert!(
        format!("{error:?}").contains("xref.bind_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(db_of(&app).external_references().count(), 2);
    assert_eq!(layer_name(db_of(&app), 2), "XREF-A|WALLS");

    session.switch_mode(AppMode::Viewer).expect("Viewer");
    let error = bind(&mut app, &mut session, &["XREF-A"]).expect_err("Viewer refuses bind");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).external_reference("XREF-A").is_some());
}

#[test]
fn bind_interacts_with_detach_and_unload_by_removing_the_row() {
    let (mut app, mut session) = fixture();
    bind(&mut app, &mut session, &["XREF-A"]).expect("bind");
    let after_bind = revision(&app);
    assert!(db_of(&app).external_reference("XREF-A").is_none());

    // Detach refuses an already-bound name with zero writes.
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::DashXRef),
                CommandPayload::XrefDetach(vec!["XREF-A".to_string()]),
            ),
        )
        .expect_err("detach after bind");
    assert!(
        format!("{error:?}").contains("xref.detach_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), after_bind);

    // Unload refuses the same name with zero writes.
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::DashXRef),
                CommandPayload::XrefUnload(vec!["XREF-A".to_string()]),
            ),
        )
        .expect_err("unload after bind");
    assert!(
        format!("{error:?}").contains("xref.unload_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), after_bind);

    // Undo restores the reference row; detach then works again in one step.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo bind");
    assert!(db_of(&app).external_reference("XREF-A").is_some());
    app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefDetach(vec!["XREF-A".to_string()]),
        ),
    )
    .expect("detach after undo");
    assert!(db_of(&app).external_reference("XREF-A").is_none());
}
