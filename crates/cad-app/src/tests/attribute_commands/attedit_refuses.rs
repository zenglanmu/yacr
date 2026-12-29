
#[test]
pub(crate) fn attedit_refuses_unknown_constant_and_locked_position_without_writing() {
    let constant = AttributeFlags {
        constant: true,
        ..AttributeFlags::default()
    };
    let locked = AttributeFlags {
        locked_position: true,
        ..AttributeFlags::default()
    };
    let (mut app, mut session) = application_with_attributes(
        &[
            ("ROOM", "A", AttributeFlags::default(), 0),
            ("SERIAL", "S", constant, 1),
            ("LOCKED", "L", locked, 2),
        ],
        &[vec![
            attribute_value("ROOM", "A", AttributeFlags::default()),
            attribute_value("SERIAL", "S", constant),
            attribute_value("LOCKED", "L", locked),
        ]],
    );
    let insert = drawing(&app).model_space()[0].id;
    session.selection = SelectionSet::from_refs([ref_of(insert.0)]);
    let before = revision_of(&app);

    let unknown = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(edit_payload(
            "NOPE",
            "X",
            AttributeEditScope::Selection,
        ))),
    )
    .expect_err("unknown tag");
    assert!(
        unknown.to_string().contains("attribute.unknown_tag"),
        "{unknown}"
    );

    let constant_error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(edit_payload(
            "SERIAL",
            "X",
            AttributeEditScope::Selection,
        ))),
    )
    .expect_err("constant");
    assert!(
        constant_error.to_string().contains("attribute.constant"),
        "{constant_error}"
    );

    let mut placement = edit_payload("LOCKED", "X", AttributeEditScope::Selection);
    placement.position = Some(point(9.0, 9.0));
    let locked_error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(placement)),
    )
    .expect_err("locked position");
    assert!(
        locked_error
            .to_string()
            .contains("attribute.locked_position"),
        "{locked_error}"
    );
    assert_eq!(revision_of(&app), before, "every refusal writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn attsync_materializes_missing_values_on_every_reference() {
    let (mut app, mut session) = application_with_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[Vec::new(), Vec::new()],
    );
    let before = revision_of(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttSync),
        CommandPayload::Attribute(AttributeCommand::Sync(AttributeSyncCommand {
            block: "TITLE".into(),
        })),
    )
    .expect("ATTSYNC writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    for insert in drawing(&app).model_space() {
        assert_eq!(
            tags_and_values(drawing(&app), insert.id),
            vec![("ROOM".into(), "A".into())]
        );
    }
}
#[test]
pub(crate) fn attredef_propagates_the_new_definition_to_every_reference() {
    let (mut app, mut session) = application_with_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[vec![attribute_value(
            "ROOM",
            "KEEP",
            AttributeFlags::default(),
        )]],
    );
    let before = revision_of(&app);
    let mut payload = definition_payload("FLOOR", "1");
    payload.order = Some(1);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttRedef),
        CommandPayload::Attribute(AttributeCommand::Definition(payload)),
    )
    .expect("ATTREDEF writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    assert!(outcome.changes.is_some());
    let insert = drawing(&app).model_space()[0].id;
    assert_eq!(
        tags_and_values(drawing(&app), insert),
        vec![("ROOM".into(), "KEEP".into()), ("FLOOR".into(), "1".into())],
        "matching values survive and the new tag is materialized"
    );
}
#[test]
pub(crate) fn battorder_rewrites_every_definition_and_reference_order() {
    let (mut app, mut session) = application_with_attributes(
        &[
            ("A", "1", AttributeFlags::default(), 0),
            ("B", "2", AttributeFlags::default(), 1),
        ],
        &[vec![
            attribute_value("A", "1", AttributeFlags::default()),
            attribute_value("B", "2", AttributeFlags::default()),
        ]],
    );
    let before = revision_of(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::BattOrder),
        CommandPayload::Attribute(AttributeCommand::Order(AttributeOrderCommand {
            block: "TITLE".into(),
            tags: vec!["B".into(), "A".into()],
        })),
    )
    .expect("BATTORDER writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    assert!(
        outcome
            .changes
            .as_ref()
            .unwrap()
            .scope
            .tables
            .contains(&cad_db::TableKind::Blocks),
        "reordering definitions dirties the block table (ADR-0055 D3)"
    );
    let insert = drawing(&app).model_space()[0].id;
    assert_eq!(
        tags_and_values(drawing(&app), insert),
        vec![("B".into(), "2".into()), ("A".into(), "1".into())]
    );
    let mut order: Vec<(u32, String)> = drawing(&app)
        .block_entities(BlockId(1))
        .into_iter()
        .filter_map(|member| match &member.geometry {
            SemanticGeometry::AttributeDefinition(definition) => {
                Some((definition.order, definition.tag.clone()))
            }
            _ => None,
        })
        .collect();
    order.sort();
    assert_eq!(order, vec![(0, "B".into()), (1, "A".into())]);
}
#[test]
pub(crate) fn battorder_refuses_an_incomplete_order_without_writing() {
    let (mut app, mut session) =
        application_with_attributes(&[("A", "1", AttributeFlags::default(), 0)], &[Vec::new()]);
    let before = revision_of(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::BattOrder),
        CommandPayload::Attribute(AttributeCommand::Order(AttributeOrderCommand {
            block: "TITLE".into(),
            tags: vec!["A".into(), "B".into()],
        })),
    )
    .expect_err("order mismatch");
    assert!(
        error.to_string().contains("attribute.order_mismatch"),
        "{error}"
    );
    assert_eq!(revision_of(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn battorder_keeps_constant_attributes_in_place_and_refuses_their_move() {
    let constant = AttributeFlags {
        constant: true,
        ..AttributeFlags::default()
    };
    let (mut app, mut session) = application_with_attributes(
        &[
            ("KEEP", "K", constant, 0),
            ("A", "1", AttributeFlags::default(), 1),
            ("B", "2", AttributeFlags::default(), 2),
        ],
        &[vec![
            attribute_value("KEEP", "K", constant),
            attribute_value("A", "1", AttributeFlags::default()),
            attribute_value("B", "2", AttributeFlags::default()),
        ]],
    );
    let before = revision_of(&app);
    // Moving A above KEEP would shift the constant definition: refused before
    // any row is written.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::BattOrder),
        CommandPayload::Attribute(AttributeCommand::Order(AttributeOrderCommand {
            block: "TITLE".into(),
            tags: vec!["A".into(), "KEEP".into(), "B".into()],
        })),
    )
    .expect_err("a constant attribute cannot be shifted");
    assert!(
        error.to_string().contains("attribute.constant_order"),
        "{error}"
    );
    assert_eq!(revision_of(&app), before, "the refusal writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));

    // Reordering only the non-constant definitions keeps KEEP in slot 0 and is
    // one transaction / one undo step.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::BattOrder),
        CommandPayload::Attribute(AttributeCommand::Order(AttributeOrderCommand {
            block: "TITLE".into(),
            tags: vec!["KEEP".into(), "B".into(), "A".into()],
        })),
    )
    .expect("non-constant definitions may move");
    assert!(outcome.changes.is_some());
    assert_eq!(revision_of(&app), Revision(before.0 + 1), "one revision");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");
    let insert = drawing(&app).model_space()[0].id;
    assert_eq!(
        tags_and_values(drawing(&app), insert),
        vec![
            ("KEEP".into(), "K".into()),
            ("B".into(), "2".into()),
            ("A".into(), "1".into()),
        ]
    );
}
#[test]
pub(crate) fn attdef_writes_lock_annotative_and_text_options() {
    let (mut app, mut session) = application_with_attributes(&[], &[]);
    let before = revision_of(&app);
    let mut payload = definition_payload("TAG", "D");
    payload.flags.locked_position = true;
    payload.flags.annotative = true;
    payload.width_factor = 0.75;
    payload.wrap_width = Some(12.0);
    payload.oblique = 0.25;
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttDef),
        CommandPayload::Attribute(AttributeCommand::Definition(payload)),
    )
    .expect("ATTDEF writes the full definition");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    let definition = drawing(&app)
        .block_entities(BlockId(1))
        .into_iter()
        .find_map(|member| match &member.geometry {
            SemanticGeometry::AttributeDefinition(definition) => Some(definition.as_ref().clone()),
            _ => None,
        })
        .expect("the block owns the new ATTDEF");
    assert!(definition.flags.locked_position);
    assert!(definition.flags.annotative);
    assert!(!definition.flags.constant);
    assert!(!definition.flags.invisible);
    assert!(!definition.flags.verify);
    assert!(!definition.flags.preset);
    assert!((definition.text.width_factor - 0.75).abs() < 1e-12);
    assert_eq!(definition.text.wrap_width, Some(12.0));
    assert!((definition.text.oblique - 0.25).abs() < 1e-12);
}

#[test]
pub(crate) fn attdef_writes_backwards_and_upside_down_generation_flags() {
    let (mut app, mut session) = application_with_attributes(&[], &[]);
    let before = revision_of(&app);
    let mut payload = definition_payload("TAG", "D");
    payload.backwards = true;
    payload.upside_down = true;
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttDef),
        CommandPayload::Attribute(AttributeCommand::Definition(payload)),
    )
    .expect("ATTDEF writes the generation flags");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    let definition = drawing(&app)
        .block_entities(BlockId(1))
        .into_iter()
        .find_map(|member| match &member.geometry {
            SemanticGeometry::AttributeDefinition(definition) => Some(definition.as_ref().clone()),
            _ => None,
        })
        .expect("the block owns the new ATTDEF");
    assert!(definition.text.backwards);
    assert!(definition.text.upside_down);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app)
        .block_entities(BlockId(1))
        .into_iter()
        .all(|member| !matches!(member.geometry, SemanticGeometry::AttributeDefinition(_))));
}
#[test]
pub(crate) fn burst_converts_values_including_constants_to_text_and_deletes_the_source() {
    let constant = AttributeFlags {
        constant: true,
        ..AttributeFlags::default()
    };
    let (mut app, mut session) = application_with_attributes(
        &[
            ("ROOM", "A", AttributeFlags::default(), 0),
            ("SERIAL", "42", constant, 1),
        ],
        &[vec![
            attribute_value("ROOM", "A-101", AttributeFlags::default()),
            attribute_value("SERIAL", "42", constant),
        ]],
    );
    let source = drawing(&app).model_space()[0].id;
    session.selection = SelectionSet::from_refs([ref_of(source.0)]);
    let before = revision_of(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Burst),
        CommandPayload::None,
    )
    .expect("BURST writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    assert!(drawing(&app).entity(source).is_none(), "source deleted");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "burst.exploded"));
    let texts: Vec<String> = drawing(&app)
        .model_space()
        .into_iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.contains(&"A-101".to_string()), "{texts:?}");
    assert!(
        texts.contains(&"42".to_string()),
        "constant value converted: {texts:?}"
    );
}
#[test]
pub(crate) fn attdef_bare_is_the_read_only_definition_report() {
    let (mut app, mut session) =
        application_with_attributes(&[("ROOM", "A", AttributeFlags::default(), 0)], &[]);
    let before = revision_of(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttDef),
        CommandPayload::None,
    )
    .expect("the report is admitted");
    assert!(outcome.changes.is_none());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "attdef.entry"
                && diagnostic.message.contains("ROOM"))
    );
    assert_eq!(revision_of(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

fn insert_attributes(drawing: &DrawingDatabase, id: EntityId) -> Vec<AttributeValue> {
    let SemanticGeometry::Insert { attributes, .. } = &drawing.entity(id).unwrap().geometry else {
        panic!("not an insert");
    };
    attributes.clone()
}
