//! Document-level global parameters (`tables/global-parameters.json`, minor
//! 109).
//!
//! One whole-slot write is one revision with only `TableKind::GlobalParameters`
//! dirty; an identical write is refused as `globalparams.no_change`; the
//! snapshot writes the table only when a table exists; the strict row-array
//! codec refuses malformed, extra, unsorted, duplicate, empty or
//! inconsistent rows; and the formula evaluator reports typed errors.

use std::collections::BTreeMap;

use cad_domain::{DatabaseId, DocumentIdentity, Revision, TransactionId, UnitContext};

use super::*;

fn empty_db() -> DrawingDatabase {
    DrawingDatabaseBuilder::new(DatabaseId(1))
        .finish()
        .expect("an empty database")
}

fn parameter(name: &str, formula: &str, value: f64) -> GlobalParameter {
    GlobalParameter {
        name: name.to_string(),
        formula: formula.to_string(),
        value,
    }
}

fn table(parameters: Vec<GlobalParameter>) -> GlobalParameters {
    GlobalParameters::new(parameters).expect("valid table")
}

fn snapshot(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

fn evaluate(formulas: &[(&str, &str)]) -> Result<BTreeMap<String, f64>, GlobalParameterEvalError> {
    let map: BTreeMap<String, String> = formulas
        .iter()
        .map(|(name, formula)| (name.to_string(), formula.to_string()))
        .collect();
    evaluate_global_parameters(&map)
}

#[test]
fn an_empty_document_has_no_global_parameter_table() {
    let db = empty_db();
    assert_eq!(db.global_parameters(), None);
    let snapshot = snapshot(&db);
    assert!(!snapshot.has_global_parameters());
    assert!(snapshot.tables.get(TableKind::GlobalParameters).is_none());
}

#[test]
fn a_global_parameter_write_is_one_revision_and_one_table_dirty_mark() {
    let mut db = empty_db();
    let before = db.revision();
    let next = table(vec![parameter("Width", "2 + 3", 5.0)]);
    let changes = db
        .apply_global_parameters(next.clone(), TransactionId(1), "GLOBALPARAM ADD")
        .expect("apply");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(changes.before, before);
    assert_eq!(changes.after, db.revision());
    assert!(changes.changes.is_empty(), "no geometry row moved");
    assert!(changes.scope.tables.contains(&TableKind::GlobalParameters));
    assert!(!changes.scope.header);
    assert_eq!(db.global_parameters(), Some(next));
}

#[test]
fn a_global_parameter_table_round_trips_through_the_snapshot() {
    let mut db = empty_db();
    let next = table(vec![
        parameter("Width", "2 + 3", 5.0),
        parameter("Height", "Width * 2", 10.0),
    ]);
    db.apply_global_parameters(next.clone(), TransactionId(1), "GLOBALPARAM ADD")
        .unwrap();
    let snapshot = snapshot(&db);
    assert!(snapshot.has_global_parameters());
    let rows = snapshot
        .tables
        .get(TableKind::GlobalParameters)
        .expect("table entry");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        serde_json::json!({ "name": "Height", "formula": "Width * 2", "value": 10.0 })
    );
    assert_eq!(
        rows[1],
        serde_json::json!({ "name": "Width", "formula": "2 + 3", "value": 5.0 })
    );
    let loaded = DrawingDatabase::from_snapshot(&snapshot).unwrap();
    assert_eq!(loaded.global_parameters(), Some(next));
}

#[test]
fn a_global_parameter_table_is_sorted_by_name() {
    let table = table(vec![
        parameter("Zeta", "1", 1.0),
        parameter("Alpha", "2", 2.0),
    ]);
    let names: Vec<&str> = table
        .parameters
        .iter()
        .map(|parameter| parameter.name.as_str())
        .collect();
    assert_eq!(names, ["Alpha", "Zeta"]);
    assert_eq!(table.listed_rows(), vec!["Alpha = 2", "Zeta = 1"]);
}

#[test]
fn an_identical_write_is_refused_and_writes_nothing() {
    let mut db = empty_db();
    let next = table(vec![parameter("Width", "2 + 3", 5.0)]);
    db.apply_global_parameters(next.clone(), TransactionId(1), "GLOBALPARAM ADD")
        .unwrap();
    let revision = db.revision();
    let error = db
        .apply_global_parameters(next, TransactionId(2), "same")
        .expect_err("the table is already this table");
    assert!(
        format!("{error:?}").contains("globalparams.no_change"),
        "{error:?}"
    );
    assert_eq!(db.revision(), revision);
}

#[test]
fn a_patch_replays_the_whole_slot_with_its_sides_swapped() {
    let mut db = empty_db();
    let next = table(vec![parameter("Width", "2 + 3", 5.0)]);
    let patch = GlobalParametersPatch {
        before: None,
        after: Some(next.clone()),
    };
    db.apply_global_parameters_patches(
        std::slice::from_ref(&patch),
        TransactionId(1),
        "GLOBALPARAM ADD",
    )
    .expect("forward");
    assert_eq!(db.global_parameters(), Some(next.clone()));
    let after_forward = db.revision();
    db.apply_global_parameters_patches(
        std::slice::from_ref(&patch.inverse()),
        TransactionId(2),
        "undo",
    )
    .expect("inverse");
    assert_eq!(db.global_parameters(), None);
    assert_eq!(db.revision(), Revision(after_forward.0 + 1));
    db.apply_global_parameters_patches(std::slice::from_ref(&patch), TransactionId(3), "redo")
        .expect("redo");
    assert_eq!(db.global_parameters(), Some(next.clone()));
    let revision = db.revision();
    let stale = db
        .apply_global_parameters_patches(
            std::slice::from_ref(&patch),
            TransactionId(4),
            "already applied",
        )
        .expect_err("stale before slot");
    assert!(
        format!("{stale:?}").contains("globalparams.stale_patch"),
        "{stale:?}"
    );
    assert_eq!(db.revision(), revision);
    assert_eq!(db.global_parameters(), Some(next));
}

#[test]
fn a_patch_can_drop_the_last_parameter() {
    let mut db = empty_db();
    let first = table(vec![parameter("Width", "2 + 3", 5.0)]);
    db.apply_global_parameters(first.clone(), TransactionId(1), "seed")
        .unwrap();
    let patch = GlobalParametersPatch {
        before: Some(first),
        after: None,
    };
    let before = db.revision();
    db.apply_global_parameters_patches(
        std::slice::from_ref(&patch),
        TransactionId(2),
        "GLOBALPARAM DELETE",
    )
    .expect("delete the last parameter");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(db.global_parameters(), None);
    assert!(snapshot(&db)
        .tables
        .get(TableKind::GlobalParameters)
        .is_none());
}

#[test]
fn the_builder_installs_a_decoded_table() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let next = table(vec![parameter("Width", "2 + 3", 5.0)]);
    builder
        .set_global_parameters(Some(next.clone()))
        .expect("builder setter");
    let db = builder.finish().expect("finish");
    assert_eq!(db.global_parameters(), Some(next));
}

#[test]
fn formulas_support_precedence_parentheses_unary_and_references() {
    let values = evaluate(&[
        ("A", "1 + 2 * 3"),
        ("B", "(1 + 2) * 3"),
        ("C", "-A + +B"),
        ("D", "B / A"),
        ("E", "D - 0.5"),
        ("F", "42."),
        ("G", ".5 + .25"),
    ])
    .expect("all formulas evaluate");
    assert_eq!(values["A"], 7.0);
    assert_eq!(values["B"], 9.0);
    assert_eq!(values["C"], 2.0);
    assert_eq!(values["D"], 9.0 / 7.0);
    assert_eq!(values["E"], 9.0 / 7.0 - 0.5);
    assert_eq!(values["F"], 42.0);
    assert_eq!(values["G"], 0.75);

    // A chained reference evaluates through the dependency.
    let values = evaluate(&[
        ("Width", "2 + 3"),
        ("Height", "Width * 2"),
        ("Area", "Width * Height"),
    ])
    .expect("chained references evaluate");
    assert_eq!(values["Height"], 10.0);
    assert_eq!(values["Area"], 50.0);
}

#[test]
fn formula_evaluation_reports_typed_errors() {
    let formula = evaluate(&[("A", "1 +")]).expect_err("syntax");
    assert_eq!(formula.kind, GlobalParameterEvalErrorKind::Formula);

    let scientific = evaluate(&[("A", "1e3")]).expect_err("scientific notation is not accepted");
    assert_eq!(scientific.kind, GlobalParameterEvalErrorKind::Formula);

    let function = evaluate(&[("A", "max(2, 3)")]).expect_err("functions are not supported");
    assert_eq!(function.kind, GlobalParameterEvalErrorKind::Formula);

    let unit = evaluate(&[("A", "2mm")]).expect_err("units are not supported");
    assert_eq!(unit.kind, GlobalParameterEvalErrorKind::Formula);

    let string = evaluate(&[("A", "\"x\"")]).expect_err("strings are not supported");
    assert_eq!(string.kind, GlobalParameterEvalErrorKind::Formula);

    let unknown = evaluate(&[("A", "B + 1")]).expect_err("unknown reference");
    assert_eq!(unknown.kind, GlobalParameterEvalErrorKind::UnknownRef);
    assert!(unknown.message.contains('B'), "{}", unknown.message);

    let case = evaluate(&[("A", "2"), ("B", "a + 1")]).expect_err("references are case-sensitive");
    assert_eq!(case.kind, GlobalParameterEvalErrorKind::UnknownRef);

    let self_reference = evaluate(&[("A", "A + 1")]).expect_err("self reference");
    assert_eq!(self_reference.kind, GlobalParameterEvalErrorKind::Cycle);

    let mutual = evaluate(&[("A", "B + 1"), ("B", "A + 1")]).expect_err("mutual cycle");
    assert_eq!(mutual.kind, GlobalParameterEvalErrorKind::Cycle);

    let implicit = evaluate(&[("A", "B + 1"), ("B", "C + 1"), ("C", "A + 1")])
        .expect_err("three-parameter cycle");
    assert_eq!(implicit.kind, GlobalParameterEvalErrorKind::Cycle);

    let divide = evaluate(&[("A", "1 / 0")]).expect_err("divide by zero");
    assert_eq!(divide.kind, GlobalParameterEvalErrorKind::Divide);

    let divide_by_difference = evaluate(&[("A", "1 / (2 - 2)")]).expect_err("zero denominator");
    assert_eq!(
        divide_by_difference.kind,
        GlobalParameterEvalErrorKind::Divide
    );

    let over_limit = evaluate(&[("A", "999999999999 + 2")]).expect_err("over the limit");
    assert_eq!(over_limit.kind, GlobalParameterEvalErrorKind::Value);

    let negative_limit = evaluate(&[("A", "-999999999999 - 2")]).expect_err("negative limit");
    assert_eq!(negative_limit.kind, GlobalParameterEvalErrorKind::Value);

    let huge_formula = "9".repeat(400);
    let huge = evaluate(&[("A", huge_formula.as_str())]).expect_err("non-finite literal");
    assert_eq!(huge.kind, GlobalParameterEvalErrorKind::Value);

    let huge_product_formula = format!("{} * {}", "9".repeat(200), "9".repeat(200));
    let huge_product =
        evaluate(&[("A", huge_product_formula.as_str())]).expect_err("non-finite intermediate");
    assert_eq!(huge_product.kind, GlobalParameterEvalErrorKind::Value);
}

#[test]
fn stored_value_must_match_the_formula_within_tolerance() {
    let mut db = empty_db();
    let next = table(vec![
        parameter("Width", "2 + 3", 5.0),
        parameter("Height", "Width * 2", 10.0),
    ]);
    db.apply_global_parameters(next, TransactionId(1), "seed")
        .unwrap();
    let good = snapshot(&db);

    // Within the 1e-9 absolute tolerance near zero / relative tolerance above
    // it: accepted and preserved as stored.
    let mut within = good.clone();
    let mut rows = within
        .tables
        .get(TableKind::GlobalParameters)
        .unwrap()
        .to_vec();
    rows[1]["value"] = serde_json::json!(5.0 + 1e-10);
    within.tables.set(TableKind::GlobalParameters, rows.clone());
    let loaded = DrawingDatabase::from_snapshot(&within).expect("within tolerance");
    assert_eq!(
        loaded.global_parameters().unwrap().parameters[1].value,
        5.0 + 1e-10
    );

    // Outside the tolerance: refused as `globalparams.invalid`.
    let mut outside = good.clone();
    let mut rows = outside
        .tables
        .get(TableKind::GlobalParameters)
        .unwrap()
        .to_vec();
    rows[1]["value"] = serde_json::json!(5.0 + 1e-6);
    outside.tables.set(TableKind::GlobalParameters, rows);
    let error = DrawingDatabase::from_snapshot(&outside).expect_err("outside tolerance");
    let text = format!("{error:?}");
    assert!(text.contains("globalparams.invalid"), "{text}");
    assert!(text.contains("Width"), "{text}");

    // A dependent parameter whose stored value disagrees is refused too.
    let mut dependent = good.clone();
    let mut rows = dependent
        .tables
        .get(TableKind::GlobalParameters)
        .unwrap()
        .to_vec();
    rows[0]["value"] = serde_json::json!(10.0001);
    dependent.tables.set(TableKind::GlobalParameters, rows);
    let error = DrawingDatabase::from_snapshot(&dependent).expect_err("dependent mismatch");
    assert!(format!("{error:?}").contains("globalparams.invalid"));
}

#[test]
fn malformed_global_parameter_rows_are_refused() {
    let mut db = empty_db();
    let next = table(vec![
        parameter("Height", "Width * 2", 10.0),
        parameter("Width", "2 + 3", 5.0),
    ]);
    db.apply_global_parameters(next, TransactionId(1), "seed")
        .unwrap();
    let good = snapshot(&db);
    let row = good.tables.get(TableKind::GlobalParameters).unwrap()[1].clone();

    let mut empty_table = snapshot(&db);
    empty_table
        .tables
        .set(TableKind::GlobalParameters, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(format!("{error:?}").contains("tables/global-parameters.json"));

    let mut extra = snapshot(&db);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::GlobalParameters, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(format!("{error:?}").contains("tables/global-parameters.json"));

    let wide_name = "x".repeat(65);
    for (label, bad) in [
        (
            "missing name",
            serde_json::json!({ "formula": "1", "value": 1.0 }),
        ),
        (
            "missing formula",
            serde_json::json!({ "name": "Width", "value": 1.0 }),
        ),
        (
            "missing value",
            serde_json::json!({ "name": "Width", "formula": "1" }),
        ),
        (
            "non-string name",
            serde_json::json!({ "name": 1, "formula": "1", "value": 1.0 }),
        ),
        (
            "non-string formula",
            serde_json::json!({ "name": "Width", "formula": null, "value": 1.0 }),
        ),
        (
            "non-number value",
            serde_json::json!({ "name": "Width", "formula": "1", "value": "1" }),
        ),
        (
            "null value",
            serde_json::json!({ "name": "Width", "formula": "1", "value": null }),
        ),
        (
            "blank name",
            serde_json::json!({ "name": "", "formula": "1", "value": 1.0 }),
        ),
        (
            "name with space",
            serde_json::json!({ "name": "Wid th", "formula": "1", "value": 1.0 }),
        ),
        (
            "name starting with a digit",
            serde_json::json!({ "name": "1Width", "formula": "1", "value": 1.0 }),
        ),
        (
            "name with a hyphen",
            serde_json::json!({ "name": "Wid-th", "formula": "1", "value": 1.0 }),
        ),
        (
            "over-long name",
            serde_json::json!({ "name": wide_name, "formula": "1", "value": 1.0 }),
        ),
        (
            "blank formula",
            serde_json::json!({ "name": "Width", "formula": "   ", "value": 1.0 }),
        ),
        (
            "control character in formula",
            serde_json::json!({ "name": "Width", "formula": "1\u{0007}+1", "value": 1.0 }),
        ),
        (
            "over-long formula",
            serde_json::json!({ "name": "Width", "formula": "1 + ".repeat(70), "value": 1.0 }),
        ),
        (
            "syntax error formula",
            serde_json::json!({ "name": "Width", "formula": "1 +", "value": 1.0 }),
        ),
        (
            "unknown reference",
            serde_json::json!({ "name": "Width", "formula": "Missing + 1", "value": 1.0 }),
        ),
        (
            "self reference cycle",
            serde_json::json!({ "name": "Width", "formula": "Width + 1", "value": 1.0 }),
        ),
        (
            "divide by zero",
            serde_json::json!({ "name": "Width", "formula": "1 / 0", "value": 1.0 }),
        ),
        (
            "over-limit value",
            serde_json::json!({ "name": "Width", "formula": "999999999999 + 2", "value": 1.0 }),
        ),
        (
            "row is not an object",
            serde_json::json!(["Width", "2 + 3", 5.0]),
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot
            .tables
            .set(TableKind::GlobalParameters, vec![bad]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        let text = format!("{error:?}");
        assert!(
            text.contains("tables/global-parameters.json"),
            "{label}: {text}"
        );
        assert!(text.contains("globalparams.invalid"), "{label}: {text}");
    }

    for (label, rows) in [
        ("duplicate names", vec![row.clone(), row.clone()]),
        (
            "unsorted names",
            vec![
                serde_json::json!({ "name": "Zeta", "formula": "1", "value": 1.0 }),
                serde_json::json!({ "name": "Alpha", "formula": "2", "value": 2.0 }),
            ],
        ),
    ] {
        let mut bad_snapshot = snapshot(&db);
        bad_snapshot.tables.set(TableKind::GlobalParameters, rows);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err(&format!("{label} is refused"));
        assert!(format!("{error:?}").contains("tables/global-parameters.json"));
    }

    // A table with more than 128 rows is refused.
    let many: Vec<serde_json::Value> = (0..=128)
        .map(|index| {
            serde_json::json!({
                "name": format!("P{index:03}"),
                "formula": "1",
                "value": 1.0,
            })
        })
        .collect();
    let mut too_many = snapshot(&db);
    too_many
        .tables
        .set(TableKind::GlobalParameters, many.clone());
    let error = DrawingDatabase::from_snapshot(&too_many).expect_err("too many rows");
    assert!(format!("{error:?}").contains("tables/global-parameters.json"));
    // Exactly 128 rows are accepted.
    let mut limit = snapshot(&db);
    limit
        .tables
        .set(TableKind::GlobalParameters, many[..128].to_vec());
    DrawingDatabase::from_snapshot(&limit).expect("128 rows are within the cap");
}

#[test]
fn listed_rows_format_values_without_a_trailing_zero() {
    let table = table(vec![
        parameter("Height", "Width * 1.5", 7.5),
        parameter("Width", "2 + 3", 5.0),
        parameter("Zero", "0 * -1", -0.0),
    ]);
    assert_eq!(
        table.listed_rows(),
        vec!["Height = 7.5", "Width = 5", "Zero = 0"]
    );
    assert_eq!(format_global_parameter_value(5.0), "5");
    assert_eq!(format_global_parameter_value(0.0), "0");
    assert_eq!(format_global_parameter_value(-0.0), "0");
    assert_eq!(format_global_parameter_value(7.5), "7.5");
}
