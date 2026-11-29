#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn block_entities(document: &CadDocument, name: &str) -> Vec<EntityType> {
    let record = document
        .block_records
        .get(name)
        .unwrap_or_else(|| panic!("no BLOCK_RECORD named {name}"));
    record
        .entity_handles
        .iter()
        .filter_map(|handle| document.get_entity(*handle).cloned())
        .collect()
}
/// A database with one named block whose single member is an exact planar box,
/// referenced once from model space.
pub(crate) fn db_with_blocked_solid() -> DrawingDatabase {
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
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "BOXBLOCK", p(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(2),
                type_key: "AcDb3dSolid".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(2),
            layer: LayerId(0),
            space: SpaceId::Block(BlockId(1)),
            geometry: solid_body(box_brep(1.0, 2.0, 3.0)),
            draw_order: 0,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "test".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Insert {
                block: BlockId(1),
                transform: Transform3::translation(p(10.0, 0.0, 0.0)),
                attributes: Vec::new(),
            },
            draw_order: 0,
        })
        .unwrap();
    builder.finish().unwrap()
}
