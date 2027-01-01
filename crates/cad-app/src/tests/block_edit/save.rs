//! `BCLOSE SAVE|DISCARD` write-back contracts: member rows, adopted entities,
//! the block row, dynamic-visibility preservation and one-step undo.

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
pub(crate) fn bclose_save_replaces_members_adopts_new_entities_and_is_one_undo_step() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session, "DOOR");
    assert_eq!(clones.len(), 2);

    // Edit copy 0: move it right by 5 and move it to WALLS.
    move_refs(&mut app, &mut session, &[clones[0]], p3(5.0, 0.0, 0.0)).unwrap();
    set_layer(&mut app, &mut session, clones[0], "WALLS").unwrap();
    // Delete copy 1: its member leaves the block.
    select(&mut session, &[clones[1]]);
    erase_selection(&mut app, &mut session).unwrap();
    // Draw a new line while the editor is open: it is adopted by SAVE.
    let new_id = draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(3.0, 2.0, 0.0));
    assert_eq!(
        model_count(&app),
        4,
        "INSERT + host line + copy 0 + new line"
    );

    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let outcome = close_save(&mut app, &mut session).expect("BCLOSE SAVE");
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
    assert!(drawing.entity(EntityId(clones[0])).is_none());
    assert!(drawing.entity(EntityId(clones[1])).is_none());
    assert_eq!(
        model_count(&app),
        2,
        "only the INSERT and the host line remain"
    );
    // The reference row itself is unchanged; its instances draw the new
    // definition through the same ChangeSet's member-row updates.
    assert_eq!(
        drawing.entity(EntityId(1)).unwrap().geometry,
        insert_geom(1, placement())
    );
    let changes = outcome.changes.expect("SAVE publishes a ChangeSet");
    assert!(
        changes
            .changes
            .iter()
            .any(|change| matches!(change, ObjectChange::Update(ObjectId(100), _))),
        "the updated member is in the ChangeSet"
    );
    assert!(
        changes
            .changes
            .iter()
            .any(|change| matches!(change, ObjectChange::Delete(ObjectId(101)))),
        "the removed member is in the ChangeSet"
    );
    assert!(
        changes
            .changes
            .iter()
            .any(|change| matches!(change, ObjectChange::Delete(ObjectId(c)) if *c == clones[0])),
        "the working copy deletion is in the ChangeSet"
    );
    assert!(
        changes
            .changes
            .iter()
            .any(|change| matches!(change, ObjectChange::Update(ObjectId(id), _) if *id == new_id)),
        "the adopted entity move is in the ChangeSet"
    );
    assert!(!session.block_edit.is_active(), "the session is closed");
    assert!(session.selection.refs().is_empty());

    // One undo restores the pre-save definition and the working copies.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );
    let member100 = drawing.entity(EntityId(100)).unwrap();
    assert_eq!(member100.layer, LayerId(0));
    assert_eq!(
        member100.geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );
    let member101 = drawing.entity(EntityId(101)).unwrap();
    assert_eq!(member101.space, SpaceId::Block(BlockId(1)));
    assert_eq!(member101.geometry, circle(p3(0.0, 0.0, 0.0), 1.0));
    assert_eq!(
        drawing.entity(EntityId(new_id)).unwrap().space,
        SpaceId::Model,
        "the adopted entity is back in model space"
    );
    assert_eq!(
        drawing.entity(EntityId(clones[0])).unwrap().space,
        SpaceId::Model,
        "the working copies are restored in model space"
    );
    assert!(
        drawing.entity(EntityId(clones[1])).is_none(),
        "the clone erased before SAVE stays erased; its ERASE is an earlier undo step"
    );
    assert_eq!(model_count(&app), 4);
    assert!(
        !session.block_edit.is_active(),
        "undo does not resurrect the derived session"
    );

    // Redo returns to the saved state.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(new_id)]
    );
    assert!(drawing.entity(EntityId(101)).is_none());
    assert!(drawing.entity(EntityId(clones[0])).is_none());
    assert_eq!(model_count(&app), 2);
}

#[test]
pub(crate) fn bclose_save_preserves_dynamic_visibility_and_read_only_dynamic_parameters() {
    let (mut app, mut session) = dynamic_app();
    let clones = begin(&mut app, &mut session, "DYN");
    assert_eq!(
        clones.len(),
        2,
        "every member is copied, including the member hidden by the active visibility state"
    );
    let c101 = clones
        .iter()
        .copied()
        .find(|id| session.block_edit.clone_of(EntityId(*id)) == Some(EntityId(101)))
        .expect("the copy of member 101");
    move_refs(&mut app, &mut session, &[c101], p3(0.0, 3.0, 0.0)).unwrap();
    close_save(&mut app, &mut session).expect("BCLOSE SAVE");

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
    assert!(parameters[0].read_only);
    assert_eq!(
        drawing.entity(EntityId(101)).unwrap().geometry,
        circle(p3(0.0, 3.0, 0.0), 1.0),
        "the hidden member's copy is written back too"
    );
    assert_eq!(
        drawing.entity(EntityId(100)).unwrap().geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );
    assert_eq!(model_count(&app), 1);
}

#[test]
pub(crate) fn bclose_save_prunes_a_deleted_governed_member_from_the_visibility_descriptor() {
    let (mut app, mut session) = dynamic_app();
    let clones = begin(&mut app, &mut session, "DYN");
    let c101 = clones
        .iter()
        .copied()
        .find(|id| session.block_edit.clone_of(EntityId(*id)) == Some(EntityId(101)))
        .expect("the copy of member 101");
    select(&mut session, &[c101]);
    erase_selection(&mut app, &mut session).unwrap();
    close_save(&mut app, &mut session).expect("BCLOSE SAVE");

    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100)]
    );
    assert!(drawing.entity(EntityId(101)).is_none());
    let visibility = drawing.block_dynamic_visibility(BlockId(1)).unwrap();
    assert_eq!(visibility.member_entities, vec![EntityId(100)]);
    assert_eq!(visibility.states[0].entities, vec![EntityId(100)]);
    assert!(
        visibility.states[1].entities.is_empty(),
        "the deleted member is pruned from every visibility state"
    );
    assert_eq!(visibility.active_state.as_deref(), Some("A"));
    assert!(
        drawing.block_dynamic_parameters(BlockId(1)).is_some(),
        "the read-only parameter descriptor is untouched"
    );
}

#[test]
pub(crate) fn bclose_save_keeps_a_nested_insert_member_as_a_reference() {
    let (mut app, mut session) = nested_app();
    let clones = begin(&mut app, &mut session, "OUTER");
    assert_eq!(clones.len(), 2, "LINE 100 and nested INSERT 101");
    let c101 = clones
        .iter()
        .copied()
        .find(|id| session.block_edit.clone_of(EntityId(*id)) == Some(EntityId(101)))
        .expect("the copy of the nested reference");
    assert_eq!(
        drawing_of(&app).entity(EntityId(c101)).unwrap().geometry,
        insert_geom(2, Transform3::translation(p3(2.0, 0.0, 0.0))),
        "the nested member is copied unchanged as a reference"
    );
    move_refs(&mut app, &mut session, &[c101], p3(1.0, 0.0, 0.0)).unwrap();
    let moved = drawing_of(&app)
        .entity(EntityId(c101))
        .unwrap()
        .geometry
        .clone();
    close_save(&mut app, &mut session).expect("BCLOSE SAVE");

    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)]
    );
    let nested = drawing.entity(EntityId(101)).expect("nested member");
    assert_eq!(nested.space, SpaceId::Block(BlockId(1)));
    assert_eq!(
        nested.geometry, moved,
        "the moved nested reference is written back as a reference"
    );
    match &nested.geometry {
        SemanticGeometry::Insert {
            block, transform, ..
        } => {
            assert_eq!(*block, BlockId(2), "the nested block stays block 2");
            assert_eq!(
                *transform,
                Transform3::translation(p3(3.0, 0.0, 0.0)),
                "MOVE composed the translation onto the nested placement"
            );
        }
        other => panic!("expected a nested INSERT, got {other:?}"),
    }
    // The inner block is never opened or edited.
    assert_eq!(
        drawing.block(BlockId(2)).unwrap().entities,
        vec![EntityId(200)]
    );
    assert_eq!(
        drawing.entity(EntityId(200)).unwrap().space,
        SpaceId::Block(BlockId(2))
    );
    assert_eq!(model_count(&app), 1, "only INSERT 1 remains in model space");
}

#[test]
pub(crate) fn bclose_discard_deletes_the_copies_and_keeps_the_definition() {
    let (mut app, mut session) = two_member_app();
    let clones = begin(&mut app, &mut session, "DOOR");
    move_refs(&mut app, &mut session, &[clones[0]], p3(5.0, 0.0, 0.0)).unwrap();
    let new_id = draw_line(&mut app, &mut session, p3(0.0, 2.0, 0.0), p3(3.0, 2.0, 0.0));
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    close_discard(&mut app, &mut session).expect("BCLOSE DISCARD");
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_depth + 1);

    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(100), EntityId(101)],
        "DISCARD never rewrites the definition"
    );
    assert_eq!(
        drawing.entity(EntityId(100)).unwrap().geometry,
        line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        "the member row keeps its pre-session geometry"
    );
    assert_eq!(drawing.entity(EntityId(101)).unwrap().layer, LayerId(3));
    assert!(drawing.entity(EntityId(clones[0])).is_none());
    assert!(drawing.entity(EntityId(clones[1])).is_none());
    let drawn = drawing.entity(EntityId(new_id)).expect("the drawn line");
    assert_eq!(
        drawn.space,
        SpaceId::Model,
        "entities drawn during the session stay in model space"
    );
    assert_eq!(model_count(&app), 3, "INSERT + host line + the drawn line");
    assert!(!session.block_edit.is_active());
    assert!(session.selection.refs().is_empty());
}

#[test]
pub(crate) fn bclose_save_refuses_when_the_definition_changed_while_open() {
    let (mut app, mut session) = two_member_app();
    let _clones = begin(&mut app, &mut session, "DOOR");

    // Replace the drawing with one whose block 1 has a different member list:
    // the session snapshot no longer matches the stored definition.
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

    let error = close_save(&mut app, &mut session).expect_err("definition changed");
    assert!(
        error_text(&error).contains("bclose.block_changed"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before, "nothing was written");
    assert!(
        session.block_edit.is_active(),
        "the session stays open so DISCARD can close it"
    );
    assert_eq!(
        drawing_of(&app).block(BlockId(1)).unwrap().entities,
        vec![EntityId(100)],
        "the newer definition is not clobbered"
    );

    close_discard(&mut app, &mut session).expect("DISCARD closes the changed session");
    assert!(!session.block_edit.is_active());
    assert_eq!(
        drawing_of(&app).block(BlockId(1)).unwrap().entities,
        vec![EntityId(100)]
    );
}

#[test]
pub(crate) fn empty_block_opens_without_a_transaction_and_can_adopt_drawn_geometry() {
    // A session on an empty definition starts no transaction and no history.
    let (mut app, mut session) = empty_block_app();
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let clones = begin(&mut app, &mut session, "EMPTY");
    assert!(clones.is_empty(), "nothing to copy");
    assert_eq!(revision(&app), before_revision, "no revision bump");
    assert_eq!(undo_depth(&app), before_depth, "no undo entry");
    let active = session.block_edit.active().expect("active session");
    assert!(active.clone_of.is_empty());
    assert!(active.definition.entities.is_empty());
    assert!(active.preexisting.contains(&EntityId(2)));

    // Geometry drawn during the session is adopted by SAVE.
    let new_id = draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    close_save(&mut app, &mut session).expect("BCLOSE SAVE adopts the drawn line");
    let drawing = drawing_of(&app);
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(new_id)]
    );
    let adopted = drawing.entity(EntityId(new_id)).unwrap();
    assert_eq!(adopted.space, SpaceId::Block(BlockId(1)));
    assert_eq!(adopted.draw_order, 0);
    assert_eq!(model_count(&app), 1, "only the untouched host line remains");

    // Undo restores the empty definition and the line in model space.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = drawing_of(&app);
    assert!(drawing.block(BlockId(1)).unwrap().entities.is_empty());
    assert_eq!(
        drawing.entity(EntityId(new_id)).unwrap().space,
        SpaceId::Model
    );
    assert_eq!(model_count(&app), 2);

    // DISCARD with no working copies is a session-only close: no transaction.
    let (mut app, mut session) = empty_block_app();
    let _ = begin(&mut app, &mut session, "EMPTY");
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    close_discard(&mut app, &mut session).expect("DISCARD with nothing to delete");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert!(!session.block_edit.is_active());
}
