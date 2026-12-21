//! `BATTMAN EDIT` / `BATTMAN REMOVE` contracts (ADR-0055 P1).
//!
//! The Block Attribute Manager's Edit/Remove actions are definition-level
//! patches over the block's `ATTDEF` member. These tests pin:
//!
//! * one successful edit/removal = one revision / one `ChangeSet` / one undo
//!   step, with the block table dirtied beside the entity rows (ADR-0055 D3);
//! * a tag rename migrates every referencing `INSERT`'s stored `tag`, keeping
//!   the value and its placement/flags/layer, and reports unmatched stale values
//!   without dropping them;
//! * prompt/default/mode changes live on the definition only (existing
//!   references receive them through `ATTSYNC`);
//! * a `constant` attribute refuses a tag or mode change, the last attribute
//!   definition refuses removal, and an unknown block/tag refuses without any
//!   write.

#![allow(unused_imports, unused_macros)]
use super::*;

fn manager_edit(tag: &str) -> AttributeManagerEditCommand {
    AttributeManagerEditCommand {
        block: "TITLE".into(),
        tag: tag.into(),
        new_tag: None,
        prompt: None,
        default_value: None,
        flags: None,
    }
}

fn manager_remove(tag: &str) -> AttributeManagerRemoveCommand {
    AttributeManagerRemoveCommand {
        block: "TITLE".into(),
        tag: tag.into(),
    }
}

fn run_edit(
    app: &mut Application,
    session: &mut SessionState,
    payload: AttributeManagerEditCommand,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::BattMan),
        CommandPayload::Attribute(AttributeCommand::ManagerEdit(payload)),
    )
}

fn run_remove(
    app: &mut Application,
    session: &mut SessionState,
    payload: AttributeManagerRemoveCommand,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::BattMan),
        CommandPayload::Attribute(AttributeCommand::ManagerRemove(payload)),
    )
}

fn run_apply(
    app: &mut Application,
    session: &mut SessionState,
    block: &str,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::BattMan),
        CommandPayload::Attribute(AttributeCommand::ManagerApply(
            AttributeManagerApplyCommand {
                block: block.into(),
            },
        )),
    )
}

fn definition_of(app: &Application, tag: &str) -> Option<AttributeDefinition> {
    drawing(app)
        .block_entities(BlockId(1))
        .into_iter()
        .find_map(|member| match &member.geometry {
            SemanticGeometry::AttributeDefinition(definition)
                if definition.tag.eq_ignore_ascii_case(tag) =>
            {
                Some(definition.as_ref().clone())
            }
            _ => None,
        })
}

fn insert_values(app: &Application, id: EntityId) -> Vec<AttributeValue> {
    let SemanticGeometry::Insert { attributes, .. } =
        &drawing(app).entity(id).expect("insert exists").geometry
    else {
        panic!("entity {id:?} is not an INSERT");
    };
    attributes.clone()
}

/// A drawing whose block members carry distinct `draw_order` values.
///
/// The shared `application_with_attributes` fixture gives every member
/// `draw_order = 0`; a member deletion followed by undo then restores the
/// member at the end of its tie group and the block member-list invariant
/// rejects the result. Real drawings store distinct member orders (new
/// definitions get the next highest order), so this fixture mirrors that.
fn application_with_manager_attributes(
    definitions: &[(&str, &str, AttributeFlags, u32)],
    inserts: &[Vec<AttributeValue>],
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let block = BlockId(1);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    let mut members = Vec::new();
    let mut next = 10u128;
    let mut draw_order = 0i64;
    let mut line = entity(
        next,
        SpaceId::Block(block),
        LayerId(0),
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
    );
    line.draw_order = draw_order;
    draw_order += 1;
    builder.insert_entity(line).unwrap();
    members.push(EntityId(next));
    next += 1;
    for (tag, default_value, flags, order) in definitions {
        let mut member = entity(
            next,
            SpaceId::Block(block),
            LayerId(0),
            definition_geometry(tag, default_value, *flags, *order),
        );
        member.draw_order = draw_order;
        draw_order += 1;
        builder.insert_entity(member).unwrap();
        members.push(EntityId(next));
        next += 1;
    }
    builder
        .insert_block(BlockDefinition {
            id: block,
            entities: members,
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(block, "TITLE", point(0.0, 0.0))
        .unwrap();
    for values in inserts {
        let insert = entity(
            next,
            SpaceId::Model,
            LayerId(0),
            insert_geometry(block, values.clone()),
        );
        builder.insert_entity(insert).unwrap();
        next += 1;
    }
    let drawing = builder.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}

fn reference_ids(app: &Application) -> Vec<EntityId> {
    drawing(app)
        .model_space()
        .iter()
        .map(|entity| entity.id)
        .collect()
}

fn diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing {code}"))
}

fn flags() -> AttributeFlags {
    AttributeFlags::default()
}

fn constant_flags() -> AttributeFlags {
    AttributeFlags {
        constant: true,
        ..AttributeFlags::default()
    }
}

#[test]
fn battman_edit_renames_tag_and_migrates_every_reference_value_in_one_transaction() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0), ("FLOOR", "1", flags(), 1)],
        &[
            vec![
                attribute_value("ROOM", "B", flags()),
                attribute_value("FLOOR", "2", flags()),
            ],
            vec![attribute_value("room", "C", flags())],
        ],
    );
    let refs = reference_ids(&app);
    assert_eq!(refs.len(), 2);
    let before = revision_of(&app);
    let mut payload = manager_edit("ROOM");
    payload.new_tag = Some("ROOM_NAME".into());

    let outcome = run_edit(&mut app, &mut session, payload).expect("BATTMAN EDIT writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1), "one revision");
    assert!(outcome.changes.is_some(), "one ChangeSet");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");
    assert!(
        outcome
            .changes
            .as_ref()
            .unwrap()
            .scope
            .tables
            .contains(&cad_db::TableKind::Blocks),
        "a definition edit dirties the block table (ADR-0055 D3)"
    );

    let renamed = definition_of(&app, "ROOM_NAME").expect("definition renamed");
    assert_eq!(renamed.tag, "ROOM_NAME");
    assert_eq!(
        renamed.prompt, "ROOM?",
        "the prompt is not touched by a tag rename"
    );
    assert_eq!(renamed.default_value, "A");
    assert_eq!(renamed.flags, flags());
    assert_eq!(renamed.order, 0, "the declared order is preserved");
    assert!(definition_of(&app, "ROOM").is_none(), "the old tag is gone");

    // Every reference's stored `tag` migrated, case-insensitive source
    // included; the stored values (and their relative order) are kept.
    assert_eq!(
        tags_and_values(drawing(&app), refs[0]),
        vec![
            ("ROOM_NAME".into(), "B".into()),
            ("FLOOR".into(), "2".into())
        ]
    );
    assert_eq!(
        tags_and_values(drawing(&app), refs[1]),
        vec![("ROOM_NAME".into(), "C".into())]
    );
    // The whole value record (flags/text/layer) survives the migration.
    let value = &insert_values(&app, refs[0])[0];
    assert_eq!(value.value, "B");
    assert_eq!(value.flags, flags());
    assert_eq!(value.text.position, point(1.0, 2.0));
    assert_eq!(value.layer, LayerId(0));

    let updated = &diagnostic(&outcome, "battman.edit.updated").message;
    assert!(
        updated.contains("migrated 2 stored value(s) on 2 reference(s)"),
        "{updated}"
    );
    assert!(updated.contains("one undo step"), "{updated}");

    // One undo restores the definition and both references.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        definition_of(&app, "ROOM").expect("tag restored").tag,
        "ROOM"
    );
    assert!(definition_of(&app, "ROOM_NAME").is_none());
    assert_eq!(
        tags_and_values(drawing(&app), refs[0]),
        vec![("ROOM".into(), "B".into()), ("FLOOR".into(), "2".into())]
    );
    assert_eq!(
        tags_and_values(drawing(&app), refs[1]),
        vec![("room".into(), "C".into())],
        "the original spelling comes back on undo"
    );
}

#[test]
fn battman_edit_updates_prompt_default_and_modes_on_the_definition_only() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0)],
        &[vec![attribute_value("ROOM", "B", flags())]],
    );
    let reference = reference_ids(&app)[0];
    let before_values = insert_values(&app, reference);
    let before = revision_of(&app);
    let mut payload = manager_edit("ROOM");
    payload.prompt = Some("Which room?".into());
    payload.default_value = Some("Z".into());
    payload.flags = Some(AttributeFlags {
        verify: true,
        invisible: true,
        ..AttributeFlags::default()
    });

    let outcome = run_edit(&mut app, &mut session, payload).expect("BATTMAN EDIT writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    assert!(app.can_undo(&DocumentId(1)));
    assert!(outcome
        .changes
        .as_ref()
        .unwrap()
        .scope
        .tables
        .contains(&cad_db::TableKind::Blocks));

    let definition = definition_of(&app, "ROOM").expect("definition exists");
    assert_eq!(definition.prompt, "Which room?");
    assert_eq!(definition.default_value, "Z");
    assert!(definition.flags.verify && definition.flags.invisible);
    assert!(!definition.flags.constant);
    // The definition change does not rewrite existing reference rows; ATTSYNC
    // is the real command that applies the definition to them.
    assert_eq!(insert_values(&app, reference), before_values);
    let message = &diagnostic(&outcome, "battman.edit.updated").message;
    assert!(
        message.contains("prompt, default and mode changes live on the definition"),
        "{message}"
    );
    assert!(message.contains("ATTSYNC"), "{message}");
    assert!(!message.contains("migrated"), "no tag changed: {message}");
}

#[test]
fn battman_edit_allows_clearing_text_and_modes() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0)],
        &[vec![attribute_value("ROOM", "B", flags())]],
    );
    let mut payload = manager_edit("ROOM");
    payload.prompt = Some(String::new());
    payload.default_value = Some(String::new());
    payload.flags = Some(attribute_flags_all());
    run_edit(&mut app, &mut session, payload).expect("set every mode and text");
    let definition = definition_of(&app, "ROOM").unwrap();
    assert_eq!(definition.prompt, "");
    assert_eq!(definition.default_value, "");
    assert_eq!(definition.flags, attribute_flags_all());

    let mut clear = manager_edit("ROOM");
    clear.prompt = Some(String::new());
    clear.default_value = Some(String::new());
    clear.flags = Some(flags());
    let before = revision_of(&app);
    run_edit(&mut app, &mut session, clear).expect("clear modes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    let definition = definition_of(&app, "ROOM").unwrap();
    assert_eq!(definition.flags, flags());
    assert_eq!(definition.prompt, "");
    assert_eq!(definition.default_value, "");
}

fn attribute_flags_all() -> AttributeFlags {
    AttributeFlags {
        invisible: true,
        constant: false,
        verify: true,
        preset: true,
        locked_position: true,
        annotative: true,
        multiple_lines: true,
    }
}

#[test]
fn battman_edit_refuses_constant_tag_and_mode_changes_without_writing() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[
            ("ROOM", "A", flags(), 0),
            ("SERIAL", "S", constant_flags(), 1),
        ],
        &[vec![
            attribute_value("ROOM", "B", flags()),
            attribute_value("SERIAL", "S", constant_flags()),
        ]],
    );
    let reference = reference_ids(&app)[0];
    let before = revision_of(&app);

    let mut rename = manager_edit("SERIAL");
    rename.new_tag = Some("SERIAL2".into());
    let refused = run_edit(&mut app, &mut session, rename).expect_err("constant tag change");
    assert!(
        refused.to_string().contains("attribute.constant_tag"),
        "{refused}"
    );

    let mut mode = manager_edit("SERIAL");
    mode.flags = Some(flags());
    let refused = run_edit(&mut app, &mut session, mode).expect_err("constant mode change");
    assert!(
        refused.to_string().contains("attribute.constant_mode"),
        "{refused}"
    );

    assert_eq!(revision_of(&app), before, "the refusals write nothing");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry on refusal");
    assert_eq!(definition_of(&app, "SERIAL").unwrap().tag, "SERIAL");
    assert_eq!(
        tags_and_values(drawing(&app), reference),
        vec![("ROOM".into(), "B".into()), ("SERIAL".into(), "S".into())]
    );

    // A constant attribute may still change its prompt/default; the mode and tag
    // are the two frozen fields, and the default stays on the definition.
    let mut text = manager_edit("SERIAL");
    text.prompt = Some("Serial number?".into());
    text.default_value = Some("T".into());
    text.flags = Some(constant_flags());
    run_edit(&mut app, &mut session, text).expect("constant prompt/default edit");
    let definition = definition_of(&app, "SERIAL").unwrap();
    assert_eq!(definition.prompt, "Serial number?");
    assert_eq!(definition.default_value, "T");
    assert_eq!(definition.flags, constant_flags());
    assert_eq!(
        tags_and_values(drawing(&app), reference),
        vec![("ROOM".into(), "B".into()), ("SERIAL".into(), "S".into())],
        "existing reference values are untouched until ATTSYNC"
    );
}

#[test]
fn battman_edit_refuses_unknown_block_tag_duplicate_and_empty_edits_without_writing() {
    let (mut app, mut session) = application_with_manager_attributes(
        &[("ROOM", "A", flags(), 0), ("FLOOR", "1", flags(), 1)],
        &[vec![attribute_value("ROOM", "B", flags())]],
    );
    let before = revision_of(&app);

    let empty = run_edit(&mut app, &mut session, manager_edit("ROOM"))
        .expect_err("an edit needs at least one field");
    assert!(
        empty.to_string().contains("attribute.edit_empty"),
        "{empty}"
    );

    let mut unknown_tag = manager_edit("NOPE");
    unknown_tag.prompt = Some("X".into());
    let unknown_tag = run_edit(&mut app, &mut session, unknown_tag).expect_err("unknown tag");
    assert!(
        unknown_tag.to_string().contains("attribute.unknown_tag"),
        "{unknown_tag}"
    );

    let mut unknown_block = manager_edit("ROOM");
    unknown_block.block = "MISSING".into();
    unknown_block.prompt = Some("X".into());
    let unknown_block = run_edit(&mut app, &mut session, unknown_block).expect_err("unknown block");
    assert!(
        unknown_block
            .to_string()
            .contains("attribute.unknown_block"),
        "{unknown_block}"
    );

    let mut duplicate = manager_edit("ROOM");
    duplicate.new_tag = Some("floor".into());
    let duplicate = run_edit(&mut app, &mut session, duplicate).expect_err("duplicate new tag");
    assert!(
        duplicate.to_string().contains("attribute.duplicate_tag"),
        "{duplicate}"
    );

    let mut blank = manager_edit("ROOM");
    blank.new_tag = Some("   ".into());
    let blank = run_edit(&mut app, &mut session, blank).expect_err("blank tag");
    assert!(
        blank.to_string().contains("attribute.invalid_tag"),
        "{blank}"
    );

    assert_eq!(revision_of(&app), before, "every refusal writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(
        tags_and_values(drawing(&app), reference_ids(&app)[0]),
        vec![("ROOM".into(), "B".into())]
    );
}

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
