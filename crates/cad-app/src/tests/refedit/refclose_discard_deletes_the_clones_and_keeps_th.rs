#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn refclose_discard_deletes_the_clones_and_keeps_the_block() {
    let (mut app, mut session) = two_member_app();
    let before = revision(&app);
    let clones = begin(&mut app, &mut session);

    execute(
        &mut app,
        &mut session,
        CommandId::RefClose,
        CommandPayload::RefClose(RefCloseOption::Discard),
    )
    .expect("REFCLOSE DISCARD deletes the clones");

    assert_eq!(revision(&app), Revision(before.0 + 2), "extract + discard");
    assert_eq!(undo_depth(&app), 2);
    assert_eq!(model_count(&app), 1, "only the source INSERT remains");
    for clone in clones {
        assert!(
            drawing_of(&app).entity(EntityId(clone)).is_none(),
            "clone {clone} must be deleted"
        );
    }
    assert_eq!(
        drawing_of(&app).block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)],
        "DISCARD leaves the block definition unchanged"
    );
    assert_eq!(
        drawing_of(&app).entity(EntityId(100)).unwrap().geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );
    assert!(session.hidden_entities.is_empty());
    assert!(!session.refedit.is_active());
}
#[test]
pub(crate) fn refset_add_moves_a_host_object_into_the_block_on_save() {
    let (mut app, mut session) = one_member_app_with_host_line();
    let clones = begin(&mut app, &mut session);
    let revision_after_begin = revision(&app);

    // Bare REFSET is the ADD default; the current selection is the host LINE.
    select(&mut session, &[2]);
    execute(
        &mut app,
        &mut session,
        CommandId::RefSet,
        CommandPayload::None,
    )
    .expect("REFSET adds the host line");
    assert_eq!(
        revision(&app),
        revision_after_begin,
        "REFSET is session state only"
    );
    assert_eq!(undo_depth(&app), 1);
    assert!(session.refedit.working().unwrap().contains(&EntityId(2)));

    execute(
        &mut app,
        &mut session,
        CommandId::RefClose,
        CommandPayload::RefClose(RefCloseOption::Save),
    )
    .expect("REFCLOSE SAVE moves the host line into the block");

    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(2)],
        "the host line is a block member now"
    );
    let moved = drawing.entity(EntityId(2)).unwrap();
    assert_eq!(moved.space, SpaceId::Block(BlockId(1)));
    assert_eq!(
        moved.geometry,
        line(p3(2.5, 2.5, 0.0), p3(3.0, 2.5, 0.0)),
        "the host geometry is inverse-transformed into block coordinates"
    );
    assert!(drawing.entity(EntityId(clones[0])).is_none());
    assert!(session.hidden_entities.is_empty());
}
#[test]
pub(crate) fn refset_remove_deletes_the_original_and_keeps_the_host_copy() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session);
    // The clone order follows the stored member order (100, then 101).
    let removed_clone = clones[0];

    select(&mut session, &[removed_clone]);
    execute(
        &mut app,
        &mut session,
        CommandId::RefSet,
        CommandPayload::RefSet(RefSetOption::Remove),
    )
    .expect("REFSET removes the clone from the working set");
    assert!(!session
        .refedit
        .working()
        .unwrap()
        .contains(&EntityId(removed_clone)));

    execute(
        &mut app,
        &mut session,
        CommandId::RefClose,
        CommandPayload::RefClose(RefCloseOption::Save),
    )
    .expect("REFCLOSE SAVE deletes the removed member from the block");

    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(101)],
        "the removed member is deleted from the block"
    );
    assert!(drawing.entity(EntityId(100)).is_none());
    // The removed clone stays in model space as an ordinary host copy.
    let host_copy = drawing.entity(EntityId(removed_clone)).unwrap();
    assert_eq!(host_copy.space, SpaceId::Model);
    // The remaining clone is gone (it was still in the working set).
    assert!(drawing.entity(EntityId(clones[1])).is_none());
}
#[test]
pub(crate) fn refedit_refuses_a_bad_selection_and_a_non_insert_without_writing() {
    // No selection at all.
    let (mut app, mut session) = two_member_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefEdit,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(error.to_string().contains("refedit.selection"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(!session.refedit.is_active());

    // A directly addressable LINE is not an INSERT.
    let (mut app, mut session) = build(
        vec![part(
            1,
            line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            LayerId(0),
            SpaceId::Model,
            "AcDbLine",
            0,
        )],
        Vec::new(),
    );
    select(&mut session, &[1]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefEdit,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(error.to_string().contains("refedit.not_insert"), "{error}");
    assert_eq!(revision(&app), Revision(0));
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn refedit_refuses_a_non_uniform_placement_without_writing() {
    let mut non_uniform = Transform3::identity();
    non_uniform.matrix[0][0] = 2.0;
    non_uniform.matrix[1][1] = 3.0;
    let (mut app, mut session) = build(
        vec![
            part(
                100,
                line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
                LayerId(0),
                SpaceId::Block(BlockId(1)),
                "AcDbLine",
                0,
            ),
            part(
                1,
                insert(1, non_uniform),
                LayerId(0),
                SpaceId::Model,
                "AcDbBlockReference",
                0,
            ),
        ],
        vec![BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        }],
    );
    select(&mut session, &[1]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefEdit,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(error.to_string().contains("refedit.non_uniform"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(session.hidden_entities.is_empty());
    assert!(!session.refedit.is_active());
}
#[test]
pub(crate) fn refset_and_refclose_refuse_without_a_session_and_write_nothing() {
    let (mut app, mut session) = two_member_app();
    select(&mut session, &[1]);
    let before = revision(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefSet,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(error.to_string().contains("refedit.no_session"), "{error}");

    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefClose,
        CommandPayload::RefClose(RefCloseOption::Save),
    )
    .unwrap_err();
    assert!(error.to_string().contains("refedit.no_session"), "{error}");

    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn refset_refuses_a_reference_to_the_edited_block_itself() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session);
    let revision_after_begin = revision(&app);

    // The source INSERT is an instance of block 1; a save would make block 1
    // contain an instance of itself.
    select(&mut session, &[1]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefSet,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(error.to_string().contains("refedit.selection"), "{error}");
    assert_eq!(revision(&app), revision_after_begin);
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(session.refedit.working().unwrap().len(), clones.len());
}
#[test]
pub(crate) fn refset_needs_a_non_empty_selection() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session);
    let revision_after_begin = revision(&app);
    session.selection = SelectionSet::new();

    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefSet,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("refedit.selection_empty"),
        "{error}"
    );
    assert_eq!(revision(&app), revision_after_begin);
    assert_eq!(undo_depth(&app), 1);
    assert!(session
        .refedit
        .working()
        .unwrap()
        .contains(&EntityId(clones[0])));
}
#[test]
pub(crate) fn a_second_refedit_is_refused_while_a_session_is_active() {
    let (mut app, mut session) = two_member_app();
    let _clones = begin(&mut app, &mut session);
    let revision_after_begin = revision(&app);

    // Select the source INSERT again (it is hidden but the request is explicit).
    select(&mut session, &[1]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefEdit,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(error.to_string().contains("refedit.active"), "{error}");
    assert_eq!(revision(&app), revision_after_begin);
    assert_eq!(undo_depth(&app), 1);
    assert!(session.refedit.is_active());
}
#[test]
pub(crate) fn bare_refclose_needs_an_option_and_keeps_the_session_open() {
    let (mut app, mut session) = two_member_app();
    let _clones = begin(&mut app, &mut session);
    let revision_after_begin = revision(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::RefClose,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("refclose.needs_option"),
        "{error}"
    );
    assert_eq!(revision(&app), revision_after_begin);
    assert_eq!(undo_depth(&app), 1);
    assert!(session.refedit.is_active());
    assert!(!session.hidden_entities.is_empty());
}
#[test]
pub(crate) fn viewer_mode_refuses_all_four_commands() {
    for (id, payload) in [
        (CommandId::RefEdit, CommandPayload::None),
        (CommandId::DashRefEdit, CommandPayload::None),
        (CommandId::RefSet, CommandPayload::RefSet(RefSetOption::Add)),
        (
            CommandId::RefClose,
            CommandPayload::RefClose(RefCloseOption::Save),
        ),
    ] {
        let (mut app, mut session) = two_member_app();
        session
            .switch_mode(AppMode::Viewer)
            .expect("Viewer is legal");
        select(&mut session, &[1]);
        let before = revision(&app);
        let error = execute(&mut app, &mut session, id, payload).unwrap_err();
        assert!(
            matches!(error, CadError::PermissionDenied),
            "{id:?} must be PermissionDenied, got {error:?}"
        );
        assert_eq!(revision(&app), before, "{id:?} must not write");
        assert_eq!(undo_depth(&app), 0, "{id:?} must not record history");
        assert!(session.hidden_entities.is_empty());
        assert!(!session.refedit.is_active());
    }
}
