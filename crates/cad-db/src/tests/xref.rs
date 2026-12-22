//! External-reference metadata and provenance.

use super::*;

fn reference(name: &str, block: Option<BlockId>) -> ExternalReference {
    ExternalReference {
        name: name.to_string(),
        raw_path: r".\xref\base.dwg".to_string(),
        resolved_path: Some("/work/drawings/xref/base.dwg".to_string()),
        block,
        overlay: false,
        depth: 0,
        status: ExternalReferenceStatus::Loaded,
        reason: None,
        path_type: None,
    }
}

fn builder_with_block() -> DrawingDatabaseBuilder {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder
        .insert_block(BlockDefinition {
            id: BlockId(3),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
}

#[test]
fn external_reference_round_trips_through_the_builder() {
    let mut builder = builder_with_block();
    let inserted = reference("XREF-A", Some(BlockId(3)));
    builder.insert_external_reference(inserted.clone()).unwrap();
    let database = builder.finish().unwrap();

    assert_eq!(database.external_references().count(), 1);
    let stored = database
        .external_reference("XREF-A")
        .expect("reference is stored");
    assert_eq!(stored, &inserted);
    assert_eq!(stored.raw_path, r".\xref\base.dwg");
    assert_eq!(
        stored.resolved_path.as_deref(),
        Some("/work/drawings/xref/base.dwg")
    );
    assert_eq!(
        database.external_reference_for_block(BlockId(3)),
        Some(&inserted)
    );
    assert!(database.is_xref_block(BlockId(3)));
    assert!(!database.is_xref_block(BlockId(4)));
    assert!(!database.is_xref_block(BlockId(0)));
    assert!(database.external_reference("missing").is_none());
    // Import metadata does not invent a revision or a transaction.
    assert_eq!(database.revision(), Revision(0));
}

#[test]
fn duplicate_external_reference_names_are_refused() {
    let mut builder = builder_with_block();
    builder
        .insert_external_reference(reference("XREF-A", Some(BlockId(3))))
        .unwrap();
    let duplicate = builder.insert_external_reference(reference("XREF-A", None));
    assert!(matches!(duplicate, Err(CadError::InvalidInput(_))));
    // The refused insert left the original entry intact.
    assert!(builder
        .insert_external_reference(reference("XREF-B", None))
        .is_ok());
    let database = builder.finish().unwrap();
    assert_eq!(database.external_references().count(), 2);
    assert_eq!(
        database.external_reference("XREF-A").unwrap().block,
        Some(BlockId(3))
    );
}

#[test]
fn dangling_provenance_block_is_refused_at_finish() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(8));
    builder
        .insert_external_reference(reference("XREF-MISSING", Some(BlockId(99))))
        .unwrap();
    let error = builder.finish().unwrap_err();
    match error {
        CadError::Invariant(message) => {
            assert!(
                message.contains("external reference 'XREF-MISSING'"),
                "unexpected message: {message}"
            );
            assert!(
                message.contains("missing block"),
                "unexpected message: {message}"
            );
        }
        other => panic!("expected an invariant failure, got {other:?}"),
    }
}

#[test]
fn databases_without_xrefs_have_an_empty_reference_map() {
    let database = DrawingDatabaseBuilder::new(DatabaseId(9)).finish().unwrap();
    assert_eq!(database.external_references().count(), 0);
    assert!(database.external_reference("anything").is_none());
    assert!(database.external_reference_for_block(BlockId(0)).is_none());
    assert!(!database.is_xref_block(BlockId(0)));
}

#[test]
fn external_reference_status_strings_are_stable() {
    let cases = [
        (ExternalReferenceStatus::Loaded, "loaded", true),
        (ExternalReferenceStatus::Missing, "missing", false),
        (
            ExternalReferenceStatus::BrowserUnavailable,
            "browser-unavailable",
            false,
        ),
        (ExternalReferenceStatus::RefusedPath, "refused-path", false),
        (ExternalReferenceStatus::Unloaded, "unloaded", false),
        (ExternalReferenceStatus::Cycle, "cycle", false),
        (
            ExternalReferenceStatus::DepthExceeded,
            "depth-exceeded",
            false,
        ),
        (
            ExternalReferenceStatus::SkippedOverlay,
            "skipped-overlay",
            false,
        ),
        (ExternalReferenceStatus::Unsupported, "unsupported", false),
    ];
    for (status, spelling, loaded) in cases {
        assert_eq!(status.as_str(), spelling);
        assert_eq!(status.is_loaded(), loaded);
    }
}

fn point3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn line_in(id: u128, layer: u128, space: SpaceId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer),
        space,
        geometry: SemanticGeometry::Line {
            start: point3(0.0, 0.0, 0.0),
            end: point3(1.0, 0.0, 0.0),
        },
        draw_order: 0,
    }
}

fn insert_of(id: u128, block: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(block),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: 0,
    }
}

fn snapshot(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

fn detach_db() -> (DrawingDatabase, ExternalReference) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(2),
            name: "XREF-A|WALLS".into(),
            visible: true,
        })
        .unwrap();
    let attributes = LayerAttributes {
        xref_dependent: true,
        ..Default::default()
    };
    builder
        .set_layer_attributes(LayerId(2), attributes)
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(3),
            entities: vec![EntityId(4)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(3), "XREF-A", point3(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_entity(line_in(4, 2, SpaceId::Block(BlockId(3))))
        .unwrap();
    builder.insert_entity(insert_of(1, 3)).unwrap();
    let reference = reference("XREF-A", Some(BlockId(3)));
    builder
        .insert_external_reference(reference.clone())
        .unwrap();
    (builder.finish().expect("valid fixture"), reference)
}

#[test]
fn xref_patch_combined_apply_is_one_revision_and_the_row_shape_round_trips() {
    let (mut db, reference) = detach_db();
    // The import-time row shape still round-trips through the snapshot codec
    // unchanged (no minor bump / no new field).
    let reopened = DrawingDatabase::from_snapshot(&snapshot(&db)).expect("pre-detach reopen");
    assert_eq!(reopened.external_reference("XREF-A"), Some(&reference));
    assert_eq!(reopened.revision(), db.revision());

    let plan = db.plan_xref_detach("XREF-A").expect("plan");
    assert_eq!(plan.reference, reference);
    assert_eq!(plan.instance_count, 1);
    let patch = XrefPatch {
        name: "XREF-A".into(),
        before: Some(reference.clone()),
        after: None,
    };
    assert_eq!(patch.inverse().before, None);
    assert_eq!(patch.inverse().after, Some(reference.clone()));
    let block_changes: Vec<(BlockId, Option<BlockRow>)> =
        plan.block_rows.iter().map(|(id, _)| (*id, None)).collect();
    let entity_changes: Vec<(EntityId, Option<DbEntity>)> =
        plan.entity_rows.iter().map(|(id, _)| (*id, None)).collect();
    let layer_changes: Vec<(LayerId, Option<LayerRow>)> =
        plan.layer_rows.iter().map(|(id, _)| (*id, None)).collect();
    let xref_changes: Vec<(String, Option<ExternalReference>)> = plan
        .xref_rows
        .iter()
        .map(|(name, _)| (name.clone(), None))
        .collect();
    let before_revision = db.revision();
    let changes = db
        .apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            "XREF DETACH",
            TransactionId(1),
            &block_changes,
            entity_changes,
            &[],
            &layer_changes,
            &xref_changes,
        )
        .expect("detach apply");
    assert_eq!(changes.before, before_revision);
    assert_eq!(changes.after, Revision(before_revision.0 + 1));
    assert!(changes
        .scope
        .tables
        .contains(&TableKind::ExternalReferences));
    assert!(db.external_reference("XREF-A").is_none());
    assert!(db.block(BlockId(3)).is_none());
    assert!(db.entity(EntityId(4)).is_none());
    assert!(db.entity(EntityId(1)).is_none());
    assert!(db.layers().all(|layer| layer.name != "XREF-A|WALLS"));

    let after = snapshot(&db);
    // The snapshot always writes all ten row tables, including empty ones (so
    // a reader never guesses "missing" vs "not modelled"); the detached xref
    // table is therefore present and empty.
    let rows = after
        .tables
        .get(TableKind::ExternalReferences)
        .expect("the empty xref table is still written");
    assert!(rows.is_empty(), "the detached xref row is gone: {rows:?}");
    let hydrated = DrawingDatabase::from_snapshot(&after).expect("post-detach reopen");
    assert!(hydrated.external_reference("XREF-A").is_none());
    assert!(hydrated.block(BlockId(3)).is_none());
}

#[test]
fn xref_batch_refuses_dangling_provenance_and_unknown_deletes_without_writing() {
    let (mut db, _reference) = detach_db();
    let before = db.revision();
    // Deleting the block + its INSERT instance while leaving the xref row
    // would leave a dangling provenance block: refused before any mutation.
    let error = db
        .apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            "dangling",
            TransactionId(1),
            &[(BlockId(3), None)],
            vec![(EntityId(1), None), (EntityId(4), None)],
            &[],
            &[],
            &[],
        )
        .expect_err("dangling provenance refused");
    assert!(
        format!("{error:?}").contains("xref.block_missing"),
        "{error:?}"
    );
    assert_eq!(db.revision(), before);
    assert!(db.block(BlockId(3)).is_some());
    assert!(db.entity(EntityId(1)).is_some());
    assert!(db.external_reference("XREF-A").is_some());

    let error = db
        .apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            "unknown row",
            TransactionId(2),
            &[],
            Vec::new(),
            &[],
            &[],
            &[("NOPE".to_string(), None)],
        )
        .expect_err("unknown xref row refused");
    assert!(
        format!("{error:?}").contains("xref.detach_unknown"),
        "{error:?}"
    );
    assert_eq!(db.revision(), before);
}

#[test]
fn xref_unload_keeps_every_row_and_hides_the_instances_by_status() {
    let (mut db, reference) = detach_db();
    assert!(!db.entity_hidden(EntityId(1)));
    let plan = db.plan_xref_unload("XREF-A").expect("unload plan");
    assert_eq!(plan.reference, reference);
    assert_eq!(plan.unloaded.status, ExternalReferenceStatus::Unloaded);
    assert_eq!(plan.unloaded.reason, None);
    assert_eq!(plan.unloaded.raw_path, reference.raw_path);
    assert_eq!(plan.unloaded.resolved_path, reference.resolved_path);
    assert_eq!(plan.unloaded.block, reference.block);
    assert_eq!(plan.instance_entities, vec![EntityId(1)]);

    let before = db.revision();
    let changes = db
        .apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            "XREF UNLOAD",
            TransactionId(1),
            &[],
            Vec::new(),
            &[],
            &[],
            &[("XREF-A".to_string(), Some(plan.unloaded.clone()))],
        )
        .expect("unload apply");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, Revision(before.0 + 1));
    assert!(changes
        .scope
        .tables
        .contains(&TableKind::ExternalReferences));

    // Unload keeps the row, block, member, layer and INSERT row.
    assert_eq!(
        db.external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Unloaded
    );
    assert!(db.block(BlockId(3)).is_some());
    assert!(db.entity(EntityId(4)).is_some());
    assert!(db.entity(EntityId(1)).is_some());
    assert!(db.layers().any(|layer| layer.name == "XREF-A|WALLS"));
    // Only the INSERT of the non-loaded reference is hidden; the member row
    // inside the owned block is untouched and the block member list still
    // returns it to a direct block query.
    assert!(db.entity_hidden(EntityId(1)));
    assert!(!db.entity_hidden(EntityId(4)));
    assert_eq!(db.block_entities(BlockId(3)).len(), 1);

    // The status row shape did not change: a reopen decodes it and derives the
    // same display hiding.
    let hydrated = DrawingDatabase::from_snapshot(&snapshot(&db)).expect("reopen");
    assert_eq!(
        hydrated.external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Unloaded
    );
    assert!(hydrated.entity_hidden(EntityId(1)));
    assert!(!hydrated.entity_hidden(EntityId(4)));
    assert!(hydrated.block(BlockId(3)).is_some());
    assert!(hydrated.entity(EntityId(1)).is_some());

    // Restoring the previous row restores the display without any entity
    // rewrite (the same row swap undo replays).
    let loaded = ExternalReference {
        status: ExternalReferenceStatus::Loaded,
        ..plan.unloaded.clone()
    };
    let before_restore = db.revision();
    let restore = db
        .apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            "undo unload",
            TransactionId(2),
            &[],
            Vec::new(),
            &[],
            &[],
            &[("XREF-A".to_string(), Some(loaded))],
        )
        .expect("restore apply");
    assert_eq!(restore.after, Revision(before_restore.0 + 1));
    assert!(!db.entity_hidden(EntityId(1)));
}

#[test]
fn xref_unload_plan_refuses_unknown_empty_and_already_without_writing() {
    let (mut db, _) = detach_db();
    let before = db.revision();
    let error = db.plan_xref_unload("NOPE").expect_err("unknown");
    assert!(
        format!("{error:?}").contains("xref.unload_unknown"),
        "{error:?}"
    );
    let error = db.plan_xref_unload("  ").expect_err("empty");
    assert!(
        format!("{error:?}").contains("xref.unload_name_empty"),
        "{error:?}"
    );
    assert_eq!(db.revision(), before);

    // Already unloaded refuses by name.
    let plan = db.plan_xref_unload("XREF-A").expect("plan");
    db.apply_drawing_changes_with_blocks_display_layers_and_xrefs(
        "XREF UNLOAD",
        TransactionId(1),
        &[],
        Vec::new(),
        &[],
        &[],
        &[("XREF-A".to_string(), Some(plan.unloaded.clone()))],
    )
    .expect("unload apply");
    let after_unload = db.revision();
    let error = db.plan_xref_unload("XREF-A").expect_err("already");
    assert!(
        format!("{error:?}").contains("xref.unload_already"),
        "{error:?}"
    );
    assert_eq!(db.revision(), after_unload);
    assert_eq!(
        db.external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Unloaded
    );
}

#[test]
fn xref_unload_plan_refuses_two_direct_references_sharing_a_block() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(3),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(3), "XREF-A", point3(0.0, 0.0, 0.0))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(BlockId(3))))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-B", Some(BlockId(3))))
        .unwrap();
    let db = builder.finish().expect("valid fixture");
    let before = db.revision();
    let error = db.plan_xref_unload("XREF-A").expect_err("shared block");
    assert!(
        format!("{error:?}").contains("xref.unload_in_use"),
        "{error:?}"
    );
    assert_eq!(db.revision(), before);
    assert_eq!(
        db.external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );
}
