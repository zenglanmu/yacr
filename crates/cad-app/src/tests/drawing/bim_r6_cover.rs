//! Round-6 BIM cover settings: `COVER <distance> [name]`.
//!
//! The command writes one singleton document row
//! `tables/rebar-cover.json` (`{ distance, name }`, `.ymodel` minor 102). The
//! contracts cover the initial absent state, an explicit name, the default
//! name, replacement, the identical-value no-op, the snapshot save/reopen
//! round trip, and every refusal (bad payload, zero/negative/NaN/oversized
//! distance, blank name) leaving the document, revision and undo depth
//! untouched.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{entity_count, undo_depth};
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{DrawingDatabaseBuilder, Layer, RebarCover, TableKind};
use std::sync::Arc;

fn cover_payload(distance: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::RebarCover(RebarCoverInput {
        distance,
        name: name.map(str::to_string),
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
    distance: f64,
    name: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::RebarCover,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: cover_payload(distance, name),
        },
    )
}

fn stored(app: &Application) -> Option<RebarCover> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .rebar_cover()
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

#[test]
fn a_fresh_document_has_no_cover_table() {
    let (app, _session) = empty_fixture();
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(!snapshot.has_rebar_cover());
    assert!(snapshot.tables.get(TableKind::RebarCover).is_none());
}

#[test]
fn cover_thirty_concrete_writes_and_reads_back() {
    let (mut app, mut session) = empty_fixture();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session, 30.0, Some("Concrete")).expect("COVER");
    let message = diagnostic_message(&outcome, "cover.updated");
    assert!(message.contains("Concrete"), "{message}");
    assert!(message.contains("30"), "{message}");
    assert_eq!(
        stored(&app),
        Some(RebarCover::new(30.0, "Concrete").unwrap())
    );
    let after = app.workspace.documents[&DocumentId(1)].drawing.revision();
    assert_eq!(after, Revision(before.0 + 1));
    let snapshot = snapshot(&app);
    assert!(snapshot.has_rebar_cover());
    let rows = snapshot
        .tables
        .get(TableKind::RebarCover)
        .expect("cover table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["distance"].as_f64(), Some(30.0));
    assert_eq!(rows[0]["name"], serde_json::json!("Concrete"));
    // The cover command does not record a drawing-undo step in this slice.
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn cover_twenty_five_uses_the_default_name() {
    let (mut app, mut session) = empty_fixture();
    let outcome = run(&mut app, &mut session, 25.0, None).expect("COVER 25");
    let message = diagnostic_message(&outcome, "cover.updated");
    assert!(message.contains("Default"), "{message}");
    assert!(message.contains("25"), "{message}");
    assert_eq!(
        stored(&app),
        Some(RebarCover::new(25.0, "Default").unwrap())
    );
}

#[test]
fn an_explicit_name_is_trimmed() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, 30.0, Some("  Concrete  ")).expect("COVER");
    assert_eq!(
        stored(&app),
        Some(RebarCover::new(30.0, "Concrete").unwrap())
    );
}

#[test]
fn a_second_cover_replaces_the_single_row() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, 30.0, Some("Concrete")).expect("first");
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    run(&mut app, &mut session, 40.0, Some("Steel")).expect("second");
    assert_eq!(stored(&app), Some(RebarCover::new(40.0, "Steel").unwrap()));
    let after = app.workspace.documents[&DocumentId(1)].drawing.revision();
    assert_eq!(after, Revision(before.0 + 1));
    let snapshot = snapshot(&app);
    let rows = snapshot
        .tables
        .get(TableKind::RebarCover)
        .expect("cover table");
    assert_eq!(rows.len(), 1, "the table stays a singleton");
    assert_eq!(rows[0]["distance"].as_f64(), Some(40.0));
    assert_eq!(rows[0]["name"], serde_json::json!("Steel"));
}

#[test]
fn an_identical_cover_is_a_noop_that_does_not_raise_the_revision() {
    let (mut app, mut session) = empty_fixture();
    run(&mut app, &mut session, 30.0, Some("Concrete")).expect("first");
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session, 30.0, Some("Concrete")).expect("same");
    let after = app.workspace.documents[&DocumentId(1)].drawing.revision();
    assert_eq!(after, before, "an identical cover writes nothing");
    let message = diagnostic_message(&outcome, "cover.updated");
    assert!(message.contains("nothing was written"), "{message}");
    assert_eq!(
        stored(&app),
        Some(RebarCover::new(30.0, "Concrete").unwrap())
    );
}

#[test]
fn the_cover_setting_round_trips_through_save_and_reopen() {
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
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::RebarCover,
                document,
                viewport: host.viewport_id,
                payload: cover_payload(30.0, Some("Concrete")),
            },
        )
        .expect("COVER");

    let snapshot = host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::RebarCover)
        .expect("cover table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["distance"].as_f64(), Some(30.0));
    assert_eq!(rows[0]["name"], serde_json::json!("Concrete"));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("cover.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .rebar_cover();
    assert_eq!(loaded, Some(RebarCover::new(30.0, "Concrete").unwrap()));
}

#[test]
fn invalid_payloads_and_values_are_refused_with_zero_writes() {
    let (mut app, mut session) = empty_fixture();
    // Seed one valid value so a refusal is checked against an existing record
    // as well as the absent state.
    run(&mut app, &mut session, 30.0, Some("Concrete")).expect("seed");
    let revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let entities = entity_count(&app);
    let undo = undo_depth(&app);
    let before = stored(&app);

    for distance in [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_001.0] {
        let error =
            run(&mut app, &mut session, distance, Some("Concrete")).expect_err("invalid distance");
        assert!(
            format!("{error:?}").contains("cover.distance"),
            "{distance}: {error:?}"
        );
    }
    for name in [Some("   "), Some("bad\nname")] {
        let error = run(&mut app, &mut session, 30.0, name).expect_err("invalid name");
        assert!(
            format!("{error:?}").contains("cover.name"),
            "{name:?}: {error:?}"
        );
    }
    // A payload of a different command shape is refused before any write.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::RebarCover,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("wrong payload");
    assert!(format!("{error:?}").contains("cover.payload"), "{error:?}");

    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision,
        "every refusal leaves the revision unchanged"
    );
    assert_eq!(entity_count(&app), entities);
    assert_eq!(undo_depth(&app), undo, "no undo step was recorded");
    assert_eq!(stored(&app), before, "the previous cover is preserved");
    assert_eq!(
        snapshot(&app)
            .tables
            .get(TableKind::RebarCover)
            .unwrap()
            .len(),
        1,
        "no extra row was written"
    );
}

#[test]
fn a_refusal_on_a_fresh_document_writes_no_table() {
    let (mut app, mut session) = empty_fixture();
    let error = run(&mut app, &mut session, 0.0, Some("Concrete")).expect_err("zero");
    assert!(format!("{error:?}").contains("cover.distance"));
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(snapshot.tables.get(TableKind::RebarCover).is_none());
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(0)
    );
}
