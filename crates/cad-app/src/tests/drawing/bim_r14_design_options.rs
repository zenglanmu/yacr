//! Round-14 BIM design options: `DESIGNOPTIONS <name> [ASSIGN]`.
//!
//! The command maintains one document table row `tables/design-options.json`
//! (`.ymodel` minor 107): the active design option, the ordered option list and
//! the entity-to-option assignments. The table write is one revision and
//! records no undo step. The lower-minor archive gate is covered at the store
//! layer (`crates/cad-store-zip/tests/design_options_minor.rs`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    DesignOptions, DrawingDatabase, DrawingDatabaseBuilder, Layer, TableKind,
    DESIGN_OPTIONS_MAX_OPTIONS, DESIGN_OPTIONS_NAME_MAX_CHARS,
};
use std::collections::BTreeMap;
use std::sync::Arc;

fn design_options_payload(name: &str, assign: bool) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::DesignOptions(DesignOptionsInput {
        name: name.to_string(),
        assign,
    }))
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

fn design_options(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::DesignOptions,
        design_options_payload(name, false),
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
        CommandId::DesignOptions,
        design_options_payload(name, true),
    )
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

fn stored(app: &Application) -> Option<DesignOptions> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .design_options()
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

fn expected(active: &str, options: &[&str], assignments: &[(EntityId, &str)]) -> DesignOptions {
    let assignments: BTreeMap<EntityId, String> = assignments
        .iter()
        .map(|(id, option)| (*id, option.to_string()))
        .collect();
    DesignOptions::new(
        active,
        options.iter().map(|name| name.to_string()).collect(),
        assignments,
    )
    .expect("valid design options")
}

#[test]
fn a_fresh_document_has_no_design_options_table() {
    let (app, _session) = empty_fixture();
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(!snapshot.has_design_options());
    assert!(snapshot.tables.get(TableKind::DesignOptions).is_none());
}

#[test]
fn design_options_creates_appends_and_activates() {
    let (mut app, mut session) = empty_fixture();
    let before = revision(&app);
    let outcome = design_options(&mut app, &mut session, "  Main Model  ").expect("DESIGNOPTIONS");
    let message = diagnostic_message(&outcome, "designoptions.applied");
    assert!(message.contains("Main Model"), "{message}");
    assert!(message.contains("1 option(s)"), "{message}");
    assert!(message.contains("1 added"), "{message}");
    assert!(message.contains("0 assignment(s)"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected("Main Model", &["Main Model"], &[]))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 0, "DESIGNOPTIONS records no undo step");
    let snapshot = snapshot(&app);
    assert!(snapshot.has_design_options());
    let rows = snapshot
        .tables
        .get(TableKind::DesignOptions)
        .expect("design options table");
    assert_eq!(rows.len(), 1, "the table is a singleton row");
    assert_eq!(
        rows[0],
        serde_json::json!({
            "active": "Main Model",
            "options": ["Main Model"],
            "assignments": {}
        })
    );

    // A new name appends to the end and becomes active.
    let before = revision(&app);
    let outcome = design_options(&mut app, &mut session, "Option A").expect("append");
    let message = diagnostic_message(&outcome, "designoptions.applied");
    assert!(message.contains("2 option(s) (1 added)"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected("Option A", &["Main Model", "Option A"], &[]))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));

    // An existing name only changes `active`; the list keeps its order.
    let before = revision(&app);
    let outcome = design_options(&mut app, &mut session, "Main Model").expect("activate");
    let message = diagnostic_message(&outcome, "designoptions.applied");
    assert!(message.contains("2 option(s) (0 added)"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected("Main Model", &["Main Model", "Option A"], &[]))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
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
    let outcome = assign(&mut app, &mut session, "Option A").expect("DESIGNOPTIONS ASSIGN");
    let message = diagnostic_message(&outcome, "designoptions.applied");
    assert!(message.contains("2 assigned here"), "{message}");
    assert!(message.contains("2 assignment(s)"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected(
            "Option A",
            &["Option A"],
            &[(low, "Option A"), (high, "Option A")]
        ))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 2, "ASSIGN adds no undo step");

    // Assigning a single entity to a new option overwrites only that entity.
    select(&mut session, &[high]);
    let before = revision(&app);
    assign(&mut app, &mut session, "Option B").expect("reassign");
    assert_eq!(
        stored(&app),
        Some(expected(
            "Option B",
            &["Option A", "Option B"],
            &[(low, "Option A"), (high, "Option B")]
        ))
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));

    // Without ASSIGN the assignments and the list are untouched.
    select(&mut session, &[low, high]);
    let before_revision = revision(&app);
    let outcome = design_options(&mut app, &mut session, "Option A").expect("activate");
    let message = diagnostic_message(&outcome, "designoptions.applied");
    assert!(message.contains("0 assigned here"), "{message}");
    assert_eq!(
        stored(&app),
        Some(expected(
            "Option A",
            &["Option A", "Option B"],
            &[(low, "Option A"), (high, "Option B")]
        ))
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
}

#[test]
fn assign_refuses_an_empty_or_invalid_selection_with_zero_writes() {
    let (mut app, mut session) = empty_fixture();
    let line = create_line(&mut app, &mut session, 0.0);
    design_options(&mut app, &mut session, "Main Model").expect("seed");
    select(&mut session, &[line]);
    assign(&mut app, &mut session, "Option A").expect("assign");
    let before_revision = revision(&app);
    let before = stored(&app);
    let before_entities = entity_ids(&app);
    let before_undo = undo_depth(&app);

    // Empty selection.
    session.selection = SelectionSet::default();
    let error = assign(&mut app, &mut session, "Option A").expect_err("empty selection");
    assert!(
        format!("{error:?}").contains("designoptions.selection"),
        "{error:?}"
    );
    // A selected entity that does not exist.
    select(&mut session, &[line, EntityId(9999)]);
    let error = assign(&mut app, &mut session, "Option A").expect_err("missing entity");
    assert!(
        format!("{error:?}").contains("designoptions.selection"),
        "{error:?}"
    );
    // A selection from another document.
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(2),
        entity: line,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = assign(&mut app, &mut session, "Option A").expect_err("foreign document");
    assert!(
        format!("{error:?}").contains("designoptions.selection"),
        "{error:?}"
    );
    // A block-member instance path is not a whole top-level entity.
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: line,
        instance: InstancePath(vec![line]),
        sub_element: None,
    }]);
    let error = assign(&mut app, &mut session, "Option A").expect_err("instance selection");
    assert!(
        format!("{error:?}").contains("designoptions.selection"),
        "{error:?}"
    );

    assert_eq!(revision(&app), before_revision);
    assert_eq!(stored(&app), before);
    assert_eq!(entity_ids(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
}

#[test]
fn invalid_names_and_payloads_are_refused_with_zero_writes() {
    let (mut app, mut session) = empty_fixture();
    // On a fresh document a refusal writes no table and changes no revision.
    let too_long = "a".repeat(DESIGN_OPTIONS_NAME_MAX_CHARS + 1);
    for name in ["", "   ", "bad\nname", too_long.as_str()] {
        let error = design_options(&mut app, &mut session, name).expect_err("invalid name");
        assert!(
            format!("{error:?}").contains("designoptions.name"),
            "{name:?}: {error:?}"
        );
    }
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(snapshot.tables.get(TableKind::DesignOptions).is_none());
    assert_eq!(revision(&app), Revision(0));

    // Wrong payload shapes are refused by name.
    let error = run(
        &mut app,
        &mut session,
        CommandId::DesignOptions,
        CommandPayload::None,
    )
    .expect_err("design options payload");
    assert!(
        format!("{error:?}").contains("designoptions.payload"),
        "{error:?}"
    );

    // A seeded record is preserved by every refusal.
    design_options(&mut app, &mut session, "Main Model").expect("seed");
    let before_revision = revision(&app);
    let before = stored(&app);
    let error = design_options(&mut app, &mut session, "   ").expect_err("blank name");
    assert!(
        format!("{error:?}").contains("designoptions.name"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(stored(&app), before);
}

#[test]
fn the_same_content_is_a_noop_and_writes_no_revision() {
    let (mut app, mut session) = empty_fixture();
    design_options(&mut app, &mut session, "Main Model").expect("seed");
    let before = revision(&app);
    let before_undo = undo_depth(&app);
    let outcome = design_options(&mut app, &mut session, "Main Model").expect("no-op");
    let message = diagnostic_message(&outcome, "designoptions.applied");
    assert!(message.contains("nothing was written"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(
        stored(&app),
        Some(expected("Main Model", &["Main Model"], &[]))
    );
}

#[test]
fn the_design_options_round_trip_through_save_and_reopen() {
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
                id: CommandId::DesignOptions,
                document,
                viewport: host.viewport_id,
                payload: design_options_payload("Option A", true),
            },
        )
        .expect("DESIGNOPTIONS ASSIGN");
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::DesignOptions,
                document,
                viewport: host.viewport_id,
                payload: design_options_payload("Main Model", false),
            },
        )
        .expect("DESIGNOPTIONS");

    let snapshot = host.snapshot_document().expect("snapshot");
    assert!(snapshot.has_design_options());
    let rows = snapshot
        .tables
        .get(TableKind::DesignOptions)
        .expect("design options table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["active"], serde_json::json!("Main Model"));
    assert_eq!(
        rows[0]["options"],
        serde_json::json!(["Option A", "Main Model"])
    );
    assert_eq!(
        rows[0]["assignments"],
        serde_json::json!({ format!("{}", line.0): "Option A" })
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("design-options.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .design_options();
    assert_eq!(
        loaded,
        Some(expected(
            "Main Model",
            &["Option A", "Main Model"],
            &[(line, "Option A")]
        ))
    );
}
