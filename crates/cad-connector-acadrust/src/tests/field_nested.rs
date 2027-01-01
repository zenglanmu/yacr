//! Nested child-field contract tests (`.ymodel` minor 125).
//!
//! An `AcExpr` field stores its operand fields as its own children; the
//! connector models them recursively into `FieldSpan::children` in the FIELD
//! object's `%<\_FldIdx N>%` order and refuses over-deep/over-count/malformed
//! trees by name. Evaluation resolves `%<\_FldIdx N>%` against those modeled
//! children recursively, bounded to 8 levels, and reports a missing operand or
//! a too-deep chain as `NotEvaluated` instead of a number.

use super::*;
use crate::field_eval::{
    evaluate_field_code_with_context, AcExprContext, FieldEvalOutcome, FieldEvalSource,
};
use cad_db::DocumentMetadata;
use cad_domain::FieldChild;

fn dxf_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("the synthetic field DXF writes")
}

fn import(bytes: Vec<u8>) -> ImportedDrawing {
    AcadrustImporter::default()
        .import(&request(bytes), &|| false)
        .expect("the synthetic field drawing imports")
}

fn has_code(diagnostics: &[Diagnostic], code: &str) -> bool {
    diagnostics.iter().any(|diagnostic| diagnostic.code == code)
}

fn text_of(drawing: &ImportedDrawing) -> Option<String> {
    drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
}

fn field_row_of(drawing: &ImportedDrawing) -> Option<cad_domain::FieldRow> {
    drawing.database.entities().find_map(|entity| {
        if matches!(entity.geometry, SemanticGeometry::Text { .. }) {
            drawing.database.field_row(entity.id).cloned()
        } else {
            None
        }
    })
}

/// One TEXT host whose single `_text` child is the given field (an `AcExpr`
/// with inline operands is stored by acadrust as the formula with `\_FldIdx`
/// markers and its operands as the formula field's own children).
fn host_with_field(formula: &str, display: &str) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let mut text = acadrust::entities::Text::new();
    text.height = 2.5;
    let host = doc.add_entity(EntityType::Text(text)).expect("add TEXT");
    doc.set_text_field(
        host,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new(formula, display)],
    )
    .expect("attach the AcExpr field to the TEXT");
    doc
}

/// Inline-nested AcExpr formula: `levels` `AcExpr` wrappers around `\AcVar
/// Title`, each stored by acadrust as one more nested child field level.
fn nested_formula(levels: usize) -> String {
    let mut code = "\\AcVar Title".to_string();
    for _ in 0..levels {
        code = format!("\\AcExpr (0+%<{code}>%)");
    }
    code
}

/// A 1 x 1 TABLE whose cell carries a `_text` container with a nested `AcExpr`
/// formula field (its operands stored as the formula's own children).
fn table_with_nested_cell_field(pattern: &str, display: &str) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 1);
    table.set_column_width(0, 4.0);
    table.set_row_height(0, 3.0);
    table.set_cell_text(0, 0, "");
    let table_handle = doc
        .add_entity(EntityType::Table(Box::new(table)))
        .expect("add TABLE");
    doc.set_table_cell_field(
        table_handle,
        0,
        0,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new(pattern, display)],
    )
    .expect("attach a nested AcExpr field to the TABLE cell");
    doc
}

fn child(evaluator: &str, code: &str, display: &str) -> FieldChild {
    FieldChild {
        evaluator: evaluator.into(),
        code: code.into(),
        format: String::new(),
        evaluation_option: 63,
        display: display.into(),
        children: Vec::new(),
        object_refs: Vec::new(),
    }
}

fn expr_child(code: &str, children: Vec<FieldChild>) -> FieldChild {
    FieldChild {
        evaluator: "AcExpr".into(),
        code: code.into(),
        format: String::new(),
        evaluation_option: 63,
        display: String::new(),
        children,
        object_refs: Vec::new(),
    }
}

fn metadata() -> DocumentMetadata {
    let mut metadata = DocumentMetadata::default();
    metadata.title = Some("21".into());
    metadata.author = Some("3".into());
    metadata
}

fn eval_with_nested(code: &str, nested: &[FieldChild]) -> FieldEvalOutcome {
    let context = AcExprContext {
        children: &[],
        self_index: None,
        in_table: false,
        cell: None,
        nested,
        object_refs: &[],
        tables: None,
    };
    evaluate_field_code_with_context(
        code,
        &metadata(),
        0.0,
        &FieldEvalSource::default(),
        &context,
    )
}

#[test]
fn a_nested_acexpr_text_field_models_its_child_fields_on_import() {
    let doc = host_with_field("\\AcExpr (%<\\AcVar Title>%+%<\\AcVar Author>%)", "5");
    let drawing = import(dxf_bytes(&doc));

    assert_eq!(text_of(&drawing).as_deref(), Some("5"));
    let row = field_row_of(&drawing).expect("the nested AcExpr host is modeled");
    assert_eq!(row.template, "%<\\_FldIdx 0>%");
    assert_eq!(row.fields.len(), 1);
    let expr = &row.fields[0];
    assert_eq!(expr.evaluator, "AcExpr");
    assert_eq!(expr.code, "\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 1>%)");
    assert_eq!(expr.display, "5");
    assert_eq!(expr.children.len(), 2);
    assert_eq!(expr.children[0].evaluator, "AcVar");
    assert_eq!(expr.children[0].code, "\\AcVar Title");
    assert_eq!(expr.children[1].evaluator, "AcVar");
    assert_eq!(expr.children[1].code, "\\AcVar Author");
    // The modeled operand order is the FIELD child-list order: Title is the
    // first operand and Author the second, not by handle.
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_modeled"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_static"),
        "{diagnostics:?}"
    );
    assert!(row.validate_against_text("5"));
}

#[test]
fn a_nested_tree_deeper_than_sixteen_levels_is_refused_by_name() {
    let doc = host_with_field(&nested_formula(17), "5");
    let drawing = import(dxf_bytes(&doc));

    assert_eq!(text_of(&drawing).as_deref(), Some("5"));
    assert!(field_row_of(&drawing).is_none(), "no row is invented");
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic
            .message
            .contains("nested child fields are deeper than the 16-level cap")),
        "{diagnostics:?}"
    );
    assert!(
        has_code(diagnostics, "import.field_static"),
        "{diagnostics:?}"
    );
}

#[test]
fn a_nested_acexpr_table_cell_models_its_child_fields_on_import() {
    let doc = table_with_nested_cell_field("\\AcExpr (%<\\AcVar Title>%*%<\\AcVar Author>%)", "5");
    let drawing = import(dxf_bytes(&doc));

    let table_id = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table)
                if table.cell(0, 0).map(|cell| cell.text.as_str()) == Some("5") =>
            {
                Some(entity.id)
            }
            _ => None,
        })
        .expect("the TABLE with the nested field cell is imported");
    let row = drawing
        .database
        .field_row_at(
            table_id,
            cad_domain::FieldHostKind::TableCell { row: 0, column: 0 },
        )
        .expect("the TABLE cell field row is modeled")
        .clone();
    assert_eq!(row.fields.len(), 1);
    let expr = &row.fields[0];
    assert_eq!(expr.evaluator, "AcExpr");
    assert_eq!(expr.code, "\\AcExpr (%<\\_FldIdx 0>%*%<\\_FldIdx 1>%)");
    assert_eq!(expr.display, "5");
    assert_eq!(expr.children.len(), 2);
    assert_eq!(expr.children[0].code, "\\AcVar Title");
    assert_eq!(expr.children[1].code, "\\AcVar Author");
    assert!(row.validate_against_text("5"));
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_modeled"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
}

#[test]
fn a_nested_tree_over_the_field_entry_cap_is_refused_by_name() {
    let mut formula = String::from("\\AcExpr (0");
    for _ in 0..65 {
        formula.push_str("+%<\\AcVar Title>%");
    }
    formula.push(')');
    let doc = host_with_field(&formula, "5");
    let drawing = import(dxf_bytes(&doc));

    assert_eq!(text_of(&drawing).as_deref(), Some("5"));
    assert!(field_row_of(&drawing).is_none(), "no row is invented");
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic
            .message
            .contains("nested child fields exceed the 64 field-entry cap")),
        "{diagnostics:?}"
    );
}

#[test]
fn nested_child_fields_resolve_in_place_of_the_flat_row_slots() {
    // 21 + (3 * 2) = 27; the second operand is itself an AcExpr with a nested
    // child of its own.
    let nested = vec![
        child("AcVar", "\\AcVar Title", "0"),
        expr_child(
            "\\AcExpr (%<\\_FldIdx 0>%*2)",
            vec![child("AcVar", "\\AcVar Author", "0")],
        ),
    ];
    let outcome = eval_with_nested("\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 1>%)", &nested);
    assert_eq!(outcome, FieldEvalOutcome::Evaluated("27.000000".into()));

    // A nested child's own nested children are evaluated before it:
    // (Title 21 + Author 3) * 10 + 1 = 241.
    let deep = vec![expr_child(
        "\\AcExpr (%<\\_FldIdx 0>%*10)",
        vec![expr_child(
            "\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 1>%)",
            vec![
                child("AcVar", "\\AcVar Title", "0"),
                child("AcVar", "\\AcVar Author", "0"),
            ],
        )],
    )];
    assert_eq!(
        eval_with_nested("\\AcExpr (%<\\_FldIdx 0>%+1)", &deep),
        FieldEvalOutcome::Evaluated("241.000000".into())
    );
}

#[test]
fn a_missing_modeled_nested_child_is_unresolved_not_zero() {
    let nested = vec![child("AcVar", "\\AcVar Title", "21")];
    match eval_with_nested("\\AcExpr (%<\\_FldIdx 3>%+1)", &nested) {
        FieldEvalOutcome::NotEvaluated(reason) => {
            assert!(
                reason.contains("not present in this AcExpr field's modeled child fields"),
                "{reason}"
            );
        }
        other => panic!("expected NotEvaluated, got {other:?}"),
    }
}

#[test]
fn modeled_nested_children_take_precedence_over_the_flat_slots() {
    let nested = vec![child("AcVar", "\\AcVar Title", "0")];
    let flat = vec![Some("100".to_string())];
    let context = AcExprContext {
        children: &flat,
        self_index: None,
        in_table: false,
        cell: None,
        nested: &nested,
        object_refs: &[],
        tables: None,
    };
    let outcome = evaluate_field_code_with_context(
        "\\AcExpr (%<\\_FldIdx 0>%+1)",
        &metadata(),
        0.0,
        &FieldEvalSource::default(),
        &context,
    );
    assert_eq!(outcome, FieldEvalOutcome::Evaluated("22.000000".into()));
}

#[test]
fn nested_evaluation_is_bounded_to_eight_levels_by_name() {
    // Nine AcExpr wrappers below the outer formula: the ninth child level is
    // refused instead of recursing.
    let mut nested_child = child("AcVar", "\\AcVar Title", "21");
    for _ in 0..9 {
        nested_child = expr_child("\\AcExpr (%<\\_FldIdx 0>%)", vec![nested_child]);
    }
    let nested = vec![nested_child];
    match eval_with_nested("\\AcExpr (%<\\_FldIdx 0>%)", &nested) {
        FieldEvalOutcome::NotEvaluated(reason) => {
            assert!(reason.contains("8-level evaluation bound"), "{reason}");
        }
        other => panic!("expected NotEvaluated, got {other:?}"),
    }
}

#[test]
fn a_nested_unevaluable_operand_leaves_the_formula_unresolved() {
    // `AcDiesel` is evaluated now, but `getvar x` has no value source in this
    // metadata context (Round 60): the operand is NotEvaluated, so the formula
    // that reads it stays unresolved instead of reading a guessed value.
    let nested = vec![child("AcDiesel", "\\AcDiesel $(getvar, \"x\")", "7")];
    match eval_with_nested("\\AcExpr (%<\\_FldIdx 0>%+1)", &nested) {
        FieldEvalOutcome::NotEvaluated(reason) => {
            assert!(reason.contains("could not be evaluated"), "{reason}");
        }
        other => panic!("expected NotEvaluated, got {other:?}"),
    }
}
