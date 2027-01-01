//! `BSAVE` / `BSAVEAS` write-back contracts: saving the working set without
//! closing the block editor, the rebuilt working-copy baseline, saving as a new
//! named block definition, undo semantics and the named refusals.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::ObjectChange;

fn set_layer(
    app: &mut Application,
    session: &mut SessionState,
    id: u128,
    layer: &str,
) -> CadResult<CommandOutcome> {
    select(session, &[id]);
    execute(
        app,
        session,
        CommandId::SetEntityProperty,
        CommandPayload::EntityProperty {
            key: "layer".into(),
            value: layer.into(),
        },
    )
}

#[test]
pub(crate) fn bsave_writes_back_rebuilds_the_session_and_bclose_save_still_works() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session, "DOOR");
    assert_eq!(clones.len(), 2);

    // Edit copy 0: move it right by 5 and move it to WALLS. Delete copy 1.
    // Draw a new line while the editor is open: it is adopted by BSAVE.
    move_refs(&mut app, &mut session, &[clones[0]], p3(5.0, 0.0, 0.0)).unwrap();
    set_layer(&mut app, &mut session, clones[0], "WALLS").unwrap();
    select(&mut session, &[clones[1]]);
    erase_selection(&mut app, &mut session).unwrap();
    let new_id = draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(3.0, 2.0, 0.0));

    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let outcome = save_block(&mut app, &mut session).expect("BSAVE");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_depth + 1, "one undo step");

    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(new_id)],
        "surviving member keeps its slot; the adopted entity is appended"
    );
    let member100 = drawing.entity(EntityId(100)).expect("member 100");
    assert_eq!(member100.space, SpaceId::Block(BlockId(1)));
    assert_eq!(
        member100.layer,
        LayerId(3),
        "the copy's layer is written back"
    );
    assert_eq!(member100.draw_order, 0);
    assert_eq!(
        member100.geometry,
        line(p3(5.0, 0.0, 0.0), p3(6.0, 0.0, 0.0)),
        "the copy's geometry is written back in block coordinates"
    );
    assert!(
        drawing.entity(EntityId(101)).is_none(),
        "the deleted copy's member leaves the block"
    );
    let adopted = drawing.entity(EntityId(new_id)).expect("adopted line");
    assert_eq!(adopted.space, SpaceId::Block(BlockId(1)));
    assert_eq!(adopted.draw_order, 1);
    assert_eq!(adopted.layer, LayerId(0));
    assert_eq!(adopted.geometry, line(p3(0.0, 2.0, 0.0), p3(3.0, 2.0, 0.0)));
    assert!(
        drawing.entity(EntityId(clones[0])).is_none(),
        "the old working copies are deleted"
    );
    assert!(drawing.entity(EntityId(clones[1])).is_none());
    // The reference row itself is unchanged; its instances draw the new
    // definition through the same ChangeSet's member-row updates.
    assert_eq!(
        drawing.entity(EntityId(1)).unwrap().geometry,
        insert_geom(1, placement())
    );

    // The editor stays open on freshly rebuilt working copies.
    let active = session
        .block_edit
        .active()
        .expect("BSAVE keeps the editor open");
    assert_eq!(active.block, BlockId(1));
    assert_eq!(
        active.definition.entities,
        vec![EntityId(100), EntityId(new_id)]
    );
    assert_eq!(active.metadata.as_ref().unwrap().name, "DOOR");
    assert_eq!(
        active.clone_of.len(),
        2,
        "one rebuilt copy per saved member"
    );
    let copy100 = active
        .clone_of
        .iter()
        .find(|(_, original)| **original == EntityId(100))
        .map(|(copy, _)| *copy)
        .expect("the rebuilt copy of member 100");
    let copy_new = active
        .clone_of
        .iter()
        .find(|(_, original)| **original == EntityId(new_id))
        .map(|(copy, _)| *copy)
        .expect("the rebuilt copy of the adopted line");
    assert_ne!(
        copy100,
        EntityId(clones[0]),
        "the baseline uses fresh copy ids"
    );
    for copy in [copy100, copy_new] {
        let row = drawing.entity(copy).expect("rebuilt working copy");
        assert_eq!(row.space, SpaceId::Model);
    }
    assert_eq!(
        drawing.entity(copy100).unwrap().geometry,
        line(p3(5.0, 0.0, 0.0), p3(6.0, 0.0, 0.0))
    );
    assert_eq!(drawing.entity(copy100).unwrap().layer, LayerId(3));
    assert_eq!(
        drawing.entity(copy_new).unwrap().geometry,
        line(p3(0.0, 2.0, 0.0), p3(3.0, 2.0, 0.0))
    );
    let selected: Vec<u128> = session
        .selection
        .refs()
        .iter()
        .map(|ref_| ref_.entity.0)
        .collect();
    assert_eq!(
        selected.len(),
        2,
        "the selection becomes the rebuilt copies"
    );
    assert!(selected.contains(&copy100.0));
    assert!(selected.contains(&copy_new.0));
    assert_eq!(
        active.next_entity_id,
        drawing.next_entity_id(),
        "the watermark moves above the rebuilt copies"
    );
    assert_eq!(active.members.len(), 2);
    assert_eq!(active.members[0].original, EntityId(100));
    assert_eq!(active.members[1].original, EntityId(new_id));
    assert_eq!(
        model_count(&app),
        4,
        "INSERT + host line + two rebuilt working copies"
    );

    let changes = outcome.changes.expect("BSAVE publishes a ChangeSet");
    assert!(changes
        .changes
        .iter()
        .any(|change| matches!(change, ObjectChange::Update(ObjectId(100), _))));
    assert!(changes
        .changes
        .iter()
        .any(|change| matches!(change, ObjectChange::Delete(ObjectId(101)))));
    assert!(changes
        .changes
        .iter()
        .any(|change| matches!(change, ObjectChange::Delete(ObjectId(c)) if *c == clones[0])));
    assert!(changes
        .changes
        .iter()
        .any(|change| matches!(change, ObjectChange::Insert(ObjectId(c)) if *c == copy100.0)));
    assert!(changes
        .changes
        .iter()
        .any(|change| matches!(change, ObjectChange::Update(ObjectId(id), _) if *id == new_id)));
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code.as_str() == "bsave.applied")
        .expect("bsave.applied diagnostic");
    assert!(
        diagnostic.message.contains("DOOR"),
        "{}",
        diagnostic.message
    );

    // Continue editing after BSAVE: move the rebuilt copy and close with SAVE.
    move_refs(&mut app, &mut session, &[copy100.0], p3(1.0, 0.0, 0.0)).unwrap();
    close_save(&mut app, &mut session).expect("BCLOSE SAVE after BSAVE");
    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(new_id)]
    );
    assert_eq!(
        drawing.entity(EntityId(100)).unwrap().geometry,
        line(p3(6.0, 0.0, 0.0), p3(7.0, 0.0, 0.0)),
        "the post-BSAVE edit is written back by BCLOSE SAVE"
    );
    assert!(drawing.entity(copy100).is_none());
    assert!(drawing.entity(copy_new).is_none());
    assert!(!session.block_edit.is_active());
    assert_eq!(model_count(&app), 2);
}

#[test]
pub(crate) fn bsave_without_changes_is_a_named_noop() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session, "DOOR");
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);

    let outcome = save_block(&mut app, &mut session).expect("BSAVE with no changes");
    assert_eq!(revision(&app), before_revision, "no revision bump");
    assert_eq!(undo_depth(&app), before_depth, "no undo entry");
    assert!(outcome.changes.is_none(), "no ChangeSet");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code.as_str() == "bsave.unchanged"));
    assert_eq!(model_count(&app), 4, "the working copies stay as they are");
    let active = session.block_edit.active().expect("still active");
    assert_eq!(
        active.clone_of.keys().copied().collect::<Vec<_>>(),
        clones.iter().map(|id| EntityId(*id)).collect::<Vec<_>>(),
        "the same working copies remain mapped"
    );

    // After a real save, another BSAVE without edits is a no-op again.
    move_refs(&mut app, &mut session, &[clones[0]], p3(2.0, 0.0, 0.0)).unwrap();
    save_block(&mut app, &mut session).expect("first BSAVE writes");
    let after_first_revision = revision(&app);
    let after_first_depth = undo_depth(&app);
    let outcome = save_block(&mut app, &mut session).expect("second BSAVE");
    assert_eq!(revision(&app), after_first_revision);
    assert_eq!(undo_depth(&app), after_first_depth);
    assert!(outcome.changes.is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code.as_str() == "bsave.unchanged"));
    assert!(session.block_edit.is_active());
    close_discard(&mut app, &mut session).unwrap();

    // An empty block with no working copies and no new geometry is unchanged
    // too: no transaction.
    let (mut app, mut session) = empty_block_app();
    let _ = begin(&mut app, &mut session, "EMPTY");
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let outcome = save_block(&mut app, &mut session).expect("BSAVE on an empty block");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert!(outcome.changes.is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code.as_str() == "bsave.unchanged"));
    assert!(session.block_edit.is_active());
}

#[test]
pub(crate) fn bsave_undo_restores_the_pre_save_state_and_drops_the_session() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session, "DOOR");
    move_refs(&mut app, &mut session, &[clones[0]], p3(5.0, 0.0, 0.0)).unwrap();
    let new_id = draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(3.0, 2.0, 0.0));
    save_block(&mut app, &mut session).expect("BSAVE");
    let active = session.block_edit.active().expect("active").clone();
    let new_copies: Vec<EntityId> = active.clone_of.keys().copied().collect();
    assert_eq!(
        new_copies.len(),
        3,
        "one rebuilt working copy per saved member (two original members + adopted line)"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo BSAVE");
    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)],
        "the pre-save definition is restored"
    );
    let member100 = drawing.entity(EntityId(100)).unwrap();
    assert_eq!(member100.layer, LayerId(0));
    assert_eq!(
        member100.geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );
    assert_eq!(
        drawing.entity(EntityId(101)).unwrap().space,
        SpaceId::Block(BlockId(1))
    );
    assert_eq!(drawing.entity(EntityId(101)).unwrap().layer, LayerId(3));
    assert_eq!(
        drawing.entity(EntityId(new_id)).unwrap().space,
        SpaceId::Model,
        "the adopted entity is back in model space"
    );
    assert_eq!(
        drawing.entity(EntityId(clones[0])).unwrap().space,
        SpaceId::Model,
        "the pre-save working copies are restored in model space"
    );
    assert_eq!(
        drawing.entity(EntityId(clones[1])).unwrap().space,
        SpaceId::Model
    );
    for copy in &new_copies {
        assert!(
            drawing.entity(*copy).is_none(),
            "the rebuilt copies from BSAVE are gone"
        );
    }
    assert_eq!(
        model_count(&app),
        5,
        "INSERT + host line + two pre-save copies + the drawn line"
    );
    assert!(
        !session.block_edit.is_active(),
        "the rebuilt copies are gone, so the derived session is dropped"
    );
    let error = close_save(&mut app, &mut session).expect_err("no session after the undo");
    assert!(
        error_text(&error).contains("bclose.no_session"),
        "{error:?}"
    );

    // Redo returns to the saved state without resurrecting a session.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo BSAVE");
    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101), EntityId(new_id)],
        "redo restores the saved definition (two members + adopted line)"
    );
    for copy in &new_copies {
        assert_eq!(drawing.entity(*copy).unwrap().space, SpaceId::Model);
    }
    assert!(drawing.entity(EntityId(clones[0])).is_none());
    assert!(drawing.entity(EntityId(new_id)).unwrap().space == SpaceId::Block(BlockId(1)));
    assert_eq!(
        model_count(&app),
        5,
        "INSERT + host line + three rebuilt working copies"
    );
    assert!(!session.block_edit.is_active());
}

#[test]
pub(crate) fn bsave_preserves_dynamic_visibility_and_read_only_dynamic_parameters() {
    let (mut app, mut session) = dynamic_app();
    let clones = begin(&mut app, &mut session, "DYN");
    assert_eq!(clones.len(), 2);
    let c101 = clones
        .iter()
        .copied()
        .find(|id| session.block_edit.clone_of(EntityId(*id)) == Some(EntityId(101)))
        .expect("the copy of member 101");
    move_refs(&mut app, &mut session, &[c101], p3(0.0, 3.0, 0.0)).unwrap();
    save_block(&mut app, &mut session).expect("BSAVE");

    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );
    let visibility = drawing
        .block_dynamic_visibility(BlockId(1))
        .expect("the descriptor survives");
    assert_eq!(
        visibility.member_entities,
        vec![EntityId(100), EntityId(101)]
    );
    assert_eq!(visibility.states.len(), 2);
    assert_eq!(visibility.states[0].entities, vec![EntityId(100)]);
    assert_eq!(visibility.states[1].entities, vec![EntityId(101)]);
    assert_eq!(visibility.active_state.as_deref(), Some("A"));
    let parameters = drawing
        .block_dynamic_parameters(BlockId(1))
        .expect("the read-only parameter descriptor survives");
    assert_eq!(parameters.len(), 1);
    assert_eq!(parameters[0].name, "Angle");
    assert_eq!(
        drawing.entity(EntityId(101)).unwrap().geometry,
        circle(p3(0.0, 3.0, 0.0), 1.0),
        "the hidden member's copy is written back too"
    );

    // Delete the rebuilt copy of the governed member 101 and save again: the
    // descriptor is pruned to the surviving member on the second BSAVE.
    let active = session.block_edit.active().expect("active").clone();
    let copy101 = active
        .clone_of
        .iter()
        .find(|(_, original)| **original == EntityId(101))
        .map(|(copy, _)| *copy)
        .expect("the rebuilt copy of member 101");
    select(&mut session, &[copy101.0]);
    erase_selection(&mut app, &mut session).unwrap();
    save_block(&mut app, &mut session).expect("second BSAVE");

    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100)]
    );
    assert!(drawing.entity(EntityId(101)).is_none());
    let visibility = drawing.block_dynamic_visibility(BlockId(1)).unwrap();
    assert_eq!(visibility.member_entities, vec![EntityId(100)]);
    assert_eq!(visibility.states[0].entities, vec![EntityId(100)]);
    assert!(visibility.states[1].entities.is_empty());
    assert_eq!(visibility.active_state.as_deref(), Some("A"));
    assert!(drawing.block_dynamic_parameters(BlockId(1)).is_some());
    assert_eq!(session.block_edit.active().unwrap().clone_of.len(), 1);
}

#[test]
pub(crate) fn bsaveas_creates_a_new_block_and_switches_the_session() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session, "DOOR");
    move_refs(&mut app, &mut session, &[clones[0]], p3(5.0, 0.0, 0.0)).unwrap();
    set_layer(&mut app, &mut session, clones[0], "WALLS").unwrap();
    select(&mut session, &[clones[1]]);
    erase_selection(&mut app, &mut session).unwrap();
    let new_id = draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(3.0, 2.0, 0.0));

    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let outcome = save_block_as(&mut app, &mut session, "DOOR_COPY").expect("BSAVEAS");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_depth + 1, "one undo step");

    let drawing = drawing_of(&app);
    // The original block definition and its member rows are untouched.
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );
    assert_eq!(
        drawing.entity(EntityId(100)).unwrap().geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );
    assert_eq!(drawing.entity(EntityId(100)).unwrap().layer, LayerId(0));
    assert_eq!(
        drawing.entity(EntityId(101)).unwrap().geometry,
        circle(p3(0.0, 0.0, 0.0), 1.0)
    );
    assert_eq!(drawing.entity(EntityId(101)).unwrap().layer, LayerId(3));

    // The new block definition: a fresh block id, fresh member ids for the
    // surviving working copy, the adopted entity moved into the new block.
    let new_block = BlockId(2);
    let definition = drawing.block(new_block).expect("new block definition");
    assert_eq!(definition.id, new_block);
    assert!(
        definition.dynamic_visibility.is_none(),
        "a runtime-created block cannot carry a dynamic-visibility descriptor"
    );
    assert_eq!(definition.entities.len(), 2);
    let metadata = drawing.block_metadata(new_block).expect("new block name");
    assert_eq!(metadata.name, "DOOR_COPY");
    assert_eq!(metadata.base_point, p3(0.0, 0.0, 0.0));
    let first = drawing.entity(definition.entities[0]).unwrap();
    let first_id = first.id;
    assert_eq!(first.space, SpaceId::Block(new_block));
    assert_eq!(first.geometry, line(p3(5.0, 0.0, 0.0), p3(6.0, 0.0, 0.0)));
    assert_eq!(first.layer, LayerId(3));
    assert_eq!(first.draw_order, 0);
    assert_ne!(
        first_id,
        EntityId(100),
        "the new block gets fresh member ids; the original member stays"
    );
    let second = drawing.entity(definition.entities[1]).unwrap();
    let second_id = second.id;
    assert_eq!(
        second_id,
        EntityId(new_id),
        "an adopted entity moves into the new block"
    );
    assert_eq!(second.space, SpaceId::Block(new_block));
    assert_eq!(second.draw_order, 1);
    assert_eq!(second.geometry, line(p3(0.0, 2.0, 0.0), p3(3.0, 2.0, 0.0)));
    assert!(drawing.entity(EntityId(clones[0])).is_none());
    assert!(drawing.entity(EntityId(clones[1])).is_none());

    // The session switched to the new block, on rebuilt working copies.
    let active = session
        .block_edit
        .active()
        .expect("BSAVEAS keeps the editor open");
    assert_eq!(active.block, new_block);
    assert_eq!(active.block_name, "DOOR_COPY");
    assert_eq!(active.definition.entities, definition.entities);
    assert_eq!(active.metadata.as_ref().unwrap().name, "DOOR_COPY");
    assert_eq!(active.clone_of.len(), 2);
    let copy_first = active
        .clone_of
        .iter()
        .find(|(_, original)| **original == first_id)
        .map(|(copy, _)| *copy)
        .expect("the rebuilt copy of the first new member");
    let copy_second = active
        .clone_of
        .iter()
        .find(|(_, original)| **original == second_id)
        .map(|(copy, _)| *copy)
        .expect("the rebuilt copy of the adopted member");
    assert_eq!(drawing.entity(copy_first).unwrap().space, SpaceId::Model);
    assert_eq!(
        drawing.entity(copy_first).unwrap().geometry,
        line(p3(5.0, 0.0, 0.0), p3(6.0, 0.0, 0.0))
    );
    assert_eq!(drawing.entity(copy_first).unwrap().layer, LayerId(3));
    assert_eq!(
        drawing.entity(copy_second).unwrap().geometry,
        line(p3(0.0, 2.0, 0.0), p3(3.0, 2.0, 0.0))
    );
    assert_eq!(
        model_count(&app),
        4,
        "INSERT + host line + two rebuilt working copies"
    );
    let selected: Vec<u128> = session
        .selection
        .refs()
        .iter()
        .map(|ref_| ref_.entity.0)
        .collect();
    assert_eq!(selected.len(), 2);
    assert!(selected.contains(&copy_first.0));
    assert!(selected.contains(&copy_second.0));
    assert_eq!(active.next_entity_id, drawing.next_entity_id());
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code.as_str() == "bsaveas.applied")
        .expect("bsaveas.applied diagnostic");
    assert!(
        diagnostic.message.contains("DOOR_COPY"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("as new block 2"),
        "the new block id is named: {}",
        diagnostic.message
    );
    let changes = outcome.changes.expect("BSAVEAS publishes a ChangeSet");
    assert!(changes
        .changes
        .iter()
        .any(|change| matches!(change, ObjectChange::Insert(ObjectId(id)) if *id == first_id.0)));
    assert!(changes
        .changes
        .iter()
        .any(|change| matches!(change, ObjectChange::Insert(ObjectId(id)) if *id == copy_first.0)));
    assert!(changes
        .changes
        .iter()
        .any(|change| matches!(change, ObjectChange::Delete(ObjectId(c)) if *c == clones[0])));
    assert!(changes
        .changes
        .iter()
        .any(|change| matches!(change, ObjectChange::Update(ObjectId(id), _) if *id == new_id)));

    // Continue editing the new block: move a rebuilt copy and close with SAVE.
    move_refs(&mut app, &mut session, &[copy_first.0], p3(0.0, 1.0, 0.0)).unwrap();
    close_save(&mut app, &mut session).expect("BCLOSE SAVE after BSAVEAS");
    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(new_block).unwrap().entities,
        vec![first_id, EntityId(new_id)]
    );
    assert_eq!(
        drawing.entity(first_id).unwrap().geometry,
        line(p3(5.0, 1.0, 0.0), p3(6.0, 1.0, 0.0)),
        "the post-BSAVEAS edit is written back into the new block"
    );
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)],
        "the original block is still untouched"
    );
    assert_eq!(
        drawing.entity(EntityId(100)).unwrap().geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );
    assert!(!session.block_edit.is_active());
    assert_eq!(model_count(&app), 2);
}

#[test]
pub(crate) fn bsaveas_undo_removes_the_new_block_and_drops_the_session() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session, "DOOR");
    move_refs(&mut app, &mut session, &[clones[0]], p3(5.0, 0.0, 0.0)).unwrap();
    save_block_as(&mut app, &mut session, "COPY").expect("BSAVEAS");
    assert!(drawing_of(&app).block(BlockId(2)).is_some());
    let new_copies: Vec<EntityId> = session
        .block_edit
        .active()
        .expect("active")
        .clone_of
        .keys()
        .copied()
        .collect();

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo BSAVEAS");
    let drawing = drawing_of(&app);
    assert!(
        drawing.block(BlockId(2)).is_none(),
        "the new definition is removed again"
    );
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );
    assert_eq!(
        drawing.entity(EntityId(100)).unwrap().geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );
    for copy in &new_copies {
        assert!(
            drawing.entity(*copy).is_none(),
            "the rebuilt copies from BSAVEAS are gone"
        );
    }
    assert_eq!(
        drawing.entity(EntityId(clones[0])).unwrap().space,
        SpaceId::Model,
        "the pre-save working copies are restored in model space"
    );
    assert_eq!(
        drawing.entity(EntityId(clones[1])).unwrap().space,
        SpaceId::Model
    );
    assert!(!session.block_edit.is_active());

    // Redo restores the new definition without resurrecting a session.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo BSAVEAS");
    let drawing = drawing_of(&app);
    assert_eq!(drawing.block(BlockId(2)).unwrap().entities.len(), 2);
    assert_eq!(drawing.block_metadata(BlockId(2)).unwrap().name, "COPY");
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );
    assert!(!session.block_edit.is_active());
}

#[test]
pub(crate) fn bsaveas_from_a_dynamic_block_creates_a_plain_new_block() {
    let (mut app, mut session) = dynamic_app();
    let clones = begin(&mut app, &mut session, "DYN");
    assert_eq!(clones.len(), 2);
    save_block_as(&mut app, &mut session, "DYN_COPY").expect("BSAVEAS");

    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)],
        "the original definition is unchanged"
    );
    let original = drawing
        .block_dynamic_visibility(BlockId(1))
        .expect("the original descriptor stays with the original");
    assert_eq!(original.member_entities, vec![EntityId(100), EntityId(101)]);
    assert!(
        drawing.block_dynamic_parameters(BlockId(1)).is_some(),
        "the original read-only parameters stay with the original"
    );
    let new_block = BlockId(2);
    let definition = drawing.block(new_block).expect("new block definition");
    assert_eq!(
        definition.entities.len(),
        2,
        "every member is copied, including the one hidden by the active visibility state"
    );
    assert!(
        definition.dynamic_visibility.is_none(),
        "a runtime-created block cannot carry a dynamic-visibility descriptor"
    );
    assert_eq!(drawing.block_metadata(new_block).unwrap().name, "DYN_COPY");
    assert!(drawing.block_dynamic_parameters(new_block).is_none());
    for member in &definition.entities {
        assert_eq!(
            drawing.entity(*member).unwrap().space,
            SpaceId::Block(new_block)
        );
    }
    let active = session.block_edit.active().expect("active");
    assert_eq!(active.block, new_block);
    assert_eq!(active.block_name, "DYN_COPY");
    assert_eq!(active.clone_of.len(), 2);
    close_discard(&mut app, &mut session).unwrap();
    assert_eq!(
        drawing_of(&app).block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );
}

#[test]
pub(crate) fn bsave_and_bsaveas_refuse_bad_payloads_names_and_no_session_without_writing() {
    let (mut app, mut session) = two_member_app();
    let before = revision(&app);

    // No session.
    let error = save_block(&mut app, &mut session).expect_err("no session");
    assert!(error_text(&error).contains("bsave.no_session"), "{error:?}");
    let error = save_block_as(&mut app, &mut session, "COPY").expect_err("no session");
    assert!(
        error_text(&error).contains("bsaveas.no_session"),
        "{error:?}"
    );
    // Bare BSAVEAS and payload misuse.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::BSaveAs),
        CommandPayload::None,
    )
    .expect_err("bare BSAVEAS");
    assert!(
        error_text(&error).contains("bsaveas.needs_name"),
        "{error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::BSave),
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .expect_err("BSAVE with a payload");
    assert!(
        error_text(&error).contains("bsave.invalid_option"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));

    // With a session: payload and name refusals write nothing and keep it open.
    let _clones = begin(&mut app, &mut session, "DOOR");
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::BSaveAs),
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .expect_err("BSAVEAS with a points payload");
    assert!(
        error_text(&error).contains("bsaveas.invalid_option"),
        "{error:?}"
    );
    for (name, code) in [
        ("   ", "bsaveas.invalid_name"),
        ("Copy\nOther", "bsaveas.invalid_name"),
        ("Bad/Name", "bsaveas.invalid_name"),
        ("DOOR", "bsaveas.name_exists"),
        ("door", "bsaveas.name_exists"),
    ] {
        let error = save_block_as(&mut app, &mut session, name).expect_err("refused name");
        assert!(
            error_text(&error).contains(code),
            "name {name:?} must answer {code}: {error:?}"
        );
    }
    let long = "x".repeat(MAX_TOOL_TEXT_CHARS + 1);
    let error = save_block_as(&mut app, &mut session, &long).expect_err("over-long name");
    assert!(
        error_text(&error).contains("bsaveas.invalid_name"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before, "every refusal writes nothing");
    assert_eq!(undo_depth(&app), depth);
    assert!(session.block_edit.is_active(), "the session survives");
    assert_eq!(
        drawing_of(&app).block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );
    assert!(drawing_of(&app).block(BlockId(2)).is_none());
    close_discard(&mut app, &mut session).unwrap();
}

#[test]
pub(crate) fn bsave_and_bsaveas_are_work_only_and_refuse_a_changed_definition() {
    // Viewer mode refuses both before any payload handling.
    let (mut app, mut session) = two_member_app();
    session.switch_mode(AppMode::Viewer).unwrap();
    for (id, payload) in [
        (
            CommandId::Extended(ExtendedCommandId::BSave),
            CommandPayload::None,
        ),
        (
            CommandId::Extended(ExtendedCommandId::BSaveAs),
            CommandPayload::BSaveAs("COPY".into()),
        ),
    ] {
        let error = execute(&mut app, &mut session, id, payload).expect_err("Viewer mode");
        assert_eq!(error, CadError::PermissionDenied, "{id:?}");
    }
    assert!(!session.block_edit.is_active());

    // A definition redefined by another command while the editor is open is
    // refused by name by both commands; nothing is written and the session
    // stays open so DISCARD can close it.
    let (mut app, mut session) = two_member_app();
    let _clones = begin(&mut app, &mut session, "DOOR");
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(1), "DOOR", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_entity(part(
        100,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        LayerId(0),
        SpaceId::Block(BlockId(1)),
        "AcDbLine",
        0,
    ))
    .unwrap();
    b.insert_entity(part(
        101,
        circle(p3(0.0, 0.0, 0.0), 1.0),
        LayerId(3),
        SpaceId::Model,
        "AcDbCircle",
        0,
    ))
    .unwrap();
    install(&mut app, b);
    let before = revision(&app);
    let error = save_block(&mut app, &mut session).expect_err("definition changed");
    assert!(
        error_text(&error).contains("bsave.block_changed"),
        "{error:?}"
    );
    let error = save_block_as(&mut app, &mut session, "COPY").expect_err("definition changed");
    assert!(
        error_text(&error).contains("bsaveas.block_changed"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(
        session.block_edit.is_active(),
        "the session stays open so DISCARD can close it"
    );
    assert_eq!(
        drawing_of(&app).block(BlockId(1)).unwrap().entities,
        vec![EntityId(100)]
    );
    assert!(drawing_of(&app).block(BlockId(2)).is_none());
    close_discard(&mut app, &mut session).expect("DISCARD closes the changed session");
    assert!(!session.block_edit.is_active());
}

#[test]
pub(crate) fn bsave_refuses_an_adopted_self_reference_while_bsaveas_allows_a_reference_to_the_original(
) {
    // BSAVE: an entity created during the session that references the edited
    // block would make the block contain itself; refuse by name before writing.
    let (mut app, mut session) = two_member_app();
    let _clones = begin(&mut app, &mut session, "DOOR");
    execute(
        &mut app,
        &mut session,
        CommandId::InsertBlock,
        CommandPayload::InsertBlock {
            insertion: p3(7.0, 7.0, 0.0),
            name: "DOOR".into(),
            scale: [1.0, 1.0, 1.0],
            rotation_deg: 0.0,
        },
    )
    .expect("INSERT DOOR creates an adopted reference");
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = save_block(&mut app, &mut session).expect_err("self reference");
    assert!(
        error_text(&error).contains("bsave.self_reference"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before, "nothing was written");
    assert_eq!(undo_depth(&app), depth);
    assert!(session.block_edit.is_active());
    assert_eq!(
        drawing_of(&app).block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );

    // BSAVEAS: the new block may contain a reference to the original block
    // (the new block id differs, so there is no cycle).
    let outcome = save_block_as(&mut app, &mut session, "DOOR_COPY")
        .expect("BSAVEAS allows a reference to the original block");
    let drawing = drawing_of(&app);
    let definition = drawing.block(BlockId(2)).expect("new block");
    assert_eq!(
        definition.entities.len(),
        3,
        "two surviving members + the adopted INSERT"
    );
    let adopted = definition
        .entities
        .iter()
        .copied()
        .find(|id| {
            drawing.entity(*id).is_some_and(|entity| {
                matches!(
                    &entity.geometry,
                    SemanticGeometry::Insert { block, .. } if *block == BlockId(1)
                )
            })
        })
        .expect("the adopted INSERT member");
    assert_eq!(
        drawing.entity(adopted).unwrap().space,
        SpaceId::Block(BlockId(2))
    );
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)],
        "the original block is unchanged"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code.as_str() == "bsaveas.applied"));
    close_discard(&mut app, &mut session).unwrap();
}
