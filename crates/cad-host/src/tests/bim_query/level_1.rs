#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const LEVEL_1: &str = "level:ifc:doc:L1";
pub(crate) const LEVEL_2: &str = "level:ifc:doc:L2";
pub(crate) const TYPE_1: &str = "type:ifc:doc:T1";
pub(crate) const MATERIAL_1: &str = "material:ifc:doc:M1";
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
            start: p(0.0, 0.0),
            end: p(1.0, 0.0),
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
pub(crate) fn element(
    source_id: &str,
    category: &str,
    name: &str,
    level: Option<&str>,
    psets: Vec<BimPropertySet>,
) -> BimElement {
    BimElement {
        category: Some(category.to_string()),
        name: Some(name.to_string()),
        source: source(source_id),
        level: level.map(str::to_string),
        element_type: level.map(|_| TYPE_1.to_string()),
        material: level.map(|_| MATERIAL_1.to_string()),
        psets,
        evidence: BimEvidence::Declared,
    }
}
pub(crate) fn definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    for (id, name) in [(LEVEL_1, "Level 1"), (LEVEL_2, "Level 2")] {
        definitions
            .insert(BimDefinition::Level {
                id: id.to_string(),
                name: name.to_string(),
                elevation: Some(0.0),
                source: source("storey"),
                evidence: BimEvidence::Declared,
            })
            .expect("level");
    }
    definitions
        .insert(BimDefinition::Type {
            id: TYPE_1.to_string(),
            name: "Basic Wall:Generic 200mm".to_string(),
            class: Some("IfcWallType".to_string()),
            category: None,
            psets: Vec::new(),
            source: source("type"),
            evidence: BimEvidence::Declared,
        })
        .expect("type");
    definitions
        .insert(BimDefinition::Material {
            id: MATERIAL_1.to_string(),
            name: "Concrete".to_string(),
            source: source("material"),
            evidence: BimEvidence::Declared,
        })
        .expect("material");
    definitions
}
/// Four components: `wall-1` spans two geometry rows (one component), `wall-2`
/// is on the second storey, `slab-1` is a second category and `loose` has no
/// source identifier (an entity-keyed component).
pub(crate) fn bim_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder.set_revision(Revision(3));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");

    let external = vec![property_set(
        "Pset_WallCommon",
        vec![
            ("IsExternal", BimValue::Bool(true)),
            (
                "Height",
                BimValue::Real {
                    value: 2.5,
                    ifc_type: None,
                    unit: None,
                },
            ),
        ],
    )];
    let rows = vec![
        (
            1_u128,
            element(
                "wall-1",
                "IfcWall",
                "Wall L1 A",
                Some(LEVEL_1),
                external.clone(),
            ),
        ),
        (
            2,
            element(
                "wall-1",
                "IfcWall",
                "Wall L1 A",
                Some(LEVEL_1),
                external.clone(),
            ),
        ),
        (
            3,
            element(
                "wall-2",
                "IfcWall",
                "Wall L2",
                Some(LEVEL_2),
                external.clone(),
            ),
        ),
        (
            4,
            element("slab-1", "IfcSlab", "Slab L1", Some(LEVEL_1), Vec::new()),
        ),
    ];
    for (id, bim) in rows {
        builder.insert_entity(line(id)).expect("entity");
        builder.set_entity_bim(EntityId(id), bim).expect("bim");
    }
    // A component without a source identifier: its own entity is the key.
    builder.insert_entity(line(5)).expect("entity");
    builder
        .set_entity_bim(
            EntityId(5),
            BimElement {
                category: Some("IfcWall".to_string()),
                name: Some("Loose Wall".to_string()),
                source: BimSource {
                    connector: "ifc".to_string(),
                    document_id: None,
                    id: None,
                    native_id: None,
                },
                level: None,
                element_type: None,
                material: None,
                psets: Vec::new(),
                evidence: BimEvidence::Heuristic,
            },
        )
        .expect("bim");
    builder
        .set_bim_definitions(definitions())
        .expect("definitions");
    builder.finish().expect("database")
}
/// Install the BIM fixture as the core's open document.
///
/// The other host contracts install a built database directly too (they are
/// about the host read, not about the import funnel); the query service is the
/// session's own, and it has no cached index yet.
pub(crate) fn bim_core() -> HostCore {
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the host always has a document")
            .drawing = Arc::new(bim_database());
    }
    core
}
pub(crate) fn categories(terms: &[&str]) -> BimFilter {
    BimFilter {
        categories: terms.iter().map(|term| (*term).to_string()).collect(),
        ..BimFilter::new()
    }
}
#[test]
pub(crate) fn a_category_filter_selects_the_declared_components() {
    let core = bim_core();
    let page = core
        .bim_query(&categories(&["IfcWall"]), 0, 100)
        .expect("the host answers");
    assert_eq!(page.database, Some(DatabaseId(7)));
    assert_eq!(
        page.page.total, 3,
        "wall-1, wall-2 and the entity-keyed wall"
    );
    assert_eq!(page.page.request.revision, Revision(3));
    assert_eq!(page.page.rows.len(), 3);
    assert_eq!(
        page.page
            .rows
            .iter()
            .filter(|row| row.category.as_deref() == Some("IfcWall"))
            .count(),
        3
    );

    let slabs = core
        .bim_query(&categories(&["IfcSlab"]), 0, 100)
        .expect("the host answers");
    assert_eq!(slabs.page.total, 1);
    assert_eq!(slabs.page.rows[0].name.as_deref(), Some("Slab L1"));
}
#[test]
pub(crate) fn one_source_element_across_two_geometry_rows_is_one_component() {
    let core = bim_core();
    let page = core
        .bim_query(&categories(&["IfcWall"]), 0, 100)
        .expect("the host answers");
    let wall = page
        .page
        .rows
        .iter()
        .find(|row| {
            row.object
                == (BimKey::Source {
                    connector: "ifc".to_string(),
                    document_id: "doc".to_string(),
                    id: "wall-1".to_string(),
                })
        })
        .expect("wall-1 is one component");
    assert_eq!(wall.entity_ids, vec![EntityId(1), EntityId(2)]);
    assert_eq!(page.page.total, 3, "the two geometry rows count once");
}
#[test]
pub(crate) fn the_row_carries_the_definition_display_names() {
    let core = bim_core();
    let page = core
        .bim_query(&categories(&["IfcWall"]), 0, 100)
        .expect("the host answers");
    let wall = page
        .page
        .rows
        .iter()
        .find(|row| row.name.as_deref() == Some("Wall L2"))
        .expect("the storey-2 wall");
    assert_eq!(wall.level_name.as_deref(), Some("Level 2"));
    assert_eq!(wall.type_name.as_deref(), Some("Basic Wall:Generic 200mm"));
    assert_eq!(wall.material_name.as_deref(), Some("Concrete"));
    assert!(wall
        .property_summary
        .iter()
        .any(|set| set.name == "Pset_WallCommon"));
}
/// How many components one level filter selects (`limit = 0`: total only).
pub(crate) fn level_total(core: &HostCore, terms: &[&str]) -> usize {
    let filter = BimFilter {
        levels: terms.iter().map(|term| (*term).to_string()).collect(),
        ..BimFilter::new()
    };
    core.bim_query(&filter, 0, 0)
        .expect("the host answers")
        .page
        .total
}
#[test]
pub(crate) fn a_level_filter_matches_the_definition_id_or_its_name() {
    let core = bim_core();
    assert_eq!(
        level_total(&core, &["Level 1"]),
        2,
        "wall-1 (one component across two geometry rows) + slab-1"
    );
    assert_eq!(
        level_total(&core, &[LEVEL_1]),
        2,
        "the definition id is accepted too"
    );
    assert_eq!(level_total(&core, &["Level 2"]), 1);
}
#[test]
pub(crate) fn a_property_predicate_uses_the_backend_comparison() {
    let core = bim_core();
    let eq = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_WallCommon",
            "IsExternal",
            BimPropertyOp::Eq,
            BimScalar::Bool(true),
        )),
        ..BimFilter::new()
    };
    let page = core.bim_query(&eq, 0, 0).expect("the host answers");
    assert_eq!(
        page.page.total, 2,
        "wall-1 and wall-2 declare IsExternal; the entity-keyed wall declares nothing"
    );

    // A real crosses with an integer numerically: both walls declare
    // `Height = 2.5`; the slab declares the property set at all.
    let real = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_WallCommon",
            "Height",
            BimPropertyOp::Eq,
            BimScalar::real(2.5),
        )),
        ..BimFilter::new()
    };
    let page = core.bim_query(&real, 0, 0).expect("the host answers");
    assert_eq!(page.page.total, 2);

    // A property nobody declares selects nothing even for `Ne`.
    let absent = BimFilter {
        property: Some(BimPropertyFilter::new(
            "Pset_WallCommon",
            "IsCurtainWall",
            BimPropertyOp::Ne,
            BimScalar::Bool(true),
        )),
        ..BimFilter::new()
    };
    let page = core.bim_query(&absent, 0, 0).expect("the host answers");
    assert_eq!(page.page.total, 0);
}
#[test]
pub(crate) fn paging_is_the_query_page_contract() {
    let core = bim_core();
    let first = core
        .bim_query(&BimFilter::new(), 0, 2)
        .expect("the host answers");
    assert_eq!(first.page.total, 4, "four components in the fixture");
    assert_eq!(first.page.rows.len(), 2);
    assert_eq!(first.page.request.offset, 0);
    assert_eq!(first.page.request.limit, 2);

    let second = core
        .bim_query(&BimFilter::new(), 2, 2)
        .expect("the host answers");
    assert_eq!(second.page.total, 4, "total is every match, not the page");
    assert_eq!(second.page.rows.len(), 2);
    assert_ne!(
        first.page.rows[0].object, second.page.rows[0].object,
        "offset skips real rows"
    );

    let total_only = core
        .bim_query(&BimFilter::new(), 0, 0)
        .expect("the host answers");
    assert_eq!(total_only.page.total, 4);
    assert!(
        total_only.page.rows.is_empty(),
        "limit = 0 requests only the total"
    );

    let past_the_end = core
        .bim_query(&BimFilter::new(), 10, 5)
        .expect("the host answers");
    assert_eq!(past_the_end.page.total, 4);
    assert!(past_the_end.page.rows.is_empty());
}
/// One facet's count by display name.
pub(crate) fn facet(
    counts: &[cad_app::cad_query::bim::BimFacetCount],
    name: &str,
) -> Option<usize> {
    counts
        .iter()
        .find(|count| count.name == name)
        .map(|count| count.count)
}
