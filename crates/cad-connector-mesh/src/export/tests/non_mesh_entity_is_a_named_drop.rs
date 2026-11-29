#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn non_mesh_entity_is_a_named_drop() {
    let line = entity(
        2,
        "AcDbLine",
        SemanticGeometry::Line {
            start: Point3::default(),
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
    );
    let database = database(vec![
        entity(1, "TestMesh", SemanticGeometry::Mesh(quad(None))),
        line,
    ]);
    let output = export_output(MeshFormat::Off, &database);
    let entry = output
        .report
        .entries
        .iter()
        .find(|entry| entry.code == "export.mesh.unsupported_geometry")
        .expect("the Line must be reported as unsupported geometry");
    assert_eq!(entry.status, SupportStatus::Unsupported);
    assert_eq!(entry.object, Some(ObjectId(2)));
    assert_eq!(entry.type_key.as_deref(), Some("AcDbLine"));
    assert!(entry.message.contains("Line"));
    assert!(matches!(
        output.report.completeness,
        Completeness::Missing(_)
    ));
    assert_eq!(output.report.counts.dropped, 1);
}
pub(crate) fn assert_space_is_not_exported(space: SpaceId) {
    let offset = Point3 {
        x: 500.0,
        y: 0.0,
        z: 0.0,
    };
    let database = database(vec![
        entity(1, "ModelMesh", SemanticGeometry::Mesh(quad(None))),
        in_space(
            entity(
                2,
                "OffModelMesh",
                SemanticGeometry::Mesh(translated(quad(None), offset)),
            ),
            space,
        ),
    ]);
    let output = export_output(MeshFormat::Ply, &database);
    let entry = output
        .report
        .entries
        .iter()
        .find(|entry| entry.code == "export.ply.space_not_exported")
        .expect("geometry outside model space must be a named drop");
    assert_eq!(entry.status, SupportStatus::Unsupported);
    assert_eq!(entry.object, Some(ObjectId(2)));
    assert_eq!(entry.type_key.as_deref(), Some("OffModelMesh"));
    assert!(entry.message.contains("outside model space"));
    assert_eq!(output.report.counts.exact, 1);
    assert_eq!(output.report.counts.dropped, 1);
    assert!(matches!(
        output.report.completeness,
        Completeness::Missing(_)
    ));

    // The dropped geometry must not leak into the written vertices.
    let drawing = import(&output.bytes, &PlyImporter::new());
    let mesh = one_mesh(&drawing);
    assert_eq!(mesh.vertices.len(), 4);
    assert!(mesh.vertices.iter().all(|vertex| vertex.x <= 1.0));
}
#[test]
pub(crate) fn block_space_mesh_is_a_named_drop() {
    assert_space_is_not_exported(SpaceId::Block(BlockId(1)));
}
#[test]
pub(crate) fn paper_space_mesh_is_a_named_drop() {
    assert_space_is_not_exported(SpaceId::Paper(LayoutId(1)));
}
pub(crate) fn body(mesh: Mesh) -> SemanticGeometry {
    SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Sheet,
        exact: BodyExact::Unavailable {
            reason: "test body".into(),
        },
        display: BodyDisplay {
            mesh,
            edges: Vec::new(),
            tolerance: None,
            precision: Precision::Unknown,
            completeness: Completeness::Complete,
        },
    }))
}
#[test]
pub(crate) fn body_display_mesh_is_exported() {
    let database = database(vec![entity(1, "AcDbSurface", body(quad(None)))]);
    let output = export_output(MeshFormat::StlBinary, &database);
    assert_eq!(output.report.counts.exact, 1);
    assert_eq!(output.report.completeness, Completeness::Complete);
    assert!(!output
        .report
        .entries
        .iter()
        .any(|entry| entry.code == "export.mesh.empty_mesh"));
}
#[test]
pub(crate) fn empty_mesh_and_empty_body_share_the_empty_mesh_code() {
    let database = database(vec![
        entity(1, "AcDbSurface", body(Mesh::default())),
        entity(2, "EmptyMesh", SemanticGeometry::Mesh(Mesh::default())),
        entity(3, "ModelMesh", SemanticGeometry::Mesh(quad(None))),
    ]);
    let output = export_output(MeshFormat::StlBinary, &database);
    let empty_entries: Vec<(String, Option<ObjectId>)> = output
        .report
        .entries
        .iter()
        .filter(|entry| entry.code.starts_with("export.mesh."))
        .map(|entry| (entry.code.clone(), entry.object))
        .collect();
    assert_eq!(
        empty_entries,
        vec![
            ("export.mesh.empty_mesh".to_string(), Some(ObjectId(1))),
            ("export.mesh.empty_mesh".to_string(), Some(ObjectId(2))),
        ],
        "empty Mesh and empty Body3d must share one code"
    );
    assert_eq!(output.report.counts.exact, 1);
    assert_eq!(output.report.counts.dropped, 2);
    assert!(matches!(
        output.report.completeness,
        Completeness::Missing(_)
    ));
}
#[test]
pub(crate) fn triangle_limit_refuses_by_name() {
    let database = mesh_database(quad(None));
    let task = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: None,
        space: ExportSpace::Model,
        limits: ExportLimits {
            max_output_triangles: 1,
            ..ExportLimits::default()
        },
    };
    let error = MeshExporter::new(MeshFormat::Ply, &DESCRIPTOR_PLY)
        .export("ply", &task)
        .unwrap_err();
    assert!(
        error.to_string().contains("export.ply.limits:"),
        "unexpected error: {error}"
    );
}
#[test]
pub(crate) fn entity_limit_refuses_by_name() {
    let database = mesh_database(quad(None));
    let task = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: None,
        space: ExportSpace::Model,
        limits: ExportLimits {
            max_output_entities: 0,
            ..ExportLimits::default()
        },
    };
    let error = MeshExporter::new(MeshFormat::StlBinary, &DESCRIPTOR_STL)
        .export("stl", &task)
        .unwrap_err();
    assert!(
        error.to_string().contains("export.stl.limits:"),
        "unexpected error: {error}"
    );
}
#[test]
pub(crate) fn triangle_limit_is_checked_before_copying_each_mesh() {
    let database = database(vec![
        entity(1, "FirstMesh", SemanticGeometry::Mesh(quad(None))),
        entity(2, "SecondMesh", SemanticGeometry::Mesh(quad(None))),
    ]);
    let task = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: None,
        space: ExportSpace::Model,
        limits: ExportLimits {
            max_output_triangles: 3,
            ..ExportLimits::default()
        },
    };
    let error = MeshExporter::new(MeshFormat::Off, &DESCRIPTOR_OFF)
        .export("off", &task)
        .unwrap_err();
    assert!(
        error.to_string().contains("export.off.limits:"),
        "unexpected error: {error}"
    );
    assert!(
        matches!(error, CadError::InvalidInput(_)),
        "over-budget documents must be refused"
    );
}
#[test]
pub(crate) fn empty_document_is_refused_for_every_format() {
    let database = database(Vec::new());
    for format in [
        MeshFormat::StlBinary,
        MeshFormat::StlAscii,
        MeshFormat::Obj,
        MeshFormat::Ply,
        MeshFormat::Off,
    ] {
        let error = MeshExporter::new(format, descriptor(format))
            .export(format.format_id(), &job(&database))
            .unwrap_err();
        let expected = format!("export.{}.no_geometry:", format.format_id());
        assert!(
            error.to_string().contains(&expected),
            "{} must refuse an empty document, got: {error}",
            format.format_id()
        );
        assert!(
            matches!(error, CadError::Unsupported(_)),
            "{} must report unsupported, got: {error}",
            format.format_id()
        );
    }
}
#[test]
pub(crate) fn obj_reports_normals_dropped_when_they_are_incomplete() {
    let mut without_normals = quad(None);
    without_normals.normals.clear();
    let database = database(vec![
        entity(1, "WithNormals", SemanticGeometry::Mesh(quad(None))),
        entity(2, "WithoutNormals", SemanticGeometry::Mesh(without_normals)),
    ]);
    let output = export_output(MeshFormat::Obj, &database);
    let entry = output
        .report
        .entries
        .iter()
        .find(|entry| entry.code == "export.obj.normals_dropped")
        .expect("incomplete normals must be reported");
    assert_eq!(entry.status, SupportStatus::Partial);
    assert!(entry.message.contains("normal"));
    assert!(matches!(
        output.report.completeness,
        Completeness::Partial(_)
    ));
    let text = String::from_utf8(output.bytes).expect("OBJ is UTF-8");
    assert!(
        !text.lines().any(|line| line.starts_with("vn ")),
        "no vn line may be written when the normal set is incomplete"
    );
}
#[test]
pub(crate) fn stl_exact_count_excludes_meshes_with_dropped_facets() {
    let mesh = Mesh {
        vertices: vec![
            Point3::default(),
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
        // The second facet repeats an index and is a zero-area triangle.
        triangles: vec![[0, 1, 2], [0, 1, 1]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let database = mesh_database(mesh);
    let output = export_output(MeshFormat::StlBinary, &database);
    assert_eq!(output.report.counts.exact, 0);
    assert_eq!(output.report.counts.dropped, 1);
    assert!(matches!(
        output.report.completeness,
        Completeness::Missing(_)
    ));
    let facets = u32::from_le_bytes(output.bytes[80..84].try_into().expect("4-byte facet count"));
    assert_eq!(facets, 1, "the degenerate facet must not be written");
}
#[test]
pub(crate) fn mismatched_format_id_is_refused() {
    let database = mesh_database(quad(None));
    let error = MeshExporter::new(MeshFormat::StlBinary, &DESCRIPTOR_STL)
        .export("obj", &job(&database))
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("export.obj.mismatched_descriptor"),
        "unexpected error: {error}"
    );
}
#[test]
pub(crate) fn units_are_reported_as_notes() {
    let database = mesh_database(quad(None));
    let known_units = UnitContext::from_meter();
    let task = ExportJob {
        database: &database,
        document_id: DocumentId(1),
        units: Some(&known_units),
        space: ExportSpace::Model,
        limits: ExportLimits::default(),
    };
    let with_units = MeshExporter::new(MeshFormat::Obj, &DESCRIPTOR_OBJ)
        .export("obj", &task)
        .unwrap();
    assert!(with_units
        .report
        .entries
        .iter()
        .any(|entry| entry.code == "export.obj.units_not_stored"
            && entry.status == SupportStatus::Unverified));
    assert_eq!(with_units.report.completeness, Completeness::Complete);

    let unknown = export_output(MeshFormat::Obj, &database);
    assert!(unknown
        .report
        .entries
        .iter()
        .any(|entry| entry.code == "export.obj.units_unknown"
            && entry.status == SupportStatus::Unverified));
}
