
#[test]
fn reload_refuses_cycles_and_nested_references() {
    // A directly attached reference whose path resolves to the host drawing is
    // a cycle: the loader refuses before parsing anything.
    let (mut app, mut session) =
        fixture_with_reference(ExternalReferenceStatus::Loaded, "host.dxf");
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("host.dxf", referenced_line_dxf("1.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("a reference resolving to the host drawing is a cycle");
    assert!(format!("{error:?}").contains("xref.reload_cycle"));
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).entity(EntityId(10)).is_some());

    // A nested reference inside the reloaded file that resolves back to the
    // host is also a cycle. The referenced file itself parses; its nested row
    // is recorded as `cycle`, and the loader refuses the whole reload.
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_with_xref_dxf("host.dxf"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("a nested reference back to the host is a cycle");
    assert!(format!("{error:?}").contains("xref.reload_cycle"));
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).entity(EntityId(10)).is_some());

    // depth > 0 refuses before reading anything.
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    block(&mut builder, 1, "OUTER", &[]);
    block(&mut builder, 2, "OUTER$0$INNER", &[]);
    builder
        .insert_external_reference(reference(
            "OUTER",
            "outer.dxf",
            1,
            ExternalReferenceStatus::Loaded,
        ))
        .unwrap();
    builder
        .insert_external_reference(ExternalReference {
            name: "OUTER$0$INNER".into(),
            raw_path: "inner.dxf".into(),
            resolved_path: Some("/drawings/inner.dxf".into()),
            block: Some(BlockId(2)),
            overlay: false,
            depth: 1,
            status: ExternalReferenceStatus::Loaded,
            reason: None,
            path_type: None,
        })
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["OUTER$0$INNER"],
        &[("inner.dxf", referenced_line_dxf("1.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("nested reference is refused");
    assert!(format!("{error:?}").contains("xref.reload_nested"));
    assert_eq!(revision(&app), before);
}

#[test]
fn reload_refuses_a_corrupt_source_with_a_stable_code_and_zero_writes() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    // Non-DXF bytes are refused with a stable code and zero writes (the
    // dynamic-visibility refusal is enforced in `plan_xref_merge`).
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", "not a drawing".to_string())],
        Some("/drawings/host.dxf"),
    )
    .expect_err("non-DXF source refuses");
    assert!(format!("{error:?}").contains("xref.reload_unsupported"));
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).entity(EntityId(10)).is_some());
}

#[test]
fn reload_refuses_a_locked_xref_layer_with_zero_writes() {
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 5, "REF|0", true, true);
    block(&mut builder, 1, "REF", &[10]);
    builder
        .insert_entity(line(10, 5, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference(
            "REF",
            "base.dxf",
            1,
            ExternalReferenceStatus::Loaded,
        ))
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_line_dxf("2.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("locked xref layer refuses");
    assert!(format!("{error:?}").contains("xref.reload_locked"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn reload_is_atomic_across_multiple_names() {
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    block(&mut builder, 1, "A", &[10]);
    block(&mut builder, 2, "B", &[20]);
    builder
        .insert_entity(line(10, 0, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(20, 0, SpaceId::Block(BlockId(2)), 1))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 2))
        .unwrap();
    builder
        .insert_entity(insert(2, 2, SpaceId::Model, 3))
        .unwrap();
    builder
        .insert_external_reference(reference("A", "a.dxf", 1, ExternalReferenceStatus::Loaded))
        .unwrap();
    builder
        .insert_external_reference(reference("B", "b.dxf", 2, ExternalReferenceStatus::Loaded))
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    // Only A's file exists: B fails and the whole line must write nothing.
    let error = reload(
        &mut app,
        &mut session,
        &["A", "B"],
        &[("a.dxf", referenced_line_dxf("1.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("second name fails");
    assert!(format!("{error:?}").contains("xref.reload_missing"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    let drawing = db_of(&app);
    assert!(drawing.entity(EntityId(10)).is_some());
    assert!(drawing.entity(EntityId(20)).is_some());
    assert!(drawing.layer_id_by_name("A|0").is_none());

    // Both files exist: one revision, one undo step, both replaced.
    let outcome = reload(
        &mut app,
        &mut session,
        &["A", "B", "A"],
        &[
            ("a.dxf", referenced_line_dxf("1.0")),
            ("b.dxf", referenced_line_dxf("2.0")),
        ],
        Some("/drawings/host.dxf"),
    )
    .expect("both names reload");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    assert!(drawing.entity(EntityId(10)).is_none());
    assert!(drawing.entity(EntityId(20)).is_none());
    assert_eq!(drawing.block(BlockId(1)).expect("A").entities.len(), 1);
    assert_eq!(drawing.block(BlockId(2)).expect("B").entities.len(), 1);
}

#[test]
fn reload_replaces_namespaced_nested_blocks_and_nested_xref_rows() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_with_block_dxf())],
        Some("/drawings/host.dxf"),
    )
    .expect("reload with a namespaced block");
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    let target = drawing.block(BlockId(1)).expect("target block");
    // Model-space LINE + the INSERT of the namespaced NESTED block.
    assert_eq!(target.entities.len(), 2, "{:?}", target.entities);
    let nested = drawing
        .block_by_name("REF$0$NESTED")
        .expect("namespaced block created");
    assert_eq!(nested.entities.len(), 1, "block-space member merged");
    assert_eq!(
        drawing.entity(nested.entities[0]).expect("member").space,
        SpaceId::Block(nested.id)
    );
    // Undo removes the namespaced block again.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let drawing = db_of(&app);
    assert!(drawing.block_by_name("REF$0$NESTED").is_none());
    assert_eq!(
        drawing.block(BlockId(1)).expect("block").entities,
        vec![EntityId(10)]
    );
}

#[test]
fn change_path_updates_the_saved_path_only_after_the_new_source_merges() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    // A failing new path keeps the old path and content verbatim.
    let error = change_path(
        &mut app,
        &mut session,
        "REF",
        "missing.dxf",
        &[("base.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("missing new path refuses");
    assert!(format!("{error:?}").contains("xref.path_missing"));
    assert_eq!(revision(&app), before);
    let row = db_of(&app).external_reference("REF").expect("row").clone();
    assert_eq!(row.raw_path, "base.dxf");
    assert_eq!(row.resolved_path.as_deref(), Some("/drawings/base.dxf"));
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    assert!(db_of(&app).entity(EntityId(10)).is_some());
    assert_eq!(undo_depth(&app), 0);

    // A valid new path reads+merges first, then atomically updates the row.
    let outcome = change_path(
        &mut app,
        &mut session,
        "REF",
        "new.dxf",
        &[("new.dxf", referenced_line_dxf("7.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("valid new path");
    assert!(outcome.changes.is_some());
    assert!(diagnostic(&outcome, "xref.path_changed")
        .message
        .contains("new.dxf"));
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    let row = db_of(&app).external_reference("REF").expect("row").clone();
    assert_eq!(row.raw_path, "new.dxf");
    assert_eq!(row.resolved_path.as_deref(), Some("/drawings/new.dxf"));
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    let new_member = db_of(&app).block(BlockId(1)).expect("block").entities[0];
    assert_ne!(new_member, EntityId(10));
    assert!(db_of(&app).entity(EntityId(10)).is_none());

    // Undo restores the old path, state and members in one step.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let drawing = db_of(&app);
    let row = drawing.external_reference("REF").expect("row");
    assert_eq!(row.raw_path, "base.dxf");
    assert_eq!(row.resolved_path.as_deref(), Some("/drawings/base.dxf"));
    assert_eq!(
        drawing.block(BlockId(1)).expect("block").entities,
        vec![EntityId(10)]
    );
}

#[test]
fn change_path_rejects_empty_names_paths_and_cycles_with_zero_writes() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    for (name, new_path, expected) in [
        ("", "new.dxf", "xref.path_name_empty"),
        ("REF", "", "xref.path_empty"),
    ] {
        let error = change_path(
            &mut app,
            &mut session,
            name,
            new_path,
            &[("new.dxf", referenced_line_dxf("2.0"))],
            Some("/drawings/host.dxf"),
        )
        .expect_err("empty name/path refuses");
        assert!(format!("{error:?}").contains(expected), "{error}");
    }
    let error = change_path(
        &mut app,
        &mut session,
        "REF",
        "host.dxf",
        &[("host.dxf", referenced_line_dxf("2.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("cycle refuses");
    assert!(format!("{error:?}").contains("xref.path_cycle"));
    assert_eq!(revision(&app), before);
    let row = db_of(&app).external_reference("REF").expect("row");
    assert_eq!(row.raw_path, "base.dxf");
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    assert!(db_of(&app).entity(EntityId(10)).is_some());
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn reload_without_a_host_file_source_refuses_with_zero_writes() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::DashXRef),
                CommandPayload::XrefRuntime(XrefRuntimeCommand {
                    action: XrefRuntimeAction::Reload {
                        names: vec!["REF".to_string()],
                    },
                    options: None,
                    host_path: None,
                    default_path_type: crate::XrefPathType::Full,
                }),
            ),
        )
        .expect_err("no file source refuses");
    assert!(format!("{error:?}").contains("xref.reload_browser_unavailable"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn reload_is_refused_in_viewer_mode() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    session.switch_mode(AppMode::Viewer).expect("Viewer");
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("viewer mode refuses");
    assert!(matches!(error, CadError::PermissionDenied));
    assert_eq!(revision(&app), Revision(0));
}
