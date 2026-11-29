#![allow(unused_imports, unused_macros)]
use super::*;

/// The document id (the source's `IfcProject.GlobalId`).
pub(crate) const FIXTURE_DOCUMENT_ID: &str = "2O2Fr$t4X7Zf8NOew3FLSE";
/// The two storeys' source GlobalIds (valid IFC ids, so they are reused).
pub(crate) const LEVEL0_GID: &str = "2O2Fr$t4X7Zf8NOew3FLSH";
pub(crate) const LEVEL1_GID: &str = "2O2Fr$t4X7Zf8NOew3FLSI";
/// The wall's and slab's source GlobalIds.
pub(crate) const WALL_GID: &str = "2O2Fr$t4X7Zf8NOew3FLSJ";
pub(crate) const SLAB_GID: &str = "2O2Fr$t4X7Zf8NOew3FLSK";
/// A second wall and the shared `IfcWallType`'s source GlobalIds.
pub(crate) const WALL2_GID: &str = "2O2Fr$t4X7Zf8NOew3FLSM";
pub(crate) const TYPE_GID: &str = "2O2Fr$t4X7Zf8NOew3FLSL";
pub(crate) fn exporter() -> IfcExporter {
    IfcExporter::new(&crate::DESCRIPTOR_IFC)
}
pub(crate) fn triangle_mesh() -> Mesh {
    Mesh {
        vertices: vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        ],
        triangles: vec![[0, 1, 2]],
        ..Mesh::default()
    }
}
pub(crate) fn entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "TestMesh".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Mesh(triangle_mesh()),
        draw_order: 0,
    }
}
pub(crate) fn bim_source(id: Option<&str>) -> BimSource {
    BimSource {
        connector: "ifc".into(),
        document_id: Some(FIXTURE_DOCUMENT_ID.into()),
        id: id.map(Into::into),
        native_id: None,
    }
}
pub(crate) fn wall() -> BimElement {
    BimElement {
        category: Some("IfcWall".into()),
        name: Some("Wall A".into()),
        source: bim_source(Some(WALL_GID)),
        level: Some("level:ifc:doc:0".into()),
        element_type: None,
        material: None,
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}
/// The slab carries no level, so its default container is the building.
pub(crate) fn slab() -> BimElement {
    BimElement {
        category: Some("IfcSlab".into()),
        name: Some("Slab".into()),
        source: bim_source(Some(SLAB_GID)),
        level: None,
        element_type: None,
        material: None,
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}
pub(crate) fn definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    for (id, name, elevation, source_id) in [
        ("level:ifc:doc:0", "Level 0", 0.0, LEVEL0_GID),
        ("level:ifc:doc:1", "Level 1", 3.0, LEVEL1_GID),
    ] {
        definitions
            .insert(BimDefinition::Level {
                id: id.into(),
                name: name.into(),
                elevation: Some(elevation),
                source: bim_source(Some(source_id)),
                evidence: BimEvidence::Declared,
            })
            .unwrap();
    }
    definitions
}
pub(crate) fn key(id: &str) -> BimKey {
    BimKey::Source {
        connector: "ifc".into(),
        document_id: FIXTURE_DOCUMENT_ID.into(),
        id: id.into(),
    }
}
pub(crate) fn relation(kind: BimRelationKind, parent: BimKey, child: BimKey) -> BimRelation {
    BimRelation {
        kind,
        parent,
        child,
        source: None,
        label: None,
    }
}
pub(crate) fn layers(builder: &mut DrawingDatabaseBuilder) {
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "A-WALL")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
}
pub(crate) fn layout(builder: &mut DrawingDatabaseBuilder) {
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
}
/// A database with two mesh rows carrying `first`/`second` as their BIM blocks.
pub(crate) fn bim_database(
    definitions: BimDefinitions,
    first: BimElement,
    second: BimElement,
    relations: Option<BimRelations>,
) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layers(&mut builder);
    builder.insert_entity(entity(1)).unwrap();
    builder.insert_entity(entity(2)).unwrap();
    builder.set_entity_bim(EntityId(1), first).unwrap();
    builder.set_entity_bim(EntityId(2), second).unwrap();
    builder.set_bim_definitions(definitions).unwrap();
    layout(&mut builder);
    if let Some(relations) = relations {
        builder.set_bim_relations(relations).unwrap();
    }
    builder.finish().unwrap()
}
/// A database with a wall (level 0) and a slab (building), plus `relations`.
pub(crate) fn database(relations: Option<BimRelations>) -> DrawingDatabase {
    bim_database(definitions(), wall(), slab(), relations)
}
/// A database with two meshes and no BIM data at all.
pub(crate) fn mesh_database(relations: Option<BimRelations>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layers(&mut builder);
    builder.insert_entity(entity(1)).unwrap();
    builder.insert_entity(entity(2)).unwrap();
    layout(&mut builder);
    if let Some(relations) = relations {
        builder.set_bim_relations(relations).unwrap();
    }
    builder.finish().unwrap()
}
pub(crate) fn plain_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layers(&mut builder);
    builder.insert_entity(entity(1)).unwrap();
    layout(&mut builder);
    builder.finish().unwrap()
}
pub(crate) fn export(
    database: &DrawingDatabase,
    exporter: &IfcExporter,
) -> cad_connector_core::ExportOutput {
    let units = UnitContext::from_meter();
    exporter
        .export(
            "ifc",
            &ExportJob {
                database,
                document_id: DocumentId(1),
                units: Some(&units),
                space: ExportSpace::Model,
                limits: ExportLimits::default(),
            },
        )
        .expect("the model exports")
}
pub(crate) fn text(output: &cad_connector_core::ExportOutput) -> String {
    std::str::from_utf8(&output.bytes)
        .expect("IFC is ASCII")
        .to_string()
}
/// FNV-1a 128 over the bytes: the regression pin for the BIM-free output.
pub(crate) fn fnv(bytes: &[u8]) -> String {
    let mut hash: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    for byte in bytes {
        hash ^= u128::from(*byte);
        hash = hash.wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
    }
    format!("{hash:032x}")
}
/// The step id of the record carrying `global_id`.
pub(crate) fn step_id(text: &str, global_id: &str) -> u32 {
    let needle = format!("'{global_id}'");
    for line in text.lines() {
        if line.contains(&needle) {
            let rest = line.strip_prefix('#').expect("every record starts with #");
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            return digits.parse().expect("a numeric step id");
        }
    }
    panic!("no record carries GlobalId {global_id}");
}
/// Every `#N` reference in a record body, in text order.
pub(crate) fn refs(record: &str) -> Vec<u32> {
    record
        .split('#')
        .skip(1)
        .filter_map(|part| {
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse().ok()
        })
        .collect()
}
/// `(relating, related)` of every containment record, in file order.
///
/// `IfcRelContainedInSpatialStructure` is `GlobalId, OwnerHistory, Name,
/// Description, RelatedElements, RelatingStructure`: the last reference is the
/// structure, and the related list is everything between the owner history and
/// it. The writer always synthesizes an owner history for added objects.
pub(crate) fn containment_records(text: &str) -> Vec<(u32, Vec<u32>)> {
    text.lines()
        .filter(|line| line.contains("IFCRELCONTAINEDINSPATIALSTRUCTURE"))
        .filter_map(|line| {
            let body = line.split_once('=').map_or(line, |(_, rest)| rest);
            let refs = refs(body);
            if refs.len() < 2 {
                return None;
            }
            Some((refs[refs.len() - 1], refs[1..refs.len() - 1].to_vec()))
        })
        .collect()
}
/// `(relating, related)` of every `IfcRelNests`, in file order.
///
/// `IfcRelNests` is `GlobalId, OwnerHistory, Name, Description, RelatingObject,
/// RelatedObjects`: the relating object comes **before** the list, unlike
/// `IfcRelContainedInSpatialStructure`.
pub(crate) fn nest_records(text: &str) -> Vec<(u32, Vec<u32>)> {
    text.lines()
        .filter(|line| line.contains("IFCRELNESTS"))
        .filter_map(|line| {
            let body = line.split_once('=').map_or(line, |(_, rest)| rest);
            let refs = refs(body);
            if refs.len() < 3 {
                return None;
            }
            Some((refs[1], refs[2..].to_vec()))
        })
        .collect()
}
/// The relating object of the containment record naming `element`.
pub(crate) fn container_of(text: &str, element: u32) -> Option<u32> {
    containment_records(text)
        .into_iter()
        .find(|(_, related)| related.contains(&element))
        .map(|(relating, _)| relating)
}
/// The `IfcRelAggregates` records whose related list names `element`.
///
/// The skeleton itself aggregates the site/building/storeys, so "no
/// aggregates" is only meaningful about product-to-product edges.
pub(crate) fn aggregates_referencing(text: &str, element: u32) -> usize {
    text.lines()
        .filter(|line| line.contains("IFCRELAGGREGATES"))
        .filter(|line| {
            let body = line.split_once('=').map_or(*line, |(_, rest)| rest);
            refs(body).contains(&element)
        })
        .count()
}
pub(crate) fn import(bytes: &[u8]) -> DrawingDatabase {
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(2),
        bytes: Arc::from(bytes.to_vec().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    crate::IfcImporter::new()
        .import(&request, &|| false)
        .expect("the written IFC4 bytes are readable by the pinned reader")
        .database
}
/// A `contains` edge moves the element into the storey the source declared,
/// overriding the level-derived default.
#[test]
pub(crate) fn contained_relation_places_the_element_in_its_source_storey() {
    let mut relations = BimRelations::new();
    relations
        .insert(relation(
            BimRelationKind::Contains,
            key(LEVEL1_GID),
            key(WALL_GID),
        ))
        .unwrap();
    let output = export(&database(Some(relations)), &exporter());
    let text = text(&output);
    let wall = step_id(&text, WALL_GID);
    let level0 = step_id(&text, LEVEL0_GID);
    let level1 = step_id(&text, LEVEL1_GID);

    assert_eq!(
        container_of(&text, wall),
        Some(level1),
        "the contains edge, not the element's level, decides the storey:\n{text}"
    );
    assert_ne!(container_of(&text, wall), Some(level0));
    assert!(
        output.report.entries.is_empty(),
        "a written relation is not a loss: {:?}",
        output.report.entries
    );
    assert_eq!(output.report.counts.exact, 2);
    assert_eq!(output.report.completeness, Completeness::Complete);
}
/// A `nests` edge becomes `IfcRelNests`, and its host is written first even
/// when it comes later in source order.
#[test]
pub(crate) fn nested_relation_writes_ifcrelnests() {
    let mut relations = BimRelations::new();
    relations
        .insert(relation(
            BimRelationKind::Nests,
            key(SLAB_GID),
            key(WALL_GID),
        ))
        .unwrap();
    let output = export(&database(Some(relations)), &exporter());
    let text = text(&output);
    let wall = step_id(&text, WALL_GID);
    let slab = step_id(&text, SLAB_GID);

    let nests = nest_records(&text);
    assert_eq!(nests.len(), 1, "one IfcRelNests for the one host:\n{text}");
    let (relating, related) = &nests[0];
    assert_eq!((*relating, related.clone()), (slab, vec![wall]), "{text}");
    assert!(
        text.find(&format!("IFCSLAB('{SLAB_GID}'")).unwrap()
            < text.find(&format!("IFCWALL('{WALL_GID}'")).unwrap(),
        "the nesting host must be added before its child"
    );
    assert!(
        output.report.entries.is_empty(),
        "a written relation is not a loss: {:?}",
        output.report.entries
    );
}
