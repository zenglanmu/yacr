//! The read-only `cad_status.blockAttributes` projection (Block Attribute
//! Manager / Enhanced Attribute Editor status).
//!
//! The rows are copied from the authoritative database: definitions from the
//! block's `ATTDEF` members, values from `SemanticGeometry::Insert::attributes`,
//! prompts resolved through the matching definition, and the reference counts
//! the manager prints. Nothing here writes or fabricates a row.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::block_attribute_status::{block_attribute_blocks, selected_insert_attributes};
use crate::tests::attribute_commands::{application_with_attributes, attribute_value};

fn flags() -> AttributeFlags {
    AttributeFlags::default()
}

fn constant_flags() -> AttributeFlags {
    AttributeFlags {
        constant: true,
        invisible: true,
        ..AttributeFlags::default()
    }
}

fn selected(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn insert_ids(drawing: &DrawingDatabase) -> Vec<u128> {
    drawing
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Insert { .. }))
        .map(|entity| entity.id.0)
        .collect()
}

#[test]
fn definition_rows_carry_real_fields_and_keep_the_declared_order() {
    let (app, _session) = application_with_attributes(
        &[
            ("FLOOR", "1", flags(), 5),
            ("ROOM", "A-101", constant_flags(), 1),
        ],
        &[vec![
            attribute_value("ROOM", "B", constant_flags()),
            attribute_value("FLOOR", "2", flags()),
        ]],
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.as_ref();
    let blocks = block_attribute_blocks(drawing, SpaceId::Model);
    assert_eq!(blocks.len(), 1, "one block carries attribute definitions");
    let block = &blocks[0];
    assert_eq!(block.name.as_deref(), Some("TITLE"));
    assert_eq!(block.block_id, "1");
    assert_eq!(block.reference_count, 1);
    assert_eq!(block.current_space_reference_count, 1);
    // Declared `order` decides the row order, not the member insertion order.
    let tags: Vec<&str> = block
        .attributes
        .iter()
        .map(|row| row.tag.as_str())
        .collect();
    assert_eq!(tags, vec!["ROOM", "FLOOR"]);
    let room = &block.attributes[0];
    assert_eq!(room.prompt, "ROOM?");
    assert_eq!(room.default_value, "A-101");
    assert_eq!(room.order, 1);
    assert!(room.flags.constant);
    assert!(room.flags.invisible);
    assert!(!room.flags.verify);
    let floor = &block.attributes[1];
    assert_eq!(floor.default_value, "1");
    assert_eq!(floor.order, 5);
    assert!(!floor.flags.constant);
}

#[test]
fn reference_counts_are_per_drawing_and_per_requested_space() {
    let (app, _session) = application_with_attributes(
        &[("ROOM", "A-101", flags(), 0)],
        &[
            vec![attribute_value("ROOM", "B", flags())],
            vec![attribute_value("ROOM", "C", flags())],
        ],
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.as_ref();
    let blocks = block_attribute_blocks(drawing, SpaceId::Model);
    assert_eq!(blocks[0].reference_count, 2);
    assert_eq!(blocks[0].current_space_reference_count, 2);
    // A space holding no reference reports a real zero, never the drawing-wide
    // count in disguise.
    let other = block_attribute_blocks(drawing, SpaceId::Paper(LayoutId(9)));
    assert_eq!(other[0].reference_count, 2);
    assert_eq!(other[0].current_space_reference_count, 0);
}

#[test]
fn selected_insert_rows_resolve_prompts_and_report_definition_flags() {
    let (app, _session) = application_with_attributes(
        &[
            ("ROOM", "A-101", constant_flags(), 0),
            ("FLOOR", "1", flags(), 1),
        ],
        &[vec![
            attribute_value("room", "B", flags()),
            attribute_value("FLOOR", "2", flags()),
            attribute_value("OLD", "stale", flags()),
        ]],
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.as_ref();
    let insert = insert_ids(drawing)[0];
    let selection = vec![selected(insert)];
    let selected_row = selected_insert_attributes(drawing, DocumentId(1), &selection)
        .expect("one INSERT selected");
    assert_eq!(selected_row.entity_id, insert.to_string());
    assert_eq!(selected_row.block.as_deref(), Some("TITLE"));
    assert_eq!(selected_row.attributes.len(), 3);
    // `room` resolves the ROOM definition case-insensitively; its flags come
    // from the definition (the edit authority), not from the stale value copy.
    let room = &selected_row.attributes[0];
    assert_eq!(room.value, "B");
    assert_eq!(room.prompt.as_deref(), Some("ROOM?"));
    assert!(room.flags.constant);
    assert!(room.flags.invisible);
    let floor = &selected_row.attributes[1];
    assert_eq!(floor.prompt.as_deref(), Some("FLOOR?"));
    assert!(!floor.flags.constant);
    // A value with no current definition row keeps its stored text and reports
    // no prompt instead of borrowing another definition's.
    let stale = &selected_row.attributes[2];
    assert_eq!(stale.value, "stale");
    assert_eq!(stale.prompt, None);
    assert!(!stale.flags.constant);
}

#[test]
fn the_selected_insert_is_absent_without_exactly_one_direct_top_level_insert() {
    let (app, _session) = application_with_attributes(
        &[("ROOM", "A-101", flags(), 0)],
        &[
            vec![attribute_value("ROOM", "B", flags())],
            vec![attribute_value("ROOM", "C", flags())],
        ],
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.as_ref();
    let inserts = insert_ids(drawing);
    assert_eq!(inserts.len(), 2);
    // No selection, two references, another document and a block-instance
    // member all project `None` — the manager must not pick one at random.
    assert_eq!(
        selected_insert_attributes(drawing, DocumentId(1), &[]),
        None
    );
    assert_eq!(
        selected_insert_attributes(
            drawing,
            DocumentId(1),
            &[selected(inserts[0]), selected(inserts[1])]
        ),
        None
    );
    assert_eq!(
        selected_insert_attributes(drawing, DocumentId(2), &[selected(inserts[0])]),
        None
    );
    let mut nested = selected(inserts[0]);
    nested.instance = InstancePath(vec![EntityId(inserts[0])]);
    assert_eq!(
        selected_insert_attributes(drawing, DocumentId(1), &[nested]),
        None
    );
    let mut sub = selected(inserts[0]);
    sub.sub_element = Some(SubElementId {
        source_key: "edge:1".into(),
        topology_revision: Revision(0),
    });
    assert_eq!(
        selected_insert_attributes(drawing, DocumentId(1), &[sub]),
        None
    );
}

#[test]
fn a_non_insert_selection_and_a_block_without_definitions_project_nothing() {
    let (app, _session) = application_with_attributes(&[], &[Vec::new()]);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.as_ref();
    // No block owns an attribute definition: the list is honestly empty.
    assert!(block_attribute_blocks(drawing, SpaceId::Model).is_empty());
    // The block's line member is not an INSERT.
    let line = drawing
        .entities()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .map(|entity| entity.id.0)
        .expect("the block fixture's line");
    assert_eq!(
        selected_insert_attributes(drawing, DocumentId(1), &[selected(line)]),
        None
    );
    let insert = insert_ids(drawing)[0];
    let row = selected_insert_attributes(drawing, DocumentId(1), &[selected(insert)])
        .expect("the INSERT itself is still projectable");
    assert_eq!(row.block.as_deref(), Some("TITLE"));
    assert!(row.attributes.is_empty());
}

#[test]
fn selected_insert_reports_reference_dynamic_parameters() {
    use cad_db::{
        BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, DynamicBlockParameter,
        DynamicBlockParameterValue, Layer,
    };
    use cad_domain::{
        BlockId, DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId,
        Transform3,
    };
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: 0,
    })
    .unwrap();
    let parameters = vec![DynamicBlockParameter {
        name: "Radial".into(),
        description: "radius".into(),
        type_code: 1,
        units: 2,
        value: DynamicBlockParameterValue::Real(20.0),
        allowed_values: vec![DynamicBlockParameterValue::Real(5.0)],
        show: true,
        visible: true,
        read_only: true,
        parameter_handle: Some(9001),
        source_unresolved: false,
    }];
    b.set_entity_dynamic_parameters(EntityId(1), parameters.clone())
        .unwrap();
    let drawing = b.finish().unwrap();
    let row = selected_insert_attributes(&drawing, DocumentId(1), &[selected(1)])
        .expect("one INSERT selected");
    assert_eq!(row.dynamic_parameters, parameters);
    assert_eq!(
        row.dynamic_parameters[0].value,
        DynamicBlockParameterValue::Real(20.0)
    );
}
