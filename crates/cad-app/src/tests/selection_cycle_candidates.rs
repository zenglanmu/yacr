//! Selection-cycling candidate label projection: real kind/layer/handle rows
//! from the same refs the multi-candidate pick returned.
#![allow(unused_imports, unused_macros)]
use super::*;

use crate::picking::MAX_SELECTION_CYCLE_CANDIDATES;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BlockId, DatabaseId, DocumentId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision,
    SubElementId, Transform3,
};

fn entity(
    id: u128,
    type_key: &str,
    handle: Option<&str>,
    geometry: SemanticGeometry,
    layer: LayerId,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: handle.map(str::to_string),
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order: id as i64,
    }
}

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

/// Layers `0` (id 0) and `WALLS` (id 7); a top-level line and circle, plus a
/// block whose member lives on layer `0` and is inserted on `WALLS`.
fn fixture() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(20)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(entity(
        1,
        "AcDbLine",
        Some("1A"),
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity(
        2,
        "AcDbCircle",
        Some("2B"),
        SemanticGeometry::Circle {
            center: p(5.0, 5.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
            radius: 2.0,
        },
        LayerId(7),
    ))
    .unwrap();
    b.insert_entity(entity(
        20,
        "AcDbLine",
        None,
        SemanticGeometry::Line {
            start: p(10.0, 0.0, 0.0),
            end: p(11.0, 0.0, 0.0),
        },
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity(
        3,
        "AcDbBlockReference",
        Some("3C"),
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p(20.0, 0.0, 0.0)),
            attributes: Vec::new(),
        },
        LayerId(7),
    ))
    .unwrap();
    b.finish().unwrap()
}

fn top_level(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

#[test]
pub(crate) fn rows_carry_real_kind_layer_handle_and_instance_path() {
    let db = fixture();
    let member = SelectionRef {
        document: DocumentId(1),
        entity: EntityId(20),
        instance: InstancePath(vec![EntityId(3)]),
        sub_element: None,
    };
    let refs = vec![top_level(1), member, top_level(2)];
    let rows = selection_cycle_candidate_rows(&db, &refs).expect("every ref resolves");
    assert_eq!(rows.len(), 3, "one row per real candidate, none dropped");
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(row.index, index, "rows keep the pick's stack indices");
    }

    assert_eq!(rows[0].kind, "AcDbLine");
    assert_eq!(rows[0].layer, "0");
    assert_eq!(rows[0].handle.as_deref(), Some("1A"));
    assert_eq!(rows[0].instance, None);
    assert_eq!(rows[0].sub_element, None);

    // The block member is on layer `0` inside the block and inherits the
    // INSERT's effective layer, the same rule visibility uses.
    assert_eq!(rows[1].kind, "AcDbLine");
    assert_eq!(rows[1].layer, "WALLS");
    assert_eq!(rows[1].handle, None, "no stored handle is shown as none");
    assert_eq!(rows[1].instance.as_deref(), Some("3"));

    assert_eq!(rows[2].kind, "AcDbCircle");
    assert_eq!(rows[2].layer, "WALLS");
    assert_eq!(rows[2].handle.as_deref(), Some("2B"));
}

#[test]
pub(crate) fn sub_element_and_empty_stacks_are_explicit() {
    let db = fixture();
    let face = SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "face0".into(),
            topology_revision: Revision(0),
        }),
    };
    let rows = selection_cycle_candidate_rows(&db, &[face]).expect("the ref resolves");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].sub_element.as_deref(), Some("face0"));

    assert_eq!(
        selection_cycle_candidate_rows(&db, &[]),
        Some(Vec::new()),
        "no candidates is an empty projection, never invented rows"
    );
}

#[test]
pub(crate) fn stale_or_oversized_stacks_are_refused_as_a_whole() {
    let db = fixture();
    let stale = vec![top_level(1), top_level(999)];
    assert_eq!(
        selection_cycle_candidate_rows(&db, &stale),
        None,
        "a stale ref refuses the projection instead of hiding one row"
    );

    let too_many: Vec<SelectionRef> = (0..=MAX_SELECTION_CYCLE_CANDIDATES)
        .map(|_| top_level(1))
        .collect();
    assert_eq!(
        selection_cycle_candidate_rows(&db, &too_many),
        None,
        "more rows than the pick bound is not a real candidate stack"
    );
}
