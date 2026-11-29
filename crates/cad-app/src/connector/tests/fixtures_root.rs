#![allow(unused_imports, unused_macros)]
use super::*;

#[allow(dead_code)] // used only by the full-build cases
pub(crate) fn fixtures_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}
#[allow(dead_code)] // used only by the full-build cases
pub(crate) fn fixture(relative: &str) -> Vec<u8> {
    std::fs::read(fixtures_root().join(relative)).expect("fixture is committed")
}
#[allow(dead_code)] // used only by the full-build cases
pub(crate) fn request(bytes: Vec<u8>) -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: cad_connector_core::ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}
pub(crate) fn one_line_db() -> cad_db::DrawingDatabase {
    use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
    use cad_domain::{EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                end: Point3 {
                    x: 5.0,
                    y: 0.0,
                    z: 0.0,
                },
            },
            draw_order: 0,
        })
        .unwrap();
    builder.finish().unwrap()
}
/// A one-triangle model-space mesh on layer `0`, the smallest database every
/// mesh/IFC/SKP writer accepts (same minimal pattern as
/// `cad-connector-core::mesh_import`).
pub(crate) fn triangle_db() -> cad_db::DrawingDatabase {
    use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
    use cad_domain::{
        EntityId, LayerId, Mesh, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    };
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "TestMesh".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Mesh(Mesh {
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
                normals: vec![normal; 3],
                face_sources: Vec::new(),
                colors: Vec::new(),
                uvs: Vec::new(),
                texture: None,
                pbr: None,
            }),
            draw_order: 0,
        })
        .unwrap();
    builder.finish().unwrap()
}
/// Every fixture must be claimed by the same lane the old `detect_format`
/// decision named, so the registry is the dispatch authority and the enum is
/// only a helper.
#[cfg(feature = "formats-all")]
#[test]
pub(crate) fn committed_fixtures_route_to_the_expected_connector() {
    let registry = ConnectorRegistry::builtin();
    // (fixture, expected descriptor id, expected detect_format answer)
    let cases: &[(&str, &str, DrawingFormat)] = &[
        ("dwg/synthetic-four-lines.dwg", "dwg", DrawingFormat::Dwg),
        ("dxf/synthetic-acis-cube.dxf", "dxf", DrawingFormat::Dxf),
        ("ifc/synthetic-wall.ifc", "ifc", DrawingFormat::Ifc),
        ("stl/synthetic-quad.stl", "stl", DrawingFormat::Stl),
        ("stl/synthetic-quad-binary.stl", "stl", DrawingFormat::Stl),
        ("ply/synthetic-attrs-ascii.ply", "ply", DrawingFormat::Ply),
        ("off/synthetic-quad-triangle.off", "off", DrawingFormat::Off),
        ("dgn/smalltest.dgn", "dgn", DrawingFormat::Dgn),
        // DGN V8 is an OLE container: the DGN adapter's sniff must win over
        // the RVT lane.
        ("dgn/test_dgnv8.dgn", "dgn", DrawingFormat::Ole),
        (
            "rvt/upstream-metadata-scaffold-2024-no-geometry.rvt",
            "rvt",
            DrawingFormat::Ole,
        ),
    ];
    for (relative, expected_id, expected_format) in cases {
        let bytes = fixture(relative);
        assert_eq!(
            detect_format(&bytes),
            *expected_format,
            "{relative}: the shared detector changed"
        );
        let descriptor = registry
            .route(&bytes)
            .unwrap_or_else(|| panic!("{relative}: no connector claimed the bytes"));
        assert_eq!(descriptor.id, *expected_id, "{relative}");
    }

    // SKP: the repository has no committed `.skp` model (only a SOURCE.md
    // explaining the licensing boundary), so the probe is exercised on the
    // synthetic header the dispatcher tests use. NOT a real-model claim.
    let mut header = vec![
        0xFF,
        0xFE,
        0xFF,
        "SketchUp Model".encode_utf16().count() as u8,
    ];
    for unit in "SketchUp Model".encode_utf16() {
        header.extend_from_slice(&unit.to_le_bytes());
    }
    header.extend_from_slice(&[0xFF, 0xFE, 0xFF, 9]);
    for unit in "{17.3.116}".encode_utf16() {
        header.extend_from_slice(&unit.to_le_bytes());
    }
    header.extend_from_slice(&[0u8; 16]);
    assert_eq!(registry.route(&header).map(|d| d.id), Some("skp"));
}
#[cfg(feature = "formats-all")]
#[test]
pub(crate) fn unknown_bytes_are_the_single_unsupported_input_refusal() {
    let registry = ConnectorRegistry::builtin();
    assert!(registry.route(b"glTF\x02\x00\x00\x00").is_none());
    let error = registry
        .import(
            &request(b"not a drawing".to_vec()),
            &|| false,
            &cad_connector_core::NoopProgress,
        )
        .err()
        .expect("unknown bytes are refused");
    match error {
        CadError::CorruptData(message) => {
            assert_eq!(message, crate::import::UNSUPPORTED_INPUT)
        }
        other => panic!("expected CorruptData, got {other:?}"),
    }
}
#[cfg(feature = "formats-gltf")]
#[test]
pub(crate) fn gltf_bytes_route_like_the_shared_detector() {
    // The registry owns dispatch and `detect_format` is only a helper; a glTF
    // document must not be claimed by one and called unknown by the other.
    let registry = ConnectorRegistry::builtin();
    let json = br#"{"asset":{"version":"2.0"}}"#;
    assert_eq!(detect_format(json), DrawingFormat::Gltf);
    assert_eq!(registry.route(json).map(|d| d.id), Some("gltf"));

    let mut glb = b"glTF".to_vec();
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&12u32.to_le_bytes());
    assert_eq!(detect_format(&glb), DrawingFormat::Gltf);
    assert_eq!(registry.route(&glb).map(|d| d.id), Some("gltf"));
}
#[cfg(any(feature = "formats-dgn", feature = "formats-rvt"))]
#[test]
pub(crate) fn ole_sniff_happens_after_the_file_size_limit() {
    let registry = ConnectorRegistry::builtin();
    let mut request = request(fixture("dgn/test_dgnv8.dgn"));
    request.limits.max_file_bytes = 8;
    let error = registry
        .import(&request, &|| false, &cad_connector_core::NoopProgress)
        .err()
        .expect("the OLE container is over the limit");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
}
#[cfg(feature = "formats-all")]
#[test]
pub(crate) fn unimplemented_export_keys_refuse_by_name() {
    let registry = ConnectorRegistry::builtin();
    let database = one_line_db();
    let job = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: None,
        space: cad_connector_core::ExportSpace::Model,
        limits: cad_connector_core::ExportLimits::default(),
    };
    let settings = ExportSettings::default();
    for (id, code) in [
        ("step", "export.step.not_implemented"),
        ("dgn", "export.dgn.not_implemented"),
        ("rvt", "export.rvt.not_implemented"),
    ] {
        assert!(
            registry
                .descriptor(id)
                .is_some_and(|descriptor| descriptor.export.is_none()),
            "{id} must not declare an export capability this build cannot honour"
        );
        match registry.export(id, &job, &settings) {
            Ok(_) => panic!("{id} must not silently succeed"),
            Err(CadError::Unsupported(message)) => {
                assert!(
                    message.contains(code),
                    "{id} refusal must name {code}: {message}"
                );
                assert!(
                    message.contains("writer is not wired in this build"),
                    "{id} refusal must say why: {message}"
                );
            }
            Err(other) => panic!("{id}: expected Unsupported, got {other:?}"),
        }
    }
    match registry.export("not-a-format", &job, &settings) {
        Err(CadError::Unsupported(message)) => assert!(
            message.contains("export.unknown_format: not-a-format"),
            "{message}"
        ),
        other => panic!("expected an unknown-format refusal, got {other:?}"),
    }
}
#[test]
pub(crate) fn dxf_export_goes_through_the_acadrust_adapter() {
    let registry = ConnectorRegistry::builtin();
    let database = one_line_db();
    let job = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: None,
        space: cad_connector_core::ExportSpace::Model,
        limits: cad_connector_core::ExportLimits::default(),
    };
    let output = registry
        .export("dxf", &job, &ExportSettings::default())
        .expect("the DXF writer is wired");
    assert!(!output.bytes.is_empty());
    assert_eq!(output.report.connector, "dxf");
    assert_eq!(
        output.report.direction,
        cad_connector_core::ReportDirection::Export
    );
}
/// Every read-only descriptor must be a **named** refusal.
///
/// A descriptor with `export: None` has no writer, so `export(id)` must fail
/// with `export.<id>.not_implemented` instead of falling through to
/// `export.unknown_format` (which would imply the format merely does not
/// exist). The registry derives that refusal from the connector id, so the
/// table invariant is what makes it structural: an empty export slice means a
/// read-only descriptor, and every such id is answerable by name.
#[cfg(feature = "formats-all")]
#[test]
pub(crate) fn every_descriptor_without_a_writer_is_a_named_refusal() {
    let registry = ConnectorRegistry::builtin();
    assert_eq!(registry.descriptors().count(), 12);
    let mut read_only = Vec::new();
    for connector in &registry.connectors {
        let id = connector.descriptor.id;
        assert_eq!(
            connector.exports.is_empty(),
            connector.descriptor.export.is_none(),
            "{id}: a descriptor without a writer must have no export key, and \
             vice versa"
        );
        if connector.descriptor.export.is_none() {
            read_only.push(id);
        }
    }

    let database = one_line_db();
    let job = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: None,
        space: cad_connector_core::ExportSpace::Model,
        limits: cad_connector_core::ExportLimits::default(),
    };
    for id in read_only {
        match registry.export(id, &job, &ExportSettings::default()) {
            Err(CadError::Unsupported(message)) => {
                assert!(
                    message.contains(&format!("export.{id}.not_implemented")),
                    "{id} must refuse by its own name: {message}"
                );
                assert!(
                    !message.contains("export.unknown_format"),
                    "{id} must not look like an unknown format: {message}"
                );
            }
            other => panic!("{id}: expected a named refusal, got {other:?}"),
        }
    }
}
#[cfg(feature = "formats-all")]
#[test]
pub(crate) fn every_descriptor_is_listed_once() {
    let registry = ConnectorRegistry::builtin();
    let mut ids: Vec<&'static str> = registry.descriptors().map(|d| d.id).collect();
    assert_eq!(ids.len(), 12, "descriptors: {ids:?}");
    ids.sort_unstable();
    let mut unique = ids.clone();
    unique.dedup();
    assert_eq!(unique.len(), 12, "duplicate ids in {ids:?}");
    for id in [
        "dwg", "dxf", "step", "ifc", "dgn", "rvt", "skp", "obj", "stl", "ply", "off", "gltf",
    ] {
        assert!(unique.contains(&id), "missing descriptor {id}: {unique:?}");
        assert!(
            registry.descriptor(id).is_some(),
            "descriptor({id}) is None"
        );
    }
    // Every export key names a registered descriptor, and a read-only
    // connector is never an export lane.
    for connector in &registry.connectors {
        for lane in connector.exports {
            assert!(
                registry.descriptor(lane.format_id).is_some(),
                "{} has no descriptor",
                lane.format_id
            );
            assert!(
                connector.descriptor.export.is_some(),
                "{} is a lane on a connector that declares no export capability",
                lane.format_id
            );
        }
        if connector.descriptor.export.is_none() {
            assert!(
                connector.exports.is_empty(),
                "{} declares no writer but carries an export key",
                connector.descriptor.id
            );
        }
    }
}
