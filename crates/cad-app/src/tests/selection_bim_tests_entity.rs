#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const ENTITY: EntityId = EntityId(1);
pub(crate) const OTHER: EntityId = EntityId(2);
/// The seven static keys the panel may emit, in panel order.
pub(crate) const BIM_KEYS: [&str; 7] = [
    "bim_category",
    "bim_name",
    "bim_level",
    "bim_type",
    "bim_material",
    "bim_source",
    "bim_evidence",
];
pub(crate) fn line(id: EntityId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: cad_domain::SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: cad_domain::Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: id.0 as i64,
    }
}
pub(crate) fn property_set(name: &str, properties: usize) -> BimPropertySet {
    BimPropertySet {
        name: name.into(),
        properties: (0..properties)
            .map(|index| BimProperty {
                name: format!("P{index}"),
                value: BimValue::Integer(index as i64),
            })
            .collect(),
    }
}
pub(crate) fn property(name: &str, value: BimValue) -> BimProperty {
    BimProperty {
        name: name.into(),
        value,
    }
}
pub(crate) fn set(name: &str, properties: Vec<BimProperty>) -> BimPropertySet {
    BimPropertySet {
        name: name.into(),
        properties,
    }
}
pub(crate) fn definitions() -> BimDefinitions {
    let source = BimSource {
        connector: "ifc".into(),
        document_id: Some("2O2Fr$t4XyZ1234567890".into()),
        id: Some("2O2Fr$t4XyZ1234567890".into()),
        native_id: Some("22".into()),
    };
    let mut definitions = BimDefinitions::new();
    for row in [
        BimDefinition::Level {
            id: "level:ifc:doc:1".into(),
            name: "Level 1".into(),
            elevation: Some(0.0),
            source: source.clone(),
            evidence: BimEvidence::Declared,
        },
        BimDefinition::Type {
            id: "type:ifc:doc:9".into(),
            name: "Basic Wall:Generic 200mm".into(),
            class: Some("IfcWallType".into()),
            category: Some("IfcWall".into()),
            psets: Vec::new(),
            source: source.clone(),
            evidence: BimEvidence::Declared,
        },
        BimDefinition::Material {
            id: "material:ifc:doc:3".into(),
            name: "Concrete".into(),
            source,
            evidence: BimEvidence::Declared,
        },
    ] {
        definitions.insert(row).unwrap();
    }
    definitions
}
pub(crate) fn wall_with(
    evidence: BimEvidence,
    category: &str,
    psets: Vec<BimPropertySet>,
) -> BimElement {
    BimElement {
        category: Some(category.into()),
        name: Some("Basic Wall:Generic 200mm".into()),
        source: BimSource {
            connector: "ifc".into(),
            document_id: Some("2O2Fr$t4XyZ1234567890".into()),
            id: Some("2O2Fr$t4XyZ1234567890".into()),
            native_id: Some("22".into()),
        },
        level: Some("level:ifc:doc:1".into()),
        element_type: Some("type:ifc:doc:9".into()),
        material: Some("material:ifc:doc:3".into()),
        psets,
        evidence,
    }
}
pub(crate) fn wall(evidence: BimEvidence, category: &str) -> BimElement {
    wall_with(
        evidence,
        category,
        vec![
            property_set("Pset_WallCommon", 3),
            property_set("Pset_Revit_Type", 5),
        ],
    )
}
pub(crate) fn bim_database(entities: &[(EntityId, Option<BimElement>)]) -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.set_bim_definitions(definitions()).unwrap();
    for (id, bim) in entities {
        builder.insert_entity(line(*id)).unwrap();
        if let Some(bim) = bim {
            builder.set_entity_bim(*id, bim.clone()).unwrap();
        }
    }
    builder.finish().unwrap()
}
pub(crate) fn extract(
    database: &cad_db::DrawingDatabase,
    entities: &[EntityId],
) -> SelectionProperties {
    SelectionProperties::extract(
        database,
        &SelectionSet::from_refs(entities.iter().map(|id| model_ref(DocumentId(1), *id))),
    )
}
pub(crate) fn row<'a>(properties: &'a SelectionProperties, key: &str) -> &'a PropertyRow {
    properties
        .rows
        .iter()
        .find(|row| row.key == key)
        .unwrap_or_else(|| panic!("missing row {key}"))
}
pub(crate) fn dynamic_rows(properties: &SelectionProperties) -> Vec<&PropertyRow> {
    properties
        .rows
        .iter()
        .filter(|row| row.key.starts_with("bim.pset."))
        .collect()
}
#[test]
pub(crate) fn bim_panel_rows_keep_the_seven_static_keys_and_drop_the_pset_summary() {
    let database = bim_database(&[(ENTITY, Some(wall(BimEvidence::Declared, "IfcWall")))]);
    let properties = extract(&database, &[ENTITY]);

    // Exactly the seven fixed keys, in panel order, with their stable group.
    let bim_rows: Vec<&PropertyRow> = properties
        .rows
        .iter()
        .filter(|row| row.key.starts_with("bim_"))
        .collect();
    assert_eq!(
        bim_rows
            .iter()
            .map(|row| row.key.as_ref())
            .collect::<Vec<_>>(),
        BIM_KEYS
    );
    assert!(
        properties
            .rows
            .iter()
            .all(|row| row.key != "bim_properties"),
        "the one-line PSet summary is replaced by per-property rows"
    );
    for row in &bim_rows {
        assert_eq!(
            row.group.key(),
            "bim",
            "{} must be in the BIM group",
            row.key
        );
        assert!(row.label.is_none(), "a static row has no source label");
        assert!(!row.editable, "{} is read-only", row.key);
        assert!(!row.mixed);
    }

    assert_eq!(
        row(&properties, "bim_category").value.as_deref(),
        Some("IfcWall")
    );
    assert_eq!(
        row(&properties, "bim_name").value.as_deref(),
        Some("Basic Wall:Generic 200mm")
    );
    // Definition references resolve to the shared row's display name.
    assert_eq!(
        row(&properties, "bim_level").value.as_deref(),
        Some("Level 1")
    );
    assert_eq!(
        row(&properties, "bim_type").value.as_deref(),
        Some("Basic Wall:Generic 200mm")
    );
    assert_eq!(
        row(&properties, "bim_material").value.as_deref(),
        Some("Concrete")
    );
    // One readable provenance line; both identifiers are abbreviated to 8 chars.
    assert_eq!(
        row(&properties, "bim_source").value.as_deref(),
        Some("ifc / doc 2O2Fr$t4... / id 2O2Fr$t4...")
    );
    assert_eq!(
        row(&properties, "bim_evidence").value.as_deref(),
        Some("declared")
    );

    // No key may repeat: the multi-select `find` lookup keeps only one of them.
    assert_eq!(
        unique_keys(&properties.rows).len(),
        properties.rows.len(),
        "every row key appears at most once"
    );
}
#[test]
pub(crate) fn bim_pset_properties_become_one_row_each() {
    let database = bim_database(&[(ENTITY, Some(wall(BimEvidence::Declared, "IfcWall")))]);
    let properties = extract(&database, &[ENTITY]);

    // 3 properties in the first set plus 5 in the second: one row each, in the
    // stored (declared) order.
    let rows = dynamic_rows(&properties);
    assert_eq!(rows.len(), 3 + 5);
    assert_eq!(
        rows.iter().map(|row| row.key.as_ref()).collect::<Vec<_>>(),
        vec![
            "bim.pset.0.0",
            "bim.pset.0.1",
            "bim.pset.0.2",
            "bim.pset.1.0",
            "bim.pset.1.1",
            "bim.pset.1.2",
            "bim.pset.1.3",
            "bim.pset.1.4",
        ]
    );
    for row in &rows {
        assert_eq!(row.group, PropertyGroup::Bim);
        assert_eq!(row.kind, PropertyKind::Number);
        assert!(
            row.editable,
            "a scalar property of a directly addressed element is writable"
        );
        assert!(!row.mixed);
    }
    assert_eq!(row(&properties, "bim.pset.0.0").value.as_deref(), Some("0"));
    assert_eq!(row(&properties, "bim.pset.1.4").value.as_deref(), Some("4"));
}
#[test]
pub(crate) fn dynamic_rows_have_unique_keys_and_human_labels() {
    let database = bim_database(&[(ENTITY, Some(wall(BimEvidence::Declared, "IfcWall")))]);
    let properties = extract(&database, &[ENTITY]);

    let rows = dynamic_rows(&properties);
    let keys: Vec<String> = rows.iter().map(|row| row.key.to_string()).collect();
    assert_eq!(
        unique_keys(&properties.rows).len(),
        properties.rows.len(),
        "dynamic keys must stay unique"
    );
    assert!(keys.iter().all(|key| key.starts_with("bim.pset.")));

    // The source's own names travel in `label`, not in the machine key.
    assert_eq!(
        row(&properties, "bim.pset.0.0").label.as_deref(),
        Some("Pset_WallCommon.P0")
    );
    assert_eq!(
        row(&properties, "bim.pset.1.4").label.as_deref(),
        Some("Pset_Revit_Type.P4")
    );
    for row in &rows {
        let label = row.label.as_deref().expect("a dynamic row has a label");
        assert!(
            label.is_ascii(),
            "the label is source data, not localized copy: {label:?}"
        );
        // The label is not a machine key: it carries the source's separators.
        assert!(label.contains('.'));
    }
}
#[test]
pub(crate) fn a_null_property_has_no_row() {
    let element = wall_with(
        BimEvidence::Declared,
        "IfcWall",
        vec![set(
            "Pset_WallCommon",
            vec![
                property("Missing", BimValue::Null),
                property("IsExternal", BimValue::Bool(true)),
            ],
        )],
    );
    let database = bim_database(&[(ENTITY, Some(element))]);
    let properties = extract(&database, &[ENTITY]);

    assert!(
        properties.rows.iter().all(|row| row.key != "bim.pset.0.0"),
        "a null property is not a value, so it gets no row"
    );
    // The stored index is preserved: the real value is still at position 1.
    assert_eq!(
        row(&properties, "bim.pset.0.1").value.as_deref(),
        Some("true")
    );
    assert_eq!(row(&properties, "bim.pset.0.1").kind, PropertyKind::Bool);
}
#[test]
pub(crate) fn a_real_property_with_a_unit_is_a_text_row() {
    let element = wall_with(
        BimEvidence::Declared,
        "IfcWall",
        vec![set(
            "Pset_WallCommon",
            vec![property(
                "Width",
                BimValue::Real {
                    value: 3.5,
                    ifc_type: Some("IfcPositiveLengthMeasure".into()),
                    unit: Some("m".into()),
                },
            )],
        )],
    );
    let database = bim_database(&[(ENTITY, Some(element))]);
    let properties = extract(&database, &[ENTITY]);

    let width = row(&properties, "bim.pset.0.0");
    assert_eq!(
        width.value.as_deref(),
        Some("3.5 m"),
        "the shortest round-trip form plus the source's unit symbol"
    );
    assert_eq!(
        width.kind,
        PropertyKind::Text,
        "a number editor cannot hold \"3.5 m\"; the unit makes it a text row"
    );
    assert!(width.editable, "the row itself is still writable");
}
#[test]
pub(crate) fn a_real_property_without_a_unit_is_a_number_row() {
    let element = wall_with(
        BimEvidence::Declared,
        "IfcWall",
        vec![set(
            "Pset_WallCommon",
            vec![property(
                "Volume",
                BimValue::Real {
                    value: 12.25,
                    ifc_type: None,
                    unit: None,
                },
            )],
        )],
    );
    let database = bim_database(&[(ENTITY, Some(element))]);
    let properties = extract(&database, &[ENTITY]);

    let volume = row(&properties, "bim.pset.0.0");
    assert_eq!(
        volume.value.as_deref(),
        Some("12.25"),
        "no unit means no fabricated unit suffix"
    );
    assert_eq!(
        volume.kind,
        PropertyKind::Number,
        "a unit-less real is exactly what a number editor round-trips"
    );
}
