#![allow(unused_imports, unused_macros)]
use super::*;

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

#[test]
pub(crate) fn eattedit_writes_text_options_and_properties_in_one_transaction() {
    let (mut app, mut session) = application_with_rich_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[vec![attribute_value(
            "ROOM",
            "A",
            AttributeFlags::default(),
        )]],
    );
    let insert = drawing(&app).model_space()[0].id;
    session.selection = SelectionSet::from_refs([ref_of(insert.0)]);
    let before = revision_of(&app);
    let mut payload = edit_payload("ROOM", "A", AttributeEditScope::Selection);
    payload.height = Some(3.5);
    payload.rotation = Some(45.0_f64.to_radians());
    payload.width_factor = Some(0.8);
    payload.oblique = Some(15.0_f64.to_radians());
    payload.backwards = Some(true);
    payload.upside_down = Some(true);
    payload.wrap_width = Some(10.0);
    payload.style = Some("Header".into());
    payload.h_align = Some(TextAlignH::Center);
    payload.v_align = Some(TextAlignV::Middle);
    payload.annotative = Some(true);
    payload.layer = Some("DETAIL".into());
    payload.color = Some("#ff0000".into());
    payload.linetype = Some("ByBlock".into());
    payload.lineweight = Some("0.35".into());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(payload)),
    )
    .expect("the text/property edit writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    assert!(outcome.changes.is_some());
    assert!(app.can_undo(&DocumentId(1)));
    let values = insert_attributes(drawing(&app), insert);
    assert_eq!(values.len(), 1);
    let value = &values[0];
    assert_eq!(value.value, "A", "the assignment is kept");
    assert_eq!(value.text.height, 3.5);
    assert!((value.text.rotation - 45.0_f64.to_radians()).abs() < 1e-12);
    assert_eq!(value.text.style, StyleId(1));
    assert_eq!(value.text.font.as_deref(), Some("header.shx"));
    assert_eq!(value.text.width_factor, 0.8);
    assert!((value.text.oblique - 15.0_f64.to_radians()).abs() < 1e-12);
    assert!(value.text.backwards);
    assert!(value.text.upside_down);
    assert_eq!(value.text.h_align, TextAlignH::Center);
    assert_eq!(value.text.v_align, TextAlignV::Middle);
    assert_eq!(value.text.wrap_width, Some(10.0));
    assert!(
        value.flags.annotative,
        "the value-level annotative edit is kept"
    );
    assert_eq!(value.layer, LayerId(1));
    assert_eq!(
        value.appearance.color,
        cad_domain::EntityColor::Explicit([255, 0, 0])
    );
    assert_eq!(
        value.appearance.linetype,
        cad_domain::EntityLineType::ByBlock
    );
    assert_eq!(
        value.appearance.lineweight,
        cad_domain::EntityLineWeight::Explicit(0.35)
    );
    // The generation flags can be cleared individually in a later edit; the
    // value-level row reflects the host projection.
    let row = crate::block_attribute_status::selected_insert_attributes(
        drawing(&app),
        DocumentId(1),
        session.selection.refs(),
    )
    .expect("selected insert projection");
    assert!(row.attributes[0].text.backwards);
    assert!(row.attributes[0].text.upside_down);
    let mut clear_backwards = edit_payload("ROOM", "A", AttributeEditScope::Selection);
    clear_backwards.backwards = Some(false);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(clear_backwards)),
    )
    .expect("clearing Backwards writes");
    let value = &insert_attributes(drawing(&app), insert)[0];
    assert!(!value.text.backwards);
    assert!(value.text.upside_down, "the untouched flag stays set");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the flag clear");
    let value = &insert_attributes(drawing(&app), insert)[0];
    assert!(value.text.backwards && value.text.upside_down);
    // A clear (`WRAP 0`) removes the boundary.
    let mut clear = edit_payload("ROOM", "A", AttributeEditScope::Selection);
    clear.wrap_width = Some(0.0);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(clear)),
    )
    .expect("WRAP 0 clears the boundary");
    assert_eq!(
        insert_attributes(drawing(&app), insert)[0].text.wrap_width,
        None
    );
}

#[test]
pub(crate) fn eattedit_locked_position_locks_only_the_position_override() {
    let locked = AttributeFlags {
        locked_position: true,
        ..AttributeFlags::default()
    };
    let (mut app, mut session) = application_with_rich_attributes(
        &[("LOCKED", "L", locked, 0)],
        &[vec![attribute_value("LOCKED", "L", locked)]],
    );
    let insert = drawing(&app).model_space()[0].id;
    session.selection = SelectionSet::from_refs([ref_of(insert.0)]);
    let mut payload = edit_payload("LOCKED", "X", AttributeEditScope::Selection);
    payload.height = Some(3.0);
    payload.h_align = Some(TextAlignH::Center);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(payload)),
    )
    .expect("value and non-position text options stay editable");
    let value = &insert_attributes(drawing(&app), insert)[0];
    assert_eq!(value.value, "X");
    assert_eq!(value.text.height, 3.0);
    assert_eq!(value.text.h_align, TextAlignH::Center);

    let before = revision_of(&app);
    let mut placement = edit_payload("LOCKED", "X", AttributeEditScope::Selection);
    placement.position = Some(point(9.0, 9.0));
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(placement)),
    )
    .expect_err("the position stays locked");
    assert!(
        error.to_string().contains("attribute.locked_position"),
        "{error}"
    );
    assert_eq!(revision_of(&app), before);
}

#[test]
pub(crate) fn eattedit_refuses_unknown_style_and_locked_layers_without_writing() {
    let mut on_locked = attribute_value("ROOM", "A", AttributeFlags::default());
    on_locked.layer = LayerId(2);
    let (mut app, mut session) = application_with_rich_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[vec![on_locked]],
    );
    let insert = drawing(&app).model_space()[0].id;
    session.selection = SelectionSet::from_refs([ref_of(insert.0)]);
    let before = revision_of(&app);

    // Editing a value stored on a locked layer is refused.
    let mut height = edit_payload("ROOM", "A", AttributeEditScope::Selection);
    height.height = Some(4.0);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(height)),
    )
    .expect_err("locked value layer");
    assert!(
        error.to_string().contains("attribute.layer_locked"),
        "{error}"
    );
    assert_eq!(revision_of(&app), before);

    // Reset the fixture to an unlocked value and check the other refusals.
    let (mut app, mut session) = application_with_rich_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[vec![attribute_value(
            "ROOM",
            "A",
            AttributeFlags::default(),
        )]],
    );
    let insert = drawing(&app).model_space()[0].id;
    session.selection = SelectionSet::from_refs([ref_of(insert.0)]);
    let before = revision_of(&app);

    let mut unknown = edit_payload("ROOM", "A", AttributeEditScope::Selection);
    unknown.style = Some("Missing".into());
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(unknown)),
    )
    .expect_err("unknown style");
    assert!(
        error.to_string().contains("attribute.unknown_style"),
        "{error}"
    );

    let mut locked_layer = edit_payload("ROOM", "A", AttributeEditScope::Selection);
    locked_layer.layer = Some("LOCKED".into());
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(locked_layer)),
    )
    .expect_err("locked target layer");
    assert!(
        error.to_string().contains("attribute.layer_locked"),
        "{error}"
    );
    assert_eq!(revision_of(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn attsync_resets_eattedit_overrides_and_keeps_values() {
    let mut value = attribute_value("ROOM", "A-101", AttributeFlags::default());
    value.flags.annotative = true;
    value.layer = LayerId(1);
    value.appearance.color = cad_domain::EntityColor::Explicit([10, 20, 30]);
    value.appearance.lineweight = cad_domain::EntityLineWeight::Explicit(0.7);
    value.text.height = 9.0;
    value.text.rotation = 1.0;
    value.text.style = StyleId(1);
    value.text.font = Some("header.shx".into());
    value.text.width_factor = 0.5;
    value.text.h_align = TextAlignH::Right;
    value.text.v_align = TextAlignV::Top;
    value.text.wrap_width = Some(7.0);
    value.text.oblique = 0.5;
    value.text.backwards = true;
    value.text.upside_down = true;
    let (mut app, mut session) = application_with_rich_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[vec![value]],
    );
    let insert = drawing(&app).model_space()[0].id;
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttSync),
        CommandPayload::Attribute(AttributeCommand::Sync(AttributeSyncCommand {
            block: "TITLE".into(),
        })),
    )
    .expect("ATTSYNC writes");
    let definition_text = drawing(&app)
        .block_entities(BlockId(1))
        .into_iter()
        .find_map(|member| match &member.geometry {
            SemanticGeometry::AttributeDefinition(definition) => Some(definition.text.clone()),
            _ => None,
        })
        .expect("definition text");
    let value = &insert_attributes(drawing(&app), insert)[0];
    assert_eq!(value.value, "A-101", "the stored value survives");
    assert_eq!(value.text, definition_text, "text overrides are reset");
    assert_eq!(value.layer, LayerId(0), "layer override is reset");
    assert_eq!(
        value.appearance,
        cad_domain::AttributeAppearance::default(),
        "appearance overrides are reset"
    );
    assert_eq!(
        value.flags,
        AttributeFlags::default(),
        "flag overrides are reset"
    );
}

#[test]
pub(crate) fn attdef_writes_style_and_justification_and_refuses_unknown_style() {
    let (mut app, mut session) = application_with_rich_attributes(&[], &[]);
    let before = revision_of(&app);
    let mut payload = definition_payload("TAG", "D");
    payload.style = Some("Header".into());
    payload.h_align = TextAlignH::Center;
    payload.v_align = TextAlignV::Top;
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttDef),
        CommandPayload::Attribute(AttributeCommand::Definition(payload)),
    )
    .expect("ATTDEF writes STYLE/JUSTIFY");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    let definition = drawing(&app)
        .block_entities(BlockId(1))
        .into_iter()
        .find_map(|member| match &member.geometry {
            SemanticGeometry::AttributeDefinition(definition) => Some(definition.as_ref().clone()),
            _ => None,
        })
        .expect("definition");
    assert_eq!(definition.text.style, StyleId(1));
    assert_eq!(definition.text.font.as_deref(), Some("header.shx"));
    assert_eq!(definition.text.h_align, TextAlignH::Center);
    assert_eq!(definition.text.v_align, TextAlignV::Top);

    let mut unknown = definition_payload("BAD", "X");
    unknown.style = Some("Missing".into());
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttDef),
        CommandPayload::Attribute(AttributeCommand::Definition(unknown)),
    )
    .expect_err("unknown style");
    assert!(
        error.to_string().contains("attribute.unknown_style"),
        "{error}"
    );
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
}

#[test]
pub(crate) fn block_attribute_status_projects_the_text_and_property_rows() {
    let (mut app, mut session) = application_with_rich_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[vec![attribute_value(
            "ROOM",
            "A",
            AttributeFlags::default(),
        )]],
    );
    let insert = drawing(&app).model_space()[0].id;
    session.selection = SelectionSet::from_refs([ref_of(insert.0)]);
    let mut payload = edit_payload("ROOM", "A", AttributeEditScope::Selection);
    payload.height = Some(4.0);
    payload.rotation = Some(30.0_f64.to_radians());
    payload.style = Some("Header".into());
    payload.h_align = Some(TextAlignH::Right);
    payload.v_align = Some(TextAlignV::Bottom);
    payload.wrap_width = Some(12.0);
    payload.oblique = Some(5.0_f64.to_radians());
    payload.backwards = Some(true);
    payload.upside_down = Some(true);
    payload.layer = Some("DETAIL".into());
    payload.color = Some("#102030".into());
    payload.linetype = Some("ByLayer".into());
    payload.lineweight = Some("0.25".into());
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(payload)),
    )
    .expect("write");
    let drawing = drawing(&app);
    let selected = crate::block_attribute_status::selected_insert_attributes(
        drawing,
        DocumentId(1),
        session.selection.refs(),
    )
    .expect("selected insert projection");
    let row = &selected.attributes[0];
    assert_eq!(row.text.height, 4.0);
    assert!((row.text.rotation - 30.0).abs() < 1e-9);
    assert_eq!(row.text.style.as_deref(), Some("Header"));
    assert_eq!(row.text.h_align, TextAlignH::Right);
    assert_eq!(row.text.v_align, TextAlignV::Bottom);
    assert_eq!(row.text.wrap_width, Some(12.0));
    assert!((row.text.oblique - 5.0).abs() < 1e-9);
    assert!(row.text.backwards);
    assert!(row.text.upside_down);
    assert_eq!(row.properties.layer.as_deref(), Some("DETAIL"));
    assert_eq!(row.properties.color, "#102030");
    assert_eq!(row.properties.linetype, "ByLayer");
    assert_eq!(row.properties.lineweight, "0.25");
}

#[test]
pub(crate) fn eattedit_is_refused_in_viewer_mode() {
    let (mut app, mut session) = application_with_rich_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[vec![attribute_value(
            "ROOM",
            "A",
            AttributeFlags::default(),
        )]],
    );
    let insert = drawing(&app).model_space()[0].id;
    session.selection = SelectionSet::from_refs([ref_of(insert.0)]);
    session.switch_mode(AppMode::Viewer).expect("viewer");
    let before = revision_of(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::EAttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(edit_payload(
            "ROOM",
            "B",
            AttributeEditScope::Selection,
        ))),
    )
    .expect_err("viewer refuses the write");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision_of(&app), before);
}
