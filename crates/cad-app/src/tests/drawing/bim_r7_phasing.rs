//! Round-7 BIM phasing settings: `PHASING <name>`.
//!
//! The command writes one singleton document row `tables/phases.json`
//! (`{ active, phases }`, `.ymodel` minor 103). The contracts cover the initial
//! absent state, creating a first phase, activating an existing phase, appending
//! a new phase at the end of the list, the identical-value no-op, the snapshot
//! save/reopen round trip, strict row decoding, and every refusal (bad payload,
//! blank/control/oversized name, malformed snapshot rows) leaving the document,
//! revision and undo depth untouched. The lower-minor archive gate is covered at
//! the store layer (`crates/cad-store-zip/tests/phasing_minor.rs`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{entity_count, undo_depth};
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{DrawingDatabase, DrawingDatabaseBuilder, Layer, Phasing, TableKind};
use std::sync::Arc;

fn phasing_payload(name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Phasing(PhasingInput {
        name: name.to_string(),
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
    name: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Phasing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: phasing_payload(name),
        },
    )
}

fn stored(app: &Application) -> Option<Phasing> {
    app.workspace.documents[&DocumentId(1)].drawing.phasing()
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

#[test]
fn a_fresh_document_has_no_phasing_table() {
    let (app, _session) = empty_fixture();
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(!snapshot.has_phasing());
    assert!(snapshot.tables.get(TableKind::Phasing).is_none());
}

#[test]
fn setting_a_new_phase_creates_the_list_and_activates_it() {
    let (mut app, mut session) = empty_fixture();
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "New Construction").expect("PHASING");
    let message = diagnostic_message(&outcome, "phasing.applied");
    assert!(message.contains("New Construction"), "{message}");
    assert!(message.contains("active"), "{message}");
    assert_eq!(
        stored(&app),
        Some(Phasing::new("New Construction", vec!["New Construction"]).unwrap())
    );
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let snapshot = snapshot(&app);
    assert!(snapshot.has_phasing());
    let rows = snapshot
        .tables
        .get(TableKind::Phasing)
        .expect("phasing table");
    assert_eq!(rows.len(), 1, "the table is a singleton row");
    assert_eq!(rows[0]["active"], serde_json::json!("New Construction"));
    assert_eq!(
        rows[0]["phases"],
        serde_json::json!(["New Construction"])
    );
    // The phasing command does not record a drawing-undo step in this slice.
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn existing_phases_keep_their_order_and_new_phases_append() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, "Existing").expect("first");
    run(&mut app, &mut session, "New Construction").expect("second");
    assert_eq!(
        stored(&app),
        Some(
            Phasing::new(
                "New Construction",
                vec!["Existing", "New Construction"]
            )
            .unwrap()
        )
    );

    // Activating an existing phase changes only `active` and keeps the order.
    let before = revision(&app);
    run(&mut app, &mut session, "Existing").expect("existing");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        stored(&app),
        Some(
            Phasing::new("Existing", vec!["Existing", "New Construction"]).unwrap()
        )
    );

    // A name not yet listed is appended to the end and becomes active.
    run(&mut app, &mut session, "As-Built").expect("append");
    assert_eq!(
        stored(&app),
        Some(
            Phasing::new(
                "As-Built",
                vec!["Existing", "New Construction", "As-Built"]
            )
            .unwrap()
        )
    );
    let rows = snapshot(&app)
        .tables
        .get(TableKind::Phasing)
        .expect("phasing table")
        .to_vec();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["active"], serde_json::json!("As-Built"));
    assert_eq!(
        rows[0]["phases"],
        serde_json::json!(["Existing", "New Construction", "As-Built"])
    );
}

#[test]
fn a_phase_name_is_trimmed() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, "  Existing  ").expect("trimmed");
    assert_eq!(
        stored(&app),
        Some(Phasing::new("Existing", vec!["Existing"]).unwrap())
    );
}

#[test]
fn an_identical_phasing_is_a_noop_that_does_not_raise_the_revision() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, "Existing").expect("first");
    run(&mut app, &mut session, "New Construction").expect("second");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "New Construction").expect("same");
    assert_eq!(revision(&app), before, "an identical phasing writes nothing");
    let message = diagnostic_message(&outcome, "phasing.applied");
    assert!(message.contains("nothing was written"), "{message}");
    assert!(message.contains("New Construction"), "{message}");
    assert!(message.contains("Existing"), "{message}");
    assert_eq!(
        stored(&app),
        Some(
            Phasing::new(
                "New Construction",
                vec!["Existing", "New Construction"]
            )
            .unwrap()
        )
    );
}

#[test]
fn the_phasing_setting_round_trips_through_save_and_reopen() {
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
    for name in ["Existing", "New Construction"] {
        host.application
            .execute(
                &mut host.session,
                Command {
                    schema_version: 1,
                    id: CommandId::Phasing,
                    document,
                    viewport: host.viewport_id,
                    payload: phasing_payload(name),
                },
            )
            .expect("PHASING");
    }

    let snapshot = host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::Phasing)
        .expect("phasing table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["active"], serde_json::json!("New Construction"));
    assert_eq!(
        rows[0]["phases"],
        serde_json::json!(["Existing", "New Construction"])
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("phasing.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .phasing();
    assert_eq!(
        loaded,
        Some(
            Phasing::new(
                "New Construction",
                vec!["Existing", "New Construction"]
            )
            .unwrap()
        )
    );
}

#[test]
fn a_snapshot_with_malformed_phasing_rows_is_refused() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, "Existing").expect("seed");
    let db = snapshot(&app);
    let row = db.tables.get(TableKind::Phasing).unwrap()[0].clone();

    let mut two_rows = snapshot(&app);
    two_rows
        .tables
        .set(TableKind::Phasing, vec![row.clone(), row.clone()]);
    let error = DrawingDatabase::from_snapshot(&two_rows).expect_err("two rows");
    assert!(
        format!("{error:?}").contains("tables/phases.json"),
        "{error:?}"
    );

    let mut empty_table = snapshot(&app);
    empty_table.tables.set(TableKind::Phasing, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/phases.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&app);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::Phasing, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/phases.json"),
        "{error:?}"
    );

    for (label, bad) in [
        (
            "wrong active type",
            serde_json::json!({ "active": 1, "phases": ["Existing"] }),
        ),
        (
            "phases not an array",
            serde_json::json!({ "active": "Existing", "phases": "Existing" }),
        ),
        (
            "active not listed",
            serde_json::json!({ "active": "Other", "phases": ["Existing"] }),
        ),
        (
            "empty phases",
            serde_json::json!({ "active": "Existing", "phases": [] }),
        ),
        (
            "duplicate phase",
            serde_json::json!({ "active": "Existing", "phases": ["Existing", "Existing"] }),
        ),
        (
            "untrimmed phase",
            serde_json::json!({ "active": "Existing", "phases": ["Existing " ] }),
        ),
    ] {
        let mut bad_snapshot = snapshot(&app);
        bad_snapshot.tables.set(TableKind::Phasing, vec![bad]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(
            format!("{error:?}").contains("tables/phases.json"),
            "{label}: {error:?}"
        );
    }
}

#[test]
fn invalid_payloads_and_names_are_refused_with_zero_writes() {
    let (mut app, mut session) = empty_fixture();
    // Seed one valid value so a refusal is checked against an existing record
    // as well as the absent state.
    run(&mut app, &mut session, "Existing").expect("seed");
    let before_revision = revision(&app);
    let entities = entity_count(&app);
    let undo = undo_depth(&app);
    let before = stored(&app);

    let too_long = "a".repeat(65);
    for name in ["   ", "bad\nname", too_long.as_str()] {
        let error = run(&mut app, &mut session, name).expect_err("invalid name");
        assert!(
            format!("{error:?}").contains("phasing.name"),
            "{name:?}: {error:?}"
        );
    }
    // A payload of a different command shape is refused before any write.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::Phasing,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("wrong payload");
    assert!(format!("{error:?}").contains("phasing.payload"), "{error:?}");

    assert_eq!(
        revision(&app),
        before_revision,
        "every refusal leaves the revision unchanged"
    );
    assert_eq!(entity_count(&app), entities);
    assert_eq!(undo_depth(&app), undo, "no undo step was recorded");
    assert_eq!(stored(&app), before, "the previous phases are preserved");
    assert_eq!(
        snapshot(&app)
            .tables
            .get(TableKind::Phasing)
            .unwrap()
            .len(),
        1,
        "no extra row was written"
    );
}

#[test]
fn a_refusal_on_a_fresh_document_writes_no_table() {
    let (mut app, mut session) = empty_fixture();
    let error = run(&mut app, &mut session, "   ").expect_err("blank name");
    assert!(format!("{error:?}").contains("phasing.name"));
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(snapshot.tables.get(TableKind::Phasing).is_none());
    assert_eq!(revision(&app), Revision(0));
}
