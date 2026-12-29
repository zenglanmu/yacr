
#[test]
fn attach_honors_overlay_scale_rotation_and_insertion_point() {
    let (mut app, mut session) = empty_host();
    let mut request = spec("SITE", "site.dxf");
    request.overlay = true;
    request.scale = [2.0, 2.0, 2.0];
    request.rotation_degrees = 90.0;
    request.insertion = [10.0, 20.0, 0.0];
    let outcome = attach(
        &mut app,
        &mut session,
        &request,
        &[("site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("overlay attach succeeds");
    assert!(diagnostic(&outcome, "xref.attached")
        .message
        .contains("overlay"));
    assert!(diagnostic(&outcome, "xref.attached")
        .message
        .contains("uniform scale 2"));
    assert!(diagnostic(&outcome, "xref.attached")
        .message
        .contains("rotation 90 deg"));
    assert!(diagnostic(&outcome, "xref.attached")
        .message
        .contains("(10, 20, 0)"));
    assert!(diagnostic(&outcome, "xref.attach_scale_uniform")
        .message
        .contains("(2)"));
    let drawing = db_of(&app);
    let row = drawing.external_reference("SITE").expect("row");
    assert!(row.overlay, "OVERLAY flag stored on the xref row");
    let block_id = row.block.expect("block");
    let transform = insert_transform(drawing, block_id);
    // T(10,20) * Rz(90deg) * S(2): origin maps to the insertion point, and a
    // unit X vector maps to +Y scaled by the rotation and uniform scale.
    assert_point_near(transform.apply_point(xy(0.0, 0.0)), xy(10.0, 20.0));
    assert_point_near(transform.apply_point(xy(1.0, 0.0)), xy(10.0, 22.0));
    // The placement row on disk stores the transform, not xref-row fields.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_row = reopened.external_reference("SITE").expect("row");
    assert!(reopened_row.overlay);
    let reopened_transform = insert_transform(&reopened, block_id);
    assert_point_near(reopened_transform.apply_point(xy(1.0, 0.0)), xy(10.0, 22.0));
}

#[test]
fn attach_merges_namespaced_blocks_and_nested_xref_rows_and_undo_removes_them() {
    let (mut app, mut session) = empty_host();
    let outcome = attach(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        &[("site.dxf", referenced_with_block_dxf())],
        Some("/drawings/host.dxf"),
    )
    .expect("attach with a namespaced block succeeds");
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    let block_id = drawing
        .external_reference("SITE")
        .expect("row")
        .block
        .expect("block");
    // Model-space LINE + the INSERT of `<name>$0$NESTED`.
    assert_eq!(
        drawing
            .block(block_id)
            .expect("target block")
            .entities
            .len(),
        2
    );
    let nested = drawing
        .block_by_name("SITE$0$NESTED")
        .expect("namespaced block created");
    assert_eq!(nested.entities.len(), 1, "block-space member merged");
    assert_eq!(
        drawing.entity(nested.entities[0]).expect("member").space,
        SpaceId::Block(nested.id)
    );
    let placement_id = model_insert(drawing, block_id).expect("placement").id;
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let drawing = db_of(&app);
    assert!(drawing.external_reference("SITE").is_none());
    assert!(drawing.block(block_id).is_none());
    assert!(drawing.block_by_name("SITE$0$NESTED").is_none());
    assert!(drawing.entity(placement_id).is_none());

    // A referenced drawing with its own nested xref merges that row under the
    // namespaced block name and keeps its resolved path.
    let outcome = attach(
        &mut app,
        &mut session,
        &spec("OUTER", "base.dxf"),
        &[
            ("base.dxf", referenced_with_xref_dxf("child.dxf")),
            ("child.dxf", referenced_line_dxf("1.0")),
        ],
        Some("/drawings/host.dxf"),
    )
    .expect("attach with a nested xref succeeds");
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    let nested_row = drawing
        .external_reference("OUTER$0$LOOP")
        .expect("nested external-reference row created");
    assert_eq!(nested_row.raw_path, "child.dxf");
    assert_eq!(nested_row.status, ExternalReferenceStatus::Loaded);
    assert!(nested_row.block.is_some());
    assert_eq!(nested_row.depth, 1);
}

#[test]
fn attach_refuses_duplicate_names_and_block_collisions_with_zero_writes() {
    // Existing external-reference row with the same name (case-insensitive).
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    block(&mut builder, 1, "Site", &[]);
    builder
        .insert_external_reference(ExternalReference {
            name: "Site".into(),
            raw_path: "site.dxf".into(),
            resolved_path: Some("/drawings/site.dxf".into()),
            block: Some(BlockId(1)),
            overlay: false,
            depth: 0,
            status: ExternalReferenceStatus::Loaded,
            reason: None,
            path_type: None,
        })
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    let error = attach(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        &[("site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("duplicate reference name refuses");
    let text = format!("{error:?}");
    assert!(text.contains("xref.attach_name_collision"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).external_reference("SITE").is_none());
    assert_eq!(db_of(&app).external_references().count(), 1);

    // Existing block with the requested name, no xref row.
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    block(&mut builder, 1, "SITE", &[10]);
    builder
        .insert_entity(line(10, 0, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    let error = attach(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        &[("site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("block name collision refuses");
    let text = format!("{error:?}");
    assert!(text.contains("xref.attach_block_collision"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).external_reference("SITE").is_none());
    assert!(db_of(&app).entity(EntityId(10)).is_some());

    // Namespaced block `<name>$0$NESTED` collision from the referenced drawing.
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    block(&mut builder, 1, "SITE$0$NESTED", &[]);
    publish(&mut app, builder);
    let before = revision(&app);
    let error = attach(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        &[("site.dxf", referenced_with_block_dxf())],
        Some("/drawings/host.dxf"),
    )
    .expect_err("namespaced block collision refuses");
    let text = format!("{error:?}");
    assert!(text.contains("xref.attach_block_collision"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).external_reference("SITE").is_none());
    assert!(db_of(&app).block_by_name("SITE").is_none());
    assert!(db_of(&app).layer_id_by_name("SITE|0").is_none());
}

#[test]
fn attach_refuses_missing_corrupt_cycle_depth_and_budget_sources_with_zero_writes() {
    // Missing referenced file.
    let (mut app, mut session) = empty_host();
    let before = revision(&app);
    let error = attach(
        &mut app,
        &mut session,
        &spec("SITE", "missing.dxf"),
        &[("site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("missing file refuses");
    assert!(
        format!("{error:?}").contains("xref.attach_missing"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // Corrupt/non-DXF bytes.
    let error = attach(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        &[("site.dxf", "not a drawing".to_string())],
        Some("/drawings/host.dxf"),
    )
    .expect_err("corrupt source refuses");
    assert!(
        format!("{error:?}").contains("xref.attach_unsupported"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).external_reference("SITE").is_none());

    // Direct cycle: the referenced path resolves to the host drawing.
    let error = attach(
        &mut app,
        &mut session,
        &spec("SITE", "host.dxf"),
        &[("host.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("direct cycle refuses");
    assert!(
        format!("{error:?}").contains("xref.attach_cycle"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);

    // Nested cycle: a reference inside the attached file points back to host.
    let error = attach(
        &mut app,
        &mut session,
        &spec("SITE", "base.dxf"),
        &[("base.dxf", referenced_with_xref_dxf("host.dxf"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("nested cycle refuses");
    assert!(
        format!("{error:?}").contains("xref.attach_cycle"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);

    // Depth limit (`max_depth = 0` allows direct attachments only, so the
    // nested reference in the attached file exceeds it).
    let error = attach_with_options(
        &mut app,
        &mut session,
        &spec("SITE", "base.dxf"),
        options_with(
            &[
                ("base.dxf", referenced_with_xref_dxf("child.dxf")),
                ("child.dxf", referenced_line_dxf("1.0")),
            ],
            |options| options.with_max_depth(0),
        ),
        Some("/drawings/host.dxf"),
    )
    .expect_err("depth overflow refuses");
    assert!(
        format!("{error:?}").contains("xref.attach_depth"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);

    // Byte budget: a file larger than the configured total budget refuses.
    let error = attach_with_options(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        options_with(&[("site.dxf", referenced_line_dxf("5.0"))], |options| {
            options.with_budget(10)
        }),
        Some("/drawings/host.dxf"),
    )
    .expect_err("budget overflow refuses");
    assert!(
        format!("{error:?}").contains("xref.attach_budget"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).external_reference("SITE").is_none());
    assert!(db_of(&app).block_by_name("SITE").is_none());
    assert!(db_of(&app).layer_id_by_name("SITE|0").is_none());
    assert!(db_of(&app).entities().next().is_none());

    // Runtime without a host file source.
    let error = attach_with_options(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        None,
        None,
    )
    .expect_err("no file source refuses");
    assert!(
        format!("{error:?}").contains("xref.attach_browser_unavailable"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
}

#[test]
fn attach_refuses_invalid_arguments_with_zero_writes() {
    let (mut app, mut session) = empty_host();
    let before = revision(&app);
    let files = [("site.dxf", referenced_line_dxf("5.0"))];
    let case = |expected: &'static str, change: fn(&mut XrefAttachSpec)| {
        let mut request = spec("SITE", "site.dxf");
        change(&mut request);
        (request, expected)
    };
    let cases: Vec<(XrefAttachSpec, &'static str)> = vec![
        case("xref.attach_name_empty", |r| r.name = "  ".into()),
        case("xref.attach_path_empty", |r| r.raw_path = "  ".into()),
        case("xref.attach_invalid_scale", |r| r.scale = [0.0, 1.0, 1.0]),
        case("xref.attach_invalid_scale", |r| r.scale = [1.0, -1.0, 1.0]),
        case("xref.attach_invalid_scale", |r| r.scale = [1.0, 1.0, 2.0e6]),
        case("xref.attach_invalid_scale", |r| {
            r.scale = [1.0, f64::NAN, 1.0]
        }),
        case("xref.attach_invalid_rotation", |r| {
            r.rotation_degrees = 2.0e6
        }),
        case("xref.attach_invalid_insert", |r| {
            r.insertion = [f64::NAN, 0.0, 0.0]
        }),
        case("xref.attach_invalid_insert", |r| {
            r.insertion = [0.0, 0.0, f64::INFINITY]
        }),
    ];
    for (request, expected) in cases {
        let error = attach(
            &mut app,
            &mut session,
            &request,
            &files,
            Some("/drawings/host.dxf"),
        )
        .expect_err("invalid argument refuses");
        let text = format!("{error:?}");
        assert!(text.contains(expected), "{expected}: {text}");
        assert_eq!(revision(&app), before, "{expected}");
        assert_eq!(undo_depth(&app), 0, "{expected}");
        assert!(db_of(&app).external_reference("SITE").is_none());
        assert!(db_of(&app).block_by_name("SITE").is_none());
        assert!(db_of(&app).entities().next().is_none());
    }

    // Viewer mode refuses the write outright.
    session.switch_mode(AppMode::Viewer).expect("Viewer");
    let error = attach(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        &files,
        Some("/drawings/host.dxf"),
    )
    .expect_err("viewer mode refuses");
    assert!(matches!(error, CadError::PermissionDenied));
    assert_eq!(revision(&app), before);
}
