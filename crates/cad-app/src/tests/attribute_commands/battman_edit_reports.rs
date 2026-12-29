
#[test]
fn battman_edit_reports_unmatched_values_and_keeps_them_untouched() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0), ("FLOOR", "1", flags(), 1)],
        &[vec![
            attribute_value("ROOM", "B", flags()),
            attribute_value("FLOOR", "2", flags()),
            attribute_value("STALE", "keep", flags()),
        ]],
    );
    let reference = reference_ids(&app)[0];
    let mut payload = manager_edit("ROOM");
    payload.new_tag = Some("ROOM2".into());

    let outcome = run_edit(&mut app, &mut session, payload).expect("rename writes");
    assert_eq!(
        tags_and_values(drawing(&app), reference),
        vec![
            ("ROOM2".into(), "B".into()),
            ("FLOOR".into(), "2".into()),
            ("STALE".into(), "keep".into()),
        ],
        "the stale value keeps its place and text; it is reported, not dropped"
    );
    let unmatched = &diagnostic(&outcome, "battman.edit.unmatched_value").message;
    assert!(unmatched.contains("1 stored value(s)"), "{unmatched}");
    assert!(unmatched.contains("untouched"), "{unmatched}");

    // Re-sending exactly the stored values is a named no-op: no revision, no
    // history entry and no new ChangeSet.
    let before = revision_of(&app);
    let mut noop = manager_edit("ROOM2");
    noop.new_tag = Some("ROOM2".into());
    noop.prompt = Some("ROOM?".into());
    noop.default_value = Some("A".into());
    noop.flags = Some(flags());
    let unchanged = run_edit(&mut app, &mut session, noop).expect("no-op edit");
    assert!(unchanged.changes.is_none());
    assert_eq!(revision_of(&app), before, "a no-op writes nothing");
    assert!(diagnostic(&unchanged, "attribute.unchanged")
        .message
        .contains("nothing was written"));
}

#[test]
fn battman_edit_case_only_rename_migrates_the_spelling_on_every_reference() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0)],
        &[vec![attribute_value("room", "B", flags())]],
    );
    let reference = reference_ids(&app)[0];
    let mut payload = manager_edit("ROOM");
    payload.new_tag = Some("Room".into());
    run_edit(&mut app, &mut session, payload).expect("case-only rename writes");
    assert_eq!(definition_of(&app, "Room").unwrap().tag, "Room");
    assert_eq!(
        tags_and_values(drawing(&app), reference),
        vec![("Room".into(), "B".into())],
        "the stored spelling follows the definition even when only case changes"
    );
}

#[test]
fn battman_remove_drops_definition_and_reference_values_in_one_transaction() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0), ("FLOOR", "1", flags(), 1)],
        &[
            vec![
                attribute_value("ROOM", "B", flags()),
                attribute_value("FLOOR", "2", flags()),
            ],
            vec![attribute_value("ROOM", "C", flags())],
        ],
    );
    let refs = reference_ids(&app);
    let members_before = drawing(&app).block(BlockId(1)).unwrap().entities.len();
    let before = revision_of(&app);

    let outcome =
        run_remove(&mut app, &mut session, manager_remove("ROOM")).expect("remove writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1), "one revision");
    assert!(outcome.changes.is_some(), "one ChangeSet");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");
    assert!(outcome
        .changes
        .as_ref()
        .unwrap()
        .scope
        .tables
        .contains(&cad_db::TableKind::Blocks));

    assert!(definition_of(&app, "ROOM").is_none(), "definition removed");
    assert_eq!(definition_of(&app, "FLOOR").unwrap().tag, "FLOOR");
    assert_eq!(
        drawing(&app).block(BlockId(1)).unwrap().entities.len(),
        members_before - 1,
        "the definition member leaves the block member list"
    );
    assert_eq!(
        tags_and_values(drawing(&app), refs[0]),
        vec![("FLOOR".into(), "2".into())]
    );
    assert!(tags_and_values(drawing(&app), refs[1]).is_empty());
    let message = &diagnostic(&outcome, "battman.removed").message;
    assert!(message.contains("1 definition(s) remain"), "{message}");
    assert!(
        message.contains("dropped 2 stored value(s) on 2 reference(s)"),
        "{message}"
    );

    // One undo restores the member, its definition row and both references.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(definition_of(&app, "ROOM").is_some(), "definition restored");
    assert_eq!(
        drawing(&app).block(BlockId(1)).unwrap().entities.len(),
        members_before
    );
    assert_eq!(
        tags_and_values(drawing(&app), refs[0]),
        vec![("ROOM".into(), "B".into()), ("FLOOR".into(), "2".into())]
    );
    assert_eq!(
        tags_and_values(drawing(&app), refs[1]),
        vec![("ROOM".into(), "C".into())]
    );
}

#[test]
fn battman_remove_refuses_the_last_attribute_unknown_tag_and_unknown_block() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0)],
        &[vec![attribute_value("ROOM", "B", flags())]],
    );
    let before = revision_of(&app);
    let last = run_remove(&mut app, &mut session, manager_remove("ROOM"))
        .expect_err("the last attribute cannot be removed");
    assert!(
        last.to_string().contains("attribute.last_attribute"),
        "{last}"
    );
    assert!(definition_of(&app, "ROOM").is_some());
    let mut unknown_block = manager_remove("ROOM");
    unknown_block.block = "MISSING".into();
    let unknown_block =
        run_remove(&mut app, &mut session, unknown_block).expect_err("unknown block");
    assert!(
        unknown_block
            .to_string()
            .contains("attribute.unknown_block"),
        "{unknown_block}"
    );
    assert_eq!(revision_of(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0), ("FLOOR", "1", flags(), 1)],
        &[vec![attribute_value("ROOM", "B", flags())]],
    );
    let before = revision_of(&app);
    let unknown_tag =
        run_remove(&mut app, &mut session, manager_remove("NOPE")).expect_err("unknown tag");
    assert!(
        unknown_tag.to_string().contains("attribute.unknown_tag"),
        "{unknown_tag}"
    );
    assert_eq!(revision_of(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn battman_manager_writes_are_refused_in_viewer_mode_while_the_report_stays_read_only() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0), ("FLOOR", "1", flags(), 1)],
        &[vec![attribute_value("ROOM", "B", flags())]],
    );
    session.switch_mode(AppMode::Viewer).expect("viewer mode");
    let before = revision_of(&app);
    let mut payload = manager_edit("ROOM");
    payload.new_tag = Some("ROOM2".into());
    let refused = run_edit(&mut app, &mut session, payload).expect_err("viewer cannot write");
    assert!(
        refused.to_string().contains("PermissionDenied"),
        "{refused}"
    );
    let refused = run_remove(&mut app, &mut session, manager_remove("ROOM"))
        .expect_err("viewer cannot remove");
    assert!(
        refused.to_string().contains("PermissionDenied"),
        "{refused}"
    );
    let refused = run_apply(&mut app, &mut session, "TITLE").expect_err("viewer cannot apply");
    assert!(
        refused.to_string().contains("PermissionDenied"),
        "{refused}"
    );
    assert_eq!(revision_of(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    // The bare report is still admitted in Viewer mode.
    let report = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::BattMan),
        CommandPayload::None,
    )
    .expect("the report stays viewer-legal");
    assert!(report.changes.is_none());
    assert_eq!(revision_of(&app), before);
}

#[test]
fn battman_apply_propagates_definition_changes_to_existing_references_in_one_transaction() {
    let locked_flags = AttributeFlags {
        locked_position: true,
        ..flags()
    };
    let mut pinned = attribute_value("PIN", "kept", locked_flags);
    pinned.text.position = point(9.0, 8.0);
    let (mut app, mut session) = application_with_manager_attributes(
        &[
            ("ROOM", "A", flags(), 0),
            ("SERIAL", "S", constant_flags(), 1),
            ("PIN", "P", locked_flags, 2),
        ],
        &[
            vec![
                attribute_value("ROOM", "B", flags()),
                attribute_value("SERIAL", "S", constant_flags()),
                pinned,
                attribute_value("STALE", "stale", flags()),
            ],
            vec![attribute_value("ROOM", "C", flags())],
        ],
    );
    let refs = reference_ids(&app);
    assert_eq!(refs.len(), 2);

    // Definition-level edits: references keep their stored values and flags.
    let mut room = manager_edit("ROOM");
    room.prompt = Some("Which room?".into());
    room.default_value = Some("Z".into());
    room.flags = Some(AttributeFlags {
        verify: true,
        invisible: true,
        ..flags()
    });
    run_edit(&mut app, &mut session, room).expect("room edit");
    let mut serial = manager_edit("SERIAL");
    serial.default_value = Some("T".into());
    run_edit(&mut app, &mut session, serial).expect("serial edit");
    let mut pin = manager_edit("PIN");
    pin.prompt = Some("Pin?".into());
    run_edit(&mut app, &mut session, pin).expect("pin edit");
    assert!(
        !insert_values(&app, refs[0])[0].flags.verify,
        "definition edits do not rewrite references until APPLY/ATTSYNC"
    );
    let pre_apply_0 = insert_values(&app, refs[0]);
    let pre_apply_1 = insert_values(&app, refs[1]);

    let before = revision_of(&app);
    let outcome = run_apply(&mut app, &mut session, "TITLE").expect("BATTMAN APPLY writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1), "one revision");
    assert!(outcome.changes.is_some(), "one ChangeSet");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");

    // Reference 0: existing values preserved, the constant takes the edited
    // definition default, the locked placement is kept and the stale value is
    // dropped and reported.
    let values0 = insert_values(&app, refs[0]);
    let summary0: Vec<(String, String)> = values0
        .iter()
        .map(|value| (value.tag.clone(), value.value.clone()))
        .collect();
    assert_eq!(
        summary0,
        vec![
            ("ROOM".into(), "B".into()),
            ("SERIAL".into(), "T".into()),
            ("PIN".into(), "kept".into()),
        ]
    );
    assert!(values0[0].flags.verify && values0[0].flags.invisible);
    assert!(values0[1].flags.constant);
    assert_eq!(
        values0[2].text.position,
        point(9.0, 8.0),
        "a locked-position value keeps its stored placement"
    );

    // Reference 1: the missing tags are materialized from their definitions;
    // the existing ROOM value is kept.
    let values1 = insert_values(&app, refs[1]);
    let summary1: Vec<(String, String)> = values1
        .iter()
        .map(|value| (value.tag.clone(), value.value.clone()))
        .collect();
    assert_eq!(
        summary1,
        vec![
            ("ROOM".into(), "C".into()),
            ("SERIAL".into(), "T".into()),
            ("PIN".into(), "P".into()),
        ]
    );
    assert!(values1[0].flags.verify && values1[0].flags.invisible);

    let changed = &diagnostic(&outcome, "battman.apply.changed").message;
    assert!(changed.contains("BATTMAN APPLY"), "{changed}");
    assert!(changed.contains("3 attribute definition(s)"), "{changed}");
    assert!(changed.contains("2 existing reference(s)"), "{changed}");
    assert!(
        changed.contains("one transaction, one undo step"),
        "{changed}"
    );
    let unmatched = &diagnostic(&outcome, "battman.apply.unmatched_value").message;
    assert!(unmatched.contains("1 stored value(s)"), "{unmatched}");

    // One undo restores the references to their pre-apply rows (the definition
    // edits happened in earlier transactions and stay).
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(insert_values(&app, refs[0]), pre_apply_0);
    assert_eq!(insert_values(&app, refs[1]), pre_apply_1);

    // Re-applying writes once; a second apply is a named no-op.
    let reapply_before = revision_of(&app);
    run_apply(&mut app, &mut session, "TITLE").expect("re-apply writes");
    assert_eq!(revision_of(&app), Revision(reapply_before.0 + 1));
    let noop_before = revision_of(&app);
    let noop = run_apply(&mut app, &mut session, "TITLE").expect("no-op apply");
    assert!(noop.changes.is_none());
    assert_eq!(revision_of(&app), noop_before, "a no-op writes nothing");
    let unchanged = &diagnostic(&noop, "attribute.unchanged").message;
    assert!(unchanged.contains("BATTMAN APPLY"), "{unchanged}");
    assert!(unchanged.contains("nothing was written"), "{unchanged}");
}

#[test]
fn battman_apply_refuses_unknown_block_and_an_empty_block_name_without_writing() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0)],
        &[vec![attribute_value("ROOM", "B", flags())]],
    );
    let reference = reference_ids(&app)[0];
    let before = revision_of(&app);
    let unknown = run_apply(&mut app, &mut session, "MISSING").expect_err("unknown block");
    assert!(
        unknown.to_string().contains("attribute.unknown_block"),
        "{unknown}"
    );
    let blank = run_apply(&mut app, &mut session, "   ").expect_err("blank block name");
    assert!(
        blank.to_string().contains("attribute.unknown_block"),
        "a blank name resolves to no block: {blank}"
    );
    assert_eq!(revision_of(&app), before, "the refusals write nothing");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry on refusal");
    assert_eq!(
        tags_and_values(drawing(&app), reference),
        vec![("ROOM".into(), "B".into())]
    );
}
