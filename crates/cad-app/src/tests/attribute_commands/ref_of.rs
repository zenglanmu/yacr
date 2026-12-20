#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}
pub(crate) fn revision_of(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn drawing(app: &Application) -> &DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
}
pub(crate) fn attribute_text(x: f64, y: f64, height: f64) -> AttributeText {
    AttributeText {
        position: point(x, y),
        height,
        rotation: 0.0,
        style: StyleId(0),
        width_factor: 1.0,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        line_spacing: TextLineSpacing::default(),
        font: None,
        oblique: 0.0,
        backwards: false,
        upside_down: false,
    }
}
pub(crate) fn definition_geometry(
    tag: &str,
    default_value: &str,
    flags: AttributeFlags,
    order: u32,
) -> SemanticGeometry {
    SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
        tag: tag.into(),
        prompt: format!("{tag}?"),
        default_value: default_value.into(),
        flags,
        order,
        text: attribute_text(1.0, 2.0, 2.5),
        source_handle: None,
    }))
}
pub(crate) fn attribute_value(tag: &str, value: &str, flags: AttributeFlags) -> AttributeValue {
    AttributeValue {
        tag: tag.into(),
        value: value.into(),
        flags,
        text: attribute_text(1.0, 2.0, 2.5),
        layer: LayerId(0),
        appearance: Default::default(),
        source_handle: None,
    }
}
pub(crate) fn entity(
    id: u128,
    space: SpaceId,
    layer: LayerId,
    geometry: SemanticGeometry,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: match &geometry {
                SemanticGeometry::AttributeDefinition(_) => "AcDbAttributeDefinition",
                SemanticGeometry::Insert { .. } => "AcDbBlockReference",
                _ => "AcDbLine",
            }
            .into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry,
        draw_order: 0,
    }
}
pub(crate) fn insert_geometry(block: BlockId, values: Vec<AttributeValue>) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block,
        transform: Transform3::identity(),
        attributes: values,
    }
}
/// A drawing with one block `TITLE`, the given definitions, and one INSERT per
/// entry in `inserts` (the attribute value list of each reference).
pub(crate) fn application_with_attributes(
    definitions: &[(&str, &str, AttributeFlags, u32)],
    inserts: &[Vec<AttributeValue>],
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let block = BlockId(1);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    let mut members = Vec::new();
    let mut next = 10u128;
    let line = entity(
        next,
        SpaceId::Block(block),
        LayerId(0),
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
    );
    builder.insert_entity(line).unwrap();
    members.push(EntityId(next));
    next += 1;
    for (tag, default_value, flags, order) in definitions {
        let member = entity(
            next,
            SpaceId::Block(block),
            LayerId(0),
            definition_geometry(tag, default_value, *flags, *order),
        );
        builder.insert_entity(member).unwrap();
        members.push(EntityId(next));
        next += 1;
    }
    builder
        .insert_block(BlockDefinition {
            id: block,
            entities: members,
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(block, "TITLE", point(0.0, 0.0))
        .unwrap();
    for values in inserts {
        let insert = entity(
            next,
            SpaceId::Model,
            LayerId(0),
            insert_geometry(block, values.clone()),
        );
        builder.insert_entity(insert).unwrap();
        next += 1;
    }
    let drawing = builder.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}

/// A richer fixture for the Text Options/Properties contracts: the standard
/// layer/style rows plus an unlocked `DETAIL` layer, a locked `LOCKED` layer and
/// a `Header` text style with a font key.
pub(crate) fn application_with_rich_attributes(
    definitions: &[(&str, &str, AttributeFlags, u32)],
    inserts: &[Vec<AttributeValue>],
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let block = BlockId(1);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "DETAIL".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(2),
            name: "LOCKED".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(
            LayerId(2),
            LayerAttributes {
                locked: true,
                ..LayerAttributes::default()
            },
        )
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(1),
            name: "Header".into(),
            resource_keys: vec!["header.shx".into()],
        })
        .unwrap();
    let mut members = Vec::new();
    let mut next = 10u128;
    let line = entity(
        next,
        SpaceId::Block(block),
        LayerId(0),
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
    );
    builder.insert_entity(line).unwrap();
    members.push(EntityId(next));
    next += 1;
    for (tag, default_value, flags, order) in definitions {
        let member = entity(
            next,
            SpaceId::Block(block),
            LayerId(0),
            definition_geometry(tag, default_value, *flags, *order),
        );
        builder.insert_entity(member).unwrap();
        members.push(EntityId(next));
        next += 1;
    }
    builder
        .insert_block(BlockDefinition {
            id: block,
            entities: members,
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(block, "TITLE", point(0.0, 0.0))
        .unwrap();
    for values in inserts {
        let insert = entity(
            next,
            SpaceId::Model,
            LayerId(0),
            insert_geometry(block, values.clone()),
        );
        builder.insert_entity(insert).unwrap();
        next += 1;
    }
    let drawing = builder.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}
pub(crate) fn definition_payload(tag: &str, default_value: &str) -> AttributeDefinitionCommand {
    AttributeDefinitionCommand {
        block: "TITLE".into(),
        tag: tag.into(),
        prompt: format!("{tag}?"),
        default_value: default_value.into(),
        flags: AttributeFlags::default(),
        order: None,
        position: point(3.0, 4.0),
        height: 2.5,
        rotation: 0.0,
        width_factor: 1.0,
        wrap_width: None,
        oblique: 0.0,
        backwards: false,
        upside_down: false,
        style: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
    }
}
pub(crate) fn edit_payload(
    tag: &str,
    value: &str,
    scope: AttributeEditScope,
) -> AttributeEditCommand {
    AttributeEditCommand {
        block: "TITLE".into(),
        assignments: vec![AttributeAssignment {
            tag: tag.into(),
            value: value.into(),
        }],
        scope,
        ..AttributeEditCommand::default()
    }
}
pub(crate) fn tags_and_values(drawing: &DrawingDatabase, id: EntityId) -> Vec<(String, String)> {
    let SemanticGeometry::Insert { attributes, .. } = &drawing.entity(id).unwrap().geometry else {
        panic!("not an insert");
    };
    attributes
        .iter()
        .map(|value| (value.tag.clone(), value.value.clone()))
        .collect()
}
#[test]
pub(crate) fn attdef_adds_one_member_in_one_transaction_and_carries_the_next_insert() {
    let (mut app, mut session) = application_with_attributes(&[], &[Vec::new()]);
    let before = revision_of(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttDef),
        CommandPayload::Attribute(AttributeCommand::Definition(definition_payload(
            "ROOM", "A-101",
        ))),
    )
    .expect("ATTDEF writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1), "one revision");
    assert!(outcome.changes.is_some());
    assert!(
        outcome
            .changes
            .as_ref()
            .unwrap()
            .scope
            .tables
            .contains(&cad_db::TableKind::Blocks),
        "a definition edit dirties the block table (ADR-0055 D3)"
    );
    assert!(app.can_undo(&DocumentId(1)), "one undo step");
    let block = drawing(&app).block(BlockId(1)).unwrap();
    assert_eq!(block.entities.len(), 2, "the definition becomes a member");
    let definitions = drawing(&app)
        .block_entities(BlockId(1))
        .into_iter()
        .filter(|member| matches!(member.geometry, SemanticGeometry::AttributeDefinition(_)))
        .count();
    assert_eq!(definitions, 1);
    // The already-open reference is not rewritten by ATTDEF; that is ATTSYNC's
    // job, and the next insertion receives the default value.
    let reference = drawing(&app).model_space()[0].id;
    assert!(tags_and_values(drawing(&app), reference).is_empty());
    let defaults = drawing(&app).default_attribute_values(BlockId(1));
    assert_eq!(defaults[0].tag, "ROOM");
    assert_eq!(defaults[0].value, "A-101");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(drawing(&app).block(BlockId(1)).unwrap().entities.len(), 1);
    assert!(drawing(&app)
        .block_entities(BlockId(1))
        .iter()
        .all(|member| { !matches!(member.geometry, SemanticGeometry::AttributeDefinition(_)) }));
}
#[test]
pub(crate) fn attdef_duplicate_tag_is_refused_without_a_write() {
    let (mut app, mut session) =
        application_with_attributes(&[("ROOM", "A", AttributeFlags::default(), 0)], &[]);
    let before = revision_of(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttDef),
        CommandPayload::Attribute(AttributeCommand::Definition(definition_payload(
            "room", "B",
        ))),
    )
    .expect_err("duplicate tag");
    assert!(
        error.to_string().contains("attribute.duplicate_tag"),
        "{error}"
    );
    assert_eq!(revision_of(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn attedit_selection_edits_only_the_selected_reference() {
    let values = attribute_value("ROOM", "A", AttributeFlags::default());
    let (mut app, mut session) = application_with_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[vec![values.clone()], vec![values]],
    );
    let (first, second) = {
        let model = drawing(&app).model_space();
        (model[0].id, model[1].id)
    };
    session.selection = SelectionSet::from_refs([ref_of(first.0)]);
    let before = revision_of(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::AttEdit),
        CommandPayload::Attribute(AttributeCommand::Edit(edit_payload(
            "ROOM",
            "B",
            AttributeEditScope::Selection,
        ))),
    )
    .expect("ATTEDIT writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    assert_eq!(
        tags_and_values(drawing(&app), first),
        vec![("ROOM".into(), "B".into())]
    );
    assert_eq!(
        tags_and_values(drawing(&app), second),
        vec![("ROOM".into(), "A".into())],
        "the unselected reference is untouched"
    );
}
#[test]
pub(crate) fn gatte_edits_every_reference_and_keeps_one_undo_step() {
    let values = attribute_value("ROOM", "A", AttributeFlags::default());
    let (mut app, mut session) = application_with_attributes(
        &[("ROOM", "A", AttributeFlags::default(), 0)],
        &[vec![values.clone()], vec![values]],
    );
    let before = revision_of(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Gatte),
        CommandPayload::Attribute(AttributeCommand::Edit(edit_payload(
            "ROOM",
            "B",
            AttributeEditScope::AllInstances,
        ))),
    )
    .expect("GATTE writes");
    assert_eq!(revision_of(&app), Revision(before.0 + 1));
    assert!(
        !outcome
            .changes
            .as_ref()
            .unwrap()
            .scope
            .tables
            .contains(&cad_db::TableKind::Blocks),
        "a value edit is entity-scoped, not a definition edit"
    );
    for insert in drawing(&app).model_space() {
        assert_eq!(
            tags_and_values(drawing(&app), insert.id),
            vec![("ROOM".into(), "B".into())]
        );
    }
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    for insert in drawing(&app).model_space() {
        assert_eq!(
            tags_and_values(drawing(&app), insert.id),
            vec![("ROOM".into(), "A".into())]
        );
    }
}

/// The production blank document (the one `New` installs) must carry the
/// STANDARD text style: ATTDEF's write path resolves its text style through the
/// STYLE table and refuses a dangling reference. A blank STYLE table used to
/// make ATTDEF fail with `attribute definition references missing style
/// StyleId(0)` even though TEXT/MTEXT stored the same fallback.
#[test]
pub(crate) fn attdef_writes_on_a_blank_document_that_carries_the_standard_style() {
    let mut controller =
        crate::host::HostController::with_demo_document([800.0, 600.0]).expect("host");
    controller.new_blank_document().expect("blank document");

    let drawing = controller.drawing().expect("document");
    let standard = drawing.style(StyleId(0)).expect("the STANDARD style row");
    assert_eq!(standard.name, "Standard");

    controller
        .create_line(point(0.0, 0.0), point(10.0, 0.0))
        .expect("member line");
    let line = controller
        .drawing()
        .expect("document")
        .model_space()
        .last()
        .expect("the line")
        .id;
    controller.session.selection = SelectionSet::from_refs([SelectionRef {
        document: controller.document_id,
        entity: line,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    controller
        .begin_draw_tool(DrawToolKind::BlockDefine)
        .expect("BLOCK starts");
    controller.session.set_pending_tool_text(Some("B1".into()));
    controller
        .capture_tool_point(point(0.0, 0.0))
        .expect("base point");
    controller.confirm_draw().expect("block defined");

    let outcome = controller
        .execute(crate::Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::AttDef),
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::Attribute(AttributeCommand::Definition(
                AttributeDefinitionCommand {
                    block: "B1".into(),
                    tag: "TAG".into(),
                    prompt: "TAG?".into(),
                    default_value: "V".into(),
                    flags: AttributeFlags::default(),
                    order: None,
                    position: point(1.0, 1.0),
                    height: 1.0,
                    rotation: 0.0,
                    width_factor: 1.0,
                    wrap_width: None,
                    oblique: 0.0,
                    backwards: false,
                    upside_down: false,
                    style: None,
                    h_align: TextAlignH::Left,
                    v_align: TextAlignV::Baseline,
                },
            )),
        })
        .expect("ATTDEF writes on a blank document");
    assert!(outcome.changes.is_some(), "the definition is committed");
    let drawing = controller.drawing().expect("document");
    let block = drawing.block_by_name("B1").expect("block");
    assert_eq!(block.entities.len(), 2, "line + attribute definition");
}
