//! Native XREF export: attachment definitions, dependency tables and INSERTs.
//!
//! An external reference is written as a real xref `BLOCK_RECORD` (saved path,
//! xref/overlay flags, unloaded bit), `<xref>|<name>` dependent linetype/layer
//! rows created through acadrust, and the placement `INSERT`; its resolved
//! content is never expanded into host geometry. These tests pin that contract
//! with export -> own reader/import round trips and the named refusal
//! boundaries that remain. Writer + our own reader agreement is **internal
//! consistency**, not a third-party (AutoCAD) compatibility claim.

use super::*;

use crate::export::report::ExportDiagnostic;
use cad_db::{
    ExternalReference, ExternalReferenceStatus, LayerAttributes, LayerColor, LayerLineWeight,
};

/// Tables every synthetic database needs (layer `0` + `Standard` text style).
fn builder_with_tables() -> DrawingDatabaseBuilder {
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
}

fn entity_on(
    id: u128,
    layer: LayerId,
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
        layer,
        space,
        geometry,
        draw_order,
    }
}

fn entity(id: u128, geometry: SemanticGeometry, space: SpaceId, draw_order: i64) -> DbEntity {
    entity_on(id, LayerId(0), geometry, space, draw_order)
}

fn insert_geo(block: BlockId, transform: Transform3) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block,
        transform,
        attributes: Vec::new(),
    }
}

/// `T(translation) · R(rotation radians) · S(scale)`.
fn placement(translation: Point3, rotation: f64, scale: [f64; 3]) -> Transform3 {
    let (sin, cos) = rotation.sin_cos();
    let mut linear = Transform3::identity();
    linear.matrix[0][0] = cos * scale[0];
    linear.matrix[1][0] = sin * scale[0];
    linear.matrix[0][1] = -sin * scale[1];
    linear.matrix[1][1] = cos * scale[1];
    linear.matrix[2][2] = scale[2];
    Transform3::translation(translation).matrix_mul(&linear)
}

fn xref(
    name: &str,
    raw_path: &str,
    block: BlockId,
    status: ExternalReferenceStatus,
) -> ExternalReference {
    ExternalReference {
        name: name.into(),
        raw_path: raw_path.into(),
        resolved_path: if raw_path.trim().is_empty() {
            None
        } else {
            Some(raw_path.into())
        },
        block: Some(block),
        overlay: false,
        depth: 0,
        status,
        reason: None,
        path_type: None,
    }
}

fn entries_with_code<'a>(report: &'a ExportReport, code: &str) -> Vec<&'a ExportDiagnostic> {
    report
        .entries
        .iter()
        .filter(|entry| entry.code == code)
        .collect()
}

fn read_document(bytes: &[u8]) -> CadDocument {
    DxfReader::from_reader(Cursor::new(bytes.to_vec()))
        .unwrap()
        .read()
        .unwrap()
}

fn inserts(entities: &[EntityType]) -> Vec<acadrust::entities::Insert> {
    entities
        .iter()
        .filter_map(|entity| match entity {
            EntityType::Insert(insert) => Some(insert.clone()),
            _ => None,
        })
        .collect()
}

fn model_insert_transforms(database: &DrawingDatabase, block: BlockId) -> Vec<Transform3> {
    database
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert {
                block: target,
                transform,
                ..
            } if *target == block => Some(*transform),
            _ => None,
        })
        .collect()
}

fn assert_transform_close(actual: &Transform3, expected: &Transform3, what: &str) {
    for (row, (a, b)) in actual.matrix.iter().zip(expected.matrix.iter()).enumerate() {
        for (column, (x, y)) in a.iter().zip(b.iter()).enumerate() {
            assert!(
                (x - y).abs() < 1e-9,
                "{what}: matrix[{row}][{column}] is {x}, expected {y}"
            );
        }
    }
}

/// A loaded xref `SITE` with one dependent layer/linetype (`SITE|WALLS` on
/// `SITE|DASHED`) and one resolved member. The member line lives at unique
/// coordinates so expanding it would be unmistakable in the output.
fn loaded_xref_database() -> DrawingDatabase {
    let mut builder = builder_with_tables();
    builder
        .insert_linetype(DbLineType {
            id: LinetypeId(0),
            name: "SITE|DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            complex: false,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "SITE|WALLS".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(
            LayerId(1),
            LayerAttributes {
                xref_dependent: true,
                color: LayerColor {
                    aci: Some(3),
                    rgb: [0, 255, 0],
                },
                linetype: "SITE|DASHED".into(),
                lineweight: LayerLineWeight::Hundredths(50),
                ..LayerAttributes::default()
            },
        )
        .unwrap();

    // A normal host block: member line (0,0)-(1,0), inserted at x = 10.
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "HOST", Point3::default())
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
            insert_geo(
                BlockId(1),
                placement(
                    Point3 {
                        x: 10.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    0.0,
                    [1.0, 1.0, 1.0],
                ),
            ),
            SpaceId::Model,
            0,
        ))
        .unwrap();

    // The xref block: its member is resolved external content.
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: vec![EntityId(5)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "SITE", Point3::default())
        .unwrap();
    builder
        .insert_entity(entity_on(
            5,
            LayerId(1),
            SemanticGeometry::Line {
                start: p(1000.0, 1000.0, 0.0),
                end: p(1001.0, 1000.0, 0.0),
            },
            SpaceId::Block(BlockId(2)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            4,
            insert_geo(
                BlockId(2),
                placement(
                    Point3 {
                        x: 20.0,
                        y: 30.0,
                        z: 0.0,
                    },
                    0.0,
                    [1.0, 1.0, 1.0],
                ),
            ),
            SpaceId::Model,
            1,
        ))
        .unwrap();
    builder
        .insert_external_reference(xref(
            "SITE",
            "/refs/site.dwg",
            BlockId(2),
            ExternalReferenceStatus::Loaded,
        ))
        .unwrap();
    builder.finish().expect("the xref database builds")
}

#[test]
fn loaded_xref_is_written_native_and_round_trips_without_expanding_content() {
    let db = loaded_xref_database();
    let (bytes, report) = export_db(&db);

    // Native export: no xref content drop and no "definition not written".
    assert_eq!(report.counts.dropped, 0, "{:?}", report.entries);
    assert_eq!(
        report.completeness,
        Completeness::Complete,
        "{:?}",
        report.entries
    );
    assert!(report.entries.iter().all(
        |entry| !entry.code.contains("xref_content") && !entry.code.contains("xref_definition")
    ));
    assert!(report
        .notes
        .iter()
        .any(|note| note.code == "export.note.xref_attachments"));

    // The raw DXF carries the xref BLOCK_RECORD with its path and flags, no
    // owned entities, and a dependent layer/linetype bound to its handle.
    let document = read_document(&bytes);
    let record = document
        .block_records
        .get("SITE")
        .expect("xref BLOCK_RECORD is written");
    assert!(record.flags.is_xref);
    assert!(!record.flags.is_xref_overlay);
    assert!(!record.flags.is_xref_unloaded);
    assert_eq!(record.xref_path, "/refs/site.dwg");
    assert_eq!(record.base_point, Vector3::new(0.0, 0.0, 0.0));
    assert!(
        record.entity_handles.is_empty(),
        "resolved xref content is not written as owned entities"
    );

    let layer = document
        .layers
        .get("SITE|WALLS")
        .expect("dependent layer row");
    assert!(layer.flags.xref_dependent);
    assert_eq!(layer.xref_block_record_handle, record.handle);
    assert_eq!(layer.line_type, "SITE|DASHED");
    let linetype = document
        .line_types
        .get("SITE|DASHED")
        .expect("dependent linetype row");
    assert!(linetype.xref_dependent);
    assert_eq!(linetype.xref_block_record_handle, record.handle);
    assert_eq!(linetype.elements.len(), 2);
    assert_eq!(linetype.elements[0].length, 0.5);
    assert_eq!(linetype.elements[1].length, -0.25);

    // The placement is one real INSERT naming the xref block; the normal host
    // block still writes its INSERT.
    let entities = read_entities(&bytes);
    let written_inserts = inserts(&entities);
    let site_insert = written_inserts
        .iter()
        .find(|insert| insert.block_name == "SITE")
        .expect("xref placement INSERT");
    assert_eq!(site_insert.insert_point, Vector3::new(20.0, 30.0, 0.0));
    let host_insert = written_inserts
        .iter()
        .find(|insert| insert.block_name == "HOST")
        .expect("normal block INSERT");
    assert_eq!(host_insert.insert_point, Vector3::new(10.0, 0.0, 0.0));

    // No resolved content leaks into the file.
    let text = std::str::from_utf8(&bytes).expect("ASCII DXF is valid UTF-8");
    assert!(!text.contains("1000.0"), "xref member geometry leaked");
    assert_eq!(
        written_inserts.len(),
        2,
        "only the two placements are entities"
    );

    // Import back: the attachment row, flags, placement, dependent rows and
    // empty xref block all round-trip. Import merged content is gone: without a
    // loader the attachment is explicitly `browser-unavailable`, never an empty
    // success with fabricated members.
    let imported = import_bytes(&bytes);
    let reference = imported
        .external_reference("SITE")
        .expect("external reference row round-trips");
    assert_eq!(reference.raw_path, "/refs/site.dwg");
    assert!(!reference.overlay);
    assert_eq!(
        reference.status,
        ExternalReferenceStatus::BrowserUnavailable
    );
    let block = imported
        .block_by_name("SITE")
        .expect("xref block definition round-trips");
    assert_eq!(reference.block, Some(block.id));
    assert!(
        block.entities.is_empty(),
        "xref block has no imported members"
    );

    let transforms = model_insert_transforms(&imported, block.id);
    assert_eq!(transforms.len(), 1, "one xref placement round-trips");
    assert_transform_close(
        &transforms[0],
        &placement(
            Point3 {
                x: 20.0,
                y: 30.0,
                z: 0.0,
            },
            0.0,
            [1.0, 1.0, 1.0],
        ),
        "xref placement",
    );

    let imported_layer = imported
        .layers()
        .find(|candidate| candidate.name == "SITE|WALLS")
        .expect("dependent layer round-trips");
    let attributes = imported.layer_attributes(imported_layer.id);
    assert!(attributes.xref_dependent);
    assert_eq!(attributes.linetype, "SITE|DASHED");
    assert_eq!(
        attributes.color,
        LayerColor {
            aci: Some(3),
            rgb: [0, 255, 0],
        }
    );
    assert_eq!(attributes.lineweight, LayerLineWeight::Hundredths(50));
    let imported_linetype = imported
        .linetypes()
        .find(|candidate| candidate.name == "SITE|DASHED")
        .expect("dependent linetype round-trips");
    assert_eq!(
        imported_linetype.pattern,
        LinetypePattern::from_elements([0.5, -0.25])
    );
    assert!(
        imported.entities().all(|entity| !matches!(
            &entity.geometry,
            SemanticGeometry::Line { start, .. } if start.x == 1000.0
        )),
        "the xref member line was not imported as host geometry"
    );
}

#[test]
fn unloaded_and_overlay_flags_round_trip_with_the_xref_definition() {
    for (overlay, unloaded) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut builder = builder_with_tables();
        builder
            .insert_layer(Layer {
                id: LayerId(1),
                name: "PLAN|L".into(),
                visible: true,
            })
            .unwrap();
        builder
            .set_layer_attributes(
                LayerId(1),
                LayerAttributes {
                    xref_dependent: true,
                    ..LayerAttributes::default()
                },
            )
            .unwrap();
        builder
            .insert_block(BlockDefinition {
                id: BlockId(1),
                entities: Vec::new(),
                dynamic_visibility: None,
            })
            .unwrap();
        builder
            .set_block_metadata(BlockId(1), "PLAN", Point3::default())
            .unwrap();
        builder
            .insert_entity(entity(
                1,
                insert_geo(
                    BlockId(1),
                    placement(
                        Point3 {
                            x: 5.0,
                            y: 6.0,
                            z: 0.0,
                        },
                        0.0,
                        [1.0, 1.0, 1.0],
                    ),
                ),
                SpaceId::Model,
                0,
            ))
            .unwrap();
        let mut reference = xref(
            "PLAN",
            "plan.dwg",
            BlockId(1),
            if unloaded {
                ExternalReferenceStatus::Unloaded
            } else {
                ExternalReferenceStatus::Missing
            },
        );
        reference.overlay = overlay;
        builder.insert_external_reference(reference).unwrap();
        let db = builder.finish().unwrap();
        let (bytes, report) = export_db(&db);

        assert_eq!(
            report.counts.dropped, 0,
            "overlay={overlay} unloaded={unloaded}: {:?}",
            report.entries
        );
        assert_eq!(
            report.completeness,
            Completeness::Complete,
            "overlay={overlay} unloaded={unloaded}: {:?}",
            report.entries
        );

        let document = read_document(&bytes);
        let record = document
            .block_records
            .get("PLAN")
            .expect("xref BLOCK_RECORD");
        assert!(
            record.flags.is_xref,
            "overlay={overlay} unloaded={unloaded}"
        );
        assert_eq!(record.flags.is_xref_overlay, overlay);
        assert_eq!(record.flags.is_xref_unloaded, unloaded);
        assert_eq!(record.xref_path, "plan.dwg");
        assert!(record.entity_handles.is_empty());

        let layer = document.layers.get("PLAN|L").expect("dependent layer row");
        assert!(layer.flags.xref_dependent);
        assert_eq!(layer.xref_block_record_handle, record.handle);

        // Import: path/overlay round-trip; the unloaded bit keeps the reference
        // unloaded (never read), and a non-unloaded attachment without a loader
        // is explicitly browser-unavailable rather than an empty success.
        let imported = import_bytes(&bytes);
        let reference = imported
            .external_reference("PLAN")
            .expect("external reference row");
        assert_eq!(reference.raw_path, "plan.dwg");
        assert_eq!(reference.overlay, overlay);
        assert_eq!(
            reference.status,
            if unloaded {
                ExternalReferenceStatus::Unloaded
            } else {
                ExternalReferenceStatus::BrowserUnavailable
            },
            "overlay={overlay} unloaded={unloaded}"
        );
        let block = imported
            .block_by_name("PLAN")
            .expect("xref block definition");
        assert!(block.entities.is_empty());
        let transforms = model_insert_transforms(&imported, block.id);
        assert_eq!(transforms.len(), 1);
        assert_transform_close(
            &transforms[0],
            &placement(
                Point3 {
                    x: 5.0,
                    y: 6.0,
                    z: 0.0,
                },
                0.0,
                [1.0, 1.0, 1.0],
            ),
            "xref placement",
        );
        let imported_layer = imported
            .layers()
            .find(|candidate| candidate.name == "PLAN|L")
            .expect("dependent layer round-trips");
        assert!(imported.layer_attributes(imported_layer.id).xref_dependent);
    }
}

#[test]
fn xref_definition_without_an_insert_is_written_but_reported_not_complete() {
    let mut builder = builder_with_tables();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "DETAIL", Point3::default())
        .unwrap();
    builder
        .insert_external_reference(xref(
            "DETAIL",
            "/refs/detail.dwg",
            BlockId(1),
            ExternalReferenceStatus::Missing,
        ))
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, report) = export_db(&db);

    // The definition itself is written as a real xref block...
    let document = read_document(&bytes);
    let record = document
        .block_records
        .get("DETAIL")
        .expect("xref definition is written even without an INSERT");
    assert!(record.flags.is_xref);
    assert_eq!(record.xref_path, "/refs/detail.dwg");
    assert!(record.entity_handles.is_empty());

    // ...but a written attachment with no placement is reported, never silent.
    let missing = entries_with_code(&report, "export.xref_insert_missing");
    assert_eq!(missing.len(), 1, "{:?}", report.entries);
    let message = &missing[0].message;
    assert!(message.contains("DETAIL"), "{message}");
    assert!(message.contains("no written INSERT"), "{message}");
    assert_eq!(report.counts.dropped, 1);
    assert_ne!(report.completeness, Completeness::Complete);
    assert!(entries_with_code(&report, "export.dropped.unreferenced_block").is_empty());

    let imported = import_bytes(&bytes);
    let reference = imported
        .external_reference("DETAIL")
        .expect("definition-only attachment round-trips");
    assert_eq!(reference.raw_path, "/refs/detail.dwg");
    assert!(imported
        .block_by_name("DETAIL")
        .expect("xref block definition")
        .entities
        .is_empty());
}

#[test]
fn xref_without_a_path_is_refused_by_name_and_never_flattened() {
    let mut builder = builder_with_tables();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "NOPATH", Point3::default())
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Line {
                start: p(1000.0, 1000.0, 0.0),
                end: p(1001.0, 1000.0, 0.0),
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            insert_geo(BlockId(1), Transform3::identity()),
            SpaceId::Model,
            0,
        ))
        .unwrap();
    builder
        .insert_external_reference(xref(
            "NOPATH",
            "   ",
            BlockId(1),
            ExternalReferenceStatus::Missing,
        ))
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, report) = export_db(&db);

    // The attachment with no saved path is refused by name; the INSERT of that
    // refused definition is reported separately and its content is not expanded.
    let refused = entries_with_code(&report, "export.xref_path_missing");
    assert_eq!(refused.len(), 1, "{:?}", report.entries);
    let message = &refused[0].message;
    assert!(message.contains("NOPATH"), "{message}");
    assert!(message.contains("no saved path"), "{message}");

    let insert = entries_with_code(&report, "export.xref_insert_not_written");
    assert_eq!(insert.len(), 1, "{:?}", report.entries);
    assert_eq!(insert[0].object, Some(ObjectId(1)));
    assert!(
        insert[0].message.contains("NOPATH"),
        "{}",
        insert[0].message
    );
    assert_eq!(report.counts.dropped, 2);
    assert_ne!(report.completeness, Completeness::Complete);
    assert!(entries_with_code(&report, "export.xref_insert_missing").is_empty());

    let document = read_document(&bytes);
    assert!(document.block_records.get("NOPATH").is_none());
    assert!(read_entities(&bytes).is_empty());
    let text = std::str::from_utf8(&bytes).expect("ASCII DXF is valid UTF-8");
    assert!(!text.contains("1000.0"), "refused xref content leaked");
}

#[test]
fn a_second_xref_definition_with_the_same_block_name_is_refused_by_name() {
    let mut builder = builder_with_tables();
    for (block, name, path) in [(1u128, "A", "a.dwg"), (2, "B", "b.dwg")] {
        builder
            .insert_block(BlockDefinition {
                id: BlockId(block),
                entities: Vec::new(),
                dynamic_visibility: None,
            })
            .unwrap();
        // Both references name their provenance block "DUP": the first writes
        // it, the second collides with the output document's block name.
        builder
            .set_block_metadata(BlockId(block), "DUP", Point3::default())
            .unwrap();
        builder
            .insert_entity(entity(
                block,
                insert_geo(BlockId(block), Transform3::identity()),
                SpaceId::Model,
                block as i64 - 1,
            ))
            .unwrap();
        builder
            .insert_external_reference(xref(
                name,
                path,
                BlockId(block),
                ExternalReferenceStatus::Missing,
            ))
            .unwrap();
    }
    let db = builder.finish().unwrap();
    let (bytes, report) = export_db(&db);

    let conflict = entries_with_code(&report, "export.xref_block_name_conflict");
    assert_eq!(conflict.len(), 1, "{:?}", report.entries);
    assert!(
        conflict[0].message.contains("DUP"),
        "{}",
        conflict[0].message
    );
    assert!(
        conflict[0].message.contains("already owns"),
        "{}",
        conflict[0].message
    );

    let insert = entries_with_code(&report, "export.xref_insert_not_written");
    assert_eq!(insert.len(), 1, "{:?}", report.entries);
    assert_eq!(insert[0].object, Some(ObjectId(2)));
    assert_eq!(report.counts.dropped, 2);
    assert_ne!(report.completeness, Completeness::Complete);

    let document = read_document(&bytes);
    let record = document
        .block_records
        .get("DUP")
        .expect("the first definition is written");
    assert!(record.flags.is_xref);
    assert_eq!(record.xref_path, "a.dwg");
    let written = inserts(&read_entities(&bytes));
    assert_eq!(written.len(), 1, "only the first placement is written");
    assert_eq!(written[0].block_name, "DUP");

    let imported = import_bytes(&bytes);
    let reference = imported
        .external_reference("DUP")
        .expect("the written attachment round-trips");
    assert_eq!(reference.raw_path, "a.dwg");
}

#[test]
fn a_mirrored_xref_placement_is_reported_and_never_flattened() {
    let mut builder = builder_with_tables();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "MIRROR", Point3::default())
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Line {
                start: p(1000.0, 1000.0, 0.0),
                end: p(1001.0, 1000.0, 0.0),
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    let mut mirrored = Transform3::identity();
    mirrored.matrix[0][0] = -1.0;
    builder
        .insert_entity(entity(
            1,
            insert_geo(BlockId(1), mirrored),
            SpaceId::Model,
            0,
        ))
        .unwrap();
    builder
        .insert_external_reference(xref(
            "MIRROR",
            "/refs/mirror.dwg",
            BlockId(1),
            ExternalReferenceStatus::Loaded,
        ))
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, report) = export_db(&db);

    // The xref definition is written, but a mirrored placement cannot be one
    // INSERT; the reference is reported and its content is not expanded.
    let dropped = entries_with_code(&report, "export.xref_insert_not_representable");
    assert_eq!(dropped.len(), 1, "{:?}", report.entries);
    assert_eq!(dropped[0].object, Some(ObjectId(1)));
    assert!(
        dropped[0].message.contains("MIRROR"),
        "{}",
        dropped[0].message
    );
    assert_eq!(report.counts.dropped, 1);
    assert_ne!(report.completeness, Completeness::Complete);
    assert!(entries_with_code(&report, "export.xref_insert_missing").is_empty());

    let document = read_document(&bytes);
    let record = document
        .block_records
        .get("MIRROR")
        .expect("xref definition is written");
    assert!(record.flags.is_xref);
    assert_eq!(record.xref_path, "/refs/mirror.dwg");
    assert!(record.entity_handles.is_empty());
    assert!(read_entities(&bytes).is_empty());
    let text = std::str::from_utf8(&bytes).expect("ASCII DXF is valid UTF-8");
    assert!(!text.contains("1000.0"), "mirrored xref content leaked");
}

#[test]
fn nested_attachments_and_xref_owned_blocks_are_not_host_definition_drops() {
    let mut builder = builder_with_tables();
    // Host attachment SITE (depth 0).
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(11)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "SITE", Point3::default())
        .unwrap();
    // Nested attachment owned by the referenced site.dxf.
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "SITE$0$INNER", Point3::default())
        .unwrap();
    builder
        .insert_entity(entity(
            11,
            insert_geo(BlockId(2), Transform3::identity()),
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    // A block definition from the referenced drawing, reached only from xref
    // content (never from a host model INSERT).
    builder
        .insert_block(BlockDefinition {
            id: BlockId(3),
            entities: vec![EntityId(12)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(3), "SITE$0$PART", Point3::default())
        .unwrap();
    builder
        .insert_entity(entity(
            12,
            SemanticGeometry::Line {
                start: p(1000.0, 1000.0, 0.0),
                end: p(1001.0, 1000.0, 0.0),
            },
            SpaceId::Block(BlockId(3)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            insert_geo(BlockId(1), Transform3::identity()),
            SpaceId::Model,
            0,
        ))
        .unwrap();
    builder
        .insert_external_reference(xref(
            "SITE",
            "site.dwg",
            BlockId(1),
            ExternalReferenceStatus::Loaded,
        ))
        .unwrap();
    let mut nested = xref(
        "SITE$0$INNER",
        "inner.dwg",
        BlockId(2),
        ExternalReferenceStatus::Loaded,
    );
    nested.depth = 1;
    builder.insert_external_reference(nested).unwrap();
    let db = builder.finish().unwrap();
    let (bytes, report) = export_db(&db);

    // Only the host attachment is a written definition; nested attachments and
    // xref-owned blocks are content, never reported as unreferenced host blocks
    // and never dropped as if they were flattened host geometry.
    assert_eq!(report.counts.dropped, 0, "{:?}", report.entries);
    assert_eq!(
        report.completeness,
        Completeness::Complete,
        "{:?}",
        report.entries
    );
    assert!(entries_with_code(&report, "export.dropped.unreferenced_block").is_empty());
    assert!(entries_with_code(&report, "export.xref_insert_missing").is_empty());
    assert!(report
        .notes
        .iter()
        .any(|note| note.code == "export.note.xref_nested_not_written"));

    let document = read_document(&bytes);
    let record = document
        .block_records
        .get("SITE")
        .expect("host attachment is written");
    assert!(record.flags.is_xref);
    assert!(record.entity_handles.is_empty());
    assert!(document.block_records.get("SITE$0$INNER").is_none());
    assert!(document.block_records.get("SITE$0$PART").is_none());
    let written = inserts(&read_entities(&bytes));
    assert_eq!(written.len(), 1, "only the host placement is written");
    assert_eq!(written[0].block_name, "SITE");

    let imported = import_bytes(&bytes);
    let reference = imported
        .external_reference("SITE")
        .expect("host attachment round-trips");
    assert_eq!(reference.raw_path, "site.dwg");
    assert!(imported.external_reference("SITE$0$INNER").is_none());
}
