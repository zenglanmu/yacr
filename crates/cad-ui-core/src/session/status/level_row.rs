
#[cfg(test)]
mod tests {
    use super::*;

    fn element(category: &str) -> cad_db::BimElement {
        use cad_db::{BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue};
        BimElement {
            category: Some(category.to_string()),
            name: Some("Level 1".into()),
            source: BimSource {
                connector: "native".into(),
                document_id: None,
                id: None,
                native_id: None,
            },
            level: None,
            element_type: None,
            material: None,
            psets: vec![BimPropertySet {
                name: "Level Data".into(),
                properties: vec![
                    BimProperty {
                        name: "Name".into(),
                        value: BimValue::Text("Level 1".into()),
                    },
                    BimProperty {
                        name: "Elevation".into(),
                        value: BimValue::Real {
                            value: 3.5,
                            ifc_type: None,
                            unit: None,
                        },
                    },
                ],
            }],
            evidence: BimEvidence::Declared,
        }
    }

    #[test]
    fn a_level_row_reads_the_level_data_pset() {
        let row = CadLevelStatus::from_element(&element("level")).expect("level row");
        assert_eq!(row.name, "Level 1");
        assert_eq!(row.elevation, 3.5);
        assert_eq!(row.source, "native");
        assert!(row.editable);
        assert!(CadLevelStatus::from_element(&element("wall")).is_none());
        let mut missing = element("level");
        missing.psets.clear();
        assert!(CadLevelStatus::from_element(&missing).is_none());
    }

    #[test]
    fn an_imported_level_definition_is_listed_read_only() {
        use cad_db::{BimDefinition, BimEvidence, BimSource};
        let definition = BimDefinition::Level {
            id: "level:rvt:doc:1".into(),
            name: "Level 1".into(),
            elevation: Some(3.5),
            source: BimSource {
                connector: "rvt".into(),
                document_id: Some("doc".into()),
                id: Some("1".into()),
                native_id: None,
            },
            evidence: BimEvidence::Declared,
        };
        let row = CadLevelStatus::from_definition(&definition).expect("definition row");
        assert_eq!(row.name, "Level 1");
        assert_eq!(row.elevation, 3.5);
        assert_eq!(row.source, "rvt");
        assert!(!row.editable);
        let no_elevation = BimDefinition::Level {
            id: "level:rvt:doc:2".into(),
            name: "Level 2".into(),
            elevation: None,
            source: BimSource {
                connector: "rvt".into(),
                document_id: None,
                id: None,
                native_id: None,
            },
            evidence: BimEvidence::Declared,
        };
        assert!(CadLevelStatus::from_definition(&no_elevation).is_none());
    }

    fn bim_source(connector: &str, id: &str) -> cad_db::BimSource {
        cad_db::BimSource {
            connector: connector.into(),
            document_id: Some("doc".into()),
            id: Some(id.into()),
            native_id: None,
        }
    }

    fn family_pset(name: &cad_db::BimValue) -> cad_db::BimPropertySet {
        cad_db::BimPropertySet {
            name: "Family".into(),
            properties: vec![
                cad_db::BimProperty {
                    name: "Name".into(),
                    value: name.clone(),
                },
                cad_db::BimProperty {
                    name: "HiddenProp".into(),
                    value: cad_db::BimValue::Text("ignored".into()),
                },
            ],
        }
    }

    fn type_definition(
        id: &str,
        name: &str,
        connector: &str,
        category: Option<&str>,
        class: Option<&str>,
        psets: Vec<cad_db::BimPropertySet>,
    ) -> cad_db::BimDefinition {
        cad_db::BimDefinition::Type {
            id: id.into(),
            name: name.into(),
            class: class.map(str::to_string),
            category: category.map(str::to_string),
            psets,
            source: bim_source(connector, id),
            evidence: cad_db::BimEvidence::Declared,
        }
    }

    fn bim_line(id: u128) -> cad_db::DbEntity {
        cad_db::DbEntity {
            object: cad_db::DbObject {
                id: cad_domain::ObjectId(id),
                type_key: "AcDbLine".into(),
                revision: cad_domain::Revision(0),
                source_handle: None,
            },
            id: cad_domain::EntityId(id),
            layer: cad_domain::LayerId(0),
            space: cad_domain::SpaceId::Model,
            geometry: cad_domain::SemanticGeometry::Line {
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
            draw_order: id as i64,
        }
    }

    fn family_database() -> cad_db::DrawingDatabase {
        use cad_db::{
            BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet,
            BimValue, DrawingDatabaseBuilder, Layer,
        };
        let mut builder = DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: cad_domain::LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .expect("layer");
        for id in [1u128, 2, 3] {
            builder.insert_entity(bim_line(id)).expect("entity");
        }
        let mut definitions = BimDefinitions::new();
        // Family "Doors" (`ifc`) with one rich type, one empty type, a cap type
        // and a non-family type that must be excluded.
        definitions
            .insert(type_definition(
                "type:ifc:doc:T1",
                "A Door",
                "ifc",
                None,
                Some("IfcDoorType"),
                vec![
                    family_pset(&BimValue::Text("Doors".into())),
                    BimPropertySet {
                        name: "Dimensions".into(),
                        properties: vec![
                            BimProperty {
                                name: "Width".into(),
                                value: BimValue::Real {
                                    value: 1.0,
                                    ifc_type: None,
                                    unit: Some("m".into()),
                                },
                            },
                            BimProperty {
                                name: "Height".into(),
                                value: BimValue::Real {
                                    value: 2.1,
                                    ifc_type: None,
                                    unit: None,
                                },
                            },
                            BimProperty {
                                name: "NullProp".into(),
                                value: BimValue::Null,
                            },
                            BimProperty {
                                name: "Count".into(),
                                value: BimValue::Integer(2),
                            },
                            BimProperty {
                                name: "External".into(),
                                value: BimValue::Bool(true),
                            },
                            BimProperty {
                                name: "Label".into(),
                                value: BimValue::Text("D-1".into()),
                            },
                        ],
                    },
                ],
            ))
            .expect("T1");
        definitions
            .insert(type_definition(
                "type:ifc:doc:T2",
                "B Door",
                "ifc",
                Some("IfcDoor"),
                None,
                vec![family_pset(&BimValue::Text("Doors".into()))],
            ))
            .expect("T2");
        let mut bulk_properties: Vec<BimProperty> = (1..=130)
            .map(|index| BimProperty {
                name: format!("P{index}"),
                value: BimValue::Text(format!("v{index}")),
            })
            .collect();
        bulk_properties.push(BimProperty {
            name: "P131".into(),
            value: BimValue::Null,
        });
        bulk_properties.push(BimProperty {
            name: "P132".into(),
            value: BimValue::Null,
        });
        definitions
            .insert(type_definition(
                "type:ifc:doc:T5",
                "C Bulk",
                "ifc",
                None,
                None,
                vec![
                    family_pset(&BimValue::Text("Doors".into())),
                    BimPropertySet {
                        name: "Bulk".into(),
                        properties: bulk_properties,
                    },
                ],
            ))
            .expect("T5");
        definitions
            .insert(type_definition(
                "type:ifc:doc:T3",
                "Not A Family",
                "ifc",
                Some("IfcWall"),
                None,
                vec![family_pset(&BimValue::Null)],
            ))
            .expect("T3");
        // Another connector with the same family name: a distinct family row.
        definitions
            .insert(type_definition(
                "type:rvt:doc:T4",
                "R Door",
                "rvt",
                Some("IfcDoor"),
                None,
                vec![family_pset(&BimValue::Text("Doors".into()))],
            ))
            .expect("T4");
        builder
            .set_bim_definitions(definitions)
            .expect("definitions");
        for entity in [1u128, 2] {
            builder
                .set_entity_bim(
                    cad_domain::EntityId(entity),
                    BimElement {
                        category: Some("IfcDoor".into()),
                        name: Some(format!("Door {entity}")),
                        source: bim_source("ifc", &format!("door-{entity}")),
                        level: None,
                        element_type: Some("type:ifc:doc:T2".into()),
                        material: None,
                        psets: Vec::new(),
                        evidence: BimEvidence::Declared,
                    },
                )
                .expect("element");
        }
        builder
            .set_entity_bim(
                cad_domain::EntityId(3),
                BimElement {
                    category: Some("IfcWall".into()),
                    name: Some("Wall".into()),
                    source: bim_source("ifc", "wall-3"),
                    level: None,
                    element_type: Some("type:ifc:doc:T3".into()),
                    material: None,
                    psets: Vec::new(),
                    evidence: BimEvidence::Declared,
                },
            )
            .expect("element");
        builder.finish().expect("database")
    }

    #[test]
    fn bim_families_group_sort_format_count_and_cap() {
        let families = CadBimFamilyStatus::from_database(&family_database());
        assert_eq!(families.len(), 2);
        let doors = &families[0];
        assert_eq!(doors.name, "Doors");
        assert_eq!(doors.source, "ifc");
        assert_eq!(doors.category.as_deref(), Some("IfcDoor"));
        assert_eq!(
            doors
                .types
                .iter()
                .map(|row| row.name.as_str())
                .collect::<Vec<_>>(),
            vec!["A Door", "B Door", "C Bulk"]
        );
        let rich = &doors.types[0];
        assert_eq!(rich.id, "type:ifc:doc:T1");
        assert_eq!(rich.category, None);
        assert_eq!(rich.class.as_deref(), Some("IfcDoorType"));
        assert_eq!(rich.source, "ifc");
        assert_eq!(rich.instance_count, 0);
        assert_eq!(rich.parameter_count, 5);
        assert_eq!(
            rich.parameters,
            vec![
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "Width".into(),
                    value: "1 m".into(),
                },
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "Height".into(),
                    value: "2.1".into(),
                },
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "Count".into(),
                    value: "2".into(),
                },
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "External".into(),
                    value: "true".into(),
                },
                CadBimFamilyParameterStatus {
                    group: "Dimensions".into(),
                    name: "Label".into(),
                    value: "D-1".into(),
                },
            ]
        );
        let counted = &doors.types[1];
        assert_eq!(counted.id, "type:ifc:doc:T2");
        assert_eq!(counted.instance_count, 2);
        assert_eq!(counted.parameter_count, 0);
        assert!(counted.parameters.is_empty());
        let bulk = &doors.types[2];
        assert_eq!(bulk.parameter_count, 130);
        assert_eq!(bulk.parameters.len(), 128);
        assert_eq!(bulk.parameters[0].name, "P1");
        assert_eq!(bulk.parameters[0].value, "v1");
        assert_eq!(bulk.parameters[127].name, "P128");
        assert!(bulk.parameters.iter().all(|row| row.name != "P129"));
        // Types without a non-empty Family/Name are not invented into a family.
        assert!(families
            .iter()
            .flat_map(|family| family.types.iter())
            .all(|row| row.id != "type:ifc:doc:T3"));
        let other = &families[1];
        assert_eq!(other.name, "Doors");
        assert_eq!(other.source, "rvt");
        assert_eq!(other.types.len(), 1);
        assert_eq!(other.types[0].source, "rvt");
    }
}
