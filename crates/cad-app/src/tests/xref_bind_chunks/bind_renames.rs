
fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn db_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn line(id: u128, layer: u128, space: SpaceId, order: i64) -> DbEntity {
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
        draw_order: order,
    }
}

fn insert(id: u128, block: u128, space: SpaceId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Insert {
            block: BlockId(block),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: order,
    }
}

fn reference(name: &str, block: Option<u128>, depth: u32) -> ExternalReference {
    ExternalReference {
        name: name.into(),
        raw_path: format!(r".\refs\{name}.dwg"),
        resolved_path: Some(format!("/refs/{name}.dwg")),
        block: block.map(BlockId),
        overlay: false,
        depth,
        status: ExternalReferenceStatus::Loaded,
        reason: None,
        path_type: None,
    }
}

fn layer(builder: &mut DrawingDatabaseBuilder, id: u128, name: &str, xref: bool, locked: bool) {
    builder
        .insert_layer(Layer {
            id: LayerId(id),
            name: name.into(),
            visible: true,
        })
        .unwrap();
    let mut attributes = LayerAttributes::default();
    attributes.xref_dependent = xref;
    attributes.locked = locked;
    if xref || locked {
        builder
            .set_layer_attributes(LayerId(id), attributes)
            .unwrap();
    }
}

fn block(builder: &mut DrawingDatabaseBuilder, id: u128, name: &str, members: &[u128]) {
    builder
        .insert_block(BlockDefinition {
            id: BlockId(id),
            entities: members.iter().map(|member| EntityId(*member)).collect(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(id), name, point(0.0, 0.0))
        .unwrap();
}

fn publish(app: &mut Application, builder: DrawingDatabaseBuilder) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().expect("valid fixture"));
}

/// The main bind fixture:
///
/// * layers: 0 `0`, 1 `HOST`, 2 `XREF-A|WALLS` (xref-dependent), 3
///   `XREF-A|SHARED` (xref-dependent and also used by surviving host line 50),
///   4 `XREF-B|WALLS` (xref-dependent, other reference);
/// * blocks: 1 `XREF-A` members [10, 11, 13]; 2 `XREF-A$0$NESTED` member [12]
///   (referenced by INSERT 13 inside block 1); 3 `XREF-B` member [30];
/// * entities: 1 & 2 INSERT block 1 in model space; 20 INSERT block 3; 50 host
///   line on the shared xref layer; 51 host line on HOST.
fn fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "HOST", false, false);
    layer(&mut builder, 2, "XREF-A|WALLS", true, false);
    layer(&mut builder, 3, "XREF-A|SHARED", true, false);
    layer(&mut builder, 4, "XREF-B|WALLS", true, false);
    block(&mut builder, 1, "XREF-A", &[10, 11, 13]);
    block(&mut builder, 2, "XREF-A$0$NESTED", &[12]);
    block(&mut builder, 3, "XREF-B", &[30]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(11, 1, SpaceId::Block(BlockId(1)), 1))
        .unwrap();
    builder
        .insert_entity(line(12, 2, SpaceId::Block(BlockId(2)), 2))
        .unwrap();
    builder
        .insert_entity(insert(13, 2, SpaceId::Block(BlockId(1)), 3))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 4))
        .unwrap();
    builder
        .insert_entity(insert(2, 1, SpaceId::Model, 5))
        .unwrap();
    builder
        .insert_entity(line(30, 4, SpaceId::Block(BlockId(3)), 6))
        .unwrap();
    builder
        .insert_entity(insert(20, 3, SpaceId::Model, 7))
        .unwrap();
    builder
        .insert_entity(line(50, 3, SpaceId::Model, 8))
        .unwrap();
    builder
        .insert_entity(line(51, 1, SpaceId::Model, 9))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(1), 0))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-B", Some(3), 0))
        .unwrap();
    publish(&mut app, builder);
    (app, session)
}

fn bind(
    app: &mut Application,
    session: &mut SessionState,
    names: &[&str],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefBind(names.iter().map(|name| name.to_string()).collect()),
        ),
    )
}

fn snapshot_of(app: &Application) -> DocumentSnapshot {
    let document = &app.workspace.documents[&DocumentId(1)];
    document
        .drawing
        .snapshot(
            document.units.clone(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            document.drawing.revision(),
        )
        .expect("snapshot")
}

fn layer_name(drawing: &DrawingDatabase, id: u128) -> String {
    drawing
        .layers()
        .find(|layer| layer.id == LayerId(id))
        .map(|layer| layer.name.clone())
        .unwrap_or_else(|| "<missing>".into())
}

#[test]
fn bind_renames_blocks_layers_and_references_and_keeps_shared_and_placement_rows() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    assert_eq!(undo_depth(&app), 0);

    let outcome = bind(&mut app, &mut session, &["XREF-A"]).expect("bind");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let changes = outcome.changes.as_ref().expect("a ChangeSet");
    assert!(changes
        .scope
        .tables
        .contains(&TableKind::ExternalReferences));
    assert!(changes.scope.tables.contains(&TableKind::Layers));

    let drawing = db_of(&app);
    assert!(
        drawing.external_reference("XREF-A").is_none(),
        "the bound reference row is removed"
    );
    assert!(
        drawing.external_reference("XREF-B").is_some(),
        "the other reference stays"
    );
    // Block definitions: the xref block keeps its name, the namespaced block
    // keeps its `<prefix>$0$<name>` name and the nested INSERT still reaches the
    // same id.
    assert_eq!(drawing.block_name(BlockId(1)), Some("XREF-A"));
    assert_eq!(drawing.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    let SemanticGeometry::Insert { block, .. } = &drawing.entity(EntityId(13)).unwrap().geometry
    else {
        panic!("entity 13 stays an INSERT");
    };
    assert_eq!(
        *block,
        BlockId(2),
        "nested INSERT follows the renamed block id"
    );
    // Layers: namespaced names (`prefix$0$Layer`), xref_dependent cleared; the
    // shared layer is renamed in place and the surviving host entity on it keeps
    // the same layer id.
    assert_eq!(layer_name(drawing, 2), "XREF-A$0$WALLS");
    assert_eq!(layer_name(drawing, 3), "XREF-A$0$SHARED");
    assert_eq!(layer_name(drawing, 4), "XREF-B|WALLS");
    assert!(!drawing.layer_attributes(LayerId(2)).xref_dependent);
    assert!(!drawing.layer_attributes(LayerId(3)).xref_dependent);
    assert!(
        drawing.layer_attributes(LayerId(4)).xref_dependent,
        "another xref's layer is untouched"
    );
    assert_eq!(drawing.entity(EntityId(50)).unwrap().layer, LayerId(3));
    assert!(
        drawing
            .block_metadata_entries()
            .any(|(_, metadata)| metadata.name == "XREF-A$0$NESTED"),
        "BIND keeps the xref namespace on block names"
    );
    assert!(
        drawing
            .block_metadata_entries()
            .all(|(_, metadata)| metadata.name != "NESTED"),
        "BIND never strips the bound block to a prefixless local name"
    );
    assert!(
        drawing
            .layers()
            .filter(|layer| [2u128, 3].contains(&layer.id.0))
            .all(|layer| !layer.name.contains('|') && layer.name.contains("XREF-A$0$")),
        "the `|` separator becomes `$0$` and the xref namespace survives"
    );
    // Entity rows are unchanged: same ids, same block/layer references.
    for id in [1u128, 2, 10, 11, 12, 13, 20, 30, 50, 51] {
        assert!(drawing.entity(EntityId(id)).is_some(), "entity {id} kept");
    }
    assert_eq!(drawing.entity(EntityId(10)).unwrap().layer, LayerId(2));
    let SemanticGeometry::Insert { block, .. } = &drawing.entity(EntityId(1)).unwrap().geometry
    else {
        panic!("placement stays an INSERT");
    };
    assert_eq!(*block, BlockId(1));

    let bound = outcome
        .diagnostics
        .iter()
        .find(|entry| entry.code == "xref.bound")
        .expect("bound diagnostic");
    assert!(bound.message.contains("XREF-A"), "{}", bound.message);
    assert!(
        bound.message.contains("1 namespaced block"),
        "{}",
        bound.message
    );
    assert!(
        bound.message.contains("2 xref-dependent layer"),
        "{}",
        bound.message
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|entry| entry.code == "xref.bind_shared_layers"),
        "the shared layer is reported"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|entry| entry.code == "xref.bind_tables_not_bound"),
        "styles/linetypes are not pretended to be bound"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.bind_summary"));

    // The report now lists only the surviving reference.
    let report = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::DashXRef),
                CommandPayload::None,
            ),
        )
        .expect("report");
    assert!(!report
        .diagnostics
        .iter()
        .any(|entry| entry.message.contains("xref 'XREF-A'")));
    assert!(report
        .diagnostics
        .iter()
        .any(|entry| entry.message.contains("xref 'XREF-B'")));
    assert!(report
        .diagnostics
        .iter()
        .any(|entry| entry.code == "-xref.summary" && entry.message.contains("-XREF BIND")));

    // Reopen persistence.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    assert!(reopened.external_reference("XREF-A").is_none());
    assert_eq!(reopened.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(layer_name(&reopened, 2), "XREF-A$0$WALLS");
    assert_eq!(layer_name(&reopened, 3), "XREF-A$0$SHARED");

    // Undo restores the row and the namespaced names in one step; redo binds again.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    assert!(restored.external_reference("XREF-A").is_some());
    assert_eq!(restored.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(layer_name(restored, 2), "XREF-A|WALLS");
    assert!(restored.layer_attributes(LayerId(2)).xref_dependent);
    assert_eq!(revision(&app), Revision(before.0 + 2));

    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert!(db_of(&app).external_reference("XREF-A").is_none());
    assert_eq!(db_of(&app).block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(layer_name(db_of(&app), 2), "XREF-A$0$WALLS");
    assert_eq!(layer_name(db_of(&app), 3), "XREF-A$0$SHARED");
    assert_eq!(revision(&app), Revision(before.0 + 3));
}

/// A drawing with a host layer `XREF-A$0$WALLS`, a host block `NESTED` and one
/// xref `XREF-A` whose bound layer collides with the host layer while its
/// namespaced block keeps `<prefix>$0$<name>` (block names are unique, so a
/// second block with the same namespaced name cannot exist alongside it).
fn conflict_fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-A$0$WALLS", false, false);
    layer(&mut builder, 2, "XREF-A|WALLS", true, false);
    block(&mut builder, 1, "XREF-A", &[10, 13]);
    block(&mut builder, 2, "XREF-A$0$NESTED", &[12]);
    block(&mut builder, 3, "NESTED", &[30]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(12, 2, SpaceId::Block(BlockId(2)), 1))
        .unwrap();
    builder
        .insert_entity(insert(13, 2, SpaceId::Block(BlockId(1)), 2))
        .unwrap();
    builder
        .insert_entity(line(30, 1, SpaceId::Block(BlockId(3)), 3))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 4))
        .unwrap();
    builder
        .insert_entity(line(40, 1, SpaceId::Model, 5))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(1), 0))
        .unwrap();
    publish(&mut app, builder);
    (app, session)
}

#[test]
fn bind_conflict_rules_increment_the_ns_slot_for_layers_and_keep_the_block_namespace() {
    let (mut app, mut session) = conflict_fixture();
    let outcome = bind(&mut app, &mut session, &["XREF-A"]).expect("bind");
    let drawing = db_of(&app);
    assert_eq!(drawing.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(
        drawing.block_name(BlockId(3)),
        Some("NESTED"),
        "host block kept"
    );
    assert_eq!(layer_name(drawing, 2), "XREF-A$1$WALLS");
    assert_eq!(layer_name(drawing, 1), "XREF-A$0$WALLS");
    assert!(drawing.external_reference("XREF-A").is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.bound"));
    // The bound layer id still carries both xref members and surviving host
    // entities, so references follow without rewriting entity rows.
    assert_eq!(drawing.entity(EntityId(10)).unwrap().layer, LayerId(2));
    assert_eq!(drawing.entity(EntityId(40)).unwrap().layer, LayerId(1));
    assert_eq!(drawing.entity(EntityId(13)).unwrap().layer, LayerId(0));
    // Undo restores the namespace and the conflicting host names verbatim.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(db_of(&app).block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(layer_name(db_of(&app), 2), "XREF-A|WALLS");
}
