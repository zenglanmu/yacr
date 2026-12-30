//! Round-16 BIM global parameters: `GLOBALPARAM ADD|SET|DELETE|LIST`.
//!
//! The command persists named formula parameters in
//! `tables/global-parameters.json` (`.ymodel` minor 109), evaluates the small
//! arithmetic formula language (numbers, `+ - * /`, parentheses, unary signs
//! and references to other global parameters), refuses cycles, unknown
//! references, division by zero, syntax errors, non-finite/over-limit results
//! and malformed names/formulas with zero writes, treats identical SET content
//! as a no-op, and round-trips through save/reopen. The lower-minor archive
//! gate lives at the store layer
//! (`crates/cad-store-zip/tests/global_parameters_minor.rs`); the
//! `cad_status.globalParameters` projection is covered in `cad-ui-core`.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    DrawingDatabase, DrawingDatabaseBuilder, GlobalParameter, GlobalParameters, Layer, TableKind,
};
use cad_domain::{DocumentId, Revision};
use std::sync::Arc;

fn payload(action: &str, name: Option<&str>, formula: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::GlobalParam(GlobalParamInput {
        action: action.to_string(),
        name: name.map(str::to_string),
        formula: formula.map(str::to_string),
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    name: Option<&str>,
    formula: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::GlobalParam,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: payload(action, name, formula),
        },
    )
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

fn fixture() -> (Application, SessionState) {
    let (app, session, _) = crate::tests::inquiry::app_from_builder(empty_builder());
    (app, session)
}

fn stored(app: &Application) -> Option<GlobalParameters> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .global_parameters()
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

fn value_of(app: &Application, name: &str) -> f64 {
    stored(app)
        .expect("stored table")
        .get(name)
        .unwrap_or_else(|| panic!("missing parameter {name}"))
        .value
}

#[test]
fn a_fresh_document_has_no_global_parameter_table() {
    let (app, _session) = fixture();
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(!snapshot.has_global_parameters());
    assert!(snapshot.tables.get(TableKind::GlobalParameters).is_none());
}

#[test]
fn list_without_parameters_is_empty_and_read_only() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "LIST", None, None).expect("LIST");
    let message = diagnostic_message(&outcome, "globalparam.listed");
    assert!(message.contains("no global parameters"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), None);
    // The lowercase action word and the bare form are both accepted.
    let outcome = run(&mut app, &mut session, "list", None, None).expect("lowercase list");
    assert!(diagnostic_message(&outcome, "globalparam.listed").contains("no global parameters"));
    let outcome = run(&mut app, &mut session, "", None, None).expect("bare GLOBALPARAM");
    assert!(diagnostic_message(&outcome, "globalparam.listed").contains("no global parameters"));
    assert_eq!(revision(&app), before);
}

#[test]
fn add_creates_the_table_as_one_revision_and_no_undo_step() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "ADD", Some("Width"), Some("2 + 3")).expect("ADD");
    let message = diagnostic_message(&outcome, "globalparam.added");
    assert!(message.contains("Width"), "{message}");
    assert!(message.contains("2 + 3"), "{message}");
    assert!(message.contains('5'), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 0, "the table write records no undo step");
    let expected = GlobalParameters::new(vec![GlobalParameter {
        name: "Width".into(),
        formula: "2 + 3".into(),
        value: 5.0,
    }])
    .unwrap();
    assert_eq!(stored(&app), Some(expected));
    let snapshot = snapshot(&app);
    assert!(snapshot.has_global_parameters());
    let rows = snapshot
        .tables
        .get(TableKind::GlobalParameters)
        .expect("table rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0],
        serde_json::json!({ "name": "Width", "formula": "2 + 3", "value": 5.0 })
    );
    assert!(outcome.objects.is_empty());
}

#[test]
fn formulas_support_operations_parentheses_unary_and_chained_references() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("A"), Some("1 + 2 * 3")).expect("A");
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("B"),
        Some("(1 + 2) * 3"),
    )
    .expect("B");
    run(&mut app, &mut session, "ADD", Some("C"), Some("-A + +B")).expect("C");
    run(&mut app, &mut session, "ADD", Some("D"), Some("B / A")).expect("D");
    run(&mut app, &mut session, "ADD", Some("F"), Some("42.")).expect("F");
    run(&mut app, &mut session, "ADD", Some("G"), Some(".5 + .25")).expect("G");
    assert_eq!(value_of(&app, "A"), 7.0);
    assert_eq!(value_of(&app, "B"), 9.0);
    assert_eq!(value_of(&app, "C"), 2.0);
    assert!((value_of(&app, "D") - 9.0 / 7.0).abs() < 1e-15);
    assert_eq!(value_of(&app, "F"), 42.0);
    assert_eq!(value_of(&app, "G"), 0.75);

    // A chained reference evaluates through the dependency and the rows are
    // sorted by name.
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Width"), Some("2 + 3")).expect("Width");
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Height"),
        Some("Width * 2"),
    )
    .expect("Height");
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Area"),
        Some("Width * Height"),
    )
    .expect("Area");
    assert_eq!(value_of(&app, "Width"), 5.0);
    assert_eq!(value_of(&app, "Height"), 10.0);
    assert_eq!(value_of(&app, "Area"), 50.0);
    let table = stored(&app).expect("table");
    assert_eq!(table.names(), vec!["Area", "Height", "Width"]);
    let outcome = run(&mut app, &mut session, "LIST", None, None).expect("LIST");
    let message = diagnostic_message(&outcome, "globalparam.listed");
    assert!(message.contains("3 parameter(s)"), "{message}");
    assert!(
        message.contains("Area = 50, Height = 10, Width = 5"),
        "rows are listed sorted by name as name = value: {message}"
    );
}

#[test]
fn adding_an_existing_name_is_refused_with_zero_writes() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Width"), Some("2 + 3")).expect("first");
    let before = revision(&app);
    let before_table = stored(&app);
    let undo = undo_depth(&app);
    let error =
        run(&mut app, &mut session, "ADD", Some("Width"), Some("4")).expect_err("duplicate ADD");
    assert!(
        format!("{error:?}").contains("globalparam.exists"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), before_table);
    assert_eq!(undo_depth(&app), undo);
}

#[test]
fn set_replaces_the_formula_and_recomputes_dependents() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Width"), Some("2 + 3")).expect("Width");
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Height"),
        Some("Width * 2"),
    )
    .expect("Height");
    let before = revision(&app);
    // A different formula with the same value is still an update.
    let outcome =
        run(&mut app, &mut session, "SET", Some("Width"), Some("4 + 1")).expect("SET same value");
    let message = diagnostic_message(&outcome, "globalparam.updated");
    assert!(message.contains("Width"), "{message}");
    assert!(message.contains("4 + 1"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(stored(&app).unwrap().get("Width").unwrap().formula, "4 + 1");
    assert_eq!(value_of(&app, "Height"), 10.0);

    let before = revision(&app);
    let outcome =
        run(&mut app, &mut session, "SET", Some("Width"), Some("4")).expect("SET new value");
    let message = diagnostic_message(&outcome, "globalparam.updated");
    assert!(message.contains("Width"), "{message}");
    assert!(message.contains("value 4"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(value_of(&app, "Width"), 4.0);
    assert_eq!(value_of(&app, "Height"), 8.0, "dependents are recomputed");
    assert_eq!(undo_depth(&app), 0, "SET records no undo step");
}

#[test]
fn set_with_identical_formula_and_value_is_a_noop() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Width"), Some("2 + 3")).expect("ADD");
    let before = revision(&app);
    let before_table = stored(&app);
    let outcome =
        run(&mut app, &mut session, "SET", Some("Width"), Some("2 + 3")).expect("same SET");
    let message = diagnostic_message(&outcome, "globalparam.updated");
    assert!(message.contains("nothing was written"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), before_table);
}

#[test]
fn set_and_delete_of_a_missing_name_are_refused_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let error = run(&mut app, &mut session, "SET", Some("Missing"), Some("1"))
        .expect_err("SET absent table");
    assert!(
        format!("{error:?}").contains("globalparam.not_found"),
        "{error:?}"
    );
    let error = run(&mut app, &mut session, "DELETE", Some("Missing"), None)
        .expect_err("DELETE absent table");
    assert!(
        format!("{error:?}").contains("globalparam.not_found"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), None);

    run(&mut app, &mut session, "ADD", Some("Alpha"), Some("2 + 3")).expect("Alpha");
    let before = revision(&app);
    let before_table = stored(&app);
    let error =
        run(&mut app, &mut session, "DELETE", Some("Missing"), None).expect_err("DELETE missing");
    assert!(
        format!("{error:?}").contains("globalparam.not_found"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), before_table);
}

#[test]
fn delete_removes_parameters_and_drops_the_empty_table() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Alpha"), Some("2 + 3")).expect("Alpha");
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Beta"),
        Some("Alpha * 2"),
    )
    .expect("Beta");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "DELETE", Some("Beta"), None).expect("DELETE Beta");
    let message = diagnostic_message(&outcome, "globalparam.deleted");
    assert!(message.contains("Beta"), "{message}");
    assert!(message.contains("1 parameter(s)"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(stored(&app).unwrap().names(), vec!["Alpha".to_string()]);

    let before = revision(&app);
    run(&mut app, &mut session, "DELETE", Some("Alpha"), None).expect("DELETE Alpha");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(stored(&app), None);
    assert!(snapshot(&app)
        .tables
        .get(TableKind::GlobalParameters)
        .is_none());
    let error =
        run(&mut app, &mut session, "DELETE", Some("Alpha"), None).expect_err("already deleted");
    assert!(
        format!("{error:?}").contains("globalparam.not_found"),
        "{error:?}"
    );
}

#[test]
fn deleting_a_referenced_parameter_is_refused_with_zero_writes() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Width"), Some("2 + 3")).expect("Width");
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Height"),
        Some("Width * 2"),
    )
    .expect("Height");
    let before = revision(&app);
    let before_table = stored(&app);
    let error = run(&mut app, &mut session, "DELETE", Some("Width"), None)
        .expect_err("referenced parameter delete");
    assert!(
        format!("{error:?}").contains("globalparam.unknown_ref"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), before_table);
    // Deleting the dependent first makes the referenced delete succeed.
    run(&mut app, &mut session, "DELETE", Some("Height"), None).expect("DELETE Height");
    run(&mut app, &mut session, "DELETE", Some("Width"), None).expect("DELETE Width");
    assert_eq!(stored(&app), None);
}

#[test]
fn bad_names_formulas_and_values_are_refused_with_zero_writes() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Seed"), Some("2 + 3")).expect("seed");
    let before = revision(&app);
    let before_table = stored(&app);
    let undo = undo_depth(&app);

    let over_long_name = "a".repeat(65);
    for name in [
        "",
        "   ",
        "1Width",
        "Wid-th",
        "Wid th",
        "Wid\nth",
        over_long_name.as_str(),
    ] {
        let error =
            run(&mut app, &mut session, "ADD", Some(name), Some("1")).expect_err("bad name");
        assert!(
            format!("{error:?}").contains("globalparam.name"),
            "{name:?}: {error:?}"
        );
    }

    let over_long_formula = "1 + ".repeat(70);
    for formula in [
        "",
        "   ",
        "1\n+ 1",
        "1 +",
        "1e3",
        "max(1, 2)",
        "2mm",
        "\"x\"",
        over_long_formula.as_str(),
    ] {
        let error = run(&mut app, &mut session, "ADD", Some("Bad"), Some(formula))
            .expect_err("bad formula");
        assert!(
            format!("{error:?}").contains("globalparam.formula"),
            "{formula:?}: {error:?}"
        );
    }

    let divide =
        run(&mut app, &mut session, "ADD", Some("Div"), Some("1 / 0")).expect_err("divide by zero");
    assert!(
        format!("{divide:?}").contains("globalparam.divide"),
        "{divide:?}"
    );

    let unknown = run(
        &mut app,
        &mut session,
        "ADD",
        Some("Ref"),
        Some("Missing + 1"),
    )
    .expect_err("unknown reference");
    assert!(
        format!("{unknown:?}").contains("globalparam.unknown_ref"),
        "{unknown:?}"
    );
    // References are case-sensitive.
    let case = run(
        &mut app,
        &mut session,
        "ADD",
        Some("Case"),
        Some("seed + 1"),
    )
    .expect_err("case-sensitive reference");
    assert!(
        format!("{case:?}").contains("globalparam.unknown_ref"),
        "{case:?}"
    );

    let self_reference = run(&mut app, &mut session, "ADD", Some("Cyc"), Some("Cyc + 1"))
        .expect_err("self reference");
    assert!(
        format!("{self_reference:?}").contains("globalparam.cycle"),
        "{self_reference:?}"
    );

    let over_limit = run(
        &mut app,
        &mut session,
        "ADD",
        Some("Big"),
        Some("999999999999 + 2"),
    )
    .expect_err("over limit");
    assert!(
        format!("{over_limit:?}").contains("globalparam.value"),
        "{over_limit:?}"
    );
    let huge_formula = "9".repeat(250);
    let huge = run(
        &mut app,
        &mut session,
        "ADD",
        Some("Huge"),
        Some(&huge_formula),
    )
    .expect_err("over-limit magnitude");
    assert!(
        format!("{huge:?}").contains("globalparam.value"),
        "{huge:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), before_table);
    assert_eq!(undo_depth(&app), undo);

    // A SET that would create a cycle or break the table is refused too.
    run(&mut app, &mut session, "ADD", Some("A"), Some("1")).expect("A");
    run(&mut app, &mut session, "ADD", Some("B"), Some("A + 1")).expect("B");
    let before_cycle = revision(&app);
    let before_cycle_table = stored(&app);
    let cycle =
        run(&mut app, &mut session, "SET", Some("A"), Some("B + 1")).expect_err("mutual cycle");
    assert!(
        format!("{cycle:?}").contains("globalparam.cycle"),
        "{cycle:?}"
    );
    assert_eq!(revision(&app), before_cycle);
    assert_eq!(stored(&app), before_cycle_table);
}

#[test]
fn payload_shape_and_action_errors_are_refused_with_zero_writes() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "ADD", Some("Seed"), Some("2 + 3")).expect("seed");
    let before = revision(&app);
    let before_table = stored(&app);

    for action in ["RENAME", "ADDX", "SETX"] {
        let error =
            run(&mut app, &mut session, action, Some("Seed"), Some("4")).expect_err("bad action");
        assert!(
            format!("{error:?}").contains("globalparam.action"),
            "{action:?}: {error:?}"
        );
    }
    // ADD/SET need both a name and a formula.
    for action in ["ADD", "SET"] {
        let error =
            run(&mut app, &mut session, action, Some("Seed"), None).expect_err("no formula");
        assert!(
            format!("{error:?}").contains("globalparam.payload"),
            "{action}: {error:?}"
        );
        let error = run(&mut app, &mut session, action, None, Some("1")).expect_err("no name");
        assert!(
            format!("{error:?}").contains("globalparam.payload"),
            "{action}: {error:?}"
        );
    }
    // DELETE takes only a name.
    let error =
        run(&mut app, &mut session, "DELETE", Some("Seed"), Some("1")).expect_err("extra formula");
    assert!(
        format!("{error:?}").contains("globalparam.payload"),
        "{error:?}"
    );
    let error = run(&mut app, &mut session, "DELETE", None, None).expect_err("no name");
    assert!(
        format!("{error:?}").contains("globalparam.payload"),
        "{error:?}"
    );
    // LIST takes nothing.
    for (name, formula) in [(Some("Seed"), None), (None, Some("1"))] {
        let error = run(&mut app, &mut session, "LIST", name, formula).expect_err("extra argument");
        assert!(
            format!("{error:?}").contains("globalparam.payload"),
            "{error:?}"
        );
    }
    // Wrong payload variant.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::GlobalParam,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("wrong payload");
    assert!(
        format!("{error:?}").contains("globalparam.payload"),
        "{error:?}"
    );

    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), before_table);
}

#[test]
fn the_global_parameter_table_round_trips_through_save_and_reopen() {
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
                id: CommandId::GlobalParam,
                document,
                viewport: host.viewport_id,
                payload: payload("ADD", Some("Width"), Some("2 + 3")),
            },
        )
        .expect("GLOBALPARAM ADD Width");
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::GlobalParam,
                document,
                viewport: host.viewport_id,
                payload: payload("ADD", Some("Height"), Some("Width * 2")),
            },
        )
        .expect("GLOBALPARAM ADD Height");

    let snapshot = host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::GlobalParameters)
        .expect("global parameter rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        serde_json::json!({ "name": "Height", "formula": "Width * 2", "value": 10.0 })
    );
    assert_eq!(
        rows[1],
        serde_json::json!({ "name": "Width", "formula": "2 + 3", "value": 5.0 })
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("globalparams.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .global_parameters()
        .expect("reloaded table");
    assert_eq!(
        loaded.names(),
        vec!["Height".to_string(), "Width".to_string()]
    );
    assert_eq!(loaded.get("Height").unwrap().value, 10.0);
    assert_eq!(loaded.get("Height").unwrap().formula, "Width * 2");
    assert_eq!(loaded.get("Width").unwrap().value, 5.0);
    assert_eq!(loaded.listed_rows(), vec!["Height = 10", "Width = 5"]);

    // A stored value that no longer matches its formula is refused on load.
    let mut tampered = snapshot.clone();
    let mut rows = tampered
        .tables
        .get(TableKind::GlobalParameters)
        .unwrap()
        .to_vec();
    rows[0]["value"] = serde_json::json!(10.5);
    tampered.tables.set(TableKind::GlobalParameters, rows);
    let error = DrawingDatabase::from_snapshot(&tampered).expect_err("value mismatch");
    let text = format!("{error:?}");
    assert!(text.contains("tables/global-parameters.json"), "{text}");
    assert!(text.contains("globalparams.invalid"), "{text}");
}
