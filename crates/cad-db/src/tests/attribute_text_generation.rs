//! Attribute text generation flags (`.ymodel` minor 68): `backwards` and
//! `upside_down` round-trip through the element payload, default rows omit both
//! keys, and the tier predicate is pinned.

use super::*;
use crate::builder::DrawingDatabaseBuilder;
use crate::tables::{BlockDefinition as BlockDefinitionRow, Style as StyleRow};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, DatabaseId,
    EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId, StyleId, TextAlignH,
    TextAlignV, TextLineSpacing, Transform3,
};

fn attribute_text(backwards: bool, upside_down: bool) -> AttributeText {
    AttributeText {
        position: point(1.0, 2.0),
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
        backwards,
        upside_down,
    }
}

fn definition(text: AttributeText) -> SemanticGeometry {
    SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
        tag: "PART".into(),
        prompt: "Part?".into(),
        default_value: "N/A".into(),
        flags: AttributeFlags::default(),
        order: 0,
        text,
        single_line_value: None,
        source_handle: None,
    }))
}

fn insert(block: BlockId, text: AttributeText) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block,
        transform: Transform3::identity(),
        attributes: vec![AttributeValue {
            tag: "PART".into(),
            value: "A-100".into(),
            flags: AttributeFlags::default(),
            text,
            layer: LayerId(0),
            appearance: Default::default(),
            single_line_value: None,
            source_handle: None,
        }],
    }
}

fn entity(id: u128, space: SpaceId, geometry: SemanticGeometry) -> DbEntity {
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
        layer: LayerId(0),
        space,
        geometry,
        draw_order: id as i64,
    }
}

/// A database with block 1 carrying one ATTDEF and one model-space INSERT.
fn database(definition_text: AttributeText, value_text: AttributeText) -> DrawingDatabase {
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
        .insert_style(StyleRow {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    let member = entity(2, SpaceId::Block(block), definition(definition_text));
    builder.insert_entity(member.clone()).unwrap();
    builder
        .insert_block(BlockDefinitionRow {
            id: block,
            entities: vec![member.id],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(block, "TITLE", point(0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(entity(3, SpaceId::Model, insert(block, value_text)))
        .unwrap();
    builder.finish().expect("valid database")
}

fn snapshot(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

#[test]
fn attribute_generation_flags_round_trip_and_default_omits_the_keys() {
    let biased = snapshot(&database(
        attribute_text(true, true),
        attribute_text(true, false),
    ));
    assert!(biased.has_attribute_text_generation());
    let definition_payload = biased
        .shards
        .iter()
        .flat_map(|shard| shard.elements.iter())
        .find(|element| {
            element.payload["geometry"]["class"].as_str() == Some("cad:AttributeDefinition")
        })
        .expect("definition element");
    assert_eq!(
        definition_payload.payload["geometry"]["text"]["backwards"],
        serde_json::Value::Bool(true)
    );
    assert_eq!(
        definition_payload.payload["geometry"]["text"]["upside_down"],
        serde_json::Value::Bool(true)
    );
    let insert_payload = biased
        .shards
        .iter()
        .flat_map(|shard| shard.elements.iter())
        .find(|element| element.payload["geometry"]["class"].as_str() == Some("cad:Insert"))
        .expect("insert element");
    assert_eq!(
        insert_payload.payload["geometry"]["attributes"][0]["text"]["backwards"],
        serde_json::Value::Bool(true)
    );
    assert!(
        insert_payload.payload["geometry"]["attributes"][0]["text"]
            .get("upside_down")
            .is_none(),
        "a false flag is omitted"
    );

    let hydrated = DrawingDatabase::from_snapshot(&biased).expect("hydrate");
    let moved = hydrated.block_entities(BlockId(1));
    let definition = moved
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::AttributeDefinition(definition) => Some(definition.as_ref()),
            _ => None,
        })
        .expect("definition survives");
    assert!(definition.text.backwards);
    assert!(definition.text.upside_down);
    let value = hydrated
        .model_space()
        .into_iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert { attributes, .. } => attributes.first().cloned(),
            _ => None,
        })
        .expect("value survives");
    assert!(value.text.backwards);
    assert!(!value.text.upside_down);

    let plain = snapshot(&database(
        attribute_text(false, false),
        attribute_text(false, false),
    ));
    assert!(!plain.has_attribute_text_generation());
    for element in plain.shards.iter().flat_map(|shard| shard.elements.iter()) {
        let geometry = &element.payload["geometry"];
        let text = match geometry["class"].as_str() {
            Some("cad:AttributeDefinition") => &geometry["text"],
            Some("cad:Insert") => &geometry["attributes"][0]["text"],
            _ => continue,
        };
        assert!(text.get("backwards").is_none(), "{text:?}");
        assert!(text.get("upside_down").is_none(), "{text:?}");
    }
}
