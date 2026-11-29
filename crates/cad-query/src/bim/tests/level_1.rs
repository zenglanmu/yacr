#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const LEVEL_1: &str = "level:ifc:doc:L1";
pub(crate) const LEVEL_2: &str = "level:ifc:doc:L2";
pub(crate) const TYPE_1: &str = "type:ifc:doc:T1";
pub(crate) const MATERIAL_1: &str = "material:ifc:doc:M1";
pub(crate) fn request() -> QueryRequest {
    QueryRequest {
        document: DocumentId(1),
        revision: Revision(0),
        request: RequestId(1),
        offset: 0,
        limit: 100,
    }
}
pub(crate) fn line(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 0,
    }
}
pub(crate) fn source(id: &str) -> BimSource {
    BimSource {
        connector: "ifc".to_string(),
        document_id: Some("doc".to_string()),
        id: Some(id.to_string()),
        native_id: None,
    }
}
pub(crate) fn key(id: &str) -> BimKey {
    BimKey::Source {
        connector: "ifc".to_string(),
        document_id: "doc".to_string(),
        id: id.to_string(),
    }
}
pub(crate) fn property_set(name: &str, properties: Vec<(&str, BimValue)>) -> BimPropertySet {
    BimPropertySet {
        name: name.to_string(),
        properties: properties
            .into_iter()
            .map(|(name, value)| BimProperty {
                name: name.to_string(),
                value,
            })
            .collect(),
    }
}
pub(crate) fn real(value: f64) -> BimValue {
    BimValue::Real {
        value,
        ifc_type: None,
        unit: None,
    }
}
pub(crate) fn element(
    source_id: &str,
    category: Option<&str>,
    name: Option<&str>,
    level: Option<&str>,
    element_type: Option<&str>,
    material: Option<&str>,
    psets: Vec<BimPropertySet>,
) -> BimElement {
    BimElement {
        category: category.map(str::to_string),
        name: name.map(str::to_string),
        source: source(source_id),
        level: level.map(str::to_string),
        element_type: element_type.map(str::to_string),
        material: material.map(str::to_string),
        psets,
        evidence: BimEvidence::Declared,
    }
}
pub(crate) fn wall(source_id: &str, name: &str, level: &str) -> BimElement {
    element(
        source_id,
        Some("IfcWall"),
        Some(name),
        Some(level),
        Some(TYPE_1),
        Some(MATERIAL_1),
        Vec::new(),
    )
}
pub(crate) fn definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    for (id, name, elevation) in [(LEVEL_1, "Level 1", 0.0), (LEVEL_2, "Level 2", 3.0)] {
        definitions
            .insert(BimDefinition::Level {
                id: id.to_string(),
                name: name.to_string(),
                elevation: Some(elevation),
                source: source("storey"),
                evidence: BimEvidence::Declared,
            })
            .expect("level");
    }
    for (id, name, class) in [
        (TYPE_1, "Basic Wall:Generic 200mm", "IfcWallType"),
        ("type:ifc:doc:T2", "Floor:Slab", "IfcSlabType"),
    ] {
        definitions
            .insert(BimDefinition::Type {
                id: id.to_string(),
                name: name.to_string(),
                class: Some(class.to_string()),
                category: None,
                psets: Vec::new(),
                source: source("type"),
                evidence: BimEvidence::Declared,
            })
            .expect("type");
    }
    for (id, name) in [(MATERIAL_1, "Concrete"), ("material:ifc:doc:M2", "Steel")] {
        definitions
            .insert(BimDefinition::Material {
                id: id.to_string(),
                name: name.to_string(),
                source: source("material"),
                evidence: BimEvidence::Declared,
            })
            .expect("material");
    }
    definitions
}
pub(crate) fn database_with(revision: u64, rows: Vec<(u128, BimElement)>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder.set_revision(Revision(revision));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    for (id, bim) in rows {
        builder.insert_entity(line(id)).expect("entity");
        builder
            .set_entity_bim(EntityId(id), bim)
            .expect("entity bim");
    }
    builder
        .set_bim_definitions(definitions())
        .expect("definitions");
    builder.finish().expect("database")
}
pub(crate) fn row_keys(rows: &[BimRow]) -> BTreeSet<String> {
    rows.iter()
        .map(|row| match &row.object {
            BimKey::Source { id, .. } => id.clone(),
            BimKey::Entity(entity) => entity.0.to_string(),
        })
        .collect()
}
pub(crate) fn keys_of(rows: &[&str]) -> BTreeSet<String> {
    rows.iter().map(|id| id.to_string()).collect()
}

// ---------------------------------------------------------------- the index ---
#[test]
pub(crate) fn index_groups_one_source_key_across_several_entities() {
    let db = database_with(
        0,
        vec![
            (1, wall("wall-1", "Wall", LEVEL_1)),
            (2, wall("wall-1", "Wall", LEVEL_1)),
            (3, wall("wall-1", "Wall", LEVEL_1)),
        ],
    );
    let index = BimIndex::build(&db);

    assert_eq!(index.len(), 1);
    assert_eq!(
        index.entities_of(&key("wall-1")),
        &BTreeSet::from([EntityId(1), EntityId(2), EntityId(3)])
    );
    assert_eq!(
        index.by_category().get("ifcwall"),
        Some(&BTreeSet::from([key("wall-1")]))
    );
}

// ----------------------------------------------------------------- filtering ---
#[test]
pub(crate) fn filter_ands_across_facets_and_ors_inside_one() {
    let db = database_with(
        0,
        vec![
            (1, wall("wall-l1", "Wall L1", LEVEL_1)),
            (2, wall("wall-l2", "Wall L2", LEVEL_2)),
            (
                3,
                element(
                    "slab-l1",
                    Some("IfcSlab"),
                    Some("Slab L1"),
                    Some(LEVEL_1),
                    None,
                    None,
                    Vec::new(),
                ),
            ),
            (
                4,
                element(
                    "slab-l2",
                    Some("IfcSlab"),
                    Some("Slab L2"),
                    Some(LEVEL_2),
                    None,
                    None,
                    Vec::new(),
                ),
            ),
        ],
    );
    let index = BimIndex::build(&db);

    let filter = BimFilter {
        categories: vec!["IfcWall".to_string(), "IfcSlab".to_string()],
        levels: vec!["Level 1".to_string()],
        ..BimFilter::default()
    };
    let rows = index.rows(&filter).expect("rows");
    assert_eq!(row_keys(&rows), keys_of(&["wall-l1", "slab-l1"]));

    // Case folding is ASCII-only and does not rewrite the stored token.
    let lower = BimFilter {
        categories: vec!["ifcwall".to_string()],
        ..BimFilter::default()
    };
    let rows = index.rows(&lower).expect("rows");
    assert_eq!(row_keys(&rows), keys_of(&["wall-l1", "wall-l2"]));
    assert!(rows
        .iter()
        .all(|row| row.category.as_deref() == Some("IfcWall")));
}
#[test]
pub(crate) fn property_filter_matches_numeric_bool_and_text_values() {
    let db = database_with(
        0,
        vec![
            (
                1,
                element(
                    "external",
                    Some("IfcWall"),
                    None,
                    None,
                    None,
                    None,
                    vec![property_set(
                        "Pset_WallCommon",
                        vec![("IsExternal", BimValue::Bool(true))],
                    )],
                ),
            ),
            (
                2,
                element(
                    "internal",
                    Some("IfcWall"),
                    None,
                    None,
                    None,
                    None,
                    vec![property_set(
                        "Pset_WallCommon",
                        vec![("IsExternal", BimValue::Bool(false))],
                    )],
                ),
            ),
            (
                3,
                element(
                    "rated",
                    Some("IfcWall"),
                    None,
                    None,
                    None,
                    None,
                    vec![property_set(
                        "Pset_WallCommon",
                        vec![("FireRating", BimValue::Text("Fire 2h".to_string()))],
                    )],
                ),
            ),
            (
                4,
                element(
                    "unrated",
                    Some("IfcWall"),
                    None,
                    None,
                    None,
                    None,
                    vec![property_set(
                        "Pset_WallCommon",
                        vec![("FireRating", BimValue::Text("None".to_string()))],
                    )],
                ),
            ),
        ],
    );
    let index = BimIndex::build(&db);

    let external = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_WallCommon",
            "IsExternal",
            BimPropertyOp::Eq,
            BimScalar::Bool(true),
        )),
        ..BimFilter::default()
    };
    assert_eq!(
        row_keys(&index.rows(&external).expect("rows")),
        keys_of(&["external"])
    );

    let internal = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_WallCommon",
            "IsExternal",
            BimPropertyOp::Ne,
            BimScalar::Bool(true),
        )),
        ..BimFilter::default()
    };
    assert_eq!(
        row_keys(&index.rows(&internal).expect("rows")),
        keys_of(&["internal"])
    );

    let rated = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_WallCommon",
            "FireRating",
            BimPropertyOp::Eq,
            BimScalar::text("Fire 2h"),
        )),
        ..BimFilter::default()
    };
    assert_eq!(
        row_keys(&index.rows(&rated).expect("rows")),
        keys_of(&["rated"])
    );

    let contains = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_WallCommon",
            "FireRating",
            BimPropertyOp::Contains,
            BimScalar::text("Fire"),
        )),
        ..BimFilter::default()
    };
    assert_eq!(
        row_keys(&index.rows(&contains).expect("rows")),
        keys_of(&["rated"])
    );

    // A missing property never satisfies `Ne`.
    let missing = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_WallCommon",
            "Reference",
            BimPropertyOp::Ne,
            BimScalar::text("x"),
        )),
        ..BimFilter::default()
    };
    assert!(index.rows(&missing).expect("rows").is_empty());
}
