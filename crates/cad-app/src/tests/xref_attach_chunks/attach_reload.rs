
#[test]
fn attach_then_reload_change_path_unload_and_detach_interact() {
    let (mut app, mut session) = empty_host();
    let outcome = attach(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        &[("site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("attach succeeds");
    assert!(outcome.changes.is_some());
    let block_id = db_of(&app)
        .external_reference("SITE")
        .expect("row")
        .block
        .expect("block");
    let placement_id = model_insert(db_of(&app), block_id).expect("placement").id;
    let transform = insert_transform(db_of(&app), block_id);

    // RELOAD after ATTACH replaces the members and keeps the placement.
    let outcome = reload(
        &mut app,
        &mut session,
        "SITE",
        &[("site.dxf", referenced_line_dxf("9.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload after attach succeeds");
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    let row = drawing.external_reference("SITE").expect("row kept");
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    let members = drawing.block(block_id).expect("block").entities.clone();
    assert_eq!(members.len(), 1);
    assert_eq!(
        model_insert(drawing, block_id).expect("placement kept").id,
        placement_id
    );
    assert_eq!(
        insert_transform(drawing, block_id).apply_point(xy(0.0, 0.0)),
        transform.apply_point(xy(0.0, 0.0))
    );

    // CHANGE PATH after ATTACH updates the saved path only after the new
    // source merges.
    let outcome = change_path(
        &mut app,
        &mut session,
        "SITE",
        "moved.dxf",
        &[("moved.dxf", referenced_line_dxf("12.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("change path after attach succeeds");
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    let row = drawing.external_reference("SITE").expect("row");
    assert_eq!(row.raw_path, "moved.dxf");
    assert_eq!(row.resolved_path.as_deref(), Some("/drawings/moved.dxf"));
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    let new_members = drawing.block(block_id).expect("block").entities.clone();
    assert_eq!(new_members.len(), 1);
    assert_ne!(new_members[0], members[0]);
    assert_eq!(
        model_insert(drawing, block_id).expect("placement kept").id,
        placement_id
    );

    // UNLOAD hides the placement through the shared non-loaded-reference rule
    // and keeps every row; RELOAD restores the display.
    let outcome = unload(&mut app, &mut session, "SITE").expect("unload after attach");
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    assert_eq!(
        drawing.external_reference("SITE").expect("row").status,
        ExternalReferenceStatus::Unloaded
    );
    assert!(drawing.entity_hidden(placement_id));
    assert!(drawing.entity(placement_id).is_some(), "row kept");

    let outcome = reload(
        &mut app,
        &mut session,
        "SITE",
        &[("moved.dxf", referenced_line_dxf("13.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload after unload succeeds");
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    assert_eq!(
        drawing.external_reference("SITE").expect("row").status,
        ExternalReferenceStatus::Loaded
    );
    assert!(!drawing.entity_hidden(placement_id));
    assert_eq!(drawing.block(block_id).expect("block").entities.len(), 1);

    // DETACH after ATTACH removes the row, block, layer, members and placement
    // in one undo step; undo restores the reference.
    let before_detach = revision(&app);
    let outcome = detach(&mut app, &mut session, "SITE").expect("detach after attach");
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(before_detach.0 + 1));
    let drawing = db_of(&app);
    assert!(drawing.external_reference("SITE").is_none());
    assert!(drawing.block(block_id).is_none());
    assert!(drawing.layer_id_by_name("SITE|0").is_none());
    assert!(drawing.entity(placement_id).is_none());
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo detach");
    let drawing = db_of(&app);
    assert!(drawing.external_reference("SITE").is_some());
    assert!(drawing.block(block_id).is_some());
    assert_eq!(
        model_insert(drawing, block_id)
            .expect("placement restored")
            .id,
        placement_id
    );
}
