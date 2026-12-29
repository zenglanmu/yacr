//! Round-9 BIM worksharing: `WORKSETS <name> [ASSIGN]`, `SYNC` and
//! `RELOADLATEST`.
//!
//! The commands maintain one document table row `tables/worksets.json`
//! (`.ymodel` minor 105): the active workset, the ordered workset list, the
//! entity-to-workset assignments and the revision captured by `SYNC`
//! (`synced_revision`). The table write is one revision and records no undo
//! step. `SYNC` stores the pre-write revision and the post-sync stable revision
//! is `synced_revision + 1`; `RELOADLATEST` undoes the drawing steps recorded
//! since that stable revision and rewinds the drawing revision to it, keeping
//! the undone steps on the redo stack. A short undo history refuses
//! `worksets.cannot_reload` before undoing anything. The lower-minor archive
//! gate is covered at the store layer
//! (`crates/cad-store-zip/tests/worksets_minor.rs`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    DrawingDatabase, DrawingDatabaseBuilder, Layer, TableKind, Worksets, WORKSETS_MAX_WORKSETS,
    WORKSETS_NAME_MAX_CHARS,
};
use std::collections::BTreeMap;
use std::sync::Arc;

fn worksets_payload(name: &str, assign: bool) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Worksets(WorksetsInput {
        name: name.to_string(),
        assign,
    }))
}

fn sync_payload() -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Sync)
}

fn reload_payload() -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ReloadLatest)
}

fn empty_fixture() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn worksets(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::Worksets,
        worksets_payload(name, false),
    )
}

fn assign(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::Worksets,
        worksets_payload(name, true),
    )
}

fn sync(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    run(app, session, CommandId::Sync, sync_payload())
}

fn reload(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    run(app, session, CommandId::ReloadLatest, reload_payload())
}

fn create_line(app: &mut Application, session: &mut SessionState, y: f64) -> EntityId {
    let outcome = run(
        app,
        session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![p3(0.0, y, 0.0), p3(10.0, y, 0.0)]),
    )
    .expect("CreateLine");
    EntityId(outcome.objects[0].0)
}

fn stored(app: &Application) -> Option<Worksets> {
    app.workspace.documents[&DocumentId(1)].drawing.worksets()
}

fn snapshot(app: &Application) -> cad_db::DocumentSnapshot {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .snapshot(
            cad_domain::UnitContext::drawing_units(),
            cad_domain::DocumentIdentity::Temporary(1),
            Vec::new(),
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
        )
        .expect("snapshot")
}

fn diagnostic_message(outcome: &CommandOutcome, code: &str) -> String {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}"))
        .message
        .clone()
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn entity_ids(app: &Application) -> Vec<EntityId> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .map(|entity| entity.id)
        .collect()
}

fn select(session: &mut SessionState, ids: &[EntityId]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: *id,
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn expected(
    active: &str,
    list: &[&str],
    assignments: &[(EntityId, &str)],
    synced_revision: u64,
) -> Worksets {
    let assignments: BTreeMap<EntityId, String> = assignments
        .iter()
        .map(|(id, workset)| (*id, workset.to_string()))
        .collect();
    Worksets::new(
        active,
        list.iter().map(|name| name.to_string()).collect(),
        assignments,
        synced_revision,
    )
    .expect("valid worksets")
}

#[test]
fn a_fresh_document_has_no_worksets_table() {
    let (app, _session) = empty_fixture();
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(!snapshot.has_worksets());
    assert!(snapshot.tables.get(TableKind::Worksets).is_none());
}

#[test]
fn worksets_creates_appends_and_activates() {
    let (mut app, mut session) = empty_fixture();
    let before = revision(&app);
    let outcome = worksets(&mut app, &mut session, "  Main Model  ").expect("WORKSETS");
    let message = diagnostic_message(&outcome, "worksets.applied");
    assert!(message.contains("Main Model"), "{message}");
    assert!(message.contains("1 workset(s)"), "{message}");
    assert!(message.contains("1 added"), "{message}");
    assert!(message.contains("0 assignment(s)"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected("Main Model", &["Main Model"], &[], 0))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 0, "WORKSETS records no undo step");
    let snapshot = snapshot(&app);
    assert!(snapshot.has_worksets());
    let rows = snapshot
        .tables
        .get(TableKind::Worksets)
        .expect("worksets table");
    assert_eq!(rows.len(), 1, "the table is a singleton row");
    assert_eq!(
        rows[0],
        serde_json::json!({
            "active": "Main Model",
            "worksets": ["Main Model"],
            "assignments": {},
            "synced_revision": 0
        })
    );

    // A new name appends to the end and becomes active.
    let before = revision(&app);
    let outcome = worksets(&mut app, &mut session, "Architecture").expect("append");
    let message = diagnostic_message(&outcome, "worksets.applied");
    assert!(message.contains("2 workset(s) (1 added)"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected(
            "Architecture",
            &["Main Model", "Architecture"],
            &[],
            0
        ))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));

    // An existing name only changes `active`; the list keeps its order.
    let before = revision(&app);
    let outcome = worksets(&mut app, &mut session, "Main Model").expect("activate");
    let message = diagnostic_message(&outcome, "worksets.applied");
    assert!(message.contains("2 workset(s) (0 added)"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected(
            "Main Model",
            &["Main Model", "Architecture"],
            &[],
            0
        ))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));

    // The same content is a no-op: revision unchanged, "nothing was written".
    let before = revision(&app);
    let outcome = worksets(&mut app, &mut session, "Main Model").expect("no-op");
    let message = diagnostic_message(&outcome, "worksets.applied");
    assert!(message.contains("nothing was written"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn assign_assigns_selected_entities_in_ascending_id_order() {
    let (mut app, mut session) = empty_fixture();
    let first = create_line(&mut app, &mut session, 0.0);
    let second = create_line(&mut app, &mut session, 1.0);
    assert_eq!(undo_depth(&app), 2);
    // Select in descending order; the assignment map is still keyed by id.
    let high = first.max(second);
    let low = first.min(second);
    select(&mut session, &[high, low]);
    let before = revision(&app);
    let outcome = assign(&mut app, &mut session, "Architecture").expect("WORKSETS ASSIGN");
    let message = diagnostic_message(&outcome, "worksets.applied");
    assert!(message.contains("2 assigned here"), "{message}");
    assert!(message.contains("2 assignment(s)"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected(
            "Architecture",
            &["Architecture"],
            &[(low, "Architecture"), (high, "Architecture")],
            0
        ))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 2, "ASSIGN adds no undo step");

    // Assigning a single entity to a new workset overwrites only that entity.
    select(&mut session, &[high]);
    let before = revision(&app);
    assign(&mut app, &mut session, "Structure").expect("reassign");
    assert_eq!(
        stored(&app),
        Some(expected(
            "Structure",
            &["Architecture", "Structure"],
            &[(low, "Architecture"), (high, "Structure")],
            0
        ))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));

    // Without ASSIGN the assignments and the list are untouched.
    select(&mut session, &[low, high]);
    let before_revision = revision(&app);
    let outcome = worksets(&mut app, &mut session, "Architecture").expect("activate");
    let message = diagnostic_message(&outcome, "worksets.applied");
    assert!(message.contains("0 assigned here"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected(
            "Architecture",
            &["Architecture", "Structure"],
            &[(low, "Architecture"), (high, "Structure")],
            0
        ))
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
}

#[test]
fn assign_refuses_an_empty_or_invalid_selection_with_zero_writes() {
    let (mut app, mut session) = empty_fixture();
    let line = create_line(&mut app, &mut session, 0.0);
    worksets(&mut app, &mut session, "Main Model").expect("seed");
    select(&mut session, &[line]);
    assign(&mut app, &mut session, "Architecture").expect("assign");
    let before_revision = revision(&app);
    let before = stored(&app);
    let before_entities = entity_ids(&app);
    let before_undo = undo_depth(&app);

    // Empty selection.
    session.selection = SelectionSet::default();
    let error = assign(&mut app, &mut session, "Architecture").expect_err("empty selection");
    assert!(
        format!("{error:?}").contains("worksets.selection"),
        "{error:?}"
    );
    // A selected entity that does not exist.
    select(&mut session, &[line, EntityId(9999)]);
    let error = assign(&mut app, &mut session, "Architecture").expect_err("missing entity");
    assert!(
        format!("{error:?}").contains("worksets.selection"),
        "{error:?}"
    );
    // A selection from another document.
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(2),
        entity: line,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = assign(&mut app, &mut session, "Architecture").expect_err("foreign document");
    assert!(
        format!("{error:?}").contains("worksets.selection"),
        "{error:?}"
    );

    assert_eq!(revision(&app), before_revision);
    assert_eq!(stored(&app), before);
    assert_eq!(entity_ids(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
}

#[test]
fn invalid_names_payloads_and_missing_table_are_refused_with_zero_writes() {
    let (mut app, mut session) = empty_fixture();
    // On a fresh document a refusal writes no table and changes no revision.
    let too_long = "a".repeat(WORKSETS_NAME_MAX_CHARS + 1);
    for name in ["", "   ", "bad\nname", too_long.as_str()] {
        let error = worksets(&mut app, &mut session, name).expect_err("invalid name");
        assert!(
            format!("{error:?}").contains("worksets.name"),
            "{name:?}: {error:?}"
        );
    }
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(snapshot.tables.get(TableKind::Worksets).is_none());
    assert_eq!(revision(&app), Revision(0));

    // Wrong payload shapes are refused by name.
    let error = run(
        &mut app,
        &mut session,
        CommandId::Worksets,
        CommandPayload::None,
    )
    .expect_err("worksets payload");
    assert!(
        format!("{error:?}").contains("worksets.payload"),
        "{error:?}"
    );
    let error = run(
        &mut app,
        &mut session,
        CommandId::Sync,
        CommandPayload::None,
    )
    .expect_err("sync payload");
    assert!(format!("{error:?}").contains("sync.payload"), "{error:?}");
    let error = run(
        &mut app,
        &mut session,
        CommandId::ReloadLatest,
        CommandPayload::None,
    )
    .expect_err("reloadlatest payload");
    assert!(
        format!("{error:?}").contains("reloadlatest.payload"),
        "{error:?}"
    );
    // A payload of the wrong command shape for each command id.
    let error = run(
        &mut app,
        &mut session,
        CommandId::Sync,
        worksets_payload("Main", false),
    )
    .expect_err("sync wrong payload");
    assert!(format!("{error:?}").contains("sync.payload"), "{error:?}");
    let error = run(
        &mut app,
        &mut session,
        CommandId::ReloadLatest,
        worksets_payload("Main", false),
    )
    .expect_err("reloadlatest wrong payload");
    assert!(
        format!("{error:?}").contains("reloadlatest.payload"),
        "{error:?}"
    );

    // With no table, SYNC and RELOADLATEST refuse `worksets.not_configured`.
    let error = sync(&mut app, &mut session).expect_err("sync without table");
    assert!(
        format!("{error:?}").contains("worksets.not_configured"),
        "{error:?}"
    );
    let error = reload(&mut app, &mut session).expect_err("reload without table");
    assert!(
        format!("{error:?}").contains("worksets.not_configured"),
        "{error:?}"
    );
    assert_eq!(stored(&app), None);
    assert_eq!(revision(&app), Revision(0));
    assert_eq!(undo_depth(&app), 0);

    // A seeded record is preserved by every refusal.
    worksets(&mut app, &mut session, "Main Model").expect("seed");
    let before_revision = revision(&app);
    let before = stored(&app);
    let error = worksets(&mut app, &mut session, "   ").expect_err("blank name");
    assert!(format!("{error:?}").contains("worksets.name"), "{error:?}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(stored(&app), before);
}

#[test]
fn the_worksets_round_trip_through_save_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    let created = host
        .application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::CreateLine,
                document,
                viewport: host.viewport_id,
                payload: CommandPayload::Points(vec![p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)]),
            },
        )
        .expect("CreateLine");
    let line = EntityId(created.objects[0].0);
    host.session.selection = SelectionSet::from_refs([SelectionRef {
        document,
        entity: line,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::Worksets,
                document,
                viewport: host.viewport_id,
                payload: worksets_payload("Architecture", true),
            },
        )
        .expect("WORKSETS ASSIGN");
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::Worksets,
                document,
                viewport: host.viewport_id,
                payload: worksets_payload("Main Model", false),
            },
        )
        .expect("WORKSETS");
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::Sync,
                document,
                viewport: host.viewport_id,
                payload: sync_payload(),
            },
        )
        .expect("SYNC");

    let snapshot = host.snapshot_document().expect("snapshot");
    assert!(snapshot.has_worksets());
    let rows = snapshot
        .tables
        .get(TableKind::Worksets)
        .expect("worksets table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["active"], serde_json::json!("Main Model"));
    assert_eq!(
        rows[0]["worksets"],
        serde_json::json!(["Architecture", "Main Model"])
    );
    assert_eq!(
        rows[0]["assignments"],
        serde_json::json!({ format!("{}", line.0): "Architecture" })
    );
    assert!(rows[0]["synced_revision"].as_u64().unwrap() > 0);

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("worksets.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .worksets();
    let expected_synced = rows[0]["synced_revision"].as_u64().unwrap();
    assert_eq!(
        loaded,
        Some(expected(
            "Main Model",
            &["Architecture", "Main Model"],
            &[(line, "Architecture")],
            expected_synced
        ))
    );
}

#[test]
fn sync_records_the_pre_write_revision_and_bumps_once() {
    let (mut app, mut session) = empty_fixture();
    let line = create_line(&mut app, &mut session, 0.0);
    worksets(&mut app, &mut session, "Main Model").expect("WORKSETS");
    let before = revision(&app);
    let undo_before = undo_depth(&app);
    let outcome = sync(&mut app, &mut session).expect("SYNC");
    let message = diagnostic_message(&outcome, "worksets.synced");
    assert!(message.contains("Main Model"), "{message}");
    assert!(
        message.contains(&format!("synced_revision={}", before.0)),
        "{message}"
    );
    assert!(
        message.contains(&format!("current_revision={}", before.0 + 1)),
        "{message}"
    );
    let after = stored(&app).expect("stored");
    assert_eq!(after.synced_revision, before.0);
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "SYNC is one revision"
    );
    assert_eq!(undo_depth(&app), undo_before, "SYNC records no undo step");
    // The stable revision after a sync is synced_revision + 1.
    assert_eq!(after.synced_revision + 1, revision(&app).0);
    // The rest of the record is untouched.
    assert_eq!(after.active, "Main Model");
    assert_eq!(after.worksets, vec!["Main Model".to_string()]);
    assert!(after.assignments.is_empty());
    assert_eq!(entity_ids(&app), vec![line]);
}

#[test]
fn sync_is_a_noop_when_the_record_already_holds_the_current_revision() {
    // A loaded record can carry `synced_revision == saved revision` (for
    // example a snapshot written with that revision). SYNC then writes the same
    // record and must not advance the revision.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.set_revision(Revision(4));
    builder
        .set_worksets(Some(expected("Main Model", &["Main Model"], &[], 4)))
        .expect("worksets");
    let (mut app, mut session, _) = crate::tests::inquiry::app_from_builder(builder);
    assert_eq!(revision(&app), Revision(4));
    let before = revision(&app);
    let outcome = sync(&mut app, &mut session).expect("SYNC no-op");
    let message = diagnostic_message(&outcome, "worksets.synced");
    assert!(message.contains("nothing was written"), "{message}");
    assert!(message.contains("synced_revision=4"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(
        stored(&app).map(|worksets| worksets.synced_revision),
        Some(4)
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn reloadlatest_rolls_back_to_the_sync_point_and_keeps_redo() {
    let (mut app, mut session) = empty_fixture();
    let first = create_line(&mut app, &mut session, 0.0);
    worksets(&mut app, &mut session, "Main Model").expect("WORKSETS");
    sync(&mut app, &mut session).expect("SYNC");
    let target = stored(&app).expect("stored").synced_revision + 1;
    assert_eq!(revision(&app).0, target);
    let undo_at_sync = undo_depth(&app);
    let entities_at_sync = entity_ids(&app);

    // At the sync point RELOADLATEST is a no-op.
    let before = revision(&app);
    let outcome = reload(&mut app, &mut session).expect("up to date");
    let message = diagnostic_message(&outcome, "worksets.up_to_date");
    assert!(message.contains("Main Model"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), undo_at_sync);
    assert_eq!(entity_ids(&app), entities_at_sync);

    // Edit after the sync point, then reload.
    let second = create_line(&mut app, &mut session, 5.0);
    let edited_revision = revision(&app);
    assert!(edited_revision.0 > target);
    let outcome = reload(&mut app, &mut session).expect("reload");
    let message = diagnostic_message(&outcome, "worksets.reloaded");
    assert!(message.contains("1 step(s)"), "{message}");
    assert!(
        message.contains(&format!("target_revision={target}")),
        "{message}"
    );
    assert_eq!(
        revision(&app).0,
        target,
        "revision is back on the sync point"
    );
    assert_eq!(
        entity_ids(&app),
        entities_at_sync,
        "the post-sync line is gone"
    );
    assert_eq!(entity_ids(&app), vec![first]);
    assert!(!entity_ids(&app).contains(&second));
    assert_eq!(undo_depth(&app), undo_at_sync);
    // The worksets table (including synced_revision) is not rewritten.
    assert_eq!(
        stored(&app).map(|worksets| worksets.synced_revision),
        Some(target - 1)
    );
    // The undone step stays on the redo stack.
    assert!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.can_redo())
            .unwrap_or(false),
        "REDO restores the reloaded step"
    );
    assert!(
        outcome.changes.is_some(),
        "the last undone step's changes ride along"
    );
    assert!(outcome.objects.is_empty());

    // A second reload at the target is up to date and touches nothing.
    let before = revision(&app);
    let outcome = reload(&mut app, &mut session).expect("up to date again");
    diagnostic_message(&outcome, "worksets.up_to_date");
    assert_eq!(revision(&app), before);

    // REDO brings the post-sync edit back; reload rolls it back again.
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("REDO");
    assert_eq!(entity_ids(&app).len(), 2, "redo restores the second line");
    assert_eq!(revision(&app).0, target + 1, "redo advances one revision");
    let outcome = reload(&mut app, &mut session).expect("reload again");
    diagnostic_message(&outcome, "worksets.reloaded");
    assert_eq!(revision(&app).0, target);
    assert_eq!(entity_ids(&app), vec![first]);
}

#[test]
fn reloadlatest_refuses_when_the_history_is_short_without_changing_anything() {
    let (mut app, mut session) = empty_fixture();
    worksets(&mut app, &mut session, "Main Model").expect("WORKSETS");
    sync(&mut app, &mut session).expect("SYNC");
    let target = stored(&app).expect("stored").synced_revision + 1;
    let undo_at_sync = undo_depth(&app);
    assert_eq!(
        undo_at_sync, 0,
        "no drawing step was recorded before the sync"
    );
    // A table-only write that records no undo advances the revision beyond the
    // sync point without adding an undo step.
    run(
        &mut app,
        &mut session,
        CommandId::Phasing,
        CommandPayload::Architecture(ArchCommand::Phasing(PhasingInput {
            name: "Existing".into(),
        })),
    )
    .expect("PHASING");
    let before_revision = revision(&app);
    assert_eq!(before_revision.0, target + 1);
    assert_eq!(undo_depth(&app), undo_at_sync);
    let before_worksets = stored(&app);
    let before_entities = entity_ids(&app);
    assert!(before_entities.is_empty());
    let before_redo = app
        .history
        .get(&DocumentId(1))
        .map(|history| history.redo_depth())
        .unwrap_or(0);

    let error = reload(&mut app, &mut session).expect_err("history too short");
    let message = format!("{error:?}");
    assert!(message.contains("worksets.cannot_reload"), "{message}");
    assert!(message.contains("needs 1 undo step(s)"), "{message}");
    assert!(
        message.contains(&format!("only {undo_at_sync} step(s) are available")),
        "{message}"
    );

    // Zero changes on the refusal: no undo was consumed, the revision and the
    // table are untouched, and redo is unchanged.
    assert_eq!(revision(&app), before_revision);
    assert_eq!(stored(&app), before_worksets);
    assert_eq!(entity_ids(&app), before_entities);
    assert_eq!(undo_depth(&app), undo_at_sync);
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.redo_depth())
            .unwrap_or(0),
        before_redo
    );
}
