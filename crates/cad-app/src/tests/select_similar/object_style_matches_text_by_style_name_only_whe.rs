#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn object_style_matches_text_by_style_name_only_when_enabled() {
    let (mut app, mut session) = similar_app();
    select(&mut app, &mut session, 12);

    // Default: type + layer, so both TEXTs match even though their styles differ.
    execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        CommandPayload::None,
    )
    .expect("default SELECTSIMILAR runs");
    assert_eq!(selected_ids(&session), vec![12, 13]);

    // Opt in to Object style: only the same text style matches.
    let (mut app, mut session) = similar_app();
    select(&mut app, &mut session, 12);
    let settings = SelectSimilarSettings {
        object_style: true,
        ..SelectSimilarSettings::default()
    };
    execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        settings_payload(settings),
    )
    .expect("object-style SELECTSIMILAR runs");
    assert_eq!(selected_ids(&session), vec![12]);
}
#[test]
pub(crate) fn type_only_matches_every_line_including_other_layers() {
    let (mut app, mut session) = similar_app();
    select(&mut app, &mut session, 1);
    let settings = SelectSimilarSettings {
        layer: false,
        color: false,
        linetype: false,
        lineweight: false,
        linetype_scale: false,
        plot_style: false,
        name: false,
        object_style: false,
    };
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        settings_payload(settings),
    )
    .expect("type-only similarity runs");

    assert_eq!(selected_ids(&session), vec![1, 2, 3, 4, 5, 7, 8, 14]);
    assert!(
        !session.selection.contains(&model_ref(EntityId(6))),
        "a CIRCLE is still a different type"
    );
    assert_eq!(
        outcome.diagnostics[1].message,
        "SELECTSIMILAR: matching on type"
    );
}
#[test]
pub(crate) fn paper_space_seeds_match_only_paper_space_objects() {
    let (mut app, mut session) = similar_app();
    session.active_space = SpaceId::Paper(LayoutId(1));
    select(&mut app, &mut session, 9);

    execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        CommandPayload::None,
    )
    .expect("paper-space SELECTSIMILAR runs");

    assert_eq!(selected_ids(&session), vec![9, 10]);
    assert!(
        !session.selection.contains(&model_ref(EntityId(2))),
        "a model-space entity is not in the paper-space catalogue"
    );
}
#[test]
pub(crate) fn a_seed_from_another_space_is_refused_by_name() {
    let (mut app, mut session) = similar_app();
    session.active_space = SpaceId::Paper(LayoutId(1));
    select(&mut app, &mut session, 1);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        CommandPayload::None,
    )
    .expect_err("model-space seed while paper is active");
    match error {
        CadError::Unsupported(message) => assert!(
            message.starts_with("selectsimilar.space"),
            "stable refusal prefix, got {message:?}"
        ),
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
#[test]
pub(crate) fn empty_selection_is_refused_by_name() {
    let (mut app, mut session, _, _) = two_lines_and_a_circle();
    let before = session.selection.clone();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        CommandPayload::None,
    )
    .expect_err("an empty selection cannot produce a similarity match");
    match error {
        CadError::InvalidInput(message) => assert!(
            message.starts_with("selectsimilar.selection_required"),
            "stable refusal prefix, got {message:?}"
        ),
        other => panic!("expected InvalidInput, got {other:?}"),
    }
    assert_eq!(session.selection, before);
    assert!(matches!(session.tool, ToolState::Idle));
}
#[test]
pub(crate) fn a_foreign_payload_is_refused() {
    let (mut app, mut session, lines, _) = two_lines_and_a_circle();
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![model_ref(lines[0])]),
    )
    .expect("SELECT accepts one line");
    let before = session.selection.clone();
    for payload in [
        CommandPayload::Selection(Vec::new()),
        CommandPayload::SelectionTool(Box::new(SelectionToolPayload::MatchProp(
            MatchPropSettings::default(),
        ))),
    ] {
        let error = execute(&mut app, &mut session, CommandId::SelectSimilar, payload)
            .expect_err("only SELECTSIMILAR's own settings are accepted");
        assert!(matches!(error, CadError::InvalidInput(_)));
        assert_eq!(session.selection, before);
    }
}
#[test]
pub(crate) fn a_selected_ref_outside_the_catalogue_is_stale() {
    let (mut app, mut session, _, _) = two_lines_and_a_circle();
    let stale = EntityId(9_999);
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![model_ref(stale)]),
    )
    .expect("SELECT stores the ref");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        CommandPayload::None,
    )
    .expect_err("a ref with no entity cannot be matched");
    assert!(matches!(error, CadError::StaleResult));
}

// ---------------------------------------------------------------------------
// `Name`: members expanded from block references.
// ---------------------------------------------------------------------------
pub(crate) fn block_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (block, name, member) in [(1u128, "A", 100u128), (2u128, "B", 200u128)] {
        b.insert_block(BlockDefinition {
            id: BlockId(block),
            entities: vec![EntityId(member)],
            dynamic_visibility: None,
        })
        .unwrap();
        b.set_block_metadata(BlockId(block), name, point(0.0, 0.0))
            .unwrap();
        b.insert_entity(line_entity(
            member,
            LayerId(0),
            SpaceId::Block(BlockId(block)),
            0.0,
        ))
        .unwrap();
    }
    for (id, block, x) in [(10u128, 1u128, 0.0), (20u128, 2u128, 10.0)] {
        b.insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(id),
                type_key: "AcDbBlockReference".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(id),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Insert {
                block: BlockId(block),
                transform: Transform3::translation(point(x, 0.0)),
                attributes: Vec::new(),
            },
            draw_order: id as i64,
        })
        .unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
pub(crate) fn member_ref(entity: u128, insert: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath(vec![EntityId(insert)]),
        sub_element: None,
    }
}
#[test]
pub(crate) fn name_matches_only_members_of_the_same_root_block_reference() {
    // Name disabled (type + layer only): both members are similar.
    let (mut app, mut session) = block_app();
    session.selection.insert(member_ref(100, 10));
    let settings = SelectSimilarSettings {
        name: false,
        ..SelectSimilarSettings::default()
    };
    execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        settings_payload(settings),
    )
    .expect("the type + layer similarity runs");
    assert_eq!(selected_ids(&session), vec![100, 200]);

    // Name enabled (the AutoCAD default): only the member of the same block
    // reference matches.
    let (mut app, mut session) = block_app();
    session.selection.insert(member_ref(100, 10));
    execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        CommandPayload::None,
    )
    .expect("the default similarity runs");
    assert_eq!(
        selected_ids(&session),
        vec![100],
        "default Name narrows the match: member 100 belongs to block reference 10 (block A), 200 to reference 20 (block B)"
    );
}
/// Three one-member blocks placed by references on different layers: block A
/// and C references sit on `RED`, block B's on layer `0`, and every member is
/// itself stored on layer `0`. The effective layer of members 100 and 300 is
/// therefore `RED`, while member 200 stays on layer `0`.
pub(crate) fn effective_layer_block_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "RED")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    for (block, name, member) in [
        (1u128, "A", 100u128),
        (2u128, "B", 200u128),
        (3u128, "C", 300u128),
    ] {
        b.insert_block(BlockDefinition {
            id: BlockId(block),
            entities: vec![EntityId(member)],
            dynamic_visibility: None,
        })
        .unwrap();
        b.set_block_metadata(BlockId(block), name, point(0.0, 0.0))
            .unwrap();
        b.insert_entity(line_entity(
            member,
            LayerId(0),
            SpaceId::Block(BlockId(block)),
            0.0,
        ))
        .unwrap();
    }
    for (id, block, layer, x) in [
        (10u128, 1u128, LayerId(1), 0.0),
        (20u128, 2u128, LayerId(0), 10.0),
        (30u128, 3u128, LayerId(1), 20.0),
    ] {
        b.insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(id),
                type_key: "AcDbBlockReference".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(id),
            layer,
            space: SpaceId::Model,
            geometry: SemanticGeometry::Insert {
                block: BlockId(block),
                transform: Transform3::translation(point(x, 0.0)),
                attributes: Vec::new(),
            },
            draw_order: id as i64,
        })
        .unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
#[test]
pub(crate) fn a_layer_zero_block_member_uses_the_insert_effective_layer() {
    // Seed member 100; its INSERT is on `RED`, so the layer dimension sees
    // `RED` and matches member 300 (INSERT also on `RED`) but not member 200
    // (INSERT on layer 0). The raw member layer is 0 for all three, so a
    // stored-layer comparison would wrongly include member 200.
    let (mut app, mut session) = effective_layer_block_app();
    session.selection.insert(member_ref(100, 10));
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let settings = SelectSimilarSettings {
        name: false,
        ..SelectSimilarSettings::default()
    };
    execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        settings_payload(settings),
    )
    .expect("effective-layer similarity runs");

    assert_eq!(selected_ids(&session), vec![100, 300]);
    assert_eq!(revision(&app), before_revision, "read-only");
    assert_eq!(undo_depth(&app), before_undo, "read-only");
}
