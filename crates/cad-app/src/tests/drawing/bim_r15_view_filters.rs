//! Round-15 BIM view filters: `VIEWFILTER ADD|DELETE|APPLY|CLEAR|LIST`.
//!
//! The command persists named BIM category filters in
//! `tables/view-filters.json` (`.ymodel` minor 108) and applies them as a
//! session-only hidden-set change (`HIDEOBJECTS`/`ISOLATEOBJECTS` semantics).
//! The contracts cover the absent initial state, ADD create/upsert/no-op,
//! DELETE and dropping the empty table, APPLY by category/`*`/case/no-match/
//! already-hidden with zero document revision, CLEAR, LIST, the strict refusals
//! that leave document/revision/undo/session untouched, and the save/reopen
//! round trip. The lower-minor archive gate lives at the store layer
//! (`crates/cad-store-zip/tests/view_filters_minor.rs`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    BimElement, BimEvidence, BimSource, DbEntity, DbObject, DrawingDatabase,
    DrawingDatabaseBuilder, Layer, TableKind, ViewFilter, ViewFilters,
};
use cad_domain::{DocumentId, EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
use std::sync::Arc;

fn payload(action: &str, name: Option<&str>, category: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ViewFilter(ViewFilterInput {
        action: action.to_string(),
        name: name.map(str::to_string),
        category: category.map(str::to_string),
        parameter: None,
        value: None,
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    name: Option<&str>,
    category: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::ViewFilter,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: payload(action, name, category),
        },
    )
}

fn line(id: EntityId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Model,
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
        draw_order: id.0 as i64,
    }
}

fn bim_element(category: Option<&str>) -> BimElement {
    BimElement {
        category: category.map(str::to_string),
        name: None,
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}

fn empty_builder() -> DrawingDatabaseBuilder {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
}

/// A database with three BIM elements: entity 1 is `IfcWall`, entity 2 is
/// `IfcDoor`, entity 3 carries a BIM block with no category, and entity 4 is a
/// plain non-BIM line.
fn bim_builder() -> DrawingDatabaseBuilder {
    let mut builder = empty_builder();
    for (id, category) in [
        (EntityId(1), Some("IfcWall")),
        (EntityId(2), Some("IfcDoor")),
        (EntityId(3), None),
    ] {
        builder.insert_entity(line(id)).unwrap();
        builder.set_entity_bim(id, bim_element(category)).unwrap();
    }
    builder.insert_entity(line(EntityId(4))).unwrap();
    builder
}

fn fixture() -> (Application, SessionState) {
    let (app, session, _) = crate::tests::inquiry::app_from_builder(empty_builder());
    (app, session)
}

fn bim_fixture() -> (Application, SessionState) {
    let (app, session, _) = crate::tests::inquiry::app_from_builder(bim_builder());
    (app, session)
}

fn stored(app: &Application) -> Option<ViewFilters> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .view_filters()
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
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

fn model_ref(entity: EntityId) -> cad_domain::SelectionRef {
    crate::selection::model_ref(DocumentId(1), entity)
}

#[test]
fn a_fresh_document_has_no_view_filter_table() {
    let (app, _session) = fixture();
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(!snapshot.has_view_filters());
    assert!(snapshot.tables.get(TableKind::ViewFilters).is_none());
}

#[test]
fn list_without_filters_is_empty_and_read_only() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "LIST", None, None).expect("LIST");
    let message = diagnostic_message(&outcome, "viewfilter.listed");
    assert!(message.contains("no view filters"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), None);
    // The lowercase action word is accepted.
    let outcome = run(&mut app, &mut session, "list", None, None).expect("lowercase list");
    assert!(diagnostic_message(&outcome, "viewfilter.listed").contains("no view filters"));
}

#[test]
fn add_creates_the_table_as_one_revision_and_no_undo_step() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        "ADD",
        Some("Walls only"),
        Some("IfcWall"),
    )
    .expect("ADD");
    let message = diagnostic_message(&outcome, "viewfilter.added");
    assert!(message.contains("Walls only"), "{message}");
    assert!(message.contains("IfcWall"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 0, "the table write records no undo step");
    let expected =
        ViewFilters::new(vec![ViewFilter::new("Walls only", "IfcWall").unwrap()]).unwrap();
    assert_eq!(stored(&app), Some(expected));
    let snapshot = snapshot(&app);
    assert!(snapshot.has_view_filters());
    let rows = snapshot
        .tables
        .get(TableKind::ViewFilters)
        .expect("table rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0],
        serde_json::json!({ "name": "Walls only", "category": "IfcWall" })
    );
    assert!(outcome.objects.is_empty());
}

#[test]
fn add_replaces_an_existing_name_and_keeps_names_sorted() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Zeta"), Some("*")).expect("Zeta");
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Alpha"),
        Some("IfcWall"),
    )
    .expect("Alpha");
    let before = revision(&app);
    let outcome =
        run(&mut app, &mut session, "ADD", Some("Zeta"), Some("IfcDoor")).expect("replace Zeta");
    let message = diagnostic_message(&outcome, "viewfilter.added");
    assert!(message.contains("updated"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let table = stored(&app).expect("table");
    let names: Vec<&str> = table.filters.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["Alpha", "Zeta"]);
    assert_eq!(table.get("Zeta").unwrap().category, "IfcDoor");
}

#[test]
fn adding_identical_content_is_a_noop() {
    let (mut app, mut session) = fixture();
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Alpha"),
        Some("IfcWall"),
    )
    .expect("first");
    let before = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        "ADD",
        Some("Alpha"),
        Some("IfcWall"),
    )
    .expect("same");
    let message = diagnostic_message(&outcome, "viewfilter.added");
    assert!(message.contains("nothing was written"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(
        stored(&app).unwrap().filters,
        vec![ViewFilter::new("Alpha", "IfcWall").unwrap()]
    );
}

#[test]
fn add_trims_the_name_and_category() {
    let (mut app, mut session) = fixture();
    run(
        &mut app,
        &mut session,
        "add",
        Some("  Walls only  "),
        Some("  IfcWall  "),
    )
    .expect("lowercase action with padding");
    let table = stored(&app).expect("table");
    assert_eq!(table.filters[0].name, "Walls only");
    assert_eq!(table.filters[0].category, "IfcWall");
}

#[test]
fn delete_removes_rows_and_drops_an_empty_table() {
    let (mut app, mut session) = fixture();
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Alpha"),
        Some("IfcWall"),
    )
    .expect("Alpha");
    run(&mut app, &mut session, "ADD", Some("Beta"), Some("*")).expect("Beta");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "DELETE", Some("Alpha"), None).expect("DELETE Alpha");
    let message = diagnostic_message(&outcome, "viewfilter.deleted");
    assert!(message.contains("Alpha"), "{message}");
    assert!(message.contains("1 filter"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let table = stored(&app).expect("one row remains");
    assert_eq!(table.names(), vec!["Beta".to_string()]);
    let before = revision(&app);
    run(&mut app, &mut session, "DELETE", Some("Beta"), None).expect("DELETE Beta");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(stored(&app), None);
    assert!(snapshot(&app).tables.get(TableKind::ViewFilters).is_none());
    let error =
        run(&mut app, &mut session, "DELETE", Some("Beta"), None).expect_err("missing name");
    assert!(
        format!("{error:?}").contains("viewfilter.not_found"),
        "{error:?}"
    );
    let error =
        run(&mut app, &mut session, "DELETE", Some("Beta"), None).expect_err("absent table");
    assert!(
        format!("{error:?}").contains("viewfilter.not_found"),
        "{error:?}"
    );
}

#[test]
fn apply_hides_the_matching_elements_with_zero_document_revision() {
    let (mut app, mut session) = bim_fixture();
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Walls"),
        Some("IfcWall"),
    )
    .expect("ADD");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Walls"), None).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewfilter.applied");
    assert!(message.contains("Walls"), "{message}");
    assert!(message.contains("IfcWall"), "{message}");
    assert!(message.contains("matched 1"), "{message}");
    assert!(message.contains("hidden 1"), "{message}");
    assert!(message.contains("newly hidden 1"), "{message}");
    assert_eq!(revision(&app), before, "APPLY writes no document state");
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(2))));
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(3))));
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
}

#[test]
fn apply_matches_the_category_case_insensitively() {
    let (mut app, mut session) = bim_fixture();
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Walls"),
        Some("ifcwall"),
    )
    .expect("ADD");
    let outcome = run(&mut app, &mut session, "APPLY", Some("Walls"), None).expect("APPLY");
    assert!(diagnostic_message(&outcome, "viewfilter.applied").contains("matched 1"));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(2))));

    // A stored upper-case category also matches the document's mixed-case one.
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Doors"),
        Some("IFCDOOR"),
    )
    .expect("ADD Doors");
    let outcome = run(&mut app, &mut session, "APPLY", Some("Doors"), None).expect("APPLY Doors");
    assert!(diagnostic_message(&outcome, "viewfilter.applied").contains("matched 1"));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(2))));
}

#[test]
fn apply_with_wildcard_hides_every_bim_element_including_one_without_category() {
    let (mut app, mut session) = bim_fixture();
    run(&mut app, &mut session, "ADD", Some("Everything"), Some("*")).expect("ADD");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Everything"), None).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewfilter.applied");
    assert!(message.contains("matched 3"), "{message}");
    assert!(message.contains("hidden 3"), "{message}");
    assert!(message.contains("newly hidden 3"), "{message}");
    assert_eq!(revision(&app), before);
    for entity in [EntityId(1), EntityId(2), EntityId(3)] {
        assert!(session.hidden_entities.contains(&model_ref(entity)));
    }
    // Entity 4 has no BIM block, so the wildcard does not hide it.
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(4))));
    assert_eq!(outcome.objects, vec![ObjectId(1), ObjectId(2), ObjectId(3)]);
}

#[test]
fn apply_with_no_match_succeeds_and_reports_zero() {
    let (mut app, mut session) = bim_fixture();
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Roofs"),
        Some("IfcRoof"),
    )
    .expect("ADD");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Roofs"), None).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewfilter.applied");
    assert!(message.contains("matched 0"), "{message}");
    assert!(message.contains("newly hidden 0"), "{message}");
    assert_eq!(revision(&app), before);
    assert!(outcome.objects.is_empty());
    assert!(session.hidden_entities.is_empty());
}

#[test]
fn apply_counts_an_already_hidden_match_without_double_counting_newly_hidden() {
    let (mut app, mut session) = bim_fixture();
    run(&mut app, &mut session, "ADD", Some("Everything"), Some("*")).expect("ADD");
    run(&mut app, &mut session, "APPLY", Some("Everything"), None).expect("first APPLY");
    let hidden_after_first = session.hidden_entities.len();
    assert_eq!(hidden_after_first, 3);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Everything"), None).expect("second");
    let message = diagnostic_message(&outcome, "viewfilter.applied");
    assert!(message.contains("matched 3"), "{message}");
    assert!(message.contains("hidden 3"), "{message}");
    assert!(message.contains("newly hidden 0"), "{message}");
    assert_eq!(session.hidden_entities.len(), hidden_after_first);
    assert_eq!(outcome.objects.len(), 3);
}

#[test]
fn clear_empties_the_session_hidden_set_and_writes_no_document_state() {
    let (mut app, mut session) = bim_fixture();
    run(&mut app, &mut session, "ADD", Some("Everything"), Some("*")).expect("ADD");
    run(&mut app, &mut session, "APPLY", Some("Everything"), None).expect("APPLY");
    assert_eq!(session.hidden_entities.len(), 3);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "CLEAR", None, None).expect("CLEAR");
    let message = diagnostic_message(&outcome, "viewfilter.cleared");
    assert!(message.contains("cleared 3"), "{message}");
    assert!(
        message.contains("whole session hidden set"),
        "CLEAR says it clears all session hiding: {message}"
    );
    assert!(session.hidden_entities.is_empty());
    assert_eq!(revision(&app), before, "CLEAR writes no document state");
    // With nothing hidden, CLEAR is a successful no-op.
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "CLEAR", None, None).expect("CLEAR again");
    let message = diagnostic_message(&outcome, "viewfilter.cleared");
    assert!(message.contains("nothing was hidden"), "{message}");
    assert_eq!(revision(&app), before);
    assert!(session.hidden_entities.is_empty());
}

#[test]
fn list_reports_the_stored_rows_in_name_order() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Zeta"), Some("*")).expect("Zeta");
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Alpha"),
        Some("IfcWall"),
    )
    .expect("Alpha");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "LIST", None, None).expect("LIST");
    let message = diagnostic_message(&outcome, "viewfilter.listed");
    assert!(message.contains("2 filter"), "{message}");
    assert!(
        message.contains("Alpha (IfcWall), Zeta (*)"),
        "rows are listed in table order with their categories: {message}"
    );
    assert_eq!(revision(&app), before, "LIST is read-only");
}

#[test]
fn invalid_arguments_actions_and_payloads_are_refused_with_zero_changes() {
    let (mut app, mut session) = bim_fixture();
    run(&mut app, &mut session, "ADD", Some("Seed"), Some("IfcWall")).expect("seed");
    let before = revision(&app);
    let before_table = stored(&app);
    let undo = undo_depth(&app);
    let hidden_before = session.hidden_entities.len();

    let too_long = "a".repeat(65);
    for name in ["", "   ", "bad\nname", too_long.as_str()] {
        let error =
            run(&mut app, &mut session, "ADD", Some(name), Some("IfcWall")).expect_err("bad name");
        assert!(
            format!("{error:?}").contains("viewfilter.name"),
            "{name:?}: {error:?}"
        );
    }
    for category in ["", "   ", "bad\ncat", too_long.as_str()] {
        let error = run(&mut app, &mut session, "ADD", Some("Name"), Some(category))
            .expect_err("bad category");
        assert!(
            format!("{error:?}").contains("viewfilter.category"),
            "{category:?}: {error:?}"
        );
    }
    for action in ["RENAME", "ADDX", ""] {
        let error = run(
            &mut app,
            &mut session,
            action,
            Some("Seed"),
            Some("IfcWall"),
        )
        .expect_err("bad action");
        assert!(
            format!("{error:?}").contains("viewfilter.action"),
            "{action:?}: {error:?}"
        );
    }
    // ADD needs both a name and a category.
    let error = run(&mut app, &mut session, "ADD", Some("Seed"), None).expect_err("no category");
    assert!(
        format!("{error:?}").contains("viewfilter.payload"),
        "{error:?}"
    );
    let error = run(&mut app, &mut session, "ADD", None, Some("*")).expect_err("no name");
    assert!(
        format!("{error:?}").contains("viewfilter.payload"),
        "{error:?}"
    );
    // DELETE/APPLY take only a name.
    for action in ["DELETE", "APPLY"] {
        let error = run(&mut app, &mut session, action, Some("Seed"), Some("*"))
            .expect_err("extra category");
        assert!(
            format!("{error:?}").contains("viewfilter.payload"),
            "{action}: {error:?}"
        );
        let error = run(&mut app, &mut session, action, None, None).expect_err("no name");
        assert!(
            format!("{error:?}").contains("viewfilter.payload"),
            "{action}: {error:?}"
        );
    }
    // CLEAR/LIST take nothing.
    for action in ["CLEAR", "LIST"] {
        let error =
            run(&mut app, &mut session, action, Some("Seed"), None).expect_err("extra name");
        assert!(
            format!("{error:?}").contains("viewfilter.payload"),
            "{action}: {error:?}"
        );
        let error =
            run(&mut app, &mut session, action, None, Some("IfcWall")).expect_err("extra category");
        assert!(
            format!("{error:?}").contains("viewfilter.payload"),
            "{action}: {error:?}"
        );
    }
    // Wrong payload variant.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::ViewFilter,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("wrong payload");
    assert!(
        format!("{error:?}").contains("viewfilter.payload"),
        "{error:?}"
    );
    // Missing filter on DELETE/APPLY.
    for action in ["DELETE", "APPLY"] {
        let error =
            run(&mut app, &mut session, action, Some("Missing"), None).expect_err("missing filter");
        assert!(
            format!("{error:?}").contains("viewfilter.not_found"),
            "{action}: {error:?}"
        );
    }

    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), before_table);
    assert_eq!(undo_depth(&app), undo);
    assert_eq!(session.hidden_entities.len(), hidden_before);
}

#[test]
fn the_view_filter_table_round_trips_through_save_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(empty_builder().finish().unwrap());
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewFilter,
                document,
                viewport: host.viewport_id,
                payload: payload("ADD", Some("Walls only"), Some("IfcWall")),
            },
        )
        .expect("VIEWFILTER ADD");
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewFilter,
                document,
                viewport: host.viewport_id,
                payload: payload("ADD", Some("Everything"), Some("*")),
            },
        )
        .expect("VIEWFILTER ADD second");

    let snapshot = host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::ViewFilters)
        .expect("view filter rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        serde_json::json!({ "name": "Everything", "category": "*" })
    );
    assert_eq!(
        rows[1],
        serde_json::json!({ "name": "Walls only", "category": "IfcWall" })
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("viewfilters.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .view_filters()
        .expect("reloaded table");
    assert_eq!(
        loaded.names(),
        vec!["Everything".to_string(), "Walls only".to_string()]
    );
    assert_eq!(loaded.get("Walls only").unwrap().category, "IfcWall");
}

#[test]
fn malformed_view_filter_rows_are_refused_at_load() {
    let (mut app, mut session) = fixture();
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Walls"),
        Some("IfcWall"),
    )
    .expect("seed");
    let db_snapshot = snapshot(&app);
    let row = db_snapshot.tables.get(TableKind::ViewFilters).unwrap()[0].clone();

    let mut empty_table = snapshot(&app);
    empty_table.tables.set(TableKind::ViewFilters, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/view-filters.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&app);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::ViewFilters, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/view-filters.json"),
        "{error:?}"
    );
}
