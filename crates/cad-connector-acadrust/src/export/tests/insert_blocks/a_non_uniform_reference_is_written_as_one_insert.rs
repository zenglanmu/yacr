#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_non_uniform_reference_is_written_as_one_insert_not_exploded() {
    // DXF INSERT carries three independent scale factors, so a non-uniform
    // reference is representable; only a mirror/tilt/shear is not.
    let mut builder = base_builder();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "SQUASHED", p(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Circle {
                center: p(0.0, 0.0, 0.0),
                normal: p(0.0, 0.0, 1.0),
                radius: 1.0,
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    let squashed = placement(p(7.0, -2.0, 0.0), 0.0, [2.0, 3.0, 1.0]);
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: squashed,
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
    let inserts = model_inserts(&document);
    assert_eq!(inserts.len(), 1);
    assert!((inserts[0].x_scale() - 2.0).abs() < 1e-9);
    assert!((inserts[0].y_scale() - 3.0).abs() < 1e-9);
    assert!((inserts[0].z_scale() - 1.0).abs() < 1e-9);

    let reimported = import_bytes(&bytes);
    let transforms = model_insert_geometries(&reimported);
    assert_eq!(transforms.len(), 1);
    assert_transform_close(&transforms[0], &squashed, "non-uniform reference");
}
#[test]
pub(crate) fn a_named_dynamic_block_writes_only_the_active_state_and_declares_it() {
    let mut builder = base_builder();
    for (id, y) in [(2u128, 0.0), (3u128, 1.0)] {
        builder
            .insert_entity(entity(
                id,
                SemanticGeometry::Line {
                    start: p(0.0, y, 0.0),
                    end: p(1.0, y, 0.0),
                },
                SpaceId::Block(BlockId(1)),
                0,
            ))
            .unwrap();
    }
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2), EntityId(3)],
            dynamic_visibility: Some(DynamicBlockVisibility {
                member_entities: vec![EntityId(2), EntityId(3)],
                states: vec![DynamicBlockState {
                    name: "A".into(),
                    entities: vec![EntityId(2)],
                }],
                active_state: Some("A".into()),
            }),
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "DOOR", p(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: placement(p(10.0, 0.0, 0.0), 0.0, [1.0; 3]),
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    let database = builder.finish().unwrap();

    let (bytes, report) = export_db(&database);
    // One real INSERT, and the reduced definition: only the active state's member.
    assert_eq!(count_records(&bytes, "INSERT"), 1);
    let document = read_document(&bytes);
    assert_eq!(block_entities(&document, "DOOR").len(), 1);
    assert!(
        report.entries.iter().any(|entry| {
            entry.code == "export.converted.insert" && entry.message.contains("visibility")
        }),
        "the reduced definition is declared on the reference: {:?}",
        report.entries
    );
}
#[test]
pub(crate) fn a_named_block_that_contains_itself_does_not_write_a_recursive_definition() {
    let mut builder = base_builder();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "LOOP", p(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: Transform3::identity(),
                attributes: Vec::new(),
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
                transform: placement(p(5.0, 0.0, 0.0), 0.0, [1.0; 3]),
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    let database = builder.finish().unwrap();

    let (bytes, report) = export_db(&database);
    // The export terminates and the definition is not self-referential: a DXF
    // block that contains an INSERT of itself would recurse on load.
    assert!(report
        .entries
        .iter()
        .any(|entry| entry.code == "export.dropped.insert_cycle"));
    let document = read_document(&bytes);
    assert_eq!(
        count_records(&bytes, "INSERT"),
        1,
        "only the model reference"
    );
    assert!(block_entities(&document, "LOOP").is_empty());
    let reimported = import_bytes(&bytes);
    assert_eq!(
        model_insert_geometries(&reimported).len(),
        1,
        "the host reference survives"
    );
}
