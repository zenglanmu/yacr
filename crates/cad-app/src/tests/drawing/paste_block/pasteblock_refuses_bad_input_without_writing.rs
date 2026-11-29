#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pasteblock_refuses_bad_input_without_writing() {
    // Empty clipboard.
    let (mut app, mut session) = two_line_fixture();
    assert_refused(
        &mut app,
        &mut session,
        point(0.0, 0.0),
        "pasteblock.empty_clipboard",
    );

    // Non-finite insertion point.
    copyclip(&mut app, &mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        point(f64::NAN, 0.0),
        "pasteblock.invalid_point",
    );

    // Non-finite clipboard base (possible only via session state, never capture).
    session.clipboard_base = Some(point(f64::INFINITY, 0.0));
    assert_refused(
        &mut app,
        &mut session,
        point(0.0, 0.0),
        "pasteblock.invalid_point",
    );
    session.clipboard_base = None;

    // A block-member entry (non-model space) is refused.
    let (mut app, mut session) = two_line_fixture();
    let block_member = line_entity(
        50,
        (0.0, 0.0),
        (1.0, 0.0),
        LayerId(0),
        SpaceId::Block(BlockId(0)),
        0,
    );
    session.clipboard = vec![ClipboardEntry {
        display: drawing(&app).entity_display_state(EntityId(50)),
        entity: block_member,
    }];
    assert_refused(
        &mut app,
        &mut session,
        point(0.0, 0.0),
        "pasteblock.not_model_space",
    );

    // A nested INSERT to a block that does not exist is refused.
    let (mut app, mut session) = two_line_fixture();
    let missing = DbEntity {
        object: DbObject {
            id: ObjectId(51),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(51),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(999),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: 0,
    };
    session.clipboard = vec![ClipboardEntry {
        display: drawing(&app).entity_display_state(EntityId(51)),
        entity: missing,
    }];
    assert_refused(
        &mut app,
        &mut session,
        point(0.0, 0.0),
        "pasteblock.missing_block",
    );
}
#[test]
pub(crate) fn pasteblock_is_refused_in_viewer_mode() {
    let (mut app, mut session) = two_line_fixture();
    copyclip(&mut app, &mut session, &[1]);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    viewer.clipboard = session.clipboard.clone();
    let error = paste_block(&mut app, &mut viewer, point(0.0, 0.0)).unwrap_err();
    assert_eq!(error, CadError::PermissionDenied);
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(viewer.clipboard_len(), 1);
}
#[test]
pub(crate) fn pasteblock_allows_a_nested_insert_entry() {
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(10)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(0), "Inner", point(0.0, 0.0))
        .unwrap();
    b.insert_entity(line_entity(
        10,
        (0.0, 0.0),
        (2.0, 0.0),
        LayerId(0),
        SpaceId::Block(BlockId(0)),
        0,
    ))
    .unwrap();
    let insert = DbEntity {
        object: DbObject {
            id: ObjectId(20),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(20),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(point(3.5, -2.25)),
            attributes: Vec::new(),
        },
        draw_order: 4,
    };
    b.insert_entity(insert.clone()).unwrap();
    let (mut app, mut session) = finish(b, AppMode::Work);
    copyclip(&mut app, &mut session, &[20]);

    paste_block(&mut app, &mut session, point(0.0, 0.0))
        .expect("a nested INSERT whose block exists is a legal member");

    let new_block = drawing(&app).block_by_name("PasteBlock1").unwrap().id;
    let member_id = drawing(&app).block(new_block).unwrap().entities[0];
    let member = entity(&app, member_id.0);
    assert_eq!(member.space, SpaceId::Block(new_block));
    assert_eq!(
        member.geometry, insert.geometry,
        "the nested reference's own transform is untouched"
    );
    // The inner block is not duplicated or rewritten.
    assert_eq!(drawing(&app).block_name(BlockId(0)), Some("Inner"));
}
#[test]
pub(crate) fn pasteblock_names_are_incremented_and_addressable() {
    let (mut app, mut session) = two_line_fixture();
    copyclip(&mut app, &mut session, &[1]);

    paste_block(&mut app, &mut session, point(0.0, 0.0)).unwrap();
    paste_block(&mut app, &mut session, point(100.0, 0.0)).unwrap();

    assert_eq!(undo_depth(&app), 2, "each paste is one undo step");
    for name in ["PasteBlock1", "PasteBlock2"] {
        assert!(
            drawing(&app).block_by_name(name).is_some(),
            "{name} must resolve"
        );
    }
    assert!(drawing(&app).block_by_name("PasteBlock3").is_none());
    // The second paste's reference is selected and the clipboard is unchanged.
    assert_eq!(session.clipboard_len(), 1);
    assert_eq!(session.selection.refs().len(), 1);
}
#[test]
pub(crate) fn pasteblock_restores_member_display_and_reference_draw_order() {
    let attributes = non_default_attributes();
    let mut b = builder();
    b.insert_entity(line_entity(
        1,
        (0.0, 0.0),
        (10.0, 0.0),
        LayerId(0),
        SpaceId::Model,
        3,
    ))
    .unwrap();
    b.insert_entity(line_entity(
        2,
        (0.0, 1.0),
        (10.0, 1.0),
        LayerId(0),
        SpaceId::Model,
        7,
    ))
    .unwrap();
    b.set_entity_render_attributes(EntityId(1), attributes.clone())
        .unwrap();
    let (mut app, mut session) = finish(b, AppMode::Work);
    copyclip(&mut app, &mut session, &[1, 2]);

    let outcome = paste_block(&mut app, &mut session, point(5.0, 5.0)).unwrap();

    let new_block = drawing(&app).block_by_name("PasteBlock1").unwrap().id;
    let member_ids = drawing(&app).block(new_block).unwrap().entities.clone();
    // The captured member display state is committed with the paste, not restored
    // afterwards: one revision, and one STYLE-bearing `Update` per member.
    let changes = outcome
        .changes
        .as_ref()
        .expect("paste publishes a change set");
    assert_eq!(
        changes.after.0,
        changes.before.0 + 1,
        "one paste is exactly one revision bump"
    );
    for id in &member_ids {
        let masks: Vec<cad_db::ChangeMask> = changes
            .changes
            .iter()
            .filter_map(|change| match change {
                cad_db::ObjectChange::Update(object, mask) if object.0 == id.0 => Some(*mask),
                _ => None,
            })
            .collect();
        assert_eq!(masks.len(), 1, "one update for member {id:?}");
        assert!(
            masks[0].contains(cad_db::ChangeMask::STYLE),
            "member {id:?} display restore must carry STYLE, got {:?}",
            masks[0]
        );
    }
    // The stored member order is ascending draw order.
    let orders: Vec<i64> = member_ids
        .iter()
        .map(|id| entity(&app, id.0).draw_order)
        .collect();
    assert_eq!(orders, vec![3, 7]);
    // The captured colour survives on the member.
    let restored = drawing(&app).entity_display_state(member_ids[0]).attributes;
    assert_eq!(
        restored.color, attributes.color,
        "member display attributes are restored after the commit"
    );
    // The reference draws with the highest member order.
    let model_space = drawing(&app).model_space();
    let reference = model_space
        .iter()
        .find(|candidate| {
            matches!(
                &candidate.geometry,
                SemanticGeometry::Insert { block, .. } if *block == new_block
            )
        })
        .expect("the reference is a model-space INSERT");
    assert_eq!(reference.draw_order, 7, "max member draw order");
}
#[test]
pub(crate) fn pasteblock_history_record_is_one_block_patch_plus_entity_patches() {
    let (mut app, mut session) = two_line_fixture();
    copyclip(&mut app, &mut session, &[1, 2]);
    paste_block(&mut app, &mut session, point(0.0, 0.0)).unwrap();
    let new_block = drawing(&app).block_by_name("PasteBlock1").unwrap().id;

    let step = app
        .history
        .get_mut(&DocumentId(1))
        .unwrap()
        .begin_drawing_undo()
        .unwrap();
    let record = step.record;
    assert_eq!(record.label, "paste block");
    assert_eq!(record.block_patches.len(), 1);
    assert_eq!(record.block_patches[0].id, new_block);
    assert!(record.block_patches[0].before.is_none());
    assert!(record.block_patches[0].after.is_some());
    assert_eq!(
        record.patches.len(),
        3,
        "two member patches plus the reference patch"
    );
    assert!(record.merge_key.is_none());
    app.history
        .get_mut(&DocumentId(1))
        .unwrap()
        .cancel_pending_drawing();
    assert_eq!(undo_depth(&app), 1);
}
