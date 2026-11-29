#![allow(unused_imports, unused_macros)]
use super::*;

/// Property 4: a load -> save cycle reproduces the archive byte for byte.
#[test]
pub(crate) fn two_saves_of_one_document_are_byte_identical() {
    let db = database();
    let first_snapshot = snapshot_of(&db, Revision(7));
    let first = write_archive(&mut ZipDocumentStore::new(), &first_snapshot).0;

    let mut store = ZipDocumentStore::new();
    let loaded = read_archive(&mut store, &first);
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("hydrate");
    let second_snapshot = snapshot_of(&reopened, Revision(7));
    assert_eq!(
        second_snapshot, first_snapshot,
        "the second save must encode the same document, or determinism is untested"
    );

    let second = write_archive(&mut store, &second_snapshot).0;
    assert_eq!(
        first, second,
        "the archive is a pure function of the snapshot"
    );
}
/// Property 5: content spot-checks a table-only or element-only check would miss.
#[test]
pub(crate) fn content_that_a_table_only_check_would_miss_survives() {
    let db = database();
    let reopened = round_trip(&db);

    // Entities: same count, same ids.
    let source_ids: Vec<EntityId> = db.entities().map(|entity| entity.id).collect();
    let reopened_ids: Vec<EntityId> = reopened.entities().map(|entity| entity.id).collect();
    assert_eq!(reopened.entity_count(), 3);
    assert_eq!(reopened_ids, source_ids, "the id set, not just the count");

    // The second layer's lineweight (its attributes are a separate table).
    assert_eq!(
        reopened.layer_attributes(LayerId(1)).lineweight,
        LayerLineWeight::Hundredths(35)
    );

    // The block's member list (stored on the block row and in the element shard).
    assert_eq!(
        reopened
            .block(BlockId(1))
            .map(|block| block.entities.clone()),
        Some(vec![EntityId(3)])
    );

    // Both viewports of the paper layout, including the per-viewport override.
    let sheet = reopened.layout(LayoutId(1)).expect("paper layout");
    assert_eq!(sheet.viewports.len(), 2);
    assert_eq!(sheet.viewports[0].layer_overrides.len(), 0);
    assert_eq!(sheet.viewports[1].clip.len(), 4);
    assert_eq!(
        sheet.viewports[1].layer_overrides.get(&LayerId(1)),
        Some(&true)
    );

    // Drawing-global scalars.
    assert_eq!(reopened.linetype_scale(), 2.5);
    assert!(reopened.point_display_size().is_nan());
    assert_eq!(reopened.code_page(), Some("ANSI_936"));

    // Hidden-entity membership: present for the paper entity, absent elsewhere.
    assert!(reopened.entity_hidden(EntityId(2)));
    assert!(!reopened.entity_hidden(EntityId(1)));

    // Exactly one entity in the paper space, and it is the hidden one.
    let paper = reopened.layout_entities(LayoutId(1));
    assert_eq!(paper.len(), 1);
    assert_eq!(paper[0].id, EntityId(2));
}
/// Property 6: an unmodelled entry survives two real saves and is reported.
#[test]
pub(crate) fn a_foreign_entry_survives_a_real_save_cycle() {
    let snapshot = snapshot_of(&database(), Revision(7));
    let base = write_archive(&mut ZipDocumentStore::new(), &snapshot).0;
    let previous = with_unlisted_entry(&base, FOREIGN_PATH, FOREIGN_BODY);

    // First save: the store is handed the archive that holds the unknown entry.
    let mut store = ZipDocumentStore::new().with_previous(Some(previous));
    let (bytes, report) = write_archive(&mut store, &snapshot);
    // The foreign entry is one of the raw copies; untouched shards are the others.
    assert!(report.entries_copied >= 1, "{report:?}");

    // Second save: a fresh store reads the archive (keeping it for preservation)
    // and writes it again.
    let mut store = ZipDocumentStore::new();
    let loaded = read_archive(&mut store, &bytes);
    assert_eq!(
        loaded.manifest.foreign_entries,
        vec![FOREIGN_PATH.to_string()],
        "the reopened manifest must report the carried entry"
    );
    assert_eq!(loaded.snapshot, snapshot, "the document still round-trips");
    let (bytes, report) = write_archive(&mut store, &loaded.snapshot);
    assert!(report.entries_copied >= 1, "{report:?}");

    // Reopen the final archive: the entry is still there, byte-identical, and
    // recorded as foreign rather than modelled.
    let loaded = read_archive(&mut ZipDocumentStore::new(), &bytes);
    assert_eq!(
        loaded.manifest.foreign_entries,
        vec![FOREIGN_PATH.to_string()]
    );
    let (entries, manifest) = explode(&bytes);
    let carried = entries
        .iter()
        .find(|(name, _)| name == FOREIGN_PATH)
        .expect("the foreign entry is preserved");
    assert_eq!(carried.1, FOREIGN_BODY);
    let record = manifest["entries"]
        .as_array()
        .expect("manifest entries")
        .iter()
        .find(|record| record["path"] == FOREIGN_PATH)
        .expect("the carried entry is recorded");
    assert_eq!(record["foreign"], Value::Bool(true));
}
/// A paper layout and a block with the same sequence are two distinct models.
///
/// Both allocators start at 1, so this is the ordinary case, not a contrived
/// one: a document whose paper space and block both carry sequence 1 must store
/// one shard per model and read both back.
#[test]
pub(crate) fn paper_and_block_models_with_equal_sequences_do_not_collide() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(11));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("insert layer");
    builder
        .insert_layout(Layout {
            id: LayoutId(0),
            name: "Model".to_string(),
            viewports: vec![],
        })
        .expect("model layout");
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".to_string(),
            viewports: vec![],
        })
        .expect("paper layout");
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .expect("insert block");
    // One element per model, so a collision cannot hide behind an empty model.
    builder
        .insert_entity(line(1, LayerId(0), SpaceId::Paper(LayoutId(1))))
        .expect("paper entity");
    builder
        .insert_entity(line(2, LayerId(0), SpaceId::Block(BlockId(1))))
        .expect("block entity");
    let db = builder.finish().expect("build the colliding database");

    let reopened = round_trip(&db);
    assert_eq!(
        reopened
            .layout_entities(LayoutId(1))
            .iter()
            .map(|entity| entity.id)
            .collect::<Vec<_>>(),
        vec![EntityId(1)],
        "the paper model keeps its own element"
    );
    assert_eq!(
        reopened
            .block(BlockId(1))
            .map(|block| block.entities.clone()),
        Some(vec![EntityId(2)]),
        "the block model keeps its own element"
    );
    assert_eq!(
        reopened
            .entity(EntityId(1))
            .map(|entity| entity.space.clone()),
        Some(SpaceId::Paper(LayoutId(1)))
    );
    assert_eq!(
        reopened
            .entity(EntityId(2))
            .map(|entity| entity.space.clone()),
        Some(SpaceId::Block(BlockId(1)))
    );
}

// ------------------------------------------------------- BIM (ADR-0042 D6) ---
pub(crate) fn bim_source() -> BimSource {
    BimSource {
        connector: "ifc".to_string(),
        document_id: Some("doc-1".to_string()),
        id: Some("2O2Fr$t4X7Zf8Q".to_string()),
        native_id: Some("22".to_string()),
    }
}
/// A database carrying one BIM element and the three definition rows it
/// references. Deliberately separate from [`database()`]: the shared fixture must
/// stay a minor-4 archive so its "every table" count and byte assertions keep
/// meaning what they say.
pub(crate) fn bim_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(line(1, LayerId(0), SpaceId::Model))
        .expect("entity");

    let mut definitions = BimDefinitions::new();
    definitions
        .insert(BimDefinition::Level {
            id: "level:ifc:doc-1:L1".to_string(),
            name: "Level 1".to_string(),
            elevation: Some(0.0),
            source: bim_source(),
            evidence: BimEvidence::Declared,
        })
        .expect("level");
    definitions
        .insert(BimDefinition::Type {
            id: "type:ifc:doc-1:T1".to_string(),
            name: "Basic Wall:Generic 200mm".to_string(),
            class: Some("IfcWallType".to_string()),
            category: Some("IfcWall".to_string()),
            psets: Vec::new(),
            source: bim_source(),
            evidence: BimEvidence::Declared,
        })
        .expect("type");
    definitions
        .insert(BimDefinition::Material {
            id: "material:ifc:doc-1:M1".to_string(),
            name: "Concrete".to_string(),
            source: bim_source(),
            evidence: BimEvidence::Declared,
        })
        .expect("material");
    builder
        .set_bim_definitions(definitions)
        .expect("definitions");

    builder
        .set_entity_bim(
            EntityId(1),
            BimElement {
                category: Some("IfcWall".to_string()),
                name: Some("Basic Wall:Generic 200mm".to_string()),
                source: bim_source(),
                level: Some("level:ifc:doc-1:L1".to_string()),
                element_type: Some("type:ifc:doc-1:T1".to_string()),
                material: Some("material:ifc:doc-1:M1".to_string()),
                psets: vec![BimPropertySet {
                    name: "Pset_WallCommon".to_string(),
                    properties: vec![
                        BimProperty {
                            name: "IsExternal".to_string(),
                            value: BimValue::Bool(true),
                        },
                        BimProperty {
                            name: "Reference".to_string(),
                            value: BimValue::Real {
                                value: 0.2,
                                ifc_type: Some("IfcPositiveLengthMeasure".to_string()),
                                unit: Some("m".to_string()),
                            },
                        },
                        BimProperty {
                            name: "Comment".to_string(),
                            value: BimValue::Null,
                        },
                    ],
                }],
                evidence: BimEvidence::Declared,
            },
        )
        .expect("bim");
    builder.finish().expect("database")
}
#[test]
pub(crate) fn bim_data_is_a_fixed_point_through_a_minor_seven_archive() {
    let db = bim_database();
    let first = snapshot_of(&db, Revision(3));
    let (bytes, _) = write_archive(&mut ZipDocumentStore::new(), &first);
    let (_, manifest) = explode(&bytes);
    assert_eq!(
        manifest["format"]["minor"],
        Value::from(7),
        "BIM data earns minor 7 (ADR-0042 D3 tail/D6)"
    );

    let loaded = read_archive(&mut ZipDocumentStore::new(), &bytes);
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("hydrate");
    assert_eq!(
        reopened.bim_element(EntityId(1)),
        db.bim_element(EntityId(1)),
        "the element's BIM block survives the archive"
    );
    assert_eq!(
        reopened.bim_definitions(),
        db.bim_definitions(),
        "the shared definition table survives the archive"
    );
    assert_eq!(
        reopened.bim_key(EntityId(1)),
        db.bim_key(EntityId(1)),
        "the logical-component key is derived from the persisted source"
    );
    assert_eq!(
        snapshot_of(&reopened, Revision(3)),
        first,
        "database -> archive -> database -> snapshot must lose no BIM field"
    );
}
