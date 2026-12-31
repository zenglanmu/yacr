#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_mirrored_reference_still_explodes_with_its_declared_reason() {
    let mut builder = base_builder();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "MIRRORED", p(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: mirror_at(p(4.0, 0.0, 0.0)),
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    let database = builder.finish().unwrap();

    let (bytes, report) = export_db(&database);
    let conversions: Vec<&crate::export::ExportDiagnostic> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.converted.insert")
        .collect();
    assert_eq!(
        conversions.len(),
        1,
        "exactly one declared conversion: {:?}",
        report.entries
    );
    assert!(
        conversions[0].message.contains("mirrored"),
        "the reason says what cannot be expressed: {}",
        conversions[0].message
    );

    // The members are still exported (exploded), mirrored, as a real LINE.
    let document = read_document(&bytes);
    assert_eq!(count_records(&bytes, "INSERT"), 0);
    assert!(
        document.block_records.get("MIRRORED").is_none(),
        "a reference that cannot be a record must not leave a dead definition behind"
    );
    let lines: Vec<&acadrust::entities::Line> = document
        .entities()
        .filter_map(|entity| match entity {
            EntityType::Line(line) => Some(line),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 1);
    assert!((lines[0].start - Vector3::new(4.0, 0.0, 0.0)).length() < 1e-9);
    assert!((lines[0].end - Vector3::new(3.0, 0.0, 0.0)).length() < 1e-9);
    // The reference was reached, so the definition is not also reported as an
    // unrelated unreferenced block.
    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.dropped.unreferenced_block"),
        "{:?}",
        report.entries
    );
}
#[test]
pub(crate) fn a_definition_without_a_table_name_still_explodes_with_its_reason() {
    let mut builder = base_builder();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: placement(p(3.0, 0.0, 0.0), 0.0, [1.0; 3]),
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    let database = builder.finish().unwrap();

    let (bytes, report) = export_db(&database);
    assert_eq!(count_records(&bytes, "INSERT"), 0);
    let conversions: Vec<&crate::export::ExportDiagnostic> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.converted.insert")
        .collect();
    assert_eq!(conversions.len(), 1, "{:?}", report.entries);
    assert!(
        conversions[0].message.contains("no registered table name"),
        "{}",
        conversions[0].message
    );
    match &read_entities(&bytes)[0] {
        EntityType::Line(line) => {
            assert!((line.start - Vector3::new(3.0, 0.0, 0.0)).length() < 1e-9);
        }
        other => panic!("expected the exploded LINE, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// XCLIP
// ---------------------------------------------------------------------------
/// A database with a named block and one clipped model-space reference.
pub(crate) fn clipped_database(clip: cad_domain::BlockClip) -> DrawingDatabase {
    clipped_database_with_scale(clip, [1.0; 3])
}
/// The same, with an explicit reference scale (used by the depth-band tests).
pub(crate) fn clipped_database_with_scale(
    clip: cad_domain::BlockClip,
    scale: [f64; 3],
) -> DrawingDatabase {
    let mut builder = base_builder();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "WINDOW", p(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Line {
                start: p(-5.0, -5.0, 0.0),
                end: p(5.0, 5.0, 0.0),
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: placement(p(10.0, 20.0, 0.0), std::f64::consts::FRAC_PI_6, scale),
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
pub(crate) fn model_clip(database: &DrawingDatabase) -> Option<BlockClip> {
    database
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Insert { .. }))
        .and_then(|entity| database.entity_render_attributes(entity.id).clip)
}
#[test]
pub(crate) fn a_rotated_clipped_reference_round_trips_its_block_local_boundary() {
    let stored = BlockClip::new(vec![[-2.0, -1.0], [3.0, 4.0]], true, true);
    let database = clipped_database(stored.clone());
    let (bytes, report) = export_db(&database);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.xclip_clip_dropped"),
        "the clip is written: {:?}",
        report.entries
    );
    assert_eq!(count_records(&bytes, "SPATIAL_FILTER"), 1);
    assert_eq!(count_records(&bytes, "INSERT"), 1);

    let reimported = import_bytes(&bytes);
    let restored = model_clip(&reimported).expect("the boundary comes back");
    assert_vertices_close(&restored.vertices, &stored.vertices);
    assert!(restored.inside);
    assert!(restored.visible);
    assert!(restored.is_active());
}
#[test]
pub(crate) fn an_inverted_clip_round_trips_through_the_roundtrip_record() {
    // An inverted clip (`inside == false`) is written as a plain SPATIAL_FILTER
    // whose boundary is the kept frame-with-hole polygon, plus the
    // ACAD_XREC_ROUNDTRIP record that names the drawn boundary. acadrust reads
    // that record back as an inverted clip, and our importer recovers
    // `inside == false` and the drawn boundary in the block's local space.
    let stored = BlockClip::new(vec![[-2.0, -1.0], [3.0, 4.0]], false, true);
    let database = clipped_database(stored.clone());
    let (bytes, report) = export_db(&database);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.xclip_clip_dropped"
                && entry.code != "export.xclip_depth_dropped"),
        "the inverted clip is written: {:?}",
        report.entries
    );
    assert_eq!(count_records(&bytes, "INSERT"), 1);
    assert_eq!(count_records(&bytes, "SPATIAL_FILTER"), 1);
    assert_eq!(count_records(&bytes, "XRECORD"), 1);
    let text = std::str::from_utf8(&bytes).expect("ASCII DXF is valid UTF-8");
    assert!(
        text.contains("ACAD_INVERTEDCLIP_ROUNDTRIP"),
        "the round-trip record names the drawn boundary"
    );

    // acadrust reads the clip as inverted: the drawn ring (in the filter's
    // boundary coordinates) and a copy of the filter's stored boundary.
    let document = read_document(&bytes);
    let filter = document
        .objects
        .iter()
        .find_map(|(handle, object)| match object {
            acadrust::objects::ObjectType::SpatialFilter(_) => Some(*handle),
            _ => None,
        })
        .expect("the exported SPATIAL_FILTER");
    let inverted = document
        .inverted_clip(filter)
        .expect("acadrust reads the inverted-clip round-trip record");
    assert_eq!(
        inverted.boundary.len(),
        2,
        "a rectangle keeps its two drawn corners"
    );
    // The reference sits at (10, 20) and is turned by 30°; the record's points
    // are the drawn corners in that boundary frame.
    let reference = placement(p(10.0, 20.0, 0.0), std::f64::consts::FRAC_PI_6, [1.0; 3]);
    for (record_point, vertex) in inverted.boundary.iter().zip([[-2.0, -1.0], [3.0, 4.0]]) {
        let mapped = reference.apply_point(p(vertex[0], vertex[1], 0.0));
        assert!(
            (record_point.x - mapped.x).abs() < 1e-9 && (record_point.y - mapped.y).abs() < 1e-9,
            "drawn corner {vertex:?} is stored as ({}, {}), expected ({}, {})",
            record_point.x,
            record_point.y,
            mapped.x,
            mapped.y
        );
    }
    assert!(
        inverted.stored.len() > inverted.boundary.len(),
        "the stored boundary is the kept frame-with-hole polygon, not the drawn ring"
    );

    let reimported = import_bytes(&bytes);
    let restored = model_clip(&reimported).expect("the inverted clip comes back");
    assert!(
        !restored.inside,
        "inside = false survives the export→import round trip"
    );
    assert_vertices_close(&restored.vertices, &stored.vertices);
    assert!(restored.visible);
}
#[test]
pub(crate) fn an_inverted_clip_round_trips_through_a_binary_dwg() {
    // acadrust writes the SPATIAL_FILTER's extension dictionary (the
    // ACAD_XREC_ROUNDTRIP record of an inverted clip) through its common data,
    // and the vendored 0.7.0 copy passes the filter's reactors and extension
    // dictionary explicitly (vendor/acadrust/PATCH.md, docs/acadrust-patches.md).
    // The DWG request writes the same chain as DXF: the clip is not dropped
    // and comes back inverted.
    let stored = BlockClip::new(vec![[-2.0, -1.0], [3.0, 4.0]], false, true);
    let database = clipped_database(stored.clone());
    let (bytes, report) = export_db_format(&database, ExportFormat::Dwg);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.xclip_clip_dropped"
                && entry.code != "export.xclip_depth_dropped"),
        "the inverted clip is written to DWG: {:?}",
        report.entries
    );

    // acadrust reads the clip as inverted: the drawn ring (in the filter's
    // boundary coordinates) and a copy of the filter's stored boundary.
    let document = DwgReader::from_stream(Cursor::new(bytes.to_vec()))
        .read()
        .expect("acadrust reads back its own DWG output");
    let filter = document
        .objects
        .iter()
        .find_map(|(handle, object)| match object {
            acadrust::objects::ObjectType::SpatialFilter(_) => Some(*handle),
            _ => None,
        })
        .expect("the exported SPATIAL_FILTER");
    assert!(
        document.extension_dictionary_handle(filter).is_some(),
        "the filter's extension-dictionary link is written"
    );
    assert!(
        document.xrecord(filter, "ACAD_XREC_ROUNDTRIP").is_some(),
        "the round-trip record is reachable through the extension dictionary"
    );
    let owner = match document.objects.get(&filter) {
        Some(acadrust::objects::ObjectType::SpatialFilter(spatial)) => spatial.owner,
        other => panic!("expected the SPATIAL_FILTER object, got {other:?}"),
    };
    assert_eq!(
        document.object_reactors(filter),
        [owner],
        "the ACAD_FILTER dictionary is the filter's persistent reactor"
    );
    let inverted = document
        .inverted_clip(filter)
        .expect("acadrust reads the inverted clip from the round-trip record");
    assert_eq!(
        inverted.boundary.len(),
        2,
        "a rectangle keeps its two drawn corners"
    );
    // The reference sits at (10, 20) and is turned by 30°; the record's points
    // are the drawn corners in that boundary frame.
    let reference = placement(p(10.0, 20.0, 0.0), std::f64::consts::FRAC_PI_6, [1.0; 3]);
    for (record_point, vertex) in inverted.boundary.iter().zip([[-2.0, -1.0], [3.0, 4.0]]) {
        let mapped = reference.apply_point(p(vertex[0], vertex[1], 0.0));
        assert!(
            (record_point.x - mapped.x).abs() < 1e-9 && (record_point.y - mapped.y).abs() < 1e-9,
            "drawn corner {vertex:?} is stored as ({}, {}), expected ({}, {})",
            record_point.x,
            record_point.y,
            mapped.x,
            mapped.y
        );
    }
    assert!(
        inverted.stored.len() > inverted.boundary.len(),
        "the stored boundary is the kept frame-with-hole polygon, not the drawn ring"
    );

    // The connector's importer recovers `inside == false` and the drawn ring.
    let reimported = import_bytes(&bytes);
    let restored = model_clip(&reimported).expect("the inverted clip comes back from DWG");
    assert!(
        !restored.inside,
        "inside = false survives the DWG export→import round trip"
    );
    assert_vertices_close(&restored.vertices, &stored.vertices);
    assert!(restored.visible);
}
#[test]
pub(crate) fn an_inverted_polygon_clip_round_trips_through_a_binary_dwg() {
    // A concave drawn polygon: the kept frame-with-hole polygon has a slit to
    // the hole, and the round-trip record brings the drawn polygon back.
    let stored = BlockClip::new(
        vec![[-10.0, -10.0], [10.0, -5.0], [0.0, 0.0], [5.0, 10.0]],
        false,
        true,
    );
    let database = clipped_database(stored.clone());
    let (bytes, report) = export_db_format(&database, ExportFormat::Dwg);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.xclip_clip_dropped"
                && entry.code != "export.xclip_depth_dropped"),
        "the inverted polygon is written to DWG: {:?}",
        report.entries
    );
    let reimported = import_bytes(&bytes);
    let restored = model_clip(&reimported).expect("the inverted polygon comes back from DWG");
    assert!(
        !restored.inside,
        "inside = false survives the DWG export→import round trip"
    );
    assert_vertices_close(&restored.vertices, &stored.vertices);
    assert!(!restored.is_rect(), "four drawn points stay a polygon");
    assert!(restored.visible);
}
#[test]
pub(crate) fn a_clip_on_an_exploded_reference_is_reported_with_the_explosion_reason() {
    let mut builder = base_builder();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "MIRRORED", p(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: mirror_at(p(4.0, 0.0, 0.0)),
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
                clip: Some(BlockClip::new(vec![[-1.0, -1.0], [1.0, 1.0]], true, true)),
                ..Default::default()
            },
        )
        .unwrap();
    let database = builder.finish().unwrap();

    let (_, report) = export_db(&database);
    let dropped: Vec<&crate::export::ExportDiagnostic> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.xclip_clip_dropped")
        .collect();
    assert_eq!(dropped.len(), 1, "{:?}", report.entries);
    assert!(
        dropped[0].message.contains("exploded") && dropped[0].message.contains("mirrored"),
        "the reason says the reference itself could not be written: {}",
        dropped[0].message
    );
}

// ---------------------------------------------------------------------------
// real fixture
// ---------------------------------------------------------------------------
pub(crate) fn fixture_bytes(path: &str) -> Vec<u8> {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read(root.join(path)).expect("fixture readable")
}
#[test]
pub(crate) fn a_real_fixture_keeps_its_block_instances_across_a_save() {
    // `entities.dxf` (QCAD sample) references two named model-space blocks, so
    // this is a real source file rather than a hand-built database.
    let imported = import_bytes(&fixture_bytes("fixtures/dxf/qcad-examples/entities.dxf"));
    let before = model_insert_geometries(&imported);
    assert!(
        !before.is_empty(),
        "precondition: the fixture has model-space block references"
    );
    // The definitions the references name (anonymous, INSERT-unreferenced
    // definitions such as a dimension's `*D` picture block are regenerated by the
    // dimension writer, not preserved by name).
    let names: Vec<String> = imported
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert { block, .. } => imported.block_name(*block),
            _ => None,
        })
        .map(str::to_string)
        .collect();
    assert!(
        !names.is_empty(),
        "precondition: the fixture names its blocks"
    );

    let (bytes, report) = export_db(&imported);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.converted.insert"),
        "every reference in the fixture is representable: {:?}",
        report.entries
    );

    let reimported = import_bytes(&bytes);
    let after = model_insert_geometries(&reimported);
    assert_eq!(
        before.len(),
        after.len(),
        "instance count survives the save"
    );
    for (index, (a, b)) in before.iter().zip(after.iter()).enumerate() {
        assert_transform_close(b, a, &format!("fixture instance {index}"));
    }
    for name in names {
        assert!(
            reimported
                .blocks()
                .any(|block| reimported.block_name(block.id) == Some(name.as_str())),
            "block definition '{name}' survives the save"
        );
    }
}
