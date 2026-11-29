#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn entity(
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
pub(crate) fn base_builder() -> DrawingDatabaseBuilder {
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
/// `T(translation) · R(rotation radians) · S(scale)` — the placement convention
/// the importer bakes the block base point into.
pub(crate) fn placement(translation: Point3, rotation: f64, scale: [f64; 3]) -> Transform3 {
    let (sin, cos) = rotation.sin_cos();
    let mut linear = Transform3::identity();
    linear.matrix[0][0] = cos * scale[0];
    linear.matrix[1][0] = sin * scale[0];
    linear.matrix[0][1] = -sin * scale[1];
    linear.matrix[1][1] = cos * scale[1];
    linear.matrix[2][2] = scale[2];
    Transform3::translation(translation).matrix_mul(&linear)
}
pub(crate) fn mirror_at(translation: Point3) -> Transform3 {
    let mut mirror = Transform3::identity();
    mirror.matrix[0][0] = -1.0;
    Transform3::translation(translation).matrix_mul(&mirror)
}
pub(crate) fn assert_transform_close(actual: &Transform3, expected: &Transform3, what: &str) {
    for (row, (a, b)) in actual.matrix.iter().zip(expected.matrix.iter()).enumerate() {
        for (column, (x, y)) in a.iter().zip(b.iter()).enumerate() {
            assert!(
                (x - y).abs() < 1e-9,
                "{what}: matrix[{row}][{column}] is {x}, expected {y}"
            );
        }
    }
}
pub(crate) fn assert_vertices_close(actual: &[[f64; 2]], expected: &[[f64; 2]]) {
    assert_eq!(actual.len(), expected.len(), "vertex count: {actual:?}");
    for (a, b) in actual.iter().zip(expected.iter()) {
        assert!(
            (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9,
            "vertex {a:?} != {b:?}"
        );
    }
}
/// Entities owned by one written block definition, in output order.
pub(crate) fn block_entities(document: &acadrust::CadDocument, name: &str) -> Vec<EntityType> {
    let record = document
        .block_records
        .get(name)
        .unwrap_or_else(|| panic!("no BLOCK_RECORD named {name}"));
    record
        .entity_handles
        .iter()
        .filter_map(|handle| document.get_entity(*handle).cloned())
        .collect()
}
/// How many BLOCK_RECORDs carry `name` (a definition must be written once).
pub(crate) fn block_record_count(document: &acadrust::CadDocument, name: &str) -> usize {
    document
        .block_records
        .iter()
        .filter(|record| record.name.eq_ignore_ascii_case(name))
        .count()
}
/// Model-space INSERT records of a written document.
pub(crate) fn model_inserts(document: &acadrust::CadDocument) -> Vec<DxfInsert> {
    let model = document
        .block_records
        .get("*Model_Space")
        .expect("the writer always emits the model-space block record");
    model
        .entity_handles
        .iter()
        .filter_map(|handle| match document.get_entity(*handle) {
            Some(EntityType::Insert(insert)) => Some(insert.clone()),
            _ => None,
        })
        .collect()
}
pub(crate) fn count_records(bytes: &[u8], record: &str) -> usize {
    dxf_pairs(bytes)
        .iter()
        .filter(|(code, value)| *code == 0 && value == record)
        .count()
}
pub(crate) fn read_document(bytes: &[u8]) -> acadrust::CadDocument {
    DxfReader::from_reader(Cursor::new(bytes.to_vec()))
        .unwrap()
        .read()
        .unwrap()
}
pub(crate) fn model_insert_geometries(database: &DrawingDatabase) -> Vec<Transform3> {
    let mut insertions: Vec<(i64, Transform3)> = database
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert { transform, .. } => Some((entity.draw_order, *transform)),
            _ => None,
        })
        .collect();
    insertions.sort_by_key(|(order, _)| *order);
    insertions.into_iter().map(|(_, t)| t).collect()
}

// ---------------------------------------------------------------------------
// BLOCKS + INSERT
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_named_block_with_two_references_exports_blocks_and_inserts() {
    let mut builder = base_builder();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "GEAR", p(0.0, 0.0, 0.0))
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
    // One reference rotated 90°, one scaled 2× and moved.
    let rotated = placement(p(5.0, 0.0, 0.0), std::f64::consts::FRAC_PI_2, [1.0; 3]);
    let scaled = placement(p(20.0, 0.0, 0.0), 0.0, [2.0, 2.0, 1.0]);
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: rotated,
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            3,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: scaled,
                attributes: Vec::new(),
            },
            SpaceId::Model,
            1,
        ))
        .unwrap();
    let database = builder.finish().unwrap();

    let (bytes, report) = export_db(&database);
    // No reference converted: block identity is no longer a loss.
    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.converted.insert"),
        "a representable reference is not a conversion: {:?}",
        report.entries
    );
    let text = std::str::from_utf8(&bytes).expect("ASCII DXF is valid UTF-8");
    assert!(text.contains("BLOCKS"), "the BLOCKS section is written");
    assert_eq!(count_records(&bytes, "INSERT"), 2, "two INSERT records");

    // The definition is written once, with its member in block-local coordinates.
    let document = read_document(&bytes);
    assert_eq!(block_record_count(&document, "GEAR"), 1);
    let members = block_entities(&document, "GEAR");
    assert_eq!(members.len(), 1, "the member is written in block space");
    match &members[0] {
        EntityType::Line(line) => {
            assert_eq!(line.start, Vector3::new(0.0, 0.0, 0.0));
            assert_eq!(line.end, Vector3::new(1.0, 0.0, 0.0));
        }
        other => panic!("expected the block-local LINE, got {other:?}"),
    }
    // Both records name the block and carry their own placement.
    let inserts = model_inserts(&document);
    assert_eq!(inserts.len(), 2);
    assert!(inserts.iter().all(|insert| insert.block_name == "GEAR"));
    assert!((inserts[0].rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert!((inserts[0].insert_point - Vector3::new(5.0, 0.0, 0.0)).length() < 1e-9);
    assert!((inserts[1].x_scale() - 2.0).abs() < 1e-9);
    assert!((inserts[1].insert_point - Vector3::new(20.0, 0.0, 0.0)).length() < 1e-9);

    // Re-import puts both instances back where they were, and keeps the name.
    let reimported = import_bytes(&bytes);
    let transforms = model_insert_geometries(&reimported);
    assert_eq!(transforms.len(), 2);
    assert_transform_close(&transforms[0], &rotated, "rotated reference");
    assert_transform_close(&transforms[1], &scaled, "scaled reference");
    let block = reimported
        .blocks()
        .find(|block| reimported.block_name(block.id) == Some("GEAR"))
        .expect("the block definition survives the round trip");
    assert!(reimported
        .block(block.id)
        .is_some_and(|definition| definition.entities.len() == 1));
}
#[test]
pub(crate) fn a_nested_block_reference_round_trips_as_a_nested_insert() {
    let mut builder = base_builder();
    // INNER: one line. OUTER: an INSERT of INNER, rotated inside the definition.
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: vec![EntityId(3)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "INNER", p(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "OUTER", p(0.0, 0.0, 0.0))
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
    let nested = placement(p(10.0, 0.0, 0.0), std::f64::consts::FRAC_PI_2, [1.0; 3]);
    builder
        .insert_entity(entity(
            3,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: nested,
                attributes: Vec::new(),
            },
            SpaceId::Block(BlockId(2)),
            0,
        ))
        .unwrap();
    let outer = placement(p(100.0, 50.0, 0.0), 0.0, [1.0; 3]);
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(2),
                transform: outer,
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    let database = builder.finish().unwrap();

    let (bytes, report) = export_db(&database);
    assert!(
        report
            .entries
            .iter()
            .all(|entry| entry.code != "export.converted.insert"),
        "{:?}",
        report.entries
    );

    let document = read_document(&bytes);
    // Each definition exactly once, even though OUTER's member references INNER.
    assert_eq!(block_record_count(&document, "INNER"), 1);
    assert_eq!(block_record_count(&document, "OUTER"), 1);
    let outer_members = block_entities(&document, "OUTER");
    assert_eq!(outer_members.len(), 1);
    match &outer_members[0] {
        EntityType::Insert(insert) => {
            assert_eq!(insert.block_name, "INNER");
            assert!((insert.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
            assert!((insert.insert_point - Vector3::new(10.0, 0.0, 0.0)).length() < 1e-9);
        }
        other => panic!("expected the nested INSERT, got {other:?}"),
    }

    // The nested placement survives: the outer instance is in model space and the
    // inner one keeps its block-local placement inside OUTER.
    let reimported = import_bytes(&bytes);
    let transforms = model_insert_geometries(&reimported);
    assert_eq!(transforms.len(), 1, "only OUTER is a model-space reference");
    assert_transform_close(&transforms[0], &outer, "outer reference");
    let nested_transforms: Vec<Transform3> = reimported
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Block(_)))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert { transform, .. } => Some(*transform),
            _ => None,
        })
        .collect();
    assert_eq!(nested_transforms.len(), 1);
    assert_transform_close(&nested_transforms[0], &nested, "nested reference");
}
