
#[test]
pub(crate) fn makeunique_derived_name_is_insertable() {
    let (mut app, mut session) = finish(builder());
    select(&mut session, 1);
    make_unique(&mut app, &mut session).expect("make unique");
    let new_block = drawing(&app).block_by_name("Widget unique").unwrap().id;

    let inserted = execute(
        &mut app,
        &mut session,
        CommandId::InsertBlock,
        CommandPayload::InsertBlock {
            insertion: point(40.0, 1.0),
            name: "Widget unique".into(),
            scale: [1.0, 1.0, 1.0],
            rotation_deg: 0.0,
        },
    )
    .expect("INSERT of the derived name works");
    let inserted_id = inserted.objects[0].0;
    assert_eq!(block_of(&entity(&app, inserted_id)), new_block);
}

#[test]
pub(crate) fn makeunique_names_are_unique_case_insensitively_and_numbered() {
    let (mut app, mut session) = finish(builder_with_name_collision());
    select(&mut session, 1);
    make_unique(&mut app, &mut session).expect("first make unique");

    // "widget UNIQUE" already exists, so the case-insensitive scan skips
    // "Widget unique" and takes suffix 2.
    let names: Vec<String> = drawing(&app)
        .block_metadata_entries()
        .map(|(_, metadata)| metadata.name.clone())
        .collect();
    assert!(
        names.iter().any(|name| name == "Widget unique 2"),
        "{names:?}"
    );
    assert!(
        !names.iter().any(|name| name == "Widget unique"),
        "the case-insensitive collision must skip the bare suffix: {names:?}"
    );
}

#[test]
pub(crate) fn makeunique_refuses_selection_and_addressability_before_writing() {
    let (mut app, mut session) = finish(builder());

    session.selection = SelectionSet::new();
    assert_refused(&mut app, &mut session, "makeunique.selection");

    session.selection = SelectionSet::from_refs([ref_of(1), ref_of(2)]);
    assert_refused(&mut app, &mut session, "makeunique.selection");

    select(&mut session, 3);
    assert_refused(&mut app, &mut session, "makeunique.not_insert");

    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath(vec![EntityId(99)]),
        sub_element: None,
    }]);
    assert_refused(&mut app, &mut session, "makeunique.not_addressable");

    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "mesh:edge:00".into(),
            topology_revision: Revision(0),
        }),
    }]);
    assert_refused(&mut app, &mut session, "makeunique.not_addressable");
}

#[test]
pub(crate) fn makeunique_refuses_space_and_definition_gaps_before_writing() {
    let (mut app, mut session) = finish(builder());

    select(&mut session, 4);
    assert_refused(&mut app, &mut session, "makeunique.space");

    select(&mut session, 6);
    assert_refused(&mut app, &mut session, "makeunique.block_missing");

    select(&mut session, 7);
    assert_refused(&mut app, &mut session, "makeunique.unnamed_block");

    select(&mut session, 8);
    assert_refused(&mut app, &mut session, "makeunique.dynamic_visibility");
}

#[test]
pub(crate) fn makeunique_is_work_only() {
    assert!(CommandId::MakeUnique.requires_work_mode());
    let viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    assert!(
        viewer.authorize(CommandId::MakeUnique).is_err(),
        "Viewer mode must refuse MAKEUNIQUE"
    );
}
