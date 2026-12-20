#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn entity(id: u128, layer: LayerId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(4.0, 0.0),
        },
        draw_order: id as i64,
    }
}
/// Layers `0` (id 0), `WALLS` (id 3, referenced) and `DOORS` (id 5, unused).
pub(crate) fn app_with_purge_fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [
        (LayerId(0), "0"),
        (LayerId(3), "WALLS"),
        (LayerId(5), "DOORS"),
    ] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder.insert_entity(entity(1, LayerId(3))).unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
    (app, session)
}
pub(crate) fn layer_names(app: &Application) -> Vec<String> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let mut names: Vec<String> = drawing.layers().map(|row| row.name.clone()).collect();
    names.sort();
    names
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count()
}
pub(crate) fn codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

// ---------------------------------------------------------------------------
// PURGE / -PURGE
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn purge_removes_only_unused_layers_and_refuses_referenced_ones() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::None,
    )
    .expect("bare PURGE purges what it can");
    assert_eq!(layer_names(&app), vec!["0", "WALLS"]);
    assert!(revision(&app) > before);
    let codes = codes(&outcome);
    assert!(codes.contains(&"purge.layer_removed"), "{codes:?}");
    assert!(codes.contains(&"purge.layer_refused"), "{codes:?}");
    // There is no block/style/linetype row in this fixture, so the table half is
    // a named no-op rather than a refusal.
    assert!(codes.contains(&"purge.tables_none"), "{codes:?}");
    let refused = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "purge.layer_refused")
        .unwrap();
    assert!(refused.message.contains("WALLS"), "{}", refused.message);
    // PURGE layer deletions are not undoable (out of scope for the layer lane).
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn purge_layer_narrows_to_the_layer_kind() {
    let (mut app, mut session) = app_with_purge_fixture();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::Purge(PurgeTarget::Layer),
    )
    .expect("PURGE LAYER is implemented");
    assert_eq!(layer_names(&app), vec!["0", "WALLS"]);
    assert!(!codes(&outcome).contains(&"purge.tables_none"));
    assert!(!codes(&outcome).contains(&"purge.block_removed"));
}
/// The three table kinds a `PURGE` now really removes: an unused block
/// definition (with its members), an unused text style and an unused linetype.
/// Each in-use row is a named per-object refusal that removes nothing, and the
/// whole table half is one undo step that restores rows *and* block members.
pub(crate) fn purge_table_fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder.insert_entity(entity(1, LayerId(3))).unwrap();

    // Blocks: 7 is unreferenced (member 5), 8 is used by INSERT 7.
    builder
        .insert_block(BlockDefinition {
            id: BlockId(7),
            entities: vec![EntityId(5)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(7), "UNUSED", point(0.0, 0.0))
        .unwrap();
    let mut member = entity(5, LayerId(0));
    member.space = SpaceId::Block(BlockId(7));
    builder.insert_entity(member).unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(8),
            entities: vec![EntityId(6)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(8), "USED", point(0.0, 0.0))
        .unwrap();
    let mut used_member = entity(6, LayerId(0));
    used_member.space = SpaceId::Block(BlockId(8));
    builder.insert_entity(used_member).unwrap();
    let mut reference = entity(7, LayerId(0));
    reference.geometry = SemanticGeometry::Insert {
        block: BlockId(8),
        transform: Transform3::translation(point(0.0, 0.0)),
        attributes: Vec::new(),
    };
    builder.insert_entity(reference).unwrap();

    // Text styles: Standard, an unused NOTES and a used TITLE.
    for (id, name) in [(1u128, "Standard"), (2, "NOTES"), (3, "TITLE")] {
        builder
            .insert_style(cad_db::Style {
                id: StyleId(id),
                name: name.into(),
                resource_keys: Vec::new(),
            })
            .unwrap();
    }
    let mut title = entity(9, LayerId(0));
    title.geometry = SemanticGeometry::Text {
        position: point(0.0, 0.0),
        height: 1.0,
        text: "title".into(),
        style: StyleId(3),
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        line_spacing: TextLineSpacing::default(),
        width_factor: 1.0,
        mirrored: false,
    };
    builder.insert_entity(title).unwrap();

    // Linetypes: Continuous, an unused DASHED and a used PHANTOM (by layer 0).
    for (id, name) in [(1u128, "Continuous"), (2, "DASHED"), (3, "PHANTOM")] {
        builder
            .insert_linetype(cad_db::LineType {
                id: LinetypeId(id),
                name: name.into(),
                pattern: cad_db::LinetypePattern::default(),
                complex: false,
            })
            .unwrap();
    }
    let mut drawing = builder.finish().unwrap();
    drawing
        .set_layer_attributes(
            LayerId(0),
            cad_db::LayerAttributes {
                linetype: "PHANTOM".into(),
                ..cad_db::LayerAttributes::default()
            },
            TransactionId(1),
            "fixture layer attributes",
        )
        .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}
#[test]
pub(crate) fn purge_removes_unused_block_style_and_linetype_rows_in_one_undo_step() {
    let (mut app, mut session) = purge_table_fixture();
    let depth_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::None,
    )
    .expect("bare PURGE purges every table");
    let codes = codes(&outcome);
    assert!(codes.contains(&"purge.block_removed"), "{codes:?}");
    assert!(codes.contains(&"purge.style_removed"), "{codes:?}");
    assert!(codes.contains(&"purge.linetype_removed"), "{codes:?}");
    assert!(codes.contains(&"purge.block_refused"), "{codes:?}");
    assert!(codes.contains(&"purge.style_refused"), "{codes:?}");
    assert!(codes.contains(&"purge.linetype_refused"), "{codes:?}");

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.block(BlockId(7)).is_none(), "block 7 is unused");
    assert!(
        drawing.entity(EntityId(5)).is_none(),
        "its member went with it"
    );
    assert!(drawing.block(BlockId(8)).is_some(), "INSERT 7 uses block 8");
    assert!(drawing.entity(EntityId(6)).is_some());
    assert!(drawing.style(StyleId(2)).is_none(), "NOTES is unused");
    assert!(drawing.style(StyleId(1)).is_some(), "Standard stays");
    assert!(
        drawing.style(StyleId(3)).is_some(),
        "TITLE is used by text 9"
    );
    assert!(
        drawing.linetype(LinetypeId(2)).is_none(),
        "DASHED is unused"
    );
    assert!(
        drawing.linetype(LinetypeId(3)).is_some(),
        "PHANTOM is used by layer 0"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);

    // One undo step restores the rows and the block member.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.block(BlockId(7)).is_some());
    assert_eq!(
        drawing.block(BlockId(7)).unwrap().entities,
        vec![EntityId(5)]
    );
    assert!(drawing.entity(EntityId(5)).is_some());
    assert!(drawing.style(StyleId(2)).is_some());
    assert!(drawing.linetype(LinetypeId(2)).is_some());
}
#[test]
pub(crate) fn purge_of_a_named_kind_touches_only_that_table() {
    let (mut app, mut session) = purge_table_fixture();
    execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::Purge(PurgeTarget::Style),
    )
    .expect("PURGE STYLE is implemented");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.style(StyleId(2)).is_none());
    assert!(
        drawing.block(BlockId(7)).is_some(),
        "PURGE STYLE must not touch blocks"
    );
    assert!(drawing.linetype(LinetypeId(2)).is_some());
}

#[test]
pub(crate) fn named_purge_layer_removes_only_the_named_unused_layer() {
    let (mut app, mut session) = app_with_purge_fixture();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Layer, vec!["DOORS".into()]),
    )
    .expect("PURGE LAYER <name> is implemented");
    assert_eq!(layer_names(&app), vec!["0", "WALLS"]);
    assert!(
        codes(&outcome).contains(&"purge.layer_removed"),
        "{:?}",
        codes(&outcome)
    );
    assert_eq!(
        undo_depth(&app),
        0,
        "purged layers keep the documented non-undoable DELETELAYER behaviour"
    );
}

#[test]
pub(crate) fn named_purge_layer_refuses_unknown_in_use_and_default_layers() {
    let (mut app, mut session) = app_with_purge_fixture();
    for (name, reason) in [
        ("WALLS", "layer.in_use"),
        ("0", "layer.default_undeletable"),
        ("NOPE", "layer.unknown"),
    ] {
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::Purge,
            CommandPayload::PurgeNamed(PurgeTarget::Layer, vec![name.into()]),
        )
        .expect("a per-name refusal is reported, not a hard error");
        let refused = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "purge.layer_refused")
            .unwrap_or_else(|| panic!("{name} should be refused: {:?}", codes(&outcome)));
        assert!(
            refused.message.contains(reason),
            "{name}: {}",
            refused.message
        );
    }
    assert_eq!(layer_names(&app), vec!["0", "DOORS", "WALLS"]);
}

#[test]
pub(crate) fn named_purge_does_not_clear_or_add_layer_undo_history() {
    let (mut app, mut session) = app_with_purge_fixture();
    execute(
        &mut app,
        &mut session,
        CommandId::Rename,
        CommandPayload::Rename(RenameCommand {
            kind: NamedObjectKind::Layer,
            old: "DOORS".into(),
            new: "ENTRY".into(),
        }),
    )
    .expect("an ordinary layer rename records one undo step");
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Layer, vec!["ENTRY".into()]),
    )
    .expect("PURGE LAYER ENTRY removes the renamed unused layer");
    assert_eq!(layer_names(&app), vec!["0", "WALLS"]);
    assert_eq!(
        undo_depth(&app),
        1,
        "layer purge neither pushes nor clears the existing undo history"
    );
}

#[test]
pub(crate) fn named_purge_block_removes_unused_refuses_used_and_undoes_in_one_step() {
    let (mut app, mut session) = purge_table_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::Block,
            vec![
                "UNUSED".into(),
                "USED".into(),
                "UNUSED".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE BLOCK <name>... is implemented");
    let codes = codes(&outcome);
    assert!(codes.contains(&"purge.block_removed"), "{codes:?}");
    assert!(codes.contains(&"purge.block_refused"), "{codes:?}");
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.block_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(
        refused.len(),
        2,
        "USED and MISSING are refused: {refused:?}"
    );
    assert!(refused
        .iter()
        .any(|message| message.contains("block.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("block.unknown")));

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.block(BlockId(7)).is_none(), "UNUSED is removed");
    assert!(
        drawing.entity(EntityId(5)).is_none(),
        "its member went with it"
    );
    assert!(drawing.block(BlockId(8)).is_some(), "USED stays");
    assert!(
        drawing.style(StyleId(2)).is_some(),
        "PURGE BLOCK must not touch text styles"
    );
    assert!(
        drawing.linetype(LinetypeId(2)).is_some(),
        "PURGE BLOCK must not touch linetypes"
    );
    assert_eq!(
        undo_depth(&app),
        depth_before + 1,
        "one transaction, one undo step"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.block(BlockId(7)).is_some());
    assert!(drawing.entity(EntityId(5)).is_some());
}

#[test]
pub(crate) fn named_purge_style_and_linetype_refuse_in_use_defaults_and_unknowns() {
    let (mut app, mut session) = purge_table_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::Style,
            vec![
                "NOTES".into(),
                "NOTES".into(),
                "Standard".into(),
                "TITLE".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE STYLE <name>... is implemented");
    let style_codes = codes(&outcome);
    assert!(
        style_codes.contains(&"purge.style_removed"),
        "{style_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.style_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(
        refused.len(),
        3,
        "Standard, TITLE and MISSING refuse: {refused:?}"
    );
    assert!(refused
        .iter()
        .any(|message| message.contains("style.standard_undeletable")));
    assert!(refused
        .iter()
        .any(|message| message.contains("style.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("style.unknown")));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.style(StyleId(2)).is_none(), "NOTES is removed once");
    assert!(drawing.style(StyleId(1)).is_some(), "Standard stays");
    assert!(drawing.style(StyleId(3)).is_some(), "TITLE stays");
    assert_eq!(undo_depth(&app), depth_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.style(StyleId(2)).is_some());

    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::Linetype,
            vec![
                "DASHED".into(),
                "PHANTOM".into(),
                "Continuous".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE LINETYPE <name>... is implemented");
    let linetype_codes = codes(&outcome);
    assert!(
        linetype_codes.contains(&"purge.linetype_removed"),
        "{linetype_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.linetype_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(
        refused.len(),
        3,
        "PHANTOM, Continuous and MISSING refuse: {refused:?}"
    );
    assert!(refused
        .iter()
        .any(|message| message.contains("linetype.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("linetype.continuous_undeletable")));
    assert!(refused
        .iter()
        .any(|message| message.contains("linetype.unknown")));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.linetype(LinetypeId(2)).is_none(),
        "DASHED is removed"
    );
    assert!(
        drawing.linetype(LinetypeId(1)).is_some(),
        "Continuous stays"
    );
    assert!(drawing.linetype(LinetypeId(3)).is_some(), "PHANTOM stays");
    assert!(
        drawing.style(StyleId(2)).is_some(),
        "PURGE LINETYPE must not touch styles"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.linetype(LinetypeId(2)).is_some());
}

#[test]
pub(crate) fn named_purge_with_no_names_is_an_invalid_payload() {
    let (mut app, mut session) = app_with_purge_fixture();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Layer, Vec::new()),
    )
    .expect_err("the named form needs at least one name");
    assert!(
        error.to_string().contains("at least one object name"),
        "{error:?}"
    );
    assert_eq!(layer_names(&app), vec!["0", "DOORS", "WALLS"]);
}

// ---------------------------------------------------------------------------
// RENAME / -RENAME
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn rename_layer_succeeds_and_refuses_duplicate_unknown_and_illegal_names() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);

    execute(
        &mut app,
        &mut session,
        CommandId::Rename,
        CommandPayload::Rename(RenameCommand {
            kind: NamedObjectKind::Layer,
            old: "DOORS".into(),
            new: "ENTRY".into(),
        }),
    )
    .expect("a legal rename succeeds");
    assert!(layer_names(&app).contains(&"ENTRY".to_string()));
    assert!(revision(&app) > before);
    // RENAME LAYER reuses RenameLayer, which now records one layer-table step.
    assert_eq!(undo_depth(&app), 1, "RENAME records one undo step");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the rename");
    assert!(layer_names(&app).contains(&"DOORS".to_string()));
    assert!(!layer_names(&app).contains(&"ENTRY".to_string()));
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo the rename");
    assert!(layer_names(&app).contains(&"ENTRY".to_string()));
    assert_eq!(undo_depth(&app), 1, "undo and redo stay one step");

    let before_failure = revision(&app);
    for (old, new, code) in [
        ("ENTRY", "walls", "layer.duplicate_name"),
        ("NOPE", "X", "layer.unknown"),
        ("ENTRY", "A/B", "layer.name_illegal_char"),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Rename,
            CommandPayload::Rename(RenameCommand {
                kind: NamedObjectKind::Layer,
                old: old.into(),
                new: new.into(),
            }),
        )
        .expect_err("rename refusal");
        assert!(error.to_string().contains(code), "{error}");
        assert_eq!(revision(&app), before_failure);
    }
}
