#![allow(unused_imports, unused_macros)]
use super::*;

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
pub(crate) fn entity(id: u128, type_key: &str, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: 0,
    }
}
pub(crate) fn database(entities: Vec<DbEntity>) -> DrawingDatabase {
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
    for row in entities {
        builder.insert_entity(row).unwrap();
    }
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder.finish().unwrap()
}
pub(crate) fn triangle_database() -> DrawingDatabase {
    database(vec![entity(
        1,
        "TestMesh",
        SemanticGeometry::Mesh(triangle_mesh()),
    )])
}
/// A sheet body whose display cache carries `edges` (empty = edge-less).
pub(crate) fn display_body(mesh: Mesh, edges: Vec<Vec<Point3>>) -> SemanticGeometry {
    SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Sheet,
        exact: BodyExact::Unavailable {
            reason: "test body".into(),
        },
        display: BodyDisplay {
            mesh,
            edges,
            tolerance: None,
            precision: Precision::Unknown,
            completeness: Completeness::Complete,
        },
    }))
}
/// A wire body: stored edges only, no display triangles.
pub(crate) fn wire_body(edges: Vec<Vec<Point3>>) -> SemanticGeometry {
    SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Wire,
        exact: BodyExact::Unavailable {
            reason: "test wire body".into(),
        },
        display: BodyDisplay {
            mesh: Mesh::default(),
            edges,
            tolerance: None,
            precision: Precision::Unknown,
            completeness: Completeness::Partial(vec!["edges only".into()]),
        },
    }))
}
/// Two stored edge polylines: 3 segments + 1 segment = 4 stored segments.
pub(crate) fn stored_edges() -> Vec<Vec<Point3>> {
    vec![
        vec![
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
                x: 1.0,
                y: 1.0,
                z: 0.0,
            },
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        ],
        vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.5,
            },
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.5,
            },
        ],
    ]
}
pub(crate) fn job<'a>(
    database: &'a DrawingDatabase,
    units: Option<&'a UnitContext>,
) -> ExportJob<'a> {
    ExportJob {
        database,
        document_id: DocumentId(1),
        units,
        space: ExportSpace::Model,
        limits: ExportLimits::default(),
    }
}
pub(crate) fn export(database: &DrawingDatabase, units: &UnitContext) -> ExportOutput {
    exporter()
        .export("ifc", &job(database, Some(units)))
        .expect("a triangle model exports")
}
/// The written file is IFC4 Part 21 with the spatial root and a tessellated
/// face set, and the report says one mesh was written exactly.
#[test]
pub(crate) fn a_triangle_exports_as_an_ifc4_spatial_structure_with_a_face_set() {
    let units = UnitContext::from_meter();
    let database = triangle_database();
    let output = export(&database, &units);
    let text = std::str::from_utf8(&output.bytes).expect("IFC is ASCII");
    assert!(
        text.starts_with("ISO-10303-21;"),
        "{}",
        &text[..40.min(text.len())]
    );
    assert!(text.contains("FILE_SCHEMA(('IFC4'))"), "the schema is IFC4");
    assert!(text.contains("IFCPROJECT"));
    assert!(text.contains("IFCBUILDING"));
    assert!(text.contains("IFCBUILDINGELEMENTPROXY"));
    assert!(text.contains("IFCTRIANGULATEDFACESET"));
    assert!(text.contains("'TestMesh'"), "the type key names the object");

    let report = &output.report;
    assert_eq!(report.connector, "ifc");
    assert_eq!(report.direction, ReportDirection::Export);
    assert_eq!(report.level, FidelityLevel::L1);
    assert_eq!(report.counts.exact, 1);
    assert_eq!(report.counts.converted, 0);
    assert_eq!(report.counts.dropped, 0);
    assert_eq!(report.counts.bytes, output.bytes.len());
    assert!(report.entries.is_empty());
    assert!(report.capabilities.is_empty());
    assert_eq!(report.completeness, Completeness::Complete);
}
/// Self-consistency only: the pinned reader reads the bytes back with the same
/// triangle count. Not vendor acceptance, not a golden file.
#[test]
pub(crate) fn the_written_bytes_round_trip_through_the_pinned_reader() {
    let units = UnitContext::from_meter();
    let database = triangle_database();
    let output = export(&database, &units);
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
    let meshes: Vec<&Mesh> = drawing
        .database
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some(mesh),
            _ => None,
        })
        .collect();
    assert_eq!(
        meshes.len(),
        1,
        "one IfcBuildingElementProxy carries the one mesh"
    );
    assert_eq!(meshes[0].triangles.len(), 1, "the triangle survives");
    assert_eq!(meshes[0].vertices.len(), 3);
}
/// An unknown source unit is a named refusal, never an assumed millimetre.
#[test]
pub(crate) fn unknown_units_are_refused_by_name() {
    let database = triangle_database();
    let drawing_units = UnitContext::drawing_units();
    let error = exporter()
        .export("ifc", &job(&database, Some(&drawing_units)))
        .expect_err("drawing units are not a length");
    match error {
        CadError::Unsupported(message) => assert!(
            message.starts_with("export.ifc.units_unknown"),
            "expected the stable refusal code, got: {message}"
        ),
        other => panic!("expected Unsupported, got {other:?}"),
    }

    let error = exporter()
        .export("ifc", &job(&database, None))
        .expect_err("a missing context is not a length");
    match error {
        CadError::Unsupported(message) => assert!(
            message.starts_with("export.ifc.units_unknown"),
            "expected the stable refusal code, got: {message}"
        ),
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
/// Non-mesh geometry is dropped with its own stable code and makes the report
/// `Missing`; the file itself is still a valid empty IFC4 project.
#[test]
pub(crate) fn a_line_is_reported_dropped_and_the_report_is_missing() {
    let units = UnitContext::from_meter();
    let database = database(vec![entity(
        1,
        "AcDbLine",
        SemanticGeometry::Line {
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
    )]);
    let output = export(&database, &units);
    let report = &output.report;
    assert_eq!(report.counts.exact, 0);
    assert_eq!(report.counts.converted, 0);
    assert_eq!(report.counts.dropped, 1);
    assert_eq!(report.entries.len(), 1);
    let entry = &report.entries[0];
    assert_eq!(entry.code, UNSUPPORTED_GEOMETRY);
    assert_eq!(entry.status, SupportStatus::Unsupported);
    assert_eq!(entry.object, Some(ObjectId(1)));
    assert_eq!(entry.type_key.as_deref(), Some("AcDbLine"));
    assert_eq!(entry.direction, ReportDirection::Export);
    assert!(matches!(&report.completeness, Completeness::Missing(reasons) if reasons.len() == 1));
    let text = std::str::from_utf8(&output.bytes).expect("IFC is ASCII");
    assert!(text.starts_with("ISO-10303-21;"));
    assert!(text.contains("IFCPROJECT"));
}
/// Source units are converted to SI metres once, at the export boundary.
#[test]
pub(crate) fn millimetre_coordinates_are_written_in_metres() {
    let mut mesh = triangle_mesh();
    for vertex in &mut mesh.vertices {
        vertex.x *= 1000.0;
        vertex.y *= 1000.0;
    }
    let database = database(vec![entity(1, "TestMesh", SemanticGeometry::Mesh(mesh))]);
    let units = UnitContext {
        source: Unit::Millimeter,
        ..UnitContext::from_meter()
    };
    let output = export(&database, &units);
    let text = std::str::from_utf8(&output.bytes).expect("IFC is ASCII");
    assert!(
        text.contains("(1.,0.,0.)"),
        "1000 mm is written as 1 m; got:\n{text}"
    );
}
/// The same database always produces byte-identical output: no clock, no uuid.
#[test]
pub(crate) fn exporting_twice_is_byte_identical() {
    let units = UnitContext::from_meter();
    let database = triangle_database();
    let first = export(&database, &units);
    let second = export(&database, &units);
    assert_eq!(first.bytes, second.bytes);
    assert_eq!(first.report.counts.exact, second.report.counts.exact);
}
/// A registry key this writer does not produce is refused by name.
#[test]
pub(crate) fn a_mismatched_format_id_is_refused_by_name() {
    let units = UnitContext::from_meter();
    let database = triangle_database();
    let error = exporter()
        .export("stl", &job(&database, Some(&units)))
        .expect_err("an IFC writer must not accept another key");
    match error {
        CadError::Unsupported(message) => assert_eq!(
            message,
            "export.stl.mismatched_descriptor: exporter writes ifc"
        ),
        other => panic!("expected Unsupported, got {other:?}"),
    }
}
/// A mesh with no triangle is a named drop, not an empty success.
#[test]
pub(crate) fn a_triangleless_mesh_is_reported_dropped() {
    let units = UnitContext::from_meter();
    let database = database(vec![entity(
        1,
        "TestMesh",
        SemanticGeometry::Mesh(Mesh::default()),
    )]);
    let output = export(&database, &units);
    assert_eq!(output.report.counts.dropped, 1);
    assert_eq!(output.report.entries[0].code, EMPTY_MESH);
    assert!(matches!(
        output.report.completeness,
        Completeness::Missing(_)
    ));
}
/// Per-vertex colours and normals cannot ride on an `IfcTriangulatedFaceSet`:
/// the mesh is still written, and each attribute is reported once by kind so the
/// verdict is `Partial` instead of a clean `Complete`.
#[test]
pub(crate) fn a_mesh_with_colours_and_normals_writes_but_reports_both_losses() {
    let units = UnitContext::from_meter();
    let mut mesh = triangle_mesh();
    let normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    mesh.normals = vec![normal; 3];
    mesh.colors = vec![[200, 10, 10]; 3];
    let database = database(vec![entity(1, "TestMesh", SemanticGeometry::Mesh(mesh))]);
    let output = export(&database, &units);
    let report = &output.report;
    assert_eq!(report.counts.exact, 1, "the geometry itself is written");
    assert_eq!(report.counts.dropped, 0, "nothing is missing from the file");
    assert_eq!(report.entries.len(), 2, "{:?}", report.entries);
    let codes: Vec<&str> = report.entries.iter().map(|e| e.code.as_str()).collect();
    assert!(codes.contains(&COLORS_DROPPED), "{codes:?}");
    assert!(codes.contains(&NORMALS_DROPPED), "{codes:?}");
    for entry in &report.entries {
        assert_eq!(entry.status, SupportStatus::Partial);
        assert_eq!(entry.object, None, "one entry per kind, not per entity");
    }
    assert!(matches!(
        &report.completeness,
        Completeness::Partial(reasons) if reasons.len() == 2
    ));
    let text = std::str::from_utf8(&output.bytes).expect("IFC is ASCII");
    assert!(text.contains("IFCTRIANGULATEDFACESET"));
}
