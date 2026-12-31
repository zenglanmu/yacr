#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn insert_attribute_values_fold_under_the_insert_transform() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: Vec::new(),
        dynamic_visibility: None,
    })
    .unwrap();
    // A value-only insert: the block has no members, so the extent comes from
    // the value text, mapped through the instance transform.
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(point(10.0, 0.0)),
            attributes: vec![AttributeValue {
                tag: "PART".into(),
                value: "AB".into(),
                flags: AttributeFlags::default(),
                text: attribute_text(0.0, 0.0, 2.5),
                layer: LayerId(0),
                appearance: AttributeAppearance::default(),
                single_line_value: None,
                source_handle: None,
            }],
        },
    ))
    .unwrap();
    let db = b.finish().unwrap();
    // `BoundsAccumulator` expands text conservatively by the transform's
    // Frobenius scale (here sqrt(3) for identity), exactly like a `Text` entity.
    let (min, max) = db.bounds().expect("bounds");
    let h = 2.5 * 3.0f64.sqrt();
    assert_eq!(min, point(10.0, 0.0));
    assert!((max.x - (10.0 + 2.0 * h)).abs() < 1e-9, "{max:?}");
    assert!((max.y - h).abs() < 1e-9, "{max:?}");
    assert_bounds_match_reference(&db);
}
#[test]
pub(crate) fn an_attdef_member_is_bounded_like_text() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(2)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        2,
        SpaceId::Block(BlockId(0)),
        SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
            tag: "PART".into(),
            prompt: "Part?".into(),
            default_value: "A".into(),
            flags: AttributeFlags::default(),
            order: 0,
            text: attribute_text(0.0, 0.0, 1.0),
            single_line_value: None,
            source_handle: None,
        })),
    ))
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(point(5.0, 5.0)),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    let db = b.finish().unwrap();
    let (min, max) = db.bounds().expect("bounds");
    let h = 3.0f64.sqrt();
    assert_eq!(min, point(5.0, 5.0));
    assert!((max.x - (5.0 + h)).abs() < 1e-9, "{max:?}");
    assert!((max.y - (5.0 + h)).abs() < 1e-9, "{max:?}");
    assert_bounds_match_reference(&db);
}
