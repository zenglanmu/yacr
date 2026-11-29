#![allow(unused_imports, unused_macros)]
use super::*;

/// The wall GlobalId of `fixtures/ifc/synthetic-wall-semantics.ifc`.
pub(crate) const FIXTURE_WALL_GLOBAL_ID: &str = "2O2Fr$t4X7Zf8NOew3FLSJ";
/// The document id (the fixture's `IfcProject.GlobalId`).
pub(crate) const FIXTURE_DOCUMENT_ID: &str = "2O2Fr$t4X7Zf8NOew3FLSE";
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
pub(crate) fn bim_source(document_id: Option<&str>, id: Option<&str>) -> BimSource {
    BimSource {
        connector: "ifc".into(),
        document_id: document_id.map(Into::into),
        id: id.map(Into::into),
        native_id: None,
    }
}
pub(crate) fn wall() -> BimElement {
    BimElement {
        category: Some("IfcWall".into()),
        name: Some("Wall A".into()),
        source: bim_source(Some(FIXTURE_DOCUMENT_ID), Some(FIXTURE_WALL_GLOBAL_ID)),
        level: Some("level:ifc:doc:0".into()),
        element_type: Some("type:ifc:doc:1".into()),
        material: Some("material:ifc:doc:1".into()),
        psets: vec![BimPropertySet {
            name: "Pset_WallCommon".into(),
            properties: vec![
                BimProperty {
                    name: "IsExternal".into(),
                    value: BimValue::Bool(true),
                },
                BimProperty {
                    name: "Reference".into(),
                    value: BimValue::Text("W-200-A".into()),
                },
                BimProperty {
                    name: "Height".into(),
                    value: BimValue::Real {
                        value: 2.5,
                        ifc_type: Some("IfcPositiveLengthMeasure".into()),
                        unit: Some("m".into()),
                    },
                },
            ],
        }],
        evidence: BimEvidence::Declared,
    }
}
pub(crate) fn slab() -> BimElement {
    BimElement {
        category: Some("IfcSlab".into()),
        name: Some("Slab".into()),
        source: bim_source(Some(FIXTURE_DOCUMENT_ID), None),
        level: Some("level:ifc:doc:1".into()),
        element_type: None,
        material: None,
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}
pub(crate) fn definitions() -> BimDefinitions {
    let mut definitions = BimDefinitions::new();
    for (id, name, elevation, source_id) in [
        ("level:ifc:doc:0", "Level 0", 0.0, "2O2Fr$t4X7Zf8NOew3FLSH"),
        ("level:ifc:doc:1", "Level 1", 3.0, "2O2Fr$t4X7Zf8NOew3FLSI"),
    ] {
        definitions
            .insert(BimDefinition::Level {
                id: id.into(),
                name: name.into(),
                elevation: Some(elevation),
                source: bim_source(Some(FIXTURE_DOCUMENT_ID), Some(source_id)),
                evidence: BimEvidence::Declared,
            })
            .unwrap();
    }
    definitions
        .insert(BimDefinition::Type {
            id: "type:ifc:doc:1".into(),
            name: "Basic Wall 200mm".into(),
            class: Some("IfcWallType".into()),
            category: Some("IfcWall".into()),
            psets: Vec::new(),
            source: bim_source(Some(FIXTURE_DOCUMENT_ID), Some("2O2Fr$t4X7Zf8NOew3FLSL")),
            evidence: BimEvidence::Declared,
        })
        .unwrap();
    definitions
        .insert(BimDefinition::Material {
            id: "material:ifc:doc:1".into(),
            name: "Concrete".into(),
            source: bim_source(Some(FIXTURE_DOCUMENT_ID), None),
            evidence: BimEvidence::Declared,
        })
        .unwrap();
    definitions
}
/// A database holding two mesh rows with `wall` and `slab` as their BIM blocks.
pub(crate) fn bim_database(
    definitions: BimDefinitions,
    wall: BimElement,
    slab: BimElement,
) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "A-WALL")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder.insert_entity(entity(1)).unwrap();
    builder.insert_entity(entity(2)).unwrap();
    builder.set_entity_bim(EntityId(1), wall).unwrap();
    builder.set_entity_bim(EntityId(2), slab).unwrap();
    builder.set_bim_definitions(definitions).unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder.finish().unwrap()
}
pub(crate) fn default_bim_database() -> DrawingDatabase {
    bim_database(definitions(), wall(), slab())
}
pub(crate) fn plain_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "A-WALL")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder.insert_entity(entity(1)).unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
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
/// The GlobalId decoder is the exact inverse of the pinned encoder.
#[test]
pub(crate) fn ifc_global_id_round_trips_through_the_encoder() {
    for value in [
        0u128,
        1,
        0x0123_4567_89ab_cdef_0123_4567_89ab_cdef,
        0xdead_beef_cafe_babe_0011_2233_4455_6677,
        u128::MAX,
    ] {
        let encoded = GlobalId(value).encode();
        assert_eq!(decode_global_id(&encoded), Some(value), "{encoded}");
        assert_eq!(
            GlobalId(decode_global_id(&encoded).unwrap()).encode(),
            encoded
        );
    }
    // Known vectors, independent of the encoder: 22 characters, MSB first,
    // the first one carrying only 2 bits.
    assert_eq!(decode_global_id("0000000000000000000000"), Some(0));
    assert_eq!(decode_global_id("0000000000000000000001"), Some(1));
    assert_eq!(decode_global_id("3$$$$$$$$$$$$$$$$$$$$$"), Some(u128::MAX));
    // The fixture's own GlobalId decodes and re-encodes to itself.
    assert_eq!(
        decode_global_id(FIXTURE_WALL_GLOBAL_ID)
            .map(GlobalId)
            .map(GlobalId::encode),
        Some(FIXTURE_WALL_GLOBAL_ID.to_string())
    );

    // Not a GlobalId: wrong length, a character outside the alphabet, and a
    // first character that would need a 129th bit.
    assert_eq!(decode_global_id(""), None);
    assert_eq!(decode_global_id("000000000000000000000"), None);
    assert_eq!(decode_global_id("00000000000000000000000"), None);
    assert_eq!(decode_global_id("4000000000000000000000"), None);
    assert_eq!(decode_global_id("000000000000000000000!"), None);
}
/// A database with no BIM data writes exactly what it wrote before this path
/// existed: the pinned bytes, one `IfcBuildingElementProxy`, no BIM entity.
#[test]
pub(crate) fn a_bim_free_database_exports_the_same_bytes_as_before() {
    let database = plain_database();
    let first = export(&database, &exporter());
    let second = export(&database, &exporter());
    assert_eq!(first.bytes, second.bytes, "the writer stays deterministic");

    // Pins captured from the writer *before* the BIM path existed.
    assert_eq!(first.bytes.len(), 2196);
    assert_eq!(fnv(&first.bytes), "ec72ad09a8420e2a991991a7fb3d804b");

    let text = text(&first);
    assert!(text.contains("IFCBUILDINGELEMENTPROXY"));
    for bim_entity in [
        "IFCBUILDINGSTOREY",
        "IFCWALL(",
        "IFCWALLTYPE",
        "IFCPROPERTYSET",
        "IFCMATERIAL",
        "IFCRELDEFINESBYTYPE",
        "IFCRELDEFINESBYPROPERTIES",
        "IFCRELASSOCIATESMATERIAL",
    ] {
        assert!(
            !text.contains(bim_entity),
            "a BIM-free database must not write {bim_entity}"
        );
    }
    assert_eq!(first.report.counts.exact, 1);
    assert_eq!(first.report.counts.converted, 0);
    assert_eq!(first.report.counts.dropped, 0);
    assert!(first.report.entries.is_empty());
    assert_eq!(first.report.completeness, Completeness::Complete);

    // The empty database keeps its own pinned bytes too.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let empty = builder.finish().unwrap();
    let out = export(&empty, &exporter());
    assert_eq!(out.bytes.len(), 1374);
    assert_eq!(fnv(&out.bytes), "c56f8cdb68e66d6e30a597da59c6658c");
}
/// Storeys, the category class, the type, the PSets and the material all land
/// in the file, and the pinned reader reads the result back.
#[test]
pub(crate) fn a_bim_database_writes_storeys_types_psets_and_materials() {
    let output = export(&default_bim_database(), &exporter());
    let text = text(&output);

    assert!(text.contains("IFCBUILDINGSTOREY"), "{text}");
    assert!(text.contains("'Level 0'"));
    assert!(text.contains("'Level 1'"));
    assert!(text.contains("IFCWALL("), "the wall keeps its category");
    assert!(text.contains("IFCSLAB("), "the slab keeps its category");
    assert!(text.contains("IFCWALLTYPE"));
    assert!(text.contains("IFCRELDEFINESBYTYPE"));
    assert!(text.contains("IFCPROPERTYSET"));
    assert!(text.contains("IFCRELDEFINESBYPROPERTIES"));
    assert!(text.contains("IFCMATERIAL("));
    assert!(text.contains("IFCRELASSOCIATESMATERIAL"));
    assert!(
        text.contains("'Concrete'"),
        "the material name is written as declared"
    );
    assert!(
        text.contains("IFCPROPERTYSINGLEVALUE('IsExternal'"),
        "{text}"
    );
    assert!(
        !text.contains("IFCBUILDINGELEMENTPROXY"),
        "both categories are writable, so no element falls back to a proxy"
    );
    // One material record, not one per occurrence: the executor de-duplicates
    // by name (an IfcMaterial carries no GlobalId in IFC4).
    assert_eq!(text.matches("=IFCMATERIAL(").count(), 1);

    // Storeys are written in (elevation, name) order.
    let storey_zero = text.find("'Level 0'").unwrap();
    let storey_one = text.find("'Level 1'").unwrap();
    assert!(storey_zero < storey_one);

    let report = &output.report;
    assert_eq!(report.counts.exact, 2, "two meshes, storeys are not meshes");
    assert_eq!(report.counts.dropped, 0, "{:?}", report.entries);
    assert!(report.entries.is_empty(), "{:?}", report.entries);
    assert_eq!(report.completeness, Completeness::Complete);

    // Self-consistency: the pinned reader reads the written bytes back and
    // finds both meshes. Not vendor acceptance.
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(2),
        bytes: Arc::from(output.bytes.clone().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let drawing = crate::IfcImporter::new()
        .import(&request, &|| false)
        .expect("the written IFC4 bytes are readable by the pinned reader");
    let meshes = drawing
        .database
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Mesh(_)))
        .count();
    assert_eq!(meshes, 2, "both meshes survive the roundtrip");
}
