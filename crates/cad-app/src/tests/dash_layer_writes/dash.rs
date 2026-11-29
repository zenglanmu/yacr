#![allow(unused_imports, unused_macros)]
use super::*;

/// Execute one typed `-LAYER` write line.
pub(crate) fn dash(
    app: &mut Application,
    session: &mut SessionState,
    ops: DashLayerOps,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::SetLayerProperty, CommandPayload::DashLayer(ops)),
    )
}
/// Execute one ordinary command (undo/redo, `SETLAYERPROPERTY`, …).
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}
pub(crate) fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
}
pub(crate) fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn layer_id(app: &Application, name: &str) -> Option<LayerId> {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .map(|layer| layer.id)
}
pub(crate) fn attributes(app: &Application, id: LayerId) -> LayerAttributes {
    drawing(app).layer_attributes(id)
}
pub(crate) fn row<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing {code} diagnostic"))
}
pub(crate) fn codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}
pub(crate) fn names(layers: &[&str]) -> Vec<String> {
    layers.iter().map(|name| (*name).to_string()).collect()
}
/// The shared fixture plus one `DASHED` linetype, so `LTYPE` has a real table
/// entry to resolve (the plain fixture's linetype table is empty).
pub(crate) fn app_with_linetype() -> (Application, SessionState) {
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
    builder
        .insert_linetype(cad_db::LineType {
            id: cad_domain::LinetypeId(1),
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([2.0, -1.0]),
            complex: false,
        })
        .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
    (app, session)
}

// ---------------------------------------------------------------------------
// NEW / RENAME / DELETE
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn new_creates_every_named_layer_in_one_revision_and_one_undo_step() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = dash(
        &mut app,
        &mut session,
        DashLayerOps::New(names(&["DOORS", "DIMS"])),
    )
    .expect("-LAYER NEW creates both layers");

    assert!(layer_id(&app, "DOORS").is_some());
    assert!(layer_id(&app, "DIMS").is_some());
    // Each row's validated setter raises the revision (the database's own rule,
    // the same documented limitation `write_layer_flags` has); the whole line is
    // still **one** transaction and one undo step, and its reported change set
    // spans the line's revisions.
    assert!(revision(&app).0 > before.0, "the line is a real change");
    assert_eq!(undo_depth(&app), 1, "one undo step for the line");
    assert_eq!(codes(&outcome), ["layer.created", "layer.created"]);
    let changes = outcome.changes.expect("the line reports its change set");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, revision(&app));

    // Undo removes both rows in one step, redo restores both.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(layer_id(&app, "DOORS").is_none());
    assert!(layer_id(&app, "DIMS").is_none());
    assert_eq!(drawing(&app).layers().count(), 2, "only 0 and WALLS stay");
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert!(layer_id(&app, "DOORS").is_some());
    assert!(layer_id(&app, "DIMS").is_some());
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn a_duplicate_name_in_the_list_refuses_the_whole_line() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    // The first name would be legal on its own; the second is the stored WALLS
    // name case-insensitively, so the database refuses it and the already
    // staged DOORS row must not survive.
    let error = dash(
        &mut app,
        &mut session,
        DashLayerOps::New(names(&["DOORS", "walls"])),
    )
    .expect_err("a duplicate layer name is refused");
    assert!(
        format!("{error}").contains("layer.duplicate_name"),
        "{error}"
    );
    assert!(layer_id(&app, "DOORS").is_none(), "nothing is published");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn rename_is_one_step_and_a_same_name_rename_is_a_reported_no_op() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = dash(
        &mut app,
        &mut session,
        DashLayerOps::Rename {
            old: "WALLS".into(),
            new: "PARTITIONS".into(),
        },
    )
    .expect("the rename writes");
    assert!(layer_id(&app, "WALLS").is_none());
    assert!(layer_id(&app, "PARTITIONS").is_some());
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(codes(&outcome), ["layer.renamed"]);
    assert!(row(&outcome, "layer.renamed")
        .message
        .contains("PARTITIONS"));

    // Renaming to the stored name changes nothing: no revision, no patch, and the
    // honest `layer.unchanged` report (not a fabricated "renamed").
    let before = revision(&app);
    let outcome = dash(
        &mut app,
        &mut session,
        DashLayerOps::Rename {
            old: "PARTITIONS".into(),
            new: "PARTITIONS".into(),
        },
    )
    .expect("a same-name rename is admitted");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 1, "no second undo step");
    assert_eq!(codes(&outcome), ["layer.unchanged"]);
}
#[test]
pub(crate) fn rename_of_an_unknown_layer_changes_nothing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let error = dash(
        &mut app,
        &mut session,
        DashLayerOps::Rename {
            old: "NOPE".into(),
            new: "OTHER".into(),
        },
    )
    .expect_err("an unknown old name is refused");
    assert!(format!("{error}").contains("layer.unknown"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn delete_removes_the_row_and_falls_back_when_the_active_layer_is_deleted() {
    let (mut app, mut session) = application_with_document();
    // WALLS has no entities in this fixture, so it is deletable.
    let walls = layer_id(&app, "WALLS").expect("the WALLS layer");
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(walls),
    )
    .expect("WALLS is on, thawed and unlocked");

    let before = revision(&app);
    let outcome = dash(
        &mut app,
        &mut session,
        DashLayerOps::Delete(names(&["WALLS"])),
    )
    .expect("the delete writes");
    assert!(layer_id(&app, "WALLS").is_none());
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(
        codes(&outcome),
        ["layer.deleted", "drawing.active_layer_fallback"]
    );
    assert_eq!(
        session.active_layer,
        layer_id(&app, "0").expect("the default layer"),
        "the session falls back to layer 0"
    );
}
#[test]
pub(crate) fn a_delete_list_that_hits_a_forbidden_row_deletes_nothing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    // `0` is the required default row: the second delete is refused, so the first
    // (legal) one must not be published.
    let error = dash(
        &mut app,
        &mut session,
        DashLayerOps::Delete(names(&["WALLS", "0"])),
    )
    .expect_err("deleting the default layer is refused");
    assert!(
        format!("{error}").contains("layer.default_undeletable"),
        "{error}"
    );
    assert!(
        layer_id(&app, "WALLS").is_some(),
        "the first delete is undone"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

// ---------------------------------------------------------------------------
// ON / OFF / FREEZE / THAW / LOCK / UNLOCK
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn on_and_off_write_the_flag_and_the_derived_visibility() {
    let (mut app, mut session) = application_with_document();
    let walls = layer_id(&app, "WALLS").unwrap();
    let before = revision(&app);

    let outcome = dash(&mut app, &mut session, DashLayerOps::Off(names(&["WALLS"])))
        .expect("OFF writes a non-current layer");
    assert!(attributes(&app, walls).off);
    assert!(
        !drawing(&app).layer(walls).unwrap().visible,
        "visible is derived from off/frozen"
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(codes(&outcome), ["layer.property_changed"]);

    dash(&mut app, &mut session, DashLayerOps::On(names(&["WALLS"]))).expect("ON writes");
    assert!(!attributes(&app, walls).off);
    assert!(drawing(&app).layer(walls).unwrap().visible);
    assert_eq!(undo_depth(&app), 2);

    // OFF on the session's current layer would hide the geometry it receives.
    let before = revision(&app);
    let error = dash(&mut app, &mut session, DashLayerOps::Off(names(&["0"])))
        .expect_err("the current layer must stay visible");
    assert!(format!("{error}").contains("layer.current_off"), "{error}");
    assert!(!attributes(&app, LayerId(0)).off);
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 2);

    // ON for an already-on layer is a reported no-op: no revision, no patch.
    let outcome =
        dash(&mut app, &mut session, DashLayerOps::On(names(&["WALLS"]))).expect("ON is admitted");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 2);
    assert_eq!(codes(&outcome), ["layer.unchanged"]);
}
#[test]
pub(crate) fn freeze_and_thaw_write_the_flag_and_refuse_the_current_layer() {
    let (mut app, mut session) = application_with_document();
    let walls = layer_id(&app, "WALLS").unwrap();

    dash(
        &mut app,
        &mut session,
        DashLayerOps::Freeze(names(&["WALLS"])),
    )
    .expect("FREEZE writes a non-current layer");
    assert!(attributes(&app, walls).frozen);
    assert!(!drawing(&app).layer(walls).unwrap().visible);

    dash(
        &mut app,
        &mut session,
        DashLayerOps::Thaw(names(&["WALLS"])),
    )
    .expect("THAW writes");
    assert!(!attributes(&app, walls).frozen);
    assert!(drawing(&app).layer(walls).unwrap().visible);

    let before = revision(&app);
    let error = dash(&mut app, &mut session, DashLayerOps::Freeze(names(&["0"])))
        .expect_err("freezing the current layer is refused");
    assert!(
        format!("{error}").contains("layer.current_frozen"),
        "{error}"
    );
    assert!(!attributes(&app, LayerId(0)).frozen);
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn lock_and_unlock_write_the_flag_even_on_the_current_layer() {
    let (mut app, mut session) = application_with_document();
    let walls = layer_id(&app, "WALLS").unwrap();

    dash(
        &mut app,
        &mut session,
        DashLayerOps::Lock(names(&["WALLS"])),
    )
    .expect("LOCK writes");
    assert!(attributes(&app, walls).locked);
    dash(
        &mut app,
        &mut session,
        DashLayerOps::Unlock(names(&["WALLS"])),
    )
    .expect("UNLOCK writes");
    assert!(!attributes(&app, walls).locked);

    // Locking is a write permission, not visibility, so the current layer may be
    // locked (the same rule `SETLAYERPROPERTY locked` has).
    dash(&mut app, &mut session, DashLayerOps::Lock(names(&["0"])))
        .expect("locking the current layer is allowed");
    assert!(attributes(&app, LayerId(0)).locked);
}
#[test]
pub(crate) fn an_unknown_name_in_a_list_refuses_the_whole_line() {
    let (mut app, mut session) = application_with_document();
    let walls = layer_id(&app, "WALLS").unwrap();
    let before = revision(&app);
    let error = dash(
        &mut app,
        &mut session,
        DashLayerOps::Lock(names(&["WALLS", "NOPE"])),
    )
    .expect_err("an unknown layer name is refused");
    assert!(format!("{error}").contains("layer.unknown"), "{error}");
    assert!(
        !attributes(&app, walls).locked,
        "the legal name is not written"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

// ---------------------------------------------------------------------------
// SET / MAKE
// ---------------------------------------------------------------------------
