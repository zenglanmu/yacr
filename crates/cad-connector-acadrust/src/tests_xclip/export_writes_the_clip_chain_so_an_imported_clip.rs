#![allow(unused_imports, unused_macros)]
use super::*;
use std::io::Cursor;

#[test]
pub(crate) fn export_writes_the_clip_chain_so_an_imported_clip_round_trips() {
    // This test used to assert the loss: the exporter wrote no INSERT at all, so
    // a stored XCLIP had nowhere to go (`export.xclip_clip_dropped`). Block
    // references are now written as real INSERT records, and a representable
    // clip is written as its ACAD_FILTER/SPATIAL/SPATIAL_FILTER chain.
    let doc = clipped_insert_document(
        "CLIPPED",
        [10.0, 20.0],
        Some((&[[8.0, 18.0], [12.0, 22.0]], true)),
    );
    let imported = import_document(&doc);
    let before = model_insert_clip(&imported).expect("precondition: the source clip is read");
    assert_eq!(before.vertices, vec![[-2.0, -2.0], [2.0, 2.0]]);

    let (bytes, report) = crate::export::export(&crate::export::ExportRequest {
        database: &imported.database,
        document_id: DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the drawing exports");

    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.xclip_clip_dropped"),
        "the clip is written, so no clip loss may be reported: {:?}",
        report.entries
    );
    let text = std::str::from_utf8(&bytes).expect("ASCII DXF is valid UTF-8");
    for marker in ["INSERT", "SPATIAL_FILTER", "ACAD_FILTER", "SPATIAL"] {
        assert!(
            text.contains(marker),
            "the chain is written: missing {marker}"
        );
    }

    // The boundary comes back in the referenced block's local space, with the
    // enabled state it was stored with.
    let reimported = import_bytes(bytes);
    let after = model_insert_clip(&reimported).expect("the exported clip is read back");
    assert_eq!(after.vertices, before.vertices);
    assert_eq!(after.visible, before.visible);
    assert_eq!(after.inside, before.inside);
    assert!(after.is_active());
}
#[test]
pub(crate) fn export_writes_a_switched_off_clip_as_a_disabled_boundary() {
    // XCLIP OFF stores a boundary that is not applied: group 71 = 0. It must
    // round-trip as a boundary that is present but inactive, never as "no clip".
    let doc = clipped_insert_document(
        "CLIPPED",
        [10.0, 20.0],
        Some((&[[8.0, 18.0], [12.0, 22.0]], false)),
    );
    let imported = import_document(&doc);
    let (bytes, _) = crate::export::export(&crate::export::ExportRequest {
        database: &imported.database,
        document_id: DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the drawing exports");

    let reimported = import_bytes(bytes);
    let clip = model_insert_clip(&reimported).expect("the boundary is still stored");
    assert!(!clip.visible, "group 71 = 0 round-trips");
    assert_eq!(clip.vertices, vec![[-2.0, -2.0], [2.0, 2.0]]);
    assert!(!clip.is_active());
}

// ---- clip depth (front/back distances) ----
/// The 24 code-40 doubles ACAD writes for the two 4×3 transforms of the fixture
/// INSERT at (10, 20): inverse block transform, then clip-bound transform.
pub(crate) const DEPTH_MATRIX_GROUPS: &str = "\
40\n1.0\n40\n0.0\n40\n0.0\n40\n-10.0\n40\n0.0\n40\n1.0\n40\n0.0\n40\n-20.0\n\
40\n0.0\n40\n0.0\n40\n1.0\n40\n0.0\n\
40\n1.0\n40\n0.0\n40\n0.0\n40\n10.0\n40\n0.0\n40\n1.0\n40\n0.0\n40\n20.0\n\
40\n0.0\n40\n0.0\n40\n1.0\n40\n0.0\n";
/// A literal `SPATIAL_FILTER` document in the group order ACAD writes, with the
/// depth groups (`71`/`72`/`40`/`73`/`41`) supplied verbatim.
pub(crate) fn acad_depth_document(depth_groups: &str) -> Vec<u8> {
    let dxf = format!(
        "\
0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
0\nSECTION\n2\nBLOCKS\n\
0\nBLOCK\n5\n20\n330\n1F\n8\n0\n2\nXBLK\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\nXBLK\n\
0\nLINE\n5\n21\n330\n20\n8\n0\n10\n0.0\n20\n0.0\n30\n0.0\n11\n1.0\n21\n1.0\n31\n0.0\n\
0\nENDBLK\n5\n22\n330\n20\n8\n0\n\
0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n\
0\nINSERT\n5\n30\n330\n1F\n8\n0\n2\nXBLK\n10\n10.0\n20\n20.0\n30\n0.0\n\
102\n{{ACAD_XDICTIONARY\n360\n40\n102\n}}\n\
0\nENDSEC\n\
0\nSECTION\n2\nOBJECTS\n\
0\nDICTIONARY\n5\n40\n330\n30\n100\nAcDbDictionary\n280\n0\n281\n1\n3\nACAD_FILTER\n350\n41\n\
0\nDICTIONARY\n5\n41\n330\n40\n100\nAcDbDictionary\n280\n0\n281\n1\n3\nSPATIAL\n350\n42\n\
0\nSPATIAL_FILTER\n5\n42\n330\n41\n100\nAcDbFilter\n100\nAcDbSpatialFilter\n\
70\n4\n10\n8.0\n20\n18.0\n10\n12.0\n20\n18.0\n10\n12.0\n20\n22.0\n10\n8.0\n20\n22.0\n\
210\n0.0\n220\n0.0\n230\n1.0\n11\n0.0\n21\n0.0\n31\n0.0\n\
{depth_groups}\
{DEPTH_MATRIX_GROUPS}\
0\nENDSEC\n0\nEOF\n",
        depth_groups = depth_groups,
        DEPTH_MATRIX_GROUPS = DEPTH_MATRIX_GROUPS,
    );
    dxf.into_bytes()
}
/// Patches the fixture's `SPATIAL_FILTER`, as a source with those field values
/// would have written it.
pub(crate) fn with_filter_fields(
    mut doc: acadrust::CadDocument,
    front: Option<f64>,
    back: Option<f64>,
    normal: [f64; 3],
) -> acadrust::CadDocument {
    for object in doc.objects.values_mut() {
        if let acadrust::objects::ObjectType::SpatialFilter(filter) = object {
            filter.front_clip = front;
            filter.back_clip = back;
            filter.normal = acadrust::types::Vector3::new(normal[0], normal[1], normal[2]);
        }
    }
    doc
}
pub(crate) fn has_code(codes: &[String], prefix: &str) -> bool {
    codes.iter().any(|code| code.starts_with(prefix))
}
#[test]
pub(crate) fn acad_written_depth_flags_and_distances_are_read() {
    let drawing = import_bytes(acad_depth_document(
        "71\n1\n72\n1\n40\n-1.5\n73\n1\n41\n2.5\n",
    ));
    let clip = model_insert_clip(&drawing).expect("the boundary is read");
    assert_eq!(
        clip.vertices,
        vec![[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]],
        "the boundary still comes from the same transform"
    );
    assert_eq!(clip.front_clip, Some(-1.5), "group 40 under flag 72");
    assert_eq!(clip.back_clip, Some(2.5), "group 41 under flag 73");
    assert_eq!(clip.depth_bounds(), Some((-1.5, 2.5)));
    assert!(
        !has_code(&diagnostic_codes(&drawing), "import.xclip_depth_"),
        "a storable band is not a declared loss: {:?}",
        diagnostic_codes(&drawing)
    );
}
#[test]
pub(crate) fn a_one_sided_depth_flag_is_read_as_an_unbounded_side() {
    // Only the front flag is set: the source carries no back distance at all, so
    // the absent side must stay `None` (unbounded), never zero.
    let drawing = import_bytes(acad_depth_document("71\n1\n72\n1\n40\n-2.0\n73\n0\n"));
    let clip = model_insert_clip(&drawing).expect("the boundary is read");
    assert_eq!(clip.front_clip, Some(-2.0));
    assert_eq!(clip.back_clip, None);
    assert_eq!(clip.depth_bounds(), Some((-2.0, f64::INFINITY)));
}
#[test]
pub(crate) fn a_depth_filter_whose_normal_is_not_the_block_z_is_reported_by_name() {
    let doc = with_filter_fields(
        clipped_insert_document(
            "W",
            [10.0, 20.0],
            Some((&[[8.0, 18.0], [12.0, 22.0]], true)),
        ),
        Some(-1.0),
        Some(1.0),
        [0.0, 0.0, -1.0],
    );
    let drawing = import_document(&doc);
    let clip = model_insert_clip(&drawing).expect("the 2D boundary is still stored");
    assert_eq!(
        (clip.front_clip, clip.back_clip),
        (None, None),
        "the distances measure another axis, so they are not reinterpreted"
    );
    assert!(
        has_code(&diagnostic_codes(&drawing), "import.xclip_depth_normal"),
        "the loss is named: {:?}",
        diagnostic_codes(&drawing)
    );
}
#[test]
pub(crate) fn a_backwards_depth_pair_is_reported_and_not_stored() {
    // `front > back` names an empty z band: the model refuses it, so the import
    // must say so and keep the 2D boundary rather than storing an impossible one.
    let doc = with_filter_fields(
        clipped_insert_document(
            "W",
            [10.0, 20.0],
            Some((&[[8.0, 18.0], [12.0, 22.0]], true)),
        ),
        Some(5.0),
        Some(1.0),
        [0.0, 0.0, 1.0],
    );
    let drawing = import_document(&doc);
    let clip = model_insert_clip(&drawing).expect("the 2D boundary is still stored");
    assert_eq!((clip.front_clip, clip.back_clip), (None, None));
    assert!(
        has_code(&diagnostic_codes(&drawing), "import.xclip_depth_invalid"),
        "the loss is named: {:?}",
        diagnostic_codes(&drawing)
    );
}

// ---- inverted clips (XCLIP INVERT) ----
/// A domain database with a named block and one clipped model-space reference
/// at (10, 20) whose clip is `clip` (the caller passes an inverted one).
fn inverted_clip_database(clip: BlockClip) -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(
            BlockId(1),
            "WINDOW",
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )
        .unwrap();
    builder
        .insert_entity(inverted_db_entity(
            2,
            SemanticGeometry::Line {
                start: Point3 {
                    x: -5.0,
                    y: -5.0,
                    z: 0.0,
                },
                end: Point3 {
                    x: 5.0,
                    y: 5.0,
                    z: 0.0,
                },
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(inverted_db_entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: Transform3::translation(Point3 {
                    x: 10.0,
                    y: 20.0,
                    z: 0.0,
                }),
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(1),
            EntityRenderAttributes {
                clip: Some(clip),
                ..Default::default()
            },
        )
        .unwrap();
    builder.finish().unwrap()
}
fn inverted_db_entity(
    id: u128,
    geometry: SemanticGeometry,
    space: SpaceId,
    draw_order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "test".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order,
    }
}
fn export_dxf(database: &cad_db::DrawingDatabase) -> (Vec<u8>, crate::export::ExportReport) {
    crate::export::export(&crate::export::ExportRequest {
        database,
        document_id: DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the drawing exports")
}
fn spatial_filter_handle(document: &acadrust::CadDocument) -> acadrust::types::Handle {
    document
        .objects
        .iter()
        .find_map(|(handle, object)| match object {
            acadrust::objects::ObjectType::SpatialFilter(_) => Some(*handle),
            _ => None,
        })
        .expect("the exported SPATIAL_FILTER")
}
fn spatial_boundary_points(
    document: &acadrust::CadDocument,
    filter: acadrust::types::Handle,
) -> Vec<acadrust::types::Vector2> {
    match document.objects.get(&filter) {
        Some(acadrust::objects::ObjectType::SpatialFilter(spatial)) => {
            spatial.boundary_points.clone()
        }
        _ => panic!("no SPATIAL_FILTER at {filter:?}"),
    }
}
/// The exported text carries the filter chain and the round-trip record.
fn assert_inverted_chain_written(bytes: &[u8]) {
    let text = std::str::from_utf8(bytes).expect("ASCII DXF is valid UTF-8");
    for marker in [
        "INSERT",
        "SPATIAL_FILTER",
        "ACAD_FILTER",
        "SPATIAL",
        "ACAD_XREC_ROUNDTRIP",
        "ACAD_INVERTEDCLIP_ROUNDTRIP",
        "ACAD_INVERTEDCLIP_ROUNDTRIP_COMPARE",
    ] {
        assert!(
            text.contains(marker),
            "the chain and round-trip record are written: missing {marker}"
        );
    }
}
/// How many DXF records of `record` type the exported text holds. A CLASSES
/// entry naming `SPATIAL_FILTER` is a class name, not a record, so a refusal
/// check counts `0 / <record>` pairs instead of raw substrings.
fn record_count(bytes: &[u8], record: &str) -> usize {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| line.trim_end_matches('\r'))
        .collect();
    lines
        .chunks(2)
        .filter(|pair| pair.len() == 2 && pair[0].trim() == "0" && pair[1].trim() == record)
        .count()
}
/// Export the domain database, check the report and acadrust's own read-back,
/// then return the bytes for the connector's reimport.
fn export_inverted_and_check_acadrust(
    database: &cad_db::DrawingDatabase,
    drawn: &[[f64; 2]],
) -> Vec<u8> {
    let (bytes, report) = export_dxf(database);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.xclip_clip_dropped"
                && entry.code != "export.xclip_depth_dropped"),
        "the inverted clip is written: {:?}",
        report.entries
    );
    assert_inverted_chain_written(&bytes);

    // acadrust itself reads the clip as inverted: the drawn boundary in the
    // filter's boundary coordinates (block-local + the reference's (10, 20)),
    // and the comparison list equal to the filter's stored boundary.
    let document = acadrust::DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("the exported DXF parses")
        .read()
        .expect("the exported DXF reads");
    let filter = spatial_filter_handle(&document);
    let inverted = document
        .inverted_clip(filter)
        .expect("acadrust reads the inverted clip from the round-trip record");
    assert_eq!(inverted.boundary.len(), drawn.len());
    for (record_point, vertex) in inverted.boundary.iter().zip(drawn) {
        let (x, y) = (vertex[0] + 10.0, vertex[1] + 20.0);
        assert!(
            (record_point.x - x).abs() < 1e-9 && (record_point.y - y).abs() < 1e-9,
            "the record's drawn point is ({}, {}), expected ({x}, {y})",
            record_point.x,
            record_point.y
        );
    }
    assert_eq!(
        inverted.stored,
        spatial_boundary_points(&document, filter),
        "the compare list is a copy of the filter's boundary"
    );
    assert!(
        inverted.stored.len() > inverted.boundary.len(),
        "the stored boundary is the kept frame-with-hole polygon, not the drawn ring"
    );
    bytes
}
#[test]
pub(crate) fn an_inverted_rectangle_clip_round_trips_through_the_roundtrip_record() {
    let clip = BlockClip::new(vec![[-2.0, -1.0], [3.0, 4.0]], false, true);
    let database = inverted_clip_database(clip.clone());
    let bytes = export_inverted_and_check_acadrust(&database, &clip.vertices);

    let reimported = import_bytes(bytes);
    let after = model_insert_clip(&reimported).expect("the inverted clip is read back");
    assert!(!after.inside, "inside = false survives export → import");
    assert_eq!(
        after.vertices, clip.vertices,
        "the drawn rectangle boundary is what the stored vertex list holds"
    );
    assert!(after.visible);
    assert!(
        !diagnostic_codes(&reimported)
            .iter()
            .any(|code| code == "import.xclip_mode_unmodelled"),
        "the inverted mode is read, not reported lost: {:?}",
        diagnostic_codes(&reimported)
    );
}
#[test]
pub(crate) fn an_inverted_polygon_clip_round_trips_through_the_roundtrip_record() {
    // A concave polygon, so the slit to the frame has to avoid the hole ring
    // rather than leave straight from the first vertex.
    let clip = BlockClip::new(
        vec![[-10.0, -10.0], [10.0, -5.0], [0.0, 0.0], [5.0, 10.0]],
        false,
        true,
    );
    let database = inverted_clip_database(clip.clone());
    let bytes = export_inverted_and_check_acadrust(&database, &clip.vertices);

    let reimported = import_bytes(bytes);
    let after = model_insert_clip(&reimported).expect("the inverted clip is read back");
    assert!(!after.inside, "inside = false survives export → import");
    assert_eq!(
        after.vertices, clip.vertices,
        "the drawn polygon boundary is what the stored vertex list holds"
    );
    assert!(!after.is_rect(), "four drawn points stay a polygon");
}
#[test]
pub(crate) fn a_self_intersecting_inverted_boundary_is_refused_with_no_clip_written() {
    // A bow-tie polygon cannot be the hole of the stored frame-with-hole
    // polygon; the boundary is refused by name and the export writes no filter
    // and no round-trip record instead of fabricating one.
    let clip = BlockClip::new(
        vec![[-10.0, -10.0], [10.0, 10.0], [10.0, -10.0], [-10.0, 10.0]],
        false,
        true,
    );
    let database = inverted_clip_database(clip);
    let (bytes, report) = export_dxf(&database);
    let dropped: Vec<&crate::export::ExportDiagnostic> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.xclip_clip_dropped")
        .collect();
    assert_eq!(dropped.len(), 1, "{:?}", report.entries);
    assert!(
        dropped[0].message.contains("intersects itself"),
        "the reason names the self-intersection: {}",
        dropped[0].message
    );
    assert!(
        !String::from_utf8_lossy(&bytes).contains("ACAD_XREC_ROUNDTRIP"),
        "a refused boundary writes no round-trip record"
    );
    assert_eq!(
        record_count(&bytes, "SPATIAL_FILTER"),
        0,
        "a refused boundary writes no filter and no round-trip record"
    );
    assert_eq!(
        record_count(&bytes, "INSERT"),
        1,
        "the reference is still a real INSERT"
    );
    let reimported = import_bytes(bytes);
    assert!(
        model_insert_clip(&reimported).is_none(),
        "a refused inverted boundary is not silently written as an inside one"
    );
}
#[test]
pub(crate) fn a_degenerate_inverted_rectangle_is_refused_with_no_clip_written() {
    let clip = BlockClip::new(vec![[1.0, 2.0], [1.0, 5.0]], false, true);
    let database = inverted_clip_database(clip);
    let (bytes, report) = export_dxf(&database);
    let dropped: Vec<&crate::export::ExportDiagnostic> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.xclip_clip_dropped")
        .collect();
    assert_eq!(dropped.len(), 1, "{:?}", report.entries);
    assert!(
        dropped[0].message.contains("encloses no area"),
        "the reason names the zero-area rectangle: {}",
        dropped[0].message
    );
    assert!(
        !String::from_utf8_lossy(&bytes).contains("ACAD_XREC_ROUNDTRIP"),
        "a refused boundary writes no round-trip record"
    );
    assert_eq!(
        record_count(&bytes, "SPATIAL_FILTER"),
        0,
        "a refused boundary writes no filter and no round-trip record"
    );
    let reimported = import_bytes(bytes);
    assert!(model_insert_clip(&reimported).is_none());
}
