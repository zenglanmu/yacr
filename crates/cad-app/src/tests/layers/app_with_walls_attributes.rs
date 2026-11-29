#![allow(unused_imports, unused_macros)]
use super::*;

/// Layers `0` (id 0) and `WALLS` (id 3), one model-space line on `WALLS`, and
/// `WALLS` carrying the given stored attributes.
///
/// `Layer::visible` is derived from the attributes exactly as the database does
/// (`!(off || frozen)`), because the builder's attribute write is storage only —
/// the importer is the authority for the flag.
pub(crate) fn app_with_walls_attributes(
    attributes: LayerAttributes,
) -> (Application, SessionState) {
    app_with_layers(attributes, false)
}
/// [`app_with_walls_attributes`] plus a third, plain layer `DOORS` (id 5) as an
/// eligible target for the success path.
pub(crate) fn app_with_walls_and_doors(attributes: LayerAttributes) -> (Application, SessionState) {
    app_with_layers(attributes, true)
}
pub(crate) fn app_with_layers(
    attributes: LayerAttributes,
    doors: bool,
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    let mut layers = vec![(LayerId(0), "0"), (LayerId(3), "WALLS")];
    if doors {
        layers.push((LayerId(5), "DOORS"));
    }
    for (id, name) in layers {
        let visible = if id == LayerId(3) {
            attributes.is_visible()
        } else {
            true
        };
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible,
        })
        .unwrap();
    }
    b.set_layer_attributes(LayerId(3), attributes).unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(3),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        draw_order: 0,
    })
    .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().unwrap());
    (app, session)
}
/// The same fixture with `WALLS` on, thawed and unlocked.
pub(crate) fn app_with_entity_on_walls() -> (Application, SessionState) {
    app_with_walls_attributes(LayerAttributes::default())
}
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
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
pub(crate) fn drawing(app: &Application) -> Arc<DrawingDatabase> {
    app.workspace.documents[&DocumentId(1)].drawing.clone()
}
pub(crate) fn layer_names(app: &Application) -> Vec<String> {
    let mut names: Vec<String> = drawing(app).layers().map(|row| row.name.clone()).collect();
    names.sort();
    names
}
pub(crate) fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("no layer named {name}"))
        .id
}

// ---------------------------------------------------------------------------
// Create
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn create_layer_adds_a_row_in_one_revision_bump_and_one_undo_step() {
    let (mut app, mut session) = app_with_entity_on_walls();
    let before = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("DOORS".into()),
    )
    .expect("a fresh legal name is accepted");

    assert_eq!(layer_names(&app), vec!["0", "DOORS", "WALLS"]);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let changes = outcome.changes.expect("a revision-tagged ChangeSet");
    assert_eq!(changes.after, revision(&app));
    assert!(
        changes.changes.is_empty(),
        "layer edits are revision-tagged, not entity-addressed"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.layer_created");
    // The session's active layer is untouched by a structural create.
    assert_eq!(session.active_layer, LayerId(0));
    // One layer patch: a create is one undo step (before: None).
    assert_eq!(undo_depth(&app), 1, "create records one undo step");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the create");
    assert_eq!(layer_names(&app), vec!["0", "WALLS"]);
    assert_eq!(undo_depth(&app), 0);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo the create");
    assert_eq!(layer_names(&app), vec!["0", "DOORS", "WALLS"]);
}
#[test]
pub(crate) fn create_layer_refuses_a_duplicate_name_and_an_empty_name_without_writing() {
    let (mut app, mut session) = app_with_entity_on_walls();
    let before = revision(&app);
    let rows = layer_names(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("walls".into()),
    )
    .expect_err("WALLS exists; names are case-insensitive");
    assert!(
        error.to_string().contains("layer.duplicate_name"),
        "{error}"
    );

    let error = execute(
        &mut app,
        &mut session,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("   ".into()),
    )
    .expect_err("a whitespace-only name is refused");
    assert!(error.to_string().contains("layer.name_empty"), "{error}");

    assert_eq!(revision(&app), before);
    assert_eq!(layer_names(&app), rows);
}

// ---------------------------------------------------------------------------
// Rename
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn rename_layer_makes_the_entity_property_label_follow_and_retires_the_old_name() {
    let (mut app, mut session) = app_with_entity_on_walls();
    let before = revision(&app);

    execute(
        &mut app,
        &mut session,
        CommandId::RenameLayer,
        CommandPayload::RenameLayer {
            layer: "WALLS".into(),
            name: " PARTITIONS ".into(),
        },
    )
    .expect("a fresh legal name is accepted");

    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1, "rename records one undo step");
    // The panel's layer row is derived from the database, so the entity's
    // property label follows the rename with no second source of truth.
    let db = drawing(&app);
    let entity = db.entity(EntityId(1)).expect("the line").clone();
    let rows = crate::selection::entity_property_rows(
        &db,
        &SelectionRef {
            document: DocumentId(1),
            entity: EntityId(1),
            instance: InstancePath::default(),
            sub_element: None,
        },
        &entity,
    );
    let layer_row = rows
        .iter()
        .find(|row| row.key == "layer")
        .expect("layer row");
    assert_eq!(layer_row.value.as_deref(), Some("PARTITIONS (3)"));

    // The old name no longer resolves; the new one resolves
    // case-insensitively (and is then refused as in-use, proving resolution).
    let error = execute(
        &mut app,
        &mut session,
        CommandId::RenameLayer,
        CommandPayload::RenameLayer {
            layer: "WALLS".into(),
            name: "OTHER".into(),
        },
    )
    .expect_err("WALLS no longer exists");
    assert!(error.to_string().contains("layer.unknown"), "{error}");

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DeleteLayer,
        CommandPayload::DeleteLayer {
            layer: "partitions".into(),
        },
    )
    .expect_err("entity 1 is still on the renamed layer");
    assert!(error.to_string().contains("layer.in_use"), "{error}");

    // The rename is one undo step: undo retires PARTITIONS and restores WALLS,
    // redo re-applies it.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the rename");
    assert_eq!(layer_names(&app), vec!["0", "WALLS"]);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo the rename");
    assert_eq!(layer_names(&app), vec!["0", "PARTITIONS"]);
}

// ---------------------------------------------------------------------------
// Delete
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn delete_layer_in_use_is_refused_and_the_revision_is_unchanged() {
    let (mut app, mut session) = app_with_entity_on_walls();
    let before = revision(&app);
    let rows = layer_names(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DeleteLayer,
        CommandPayload::DeleteLayer {
            layer: "WALLS".into(),
        },
    )
    .expect_err("entity 1 references WALLS");
    let text = error.to_string();
    assert!(text.contains("layer.in_use"), "{text}");
    assert!(text.contains('1'), "the refusal names the count: {text}");

    assert_eq!(revision(&app), before);
    assert_eq!(layer_names(&app), rows);
    assert_eq!(
        drawing(&app).entity(EntityId(1)).expect("the line").layer,
        LayerId(3),
        "no entity was silently retargeted"
    );
}
#[test]
pub(crate) fn deleting_the_active_layer_falls_back_to_layer_zero_and_prunes_its_override() {
    let (mut app, mut session) = app_with_entity_on_walls();
    execute(
        &mut app,
        &mut session,
        CommandId::CreateLayer,
        CommandPayload::CreateLayer("DOORS".into()),
    )
    .expect("DOORS is free");
    let doors = layer_id(&app, "DOORS");
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(doors),
    )
    .expect("the session may make the new layer current");
    // A temporary override naming the same row must not outlive the row.
    session.layer_overrides.set(doors, false);
    let before = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::DeleteLayer,
        CommandPayload::DeleteLayer {
            layer: "DOORS".into(),
        },
    )
    .expect("nothing references DOORS");

    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert!(!layer_names(&app).contains(&"DOORS".to_string()));
    assert_eq!(
        session.active_layer,
        LayerId(0),
        "the session never keeps a dangling active layer"
    );
    assert!(
        session.layer_overrides.get(doors).is_none(),
        "the override for the deleted row is pruned"
    );
    let fallback = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.active_layer_fallback")
        .expect("the fallback is reported, never silent");
    assert!(fallback.message.contains("'0'"), "{}", fallback.message);
    // Create + delete are two recorded layer-table steps.
    assert_eq!(
        undo_depth(&app),
        2,
        "create and delete each record one step"
    );

    // Undo restores the deleted row, but the session's fallback to layer 0 is
    // session state: it is deliberately not part of the layer-table patch.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the delete");
    assert!(layer_names(&app).contains(&"DOORS".to_string()));
    assert_eq!(
        session.active_layer,
        LayerId(0),
        "undo restores the row but not the session active-layer choice"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo the delete");
    assert!(!layer_names(&app).contains(&"DOORS".to_string()));
}
#[test]
pub(crate) fn deleting_layer_zero_is_refused() {
    let (mut app, mut session) = app_with_entity_on_walls();
    let before = revision(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DeleteLayer,
        CommandPayload::DeleteLayer { layer: "0".into() },
    )
    .expect_err("the default layer cannot be deleted");
    assert!(
        error.to_string().contains("layer.default_undeletable"),
        "{error}"
    );

    assert_eq!(revision(&app), before);
    assert!(layer_names(&app).contains(&"0".to_string()));
}
