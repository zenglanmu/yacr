#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn layers() -> Vec<(LayerId, &'static str, LayerAttributes)> {
    vec![
        (LayerId(0), "0", LayerAttributes::default()),
        (LayerId(3), "WALLS", LayerAttributes::default()),
        (LayerId(5), "DOORS", LayerAttributes::default()),
    ]
}
#[test]
pub(crate) fn laydel_deletes_the_model_entities_and_the_layer_rows() {
    let (mut app, mut session) = app_with(
        layers(),
        vec![
            line(1, LayerId(3), 0.0),
            line(2, LayerId(3), 5.0),
            line(3, LayerId(5), 10.0),
        ],
    );
    select(&mut app, &mut session, &[1]);
    let before = state(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::None,
    )
    .expect("LAYDEL deletes the selection's layer");

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.entity(EntityId(1)).is_none());
    assert!(
        drawing.entity(EntityId(2)).is_none(),
        "the whole layer's model entities go"
    );
    assert!(
        drawing.entity(EntityId(3)).is_some(),
        "another layer is untouched"
    );
    assert!(drawing.layer(LayerId(3)).is_none());
    assert!(drawing.layer(LayerId(5)).is_some());
    assert_eq!(
        revision(&app),
        Revision(before.0 .0 + 2),
        "one entity transaction plus one layer deletion"
    );
    assert_eq!(
        undo_depth(&app),
        before.1 + 1,
        "one undo step covers both the entities and the layer row"
    );
    assert!(outcome.changes.is_some());
    assert!(diagnostic_codes(&outcome).contains(&"laydel.applied"));
    assert!(
        session.selection.refs().is_empty(),
        "the deleted entities are dropped from the selection"
    );

    // Undo restores the layer row first and then its entities, all in one
    // revision: no entity is left pointing at a missing layer.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo LAYDEL");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(revision(&app), Revision(before.0 .0 + 3));
    assert_eq!(
        drawing.layer(LayerId(3)).map(|row| row.name.as_str()),
        Some("WALLS")
    );
    assert_eq!(entity_layer(&app, 1), LayerId(3));
    assert_eq!(entity_layer(&app, 2), LayerId(3));
    assert_eq!(entity_layer(&app, 3), LayerId(5));

    // Redo removes the layer rows and the entities again.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo LAYDEL");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(revision(&app), Revision(before.0 .0 + 4));
    assert!(drawing.layer(LayerId(3)).is_none());
    assert!(drawing.entity(EntityId(1)).is_none());
    assert!(drawing.entity(EntityId(2)).is_none());
    assert!(drawing.entity(EntityId(3)).is_some());
}
#[test]
pub(crate) fn laydel_refuses_the_active_layer_and_the_default_layer() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    session.active_layer = LayerId(3);
    select(&mut app, &mut session, &[1]);
    let before = state(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::None,
    )
    .expect_err("the active layer cannot be deleted");
    assert!(refusal(error).starts_with("laydel.current_layer:"));
    assert_untouched(&app, before);

    session.active_layer = LayerId(5);
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(0), 0.0)]);
    session.active_layer = LayerId(5);
    select(&mut app, &mut session, &[1]);
    let before = state(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::None,
    )
    .expect_err("layer 0 cannot be deleted");
    assert!(refusal(error).starts_with("laydel.default_layer:"));
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn laydel_refuses_an_empty_selection_a_payload_and_block_instance_refs() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    let before = state(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::None,
    )
    .expect_err("empty selection is a refusal");
    assert_eq!(
        refusal(error),
        "laydel.selection: LAYDEL needs at least one selected object in model space or a \
         paper-space layout",
        "the diagnostic no longer claims model space only"
    );
    assert_untouched(&app, before);

    select(&mut app, &mut session, &[1]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::LayerVisibilities(vec![(LayerId(0), false)]),
    )
    .expect_err("a payload is refused");
    assert!(refusal(error).starts_with("laydel.payload:"));
    assert_untouched(&app, before);

    // A block-instance member has no directly addressable identity: refused by
    // name, and the refusal says which form it is.
    let block_space =
        "laydel.block_space: entity 1 is a block-instance member, a sub-element or a \
                       block-definition member; LAYDEL needs a top-level object in model space or \
                       a paper-space layout";
    let instance = SelectionRef {
        instance: InstancePath(vec![EntityId(1)]),
        ..ref_of(1)
    };
    session.selection = SelectionSet::from_refs([instance]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::None,
    )
    .expect_err("a block-instance member is refused");
    assert_eq!(refusal(error), block_space);
    assert_untouched(&app, before);

    // A sub-element ref is refused by the same stable reason.
    session.selection = SelectionSet::from_refs([SelectionRef {
        sub_element: Some(SubElementId {
            source_key: "face:0".into(),
            topology_revision: Revision(0),
        }),
        ..ref_of(1)
    }]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::None,
    )
    .expect_err("a sub-element is refused");
    assert_eq!(refusal(error), block_space);
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn laydel_accepts_a_paper_space_selection_and_deletes_every_space() {
    // The case the real-machine run exposed: the user switches to paper space,
    // selects the layout's `border` entity and runs LAYDEL. The selection is a
    // paper-space object, but the command deletes that layer's members in all
    // spaces, so it must be a legal input.
    let (mut app, mut session) = spaces_app(Vec::new());
    select(&mut app, &mut session, &[2]);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(2))
            .map(|entity| entity.space.clone()),
        Some(SpaceId::Paper(LayoutId(1))),
        "the selection is the layout's paper-space member"
    );
    let before = state(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::None,
    )
    .expect("a paper-space selection names the layer");
    assert!(diagnostic_codes(&outcome).contains(&"laydel.applied"));

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing.entity_count(),
        1,
        "the layer's model, paper and block members are all deleted"
    );
    assert!(drawing.entity(EntityId(1)).is_none(), "model member");
    assert!(drawing.entity(EntityId(2)).is_none(), "paper member");
    assert!(drawing.entity(EntityId(5)).is_none(), "block member");
    assert!(
        drawing
            .block(BlockId(0))
            .is_some_and(|block| block.entities.is_empty()),
        "the block definition is kept but its deleted member is pruned"
    );
    assert!(drawing.layer(LayerId(3)).is_none(), "the layer row is gone");
    assert_eq!(
        drawing.entity(EntityId(3)).map(|entity| entity.layer),
        Some(LayerId(5)),
        "another layer's entity is untouched"
    );
    assert_eq!(undo_depth(&app), before.1 + 1, "one undo step");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo LAYDEL");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.entity_count(), 4, "every member is restored");
    assert_eq!(
        drawing.layer(LayerId(3)).map(|row| row.name.as_str()),
        Some("WALLS")
    );
}
#[test]
pub(crate) fn laydel_deletes_a_paper_space_member_with_the_layer() {
    let (mut app, mut session) = spaces_app(Vec::new());
    select(&mut app, &mut session, &[1]);
    let before = state(&app);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(2))
            .map(|entity| entity.space.clone()),
        Some(SpaceId::Paper(LayoutId(1))),
        "the fixture's paper-space member is inside the layout"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::None,
    )
    .expect("a paper-space member no longer blocks the layer delete");

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.entity(EntityId(2)).is_none(),
        "the paper-space member is deleted with its layer"
    );
    assert!(
        drawing.entity(EntityId(1)).is_none(),
        "and the model member"
    );
    assert!(drawing.layer(LayerId(3)).is_none(), "the layer row is gone");
    assert!(
        drawing.layout(LayoutId(1)).is_some(),
        "the layout itself is untouched"
    );
    assert_eq!(undo_depth(&app), before.1 + 1, "one undo step");

    // Undo puts the paper-space member back into its layout.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo LAYDEL");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing
            .entity(EntityId(2))
            .map(|entity| entity.space.clone()),
        Some(SpaceId::Paper(LayoutId(1)))
    );
    assert!(drawing.layer(LayerId(3)).is_some());
}
#[test]
pub(crate) fn laydel_deletes_a_block_definition_member_and_drops_the_layer_row() {
    let (mut app, mut session) = spaces_app(Vec::new());
    select(&mut app, &mut session, &[1]);
    let before = state(&app);

    execute(
        &mut app,
        &mut session,
        CommandId::LayDel,
        CommandPayload::None,
    )
    .expect("a block-definition member no longer blocks the layer delete");

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.entity(EntityId(5)).is_none(),
        "the block-definition member is deleted with its layer"
    );
    assert!(drawing.layer(LayerId(3)).is_none());
    let block = drawing
        .block(BlockId(0))
        .expect("the block definition itself stays");
    assert!(
        block.entities.is_empty(),
        "the deleted member is pruned from the definition, not left dangling: {:?}",
        block.entities
    );
    assert_eq!(undo_depth(&app), before.1 + 1, "one undo step");

    // Undo restores the member row **and** its membership in the definition.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo LAYDEL");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing
            .entity(EntityId(5))
            .map(|entity| entity.space.clone()),
        Some(SpaceId::Block(BlockId(0)))
    );
    assert_eq!(
        drawing
            .block(BlockId(0))
            .map(|block| block.entities.clone()),
        Some(vec![EntityId(5)]),
        "the display state a delete prunes is restored with the row"
    );
    assert!(drawing.layer(LayerId(3)).is_some());
}
