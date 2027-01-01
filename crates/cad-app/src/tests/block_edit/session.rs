//! `BEDIT` begin / session-state / refusal contracts.

#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn bedit_copies_every_member_and_opens_a_session() {
    let (mut app, mut session) = two_member_app();
    let before = revision(&app);
    let clones = begin(&mut app, &mut session, "DOOR");

    assert_eq!(clones.len(), 2, "one working copy per member");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert_eq!(model_count(&app), 4, "INSERT + host line + two copies");
    let drawing = drawing_of(&app);
    let copy0 = drawing.entity(EntityId(clones[0])).expect("copy 0");
    let copy1 = drawing.entity(EntityId(clones[1])).expect("copy 1");
    assert_eq!(copy0.space, SpaceId::Model);
    assert_eq!(copy1.space, SpaceId::Model);
    assert_eq!(copy0.layer, LayerId(0));
    assert_eq!(copy1.layer, LayerId(3), "the member layer is preserved");
    assert_eq!(
        copy0.geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        "the copy keeps its block coordinates"
    );
    assert_eq!(copy0.draw_order, 2, "copies draw above existing model rows");
    assert_eq!(copy1.draw_order, 3);

    // The definition itself is untouched by the begin.
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );

    let active = session.block_edit.active().expect("active session");
    assert_eq!(active.block, BlockId(1));
    assert_eq!(active.block_name, "DOOR");
    assert_eq!(
        active.definition.entities,
        vec![EntityId(100), EntityId(101)]
    );
    assert_eq!(active.clone_of.len(), 2);
    assert_eq!(
        session.block_edit.clone_of(EntityId(clones[0])),
        Some(EntityId(100))
    );
    assert_eq!(
        session.block_edit.clone_of(EntityId(clones[1])),
        Some(EntityId(101))
    );
    assert!(active.preexisting.contains(&EntityId(1)));
    assert!(active.preexisting.contains(&EntityId(2)));
    assert!(!active.preexisting.contains(&EntityId(clones[0])));
    assert!(
        clones.iter().all(|id| *id >= active.next_entity_id.0),
        "the working copies are allocated at or above the begin watermark"
    );
    assert!(
        active.next_entity_id.0 > 101,
        "the watermark is above every pre-existing fixture entity id"
    );
    assert_eq!(active.metadata.as_ref().unwrap().name, "DOOR");
    assert_eq!(active.members.len(), 2);
    assert_eq!(active.members[0].original, EntityId(100));

    // The selection becomes the working copies.
    let selected: Vec<u128> = session
        .selection
        .refs()
        .iter()
        .map(|r| r.entity.0)
        .collect();
    assert_eq!(selected, clones);
}

#[test]
pub(crate) fn bedit_resolves_names_exactly_then_case_insensitively() {
    let (mut app, mut session) = duplicate_name_app();
    let before = revision(&app);

    // Exact match wins over the case-insensitive duplicate.
    let clones = begin(&mut app, &mut session, "Door");
    assert_eq!(clones.len(), 1);
    assert_eq!(
        session.block_edit.active().unwrap().block,
        BlockId(1),
        "exact spelling resolves to the exact-named block"
    );
    assert_eq!(
        session.block_edit.clone_of(EntityId(clones[0])),
        Some(EntityId(101))
    );
    close_discard(&mut app, &mut session).expect("discard");

    // A query that matches neither spelling exactly but both case-insensitively
    // is ambiguous and is refused; nothing is written and no session opens.
    let before_ambiguous = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("DOOR".into()),
    )
    .expect_err("DOOR matches both Door and door only case-insensitively");
    assert!(
        error_text(&error).contains("bedit.ambiguous_block"),
        "{error:?}"
    );
    assert_eq!(
        revision(&app),
        before_ambiguous,
        "the ambiguous query writes nothing"
    );
    assert!(!session.block_edit.is_active());

    // `door` is an exact match for block 2.
    let clones = begin(&mut app, &mut session, "door");
    assert_eq!(session.block_edit.active().unwrap().block, BlockId(2));
    assert_eq!(
        session.block_edit.clone_of(EntityId(clones[0])),
        Some(EntityId(102))
    );
    close_discard(&mut app, &mut session).expect("discard");

    // Unknown name and unnamed blocks are refused by name.
    let after_discard = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("NOPE".into()),
    )
    .expect_err("unknown block");
    assert!(
        error_text(&error).contains("bedit.unknown_block"),
        "{error:?}"
    );
    assert_eq!(revision(&app), after_discard);
    assert_eq!(undo_depth(&app), depth);
    assert!(!session.block_edit.is_active());
    let _ = before;
}

#[test]
pub(crate) fn bedit_refuses_ambiguous_case_insensitive_matches() {
    // Two blocks whose names differ only by case and no exact spelling of the
    // query: the case-insensitive phase has two matches, so it is refused
    // rather than silently picking the importer's last-wins duplicate.
    let (mut app, mut session) = application_with_document();
    let mut b = builder();
    for (id, name, member) in [
        (BlockId(1), "Alpha", 101u128),
        (BlockId(2), "alpha", 102u128),
    ] {
        b.insert_block(BlockDefinition {
            id,
            entities: vec![EntityId(member)],
            dynamic_visibility: None,
        })
        .unwrap();
        b.set_block_metadata(id, name, p3(0.0, 0.0, 0.0)).unwrap();
        b.insert_entity(part(
            member,
            line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            LayerId(0),
            SpaceId::Block(id),
            "AcDbLine",
            0,
        ))
        .unwrap();
    }
    install(&mut app, b);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("ALPHA".into()),
    )
    .expect_err("ambiguous");
    assert!(
        error_text(&error).contains("bedit.ambiguous_block"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(!session.block_edit.is_active());
    // The exact spellings still resolve uniquely.
    let clones = begin(&mut app, &mut session, "Alpha");
    assert_eq!(
        session.block_edit.clone_of(EntityId(clones[0])),
        Some(EntityId(101))
    );
    close_discard(&mut app, &mut session).unwrap();
    let clones = begin(&mut app, &mut session, "alpha");
    assert_eq!(
        session.block_edit.clone_of(EntityId(clones[0])),
        Some(EntityId(102))
    );
    close_discard(&mut app, &mut session).unwrap();
}

#[test]
pub(crate) fn bedit_refuses_a_second_session_and_a_refedit_session() {
    // A second BEDIT while active.
    let (mut app, mut session) = two_member_app();
    let _clones = begin(&mut app, &mut session, "DOOR");
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("DOOR".into()),
    )
    .expect_err("active session");
    assert!(
        error_text(&error).contains("bedit.already_editing"),
        "{error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DashBlockEdit,
        CommandPayload::BEdit("DOOR".into()),
    )
    .expect_err("active session, dash spelling");
    assert!(
        error_text(&error).contains("bedit.already_editing"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
    assert!(
        session.block_edit.is_active(),
        "the first session is untouched"
    );
    close_discard(&mut app, &mut session).unwrap();

    // BEDIT while a REFEDIT session is active.
    let (mut app, mut session) = two_member_app();
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::RefEdit,
        CommandPayload::None,
    )
    .expect("REFEDIT begins");
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("DOOR".into()),
    )
    .expect_err("REFEDIT active");
    assert!(
        error_text(&error).contains("bedit.refedit_active"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!session.block_edit.is_active());
    assert!(
        session.refedit.is_active(),
        "the REFEDIT session is untouched"
    );

    // REFEDIT while a block edit is active.
    let (mut app, mut session) = two_member_app();
    let _clones = begin(&mut app, &mut session, "DOOR");
    select(&mut session, &[1]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefEdit,
        CommandPayload::None,
    )
    .expect_err("block edit active");
    assert!(
        error_text(&error).contains("refedit.block_edit_active"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(session.block_edit.is_active());
    assert!(!session.refedit.is_active());
}

#[test]
pub(crate) fn bedit_refuses_bare_and_bad_names_self_reference_and_xref_blocks_without_writing() {
    let (mut app, mut session) = two_member_app();
    let before = revision(&app);

    // Bare BEDIT / -BEDIT have no dialog in this build.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::None,
    )
    .expect_err("bare BEDIT");
    assert!(
        error_text(&error).contains("bedit.needs_block"),
        "{error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DashBlockEdit,
        CommandPayload::None,
    )
    .expect_err("bare -BEDIT");
    assert!(
        error_text(&error).contains("bedit.needs_block"),
        "{error:?}"
    );
    // Empty / multi-line / over-long names.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("   ".into()),
    )
    .expect_err("empty name");
    assert!(
        error_text(&error).contains("bedit.needs_block"),
        "{error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("DOOR\nOTHER".into()),
    )
    .expect_err("multi-line name");
    assert!(
        error_text(&error).contains("bedit.invalid_name"),
        "{error:?}"
    );
    let long = "x".repeat(MAX_TOOL_TEXT_CHARS + 1);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit(long),
    )
    .expect_err("over-long name");
    assert!(
        error_text(&error).contains("bedit.invalid_name"),
        "{error:?}"
    );
    // An unrelated payload is refused before the name lookup.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::Points(vec![point(1.0, 2.0)]),
    )
    .expect_err("wrong payload");
    assert!(
        error_text(&error).contains("bedit.invalid_option"),
        "{error:?}"
    );
    // Unknown name.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("MISSING".into()),
    )
    .expect_err("unknown block");
    assert!(
        error_text(&error).contains("bedit.unknown_block"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(!session.block_edit.is_active());

    // Self-reference and xref definitions are refused by name.
    let (mut app, mut session) = self_reference_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("SELF".into()),
    )
    .expect_err("self reference");
    assert!(
        error_text(&error).contains("bedit.self_reference"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    let (mut app, mut session) = xref_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEdit,
        CommandPayload::BEdit("XR".into()),
    )
    .expect_err("xref block");
    assert!(
        error_text(&error).contains("bedit.xref_block_unsupported"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn bedit_blocks_save_until_bclose_and_viewer_mode_refuses_all_three() {
    let (mut app, mut session) = two_member_app();
    let _clones = begin(&mut app, &mut session, "DOOR");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::SaveDrawingAs,
        CommandPayload::None,
    )
    .expect_err("SAVE is blocked while a block edit is active");
    assert!(
        error_text(&error).contains("bedit.save_blocked"),
        "{error:?}"
    );
    close_discard(&mut app, &mut session).unwrap();
    // After the session the guard is gone; the router's own host-owned answer
    // remains.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::SaveDrawingAs,
        CommandPayload::None,
    )
    .expect_err("host-owned SAVE");
    assert!(
        !error_text(&error).contains("bedit.save_blocked"),
        "{error:?}"
    );

    // Viewer mode refuses all three selectors before any payload handling.
    let (mut app, mut session) = two_member_app();
    session.switch_mode(AppMode::Viewer).unwrap();
    for (id, payload) in [
        (CommandId::BlockEdit, CommandPayload::BEdit("DOOR".into())),
        (
            CommandId::DashBlockEdit,
            CommandPayload::BEdit("DOOR".into()),
        ),
        (
            CommandId::BlockEditorClose,
            CommandPayload::BClose(BCloseOption::Save),
        ),
    ] {
        let error = execute(&mut app, &mut session, id, payload).expect_err("Viewer mode");
        assert_eq!(error, CadError::PermissionDenied, "{id:?}");
    }
    assert!(!session.block_edit.is_active());
}

#[test]
pub(crate) fn bclose_refuses_without_a_session_and_bare_needs_option() {
    let (mut app, mut session) = two_member_app();
    let before = revision(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEditorClose,
        CommandPayload::None,
    )
    .expect_err("bare BCLOSE");
    assert!(
        error_text(&error).contains("bclose.needs_option"),
        "{error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEditorClose,
        CommandPayload::BClose(BCloseOption::Save),
    )
    .expect_err("no session");
    assert!(
        error_text(&error).contains("bclose.no_session"),
        "{error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEditorClose,
        CommandPayload::BClose(BCloseOption::Discard),
    )
    .expect_err("no session");
    assert!(
        error_text(&error).contains("bclose.no_session"),
        "{error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEditorClose,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .expect_err("wrong payload");
    assert!(
        error_text(&error).contains("bclose.invalid_option"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn undo_of_bedit_drops_the_stale_session_and_bclose_no_longer_saves() {
    let (mut app, mut session) = two_member_app();
    let _clones = begin(&mut app, &mut session, "DOOR");
    assert_eq!(model_count(&app), 4);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the BEDIT extraction");
    assert_eq!(model_count(&app), 2, "the copies are gone");
    assert!(
        !session.block_edit.is_active(),
        "the stale session is dropped with its copies"
    );
    assert_eq!(
        drawing_of(&app).block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)],
        "the definition never changed"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::BlockEditorClose,
        CommandPayload::BClose(BCloseOption::Save),
    )
    .expect_err("no session after the undo");
    assert!(
        error_text(&error).contains("bclose.no_session"),
        "{error:?}"
    );

    // A fresh BEDIT works after the reconciliation.
    let clones = begin(&mut app, &mut session, "DOOR");
    assert_eq!(clones.len(), 2);
    close_discard(&mut app, &mut session).unwrap();
    assert_eq!(model_count(&app), 2);
}
