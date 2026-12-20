//! HATCH boundary associativity (`71`/`97`/`330`) import/export round trip.
//!
//! The import test proves source handles are bound after the entity walk (not
//! during per-entity conversion) and a file with no handles never becomes
//! associated. The export test proves valid output handles are written into
//! groups 71/97/330 and survive a re-import.

use super::*;
use cad_domain::{
    HatchAssocPath, HatchAssociativity, HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags,
    HatchPatternType, HatchPlane, HatchStyle,
};

fn square_hatch_path() -> acadrust::entities::BoundaryPath {
    let corners = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
    let mut path = acadrust::entities::BoundaryPath::new();
    path.add_edge(acadrust::entities::BoundaryEdge::Polyline(
        acadrust::entities::PolylineEdge {
            vertices: corners
                .iter()
                .map(|(x, y)| acadrust::types::Vector3::new(*x, *y, 0.0))
                .collect(),
            is_closed: true,
        },
    ));
    path
}

fn acad_document(associative: bool, handles: bool) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let mut line = acadrust::entities::Line::new();
    line.start = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    line.end = acadrust::types::Vector3::new(10.0, 0.0, 0.0);
    let line_handle = doc
        .add_entity(acadrust::EntityType::Line(line))
        .expect("add boundary line");
    let mut hatch = acadrust::entities::Hatch::new();
    hatch.is_solid = true;
    let mut path = square_hatch_path();
    if handles {
        path.boundary_handles.push(line_handle);
    }
    hatch.is_associative = associative;
    hatch.paths.push(path);
    doc.add_entity(acadrust::EntityType::Hatch(Box::new(hatch)))
        .expect("add hatch");
    doc
}

fn import_doc(doc: &acadrust::CadDocument) -> ImportedDrawing {
    let bytes = acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("write synthetic DXF");
    AcadrustImporter::default()
        .import(&request(bytes), &|| false)
        .expect("import synthetic DXF")
}

fn imported_line_and_hatch(drawing: &ImportedDrawing) -> (EntityId, HatchGeometry, &[Diagnostic]) {
    let line = drawing
        .database
        .entities()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .expect("the imported boundary line");
    let hatch = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Hatch(hatch) => Some((**hatch).clone()),
            _ => None,
        })
        .expect("the imported hatch");
    (line.id, hatch, &drawing.report.diagnostics)
}

#[test]
fn import_binds_group_97_330_handles_to_imported_entity_ids() {
    let doc = acad_document(true, true);
    let drawing = import_doc(&doc);
    let (line_id, hatch, _) = imported_line_and_hatch(&drawing);
    let assoc = hatch
        .assoc()
        .expect("group 71/97/330 association is imported");
    assert_eq!(assoc.paths().len(), 1);
    assert_eq!(assoc.paths()[0].loop_index, 0);
    assert_eq!(assoc.paths()[0].boundaries, vec![line_id]);
}

#[test]
fn an_associative_flag_without_handles_does_not_fabricate_an_association() {
    // The DXF writer clears group 71 when there are no handles, so patch the
    // written record to `71 = 1` with an empty `97` list — the file shape this
    // test is about.
    let doc = acad_document(false, false);
    let bytes = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write synthetic DXF");
    let text = String::from_utf8(bytes)
        .expect("ASCII DXF")
        .replace("\r\n", "\n");
    let hatch_pos = text.find("\nHATCH\n").expect("HATCH record");
    let flag_rel = text[hatch_pos..].find("\n 71\n").expect("group 71");
    let value_pos = hatch_pos + flag_rel + "\n 71\n".len();
    assert_eq!(&text[value_pos..value_pos + 7], "     0\n");
    let mut patched = String::with_capacity(text.len());
    patched.push_str(&text[..value_pos]);
    patched.push_str("     1\n");
    patched.push_str(&text[value_pos + 7..]);
    let drawing = AcadrustImporter::default()
        .import(&request(patched.into_bytes()), &|| false)
        .expect("import patched DXF");
    let (_, hatch, diagnostics) = imported_line_and_hatch(&drawing);
    assert!(hatch.assoc().is_none());
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.hatch_assoc_no_handles"),
        "the missing handles are reported: {diagnostics:?}"
    );
}

#[test]
fn a_non_associative_source_hatch_imports_without_an_association() {
    let doc = acad_document(false, true);
    let drawing = import_doc(&doc);
    let (_, hatch, _) = imported_line_and_hatch(&drawing);
    assert!(hatch.assoc().is_none(), "group 71 = 0 means no association");
}

fn hatch_loop() -> HatchLoop {
    HatchLoop::new(
        vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
        vec![0.0; 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    )
}

fn database(assoc: Option<HatchAssociativity>) -> cad_db::DrawingDatabase {
    let mut builder = cad_db::DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let line = DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(7),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(7),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 4.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 1,
    };
    builder.insert_entity(line).unwrap();
    let hatch = HatchGeometry::new(
        vec![hatch_loop()],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .expect("fixture hatch");
    let hatch = hatch.with_associativity(assoc).expect("valid association");
    builder
        .insert_entity(DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(8),
                type_key: "AcDbHatch".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(8),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Hatch(Box::new(hatch)),
            draw_order: 2,
        })
        .unwrap();
    builder.finish().unwrap()
}

#[test]
fn export_writes_groups_71_97_330_for_valid_handles_and_round_trips() {
    let db = database(Some(HatchAssociativity::new(vec![HatchAssocPath::new(
        0,
        vec![EntityId(7)],
    )])));
    let request = crate::export::ExportRequest {
        database: &db,
        document_id: DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        limits: crate::export::ExportLimits::default(),
        units: None,
        acis_version: crate::export::AcisVersion::default(),
        dxf_target: crate::export::DxfTarget::default(),
    };
    let (bytes, report) = crate::export::export(&request).expect("export succeeds");
    let parsed = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("parse exported DXF");
    let hatch = parsed
        .model_space_entities()
        .find_map(|entity| match entity {
            acadrust::EntityType::Hatch(hatch) => Some(hatch),
            _ => None,
        })
        .expect("exported HATCH");
    assert!(hatch.is_associative, "group 71 is written as 1");
    assert_eq!(hatch.paths[0].boundary_handles.len(), 1, "group 97 count");
    assert_ne!(
        hatch.paths[0].boundary_handles[0],
        acadrust::types::Handle::NULL,
        "group 330 names a real exported handle"
    );
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code == "export.hatch_association_partial"),
        "the valid boundary handle is not reported as lost: {:?}",
        report.entries
    );

    let drawing = AcadrustImporter::default()
        .import(&request_with_bytes(bytes), &|| false)
        .expect("re-import");
    let (line_id, reimported, _) = imported_line_and_hatch(&drawing);
    assert_eq!(
        reimported.assoc().expect("association round trips").paths()[0].boundaries,
        vec![line_id]
    );
}

#[test]
fn export_reports_a_boundary_entity_without_an_exported_handle() {
    let db = database(Some(HatchAssociativity::new(vec![HatchAssocPath::new(
        0,
        vec![EntityId(99)],
    )])));
    let request = crate::export::ExportRequest {
        database: &db,
        document_id: DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        limits: crate::export::ExportLimits::default(),
        units: None,
        acis_version: crate::export::AcisVersion::default(),
        dxf_target: crate::export::DxfTarget::default(),
    };
    let (bytes, report) = crate::export::export(&request).expect("export succeeds");
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.code == "export.hatch_association_partial"),
        "the missing boundary handle is reported: {:?}",
        report.entries
    );
    let parsed = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes))
        .expect("reader")
        .read()
        .expect("parse exported DXF");
    let hatch = parsed
        .model_space_entities()
        .find_map(|entity| match entity {
            acadrust::EntityType::Hatch(hatch) => Some(hatch),
            _ => None,
        })
        .expect("exported HATCH");
    assert!(!hatch.is_associative, "no handle -> group 71 stays 0");
    assert!(hatch.paths[0].boundary_handles.is_empty());
}

fn request_with_bytes(bytes: Vec<u8>) -> ImportRequest {
    ImportRequest {
        bytes: Arc::from(bytes.into_boxed_slice()),
        ..request(Vec::new())
    }
}
