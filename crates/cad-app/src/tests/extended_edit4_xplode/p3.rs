#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn line(start: Point3, end: Point3) -> SemanticGeometry {
    SemanticGeometry::Line { start, end }
}
pub(crate) fn insert(
    block: u128,
    transform: Transform3,
    attributes: Vec<AttributeValue>,
) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block: BlockId(block),
        transform,
        attributes,
    }
}
pub(crate) fn attribute_text() -> AttributeText {
    AttributeText {
        position: p3(1.0, 2.0, 0.0),
        height: 2.5,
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
pub(crate) fn definition(tag: &str, default_value: &str) -> SemanticGeometry {
    SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
        tag: tag.into(),
        prompt: format!("{tag}?"),
        default_value: default_value.into(),
        flags: AttributeFlags::default(),
        order: 0,
        text: attribute_text(),
        single_line_value: None,
        source_handle: None,
    }))
}
pub(crate) fn value(tag: &str, value: &str) -> AttributeValue {
    AttributeValue {
        tag: tag.into(),
        value: value.into(),
        flags: AttributeFlags::default(),
        text: attribute_text(),
        layer: LayerId(0),
        appearance: Default::default(),
        single_line_value: None,
        source_handle: None,
    }
}
pub(crate) fn part(
    id: u128,
    geometry: SemanticGeometry,
    layer: LayerId,
    space: SpaceId,
    type_key: &str,
    order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry,
        draw_order: order,
    }
}
pub(crate) fn block(id: u128, entities: Vec<u128>) -> BlockDefinition {
    BlockDefinition {
        id: BlockId(id),
        entities: entities.into_iter().map(EntityId).collect(),
        dynamic_visibility: None,
    }
}
pub(crate) fn build(
    entities: Vec<DbEntity>,
    blocks: Vec<BlockDefinition>,
    display: Vec<(u128, EntityRenderAttributes)>,
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_style(Style {
        id: StyleId(0),
        name: "Standard".into(),
        resource_keys: Vec::new(),
    })
    .unwrap();
    for block in blocks {
        b.insert_block(block).unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    for (id, attributes) in display {
        b.set_entity_render_attributes(EntityId(id), attributes)
            .unwrap();
    }
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().unwrap());
    (app, session)
}
pub(crate) fn drawing_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}
pub(crate) fn revision(app: &Application) -> Revision {
    drawing_of(app).revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}
pub(crate) fn xplode(
    app: &mut Application,
    session: &mut SessionState,
    settings: Option<XPlodeSettings>,
) -> CadResult<CommandOutcome> {
    let payload = match settings {
        Some(settings) => {
            CommandPayload::SelectionTool(Box::new(SelectionToolPayload::XPlode(settings)))
        }
        None => CommandPayload::None,
    };
    app.execute(
        session,
        command(CommandId::Extended(ExtendedCommandId::XPlode), payload),
    )
}
pub(crate) fn property(key: &str, value: &str) -> EntityPropertyWrite {
    EntityPropertyWrite {
        key: key.into(),
        value: value.into(),
    }
}
/// A block with two LINE members on layer `0`.
pub(crate) fn two_line_block() -> (Application, SessionState) {
    build(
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
                101,
                line(p3(0.0, 1.0, 0.0), p3(1.0, 1.0, 0.0)),
                LayerId(0),
                SpaceId::Block(BlockId(1)),
                "AcDbLine",
                1,
            ),
            part(
                1,
                insert(1, Transform3::identity(), Vec::new()),
                LayerId(3),
                SpaceId::Model,
                "AcDbBlockReference",
                2,
            ),
        ],
        vec![block(1, vec![100, 101])],
        Vec::new(),
    )
}
#[test]
pub(crate) fn xplode_applies_layer_and_color_to_every_child_in_one_undo() {
    let (mut app, mut session) = two_line_block();
    let before = revision(&app);
    select(&mut session, &[1]);
    let outcome = xplode(
        &mut app,
        &mut session,
        Some(XPlodeSettings {
            inherit_from_parent: false,
            properties: vec![property("layer", "WALLS"), property("color", "aci:1")],
        }),
    )
    .expect("XPLODE with a typed property list is admitted");

    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1, "one transaction / one undo step");
    assert!(drawing_of(&app).entity(EntityId(1)).is_none());
    assert_eq!(outcome.objects.len(), 2);
    let children = drawing_of(&app).model_space();
    assert_eq!(children.len(), 2, "both block members were produced");
    for child in children {
        assert_eq!(
            child.layer,
            LayerId(3),
            "the whole selection's layer was set"
        );
        assert_eq!(
            drawing_of(&app).entity_render_attributes(child.id).color,
            EntityColor::Explicit([255, 0, 0]),
            "aci:1 is the canonical red"
        );
    }
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xplode.properties"));
}
#[test]
pub(crate) fn xplode_inherit_resolves_layer_zero_and_byblock_against_the_reference() {
    let member = EntityRenderAttributes {
        color: EntityColor::ByBlock,
        lineweight: EntityLineWeight::ByBlock,
        linetype: EntityLineType::ByBlock,
        transparency: EntityTransparency::ByBlock,
        ..Default::default()
    };
    let parent = EntityRenderAttributes {
        color: EntityColor::Explicit([10, 20, 30]),
        lineweight: EntityLineWeight::Explicit(0.5),
        linetype: EntityLineType::Explicit {
            name: "DASHED".into(),
            pattern: LinetypePattern {
                elements: vec![2.0, -1.0],
                cycle: 3.0,
            },
            scale: 2.0,
        },
        linetype_scale: 2.0,
        transparency: EntityTransparency::Explicit(0.75),
        ..Default::default()
    };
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
                insert(1, Transform3::identity(), Vec::new()),
                LayerId(3),
                SpaceId::Model,
                "AcDbBlockReference",
                1,
            ),
        ],
        vec![block(1, vec![100])],
        vec![(100, member), (1, parent)],
    );
    select(&mut session, &[1]);
    let outcome = xplode(
        &mut app,
        &mut session,
        Some(XPlodeSettings {
            inherit_from_parent: true,
            properties: Vec::new(),
        }),
    )
    .expect("XPLODE INHERIT is admitted");

    assert_eq!(undo_depth(&app), 1);
    let child = drawing_of(&app).model_space()[0];
    assert_eq!(
        child.layer,
        LayerId(3),
        "layer-0 member uses the reference layer"
    );
    let attributes = drawing_of(&app).entity_render_attributes(child.id);
    assert_eq!(attributes.color, EntityColor::Explicit([10, 20, 30]));
    assert_eq!(attributes.lineweight, EntityLineWeight::Explicit(0.5));
    assert_eq!(
        attributes.linetype,
        EntityLineType::Explicit {
            name: "DASHED".into(),
            pattern: LinetypePattern {
                elements: vec![2.0, -1.0],
                cycle: 3.0,
            },
            scale: 2.0,
        }
    );
    assert_eq!(attributes.linetype_scale, 2.0);
    assert_eq!(attributes.transparency, EntityTransparency::Explicit(0.75));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xplode.inherit"));
}
#[test]
pub(crate) fn xplode_drops_values_and_emits_the_block_definitions() {
    let (mut app, mut session) = build(
        vec![
            part(
                100,
                definition("TAG1", "DEFAULT"),
                LayerId(0),
                SpaceId::Block(BlockId(1)),
                "AcDbAttributeDefinition",
                0,
            ),
            part(
                101,
                line(p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
                LayerId(0),
                SpaceId::Block(BlockId(1)),
                "AcDbLine",
                1,
            ),
            part(
                1,
                insert(1, Transform3::identity(), vec![value("TAG1", "VALUE")]),
                LayerId(0),
                SpaceId::Model,
                "AcDbBlockReference",
                2,
            ),
        ],
        vec![block(1, vec![100, 101])],
        Vec::new(),
    );
    select(&mut session, &[1]);
    let outcome = xplode(
        &mut app,
        &mut session,
        Some(XPlodeSettings {
            inherit_from_parent: false,
            properties: vec![property("layer", "WALLS"), property("color", "aci:1")],
        }),
    )
    .expect("XPLODE with controls is admitted");

    assert_eq!(undo_depth(&app), 1);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "xplode.attributes_reverted"));
    let entities = drawing_of(&app).model_space();
    assert_eq!(entities.len(), 2, "the LINE and the ATTDEF were produced");
    let definition_entity = entities
        .iter()
        .find(|entity| matches!(&entity.geometry, SemanticGeometry::AttributeDefinition(_)))
        .expect("the block definition's ATTDEF is emitted");
    let SemanticGeometry::AttributeDefinition(definition) = &definition_entity.geometry else {
        unreachable!("the find above selected an ATTDEF");
    };
    assert_eq!(definition.default_value, "DEFAULT");
    assert_eq!(
        definition_entity.layer,
        LayerId(3),
        "the property controls reach the emitted ATTDEF too"
    );
    assert_eq!(
        drawing_of(&app)
            .entity_render_attributes(definition_entity.id)
            .color,
        EntityColor::Explicit([255, 0, 0])
    );
    assert!(
        !entities.iter().any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Text { text, .. } if text == "VALUE"
        )),
        "XPLODE drops the reference's value; BURST is the converting command"
    );
}
