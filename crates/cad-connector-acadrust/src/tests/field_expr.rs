//! AcExpr connector contract tests: arithmetic, operators, functions, child
//! fields, table cell references and format pictures.

use crate::field_eval::{
    evaluate_field_code_with_context, AcExprCell, AcExprContext, FieldEvalOutcome, FieldEvalSource,
};
use cad_db::DocumentMetadata;
use std::collections::BTreeMap;

fn metadata() -> DocumentMetadata {
    DocumentMetadata::default()
}

fn eval(code: &str) -> FieldEvalOutcome {
    evaluate_field_code_with_context(
        code,
        &metadata(),
        0.0,
        &FieldEvalSource::default(),
        &AcExprContext::empty(),
    )
}

fn eval_with(code: &str, context: &AcExprContext<'_>) -> FieldEvalOutcome {
    evaluate_field_code_with_context(code, &metadata(), 0.0, &FieldEvalSource::default(), context)
}

fn evaluated(outcome: FieldEvalOutcome) -> String {
    match outcome {
        FieldEvalOutcome::Evaluated(value) => value,
        other => panic!("expected an evaluated AcExpr, got {other:?}"),
    }
}

fn unresolved(outcome: FieldEvalOutcome) -> String {
    match outcome {
        FieldEvalOutcome::NotEvaluated(reason) => reason,
        other => panic!("expected NotEvaluated, got {other:?}"),
    }
}

fn unsupported(outcome: FieldEvalOutcome) -> String {
    match outcome {
        FieldEvalOutcome::Unsupported(reason) => reason,
        other => panic!("expected Unsupported, got {other:?}"),
    }
}

#[test]
fn arithmetic_precedence_unary_and_parentheses_match_upstream() {
    for (code, expected) in [
        ("\\AcExpr (2+3*4)", "14"),
        ("\\AcExpr ((2+3)*4)", "20"),
        ("\\AcExpr (2*3+4*5)", "26"),
        ("\\AcExpr (-3+5)", "2"),
        ("\\AcExpr (2*(3+4)-5)", "9"),
        ("\\AcExpr (10/4)", "2.500000"),
        ("\\AcExpr (7/2)", "3.500000"),
        ("\\AcExpr (2^3)", "8.000000"),
        ("\\AcExpr (2^3^2)", "64.000000"),
        ("\\AcExpr (pi)", "3.141593"),
        ("\\AcExpr (1.5e2)", "150.000000"),
    ] {
        assert_eq!(evaluated(eval(code)), expected, "{code}");
    }
}

#[test]
fn invalid_arithmetic_is_named_and_not_a_fabricated_number() {
    for code in [
        "\\AcExpr (1/0)",
        "\\AcExpr (2+)",
        "\\AcExpr ()",
        "\\AcExpr (1+*2)",
        "\\AcExpr (2147483647+1)",
        "\\AcExpr ((2+3)",
        "\\AcExpr (2 3)",
        "\\AcExpr (2.3.4)",
    ] {
        let reason = unsupported(eval(code));
        assert!(
            reason.contains("outside the supported UPDATEFIELD subset or invalid"),
            "{code}: {reason}"
        );
    }
}

#[test]
fn supported_functions_follow_the_upstream_list() {
    for (code, expected) in [
        ("\\AcExpr abs(0-2.5)", "2.500000"),
        ("\\AcExpr sqrt(9)", "3.000000"),
        ("\\AcExpr round(2.5)", "3"),
        ("\\AcExpr round(0-2.5)", "-3"),
    ] {
        assert_eq!(evaluated(eval(code)), expected, "{code}");
    }
    let reason = unsupported(eval("\\AcExpr sqrt(0-1)"));
    assert!(reason.contains("non-negative"), "{reason}");
}

#[test]
fn functions_absent_from_acadrust_0_7_0_are_named_unsupported() {
    for (code, name) in [
        ("\\AcExpr sin(0)", "sin"),
        ("\\AcExpr cos(0)", "cos"),
        ("\\AcExpr if(1,2,3)", "if"),
        ("\\AcExpr log(1)", "log"),
    ] {
        let reason = unsupported(eval(code));
        assert!(
            reason.contains(&format!(
                "function '{name}' is not in the supported AcExpr subset"
            )),
            "{code}: {reason}"
        );
    }
    // Aggregate functions exist only in a table-cell host.
    for code in [
        "\\AcExpr sum(1,2)",
        "\\AcExpr average(1,2)",
        "\\AcExpr min(1,2)",
        "\\AcExpr max(1,2)",
        "\\AcExpr count(1,2)",
        "\\AcExpr product(1,2)",
    ] {
        let reason = unsupported(eval(code));
        assert!(
            reason.contains("only available in a table-cell"),
            "{code}: {reason}"
        );
    }
}

#[test]
fn strings_comparisons_and_concatenation_are_not_upstream_acexpr_syntax() {
    for code in [
        "\\AcExpr (\"abc\")",
        "\\AcExpr (1=1)",
        "\\AcExpr (1<2)",
        "\\AcExpr (1&2)",
    ] {
        let reason = unsupported(eval(code));
        assert!(
            reason.contains("outside the supported UPDATEFIELD subset or invalid"),
            "{code}: {reason}"
        );
    }
}

#[test]
fn nested_child_fields_read_the_first_number_of_their_display_text() {
    let children = vec![
        Some("12.5".to_string()),
        Some("Title: 7".to_string()),
        Some("{\\H2;3.25}".to_string()),
        Some("1,234.50".to_string()),
        Some("no number".to_string()),
        None,
    ];
    let context = AcExprContext {
        children: &children,
        self_index: None,
        in_table: false,
        cell: None,

        nested: &[],
        object_refs: &[],
        tables: None,
    };
    assert_eq!(
        evaluated(eval_with("\\AcExpr (%<\\_FldIdx 0>%*2)", &context)),
        "25.000000"
    );
    assert_eq!(
        evaluated(eval_with("\\AcExpr (%<\\_FldIdx 1>%)", &context)),
        "7.000000"
    );
    assert_eq!(
        evaluated(eval_with("\\AcExpr (%<\\_FldIdx 2>%)", &context)),
        "3.250000"
    );
    assert_eq!(
        evaluated(eval_with("\\AcExpr (%<\\_FldIdx 3>%)", &context)),
        "1234.500000"
    );
    let no_number = unsupported(eval_with("\\AcExpr (%<\\_FldIdx 4>%)", &context));
    assert!(no_number.contains("contains no number"), "{no_number}");
    let no_value = unresolved(eval_with("\\AcExpr (%<\\_FldIdx 5>%)", &context));
    assert!(
        no_value.contains("child field 5 has no evaluated value"),
        "{no_value}"
    );
    let missing = unresolved(eval_with("\\AcExpr (%<\\_FldIdx 6>%)", &context));
    assert!(missing.contains("child field index 6"), "{missing}");
    let malformed = unsupported(eval_with("\\AcExpr (%<\\_FldIdx x>%)", &context));
    assert!(malformed.contains("non-numeric child index"), "{malformed}");
}

#[test]
fn a_formula_referencing_its_own_field_slot_is_unresolved() {
    let children = vec![Some("3".to_string())];
    let context = AcExprContext {
        children: &children,
        self_index: Some(0),
        in_table: false,
        cell: None,

        nested: &[],
        object_refs: &[],
        tables: None,
    };
    let reason = unresolved(eval_with("\\AcExpr (%<\\_FldIdx 0>%+1)", &context));
    assert!(reason.contains("references its own field"), "{reason}");
}

#[test]
fn inline_field_codes_in_a_formula_are_evaluated_through_the_shared_path() {
    let mut metadata = metadata();
    metadata.title = Some("Bldg 12".into());
    let outcome = evaluate_field_code_with_context(
        "\\AcExpr (%<\\AcVar Title>%*2)",
        &metadata,
        0.0,
        &FieldEvalSource::default(),
        &AcExprContext::empty(),
    );
    assert_eq!(outcome, FieldEvalOutcome::Evaluated("24.000000".into()));
    let reason = unresolved(evaluate_field_code_with_context(
        "\\AcExpr (%<\\AcBogus 1>%)",
        &metadata,
        0.0,
        &FieldEvalSource::default(),
        &AcExprContext::empty(),
    ));
    assert!(reason.contains("could not be evaluated"), "{reason}");
}

#[test]
fn cell_references_and_aggregates_work_only_in_a_table_context() {
    // A 1x3 row: A1 = 3, B1 = 7, C1 blank/non-numeric; A2 = 2.5.
    let cells: BTreeMap<(usize, usize), AcExprCell> = BTreeMap::from([
        ((0, 0), AcExprCell::Number(3.0)),
        ((1, 0), AcExprCell::Number(7.0)),
        ((2, 0), AcExprCell::Blank),
        ((0, 1), AcExprCell::Number(2.5)),
    ]);
    let resolver = |column: usize, row: usize| {
        cells
            .get(&(column, row))
            .cloned()
            .unwrap_or(AcExprCell::Blank)
    };
    let context = AcExprContext {
        children: &[],
        self_index: None,
        in_table: true,
        cell: Some(&resolver as &dyn Fn(usize, usize) -> AcExprCell),

        nested: &[],
        object_refs: &[],
        tables: None,
    };
    for (code, expected) in [
        ("\\AcExpr (A1+B1)", "10"),
        ("\\AcExpr (A1*B1)", "21"),
        ("\\AcExpr (Sum(A1:C1))", "10"),
        ("\\AcExpr (average(A1:C1))", "5"),
        ("\\AcExpr (Mean(A1:C1))", "5"),
        ("\\AcExpr (count(A1:C1))", "2"),
        ("\\AcExpr (min(A1:C1))", "3"),
        ("\\AcExpr (max(A1:C1))", "7"),
        ("\\AcExpr (product(A1:C1))", "21"),
        ("\\AcExpr (Sum(A1:C1)+A2)", "12.5"),
        ("\\AcExpr (Max(1,2,3))", "3.000000"),
    ] {
        assert_eq!(evaluated(eval_with(code, &context)), expected, "{code}");
    }
    // Lower-case cell references are accepted (upstream parse_cellref).
    assert_eq!(evaluated(eval_with("\\AcExpr (a1+b1)", &context)), "10");
    // A blank direct operand is invalid; blank cells are skipped in ranges.
    let blank = unsupported(eval_with("\\AcExpr (C1+1)", &context));
    assert!(blank.contains("blank or not numeric"), "{blank}");
    // A cell with no resolvable value is unresolved, not zero.
    let unknown_cells: BTreeMap<(usize, usize), AcExprCell> = BTreeMap::from([(
        (0, 0),
        AcExprCell::Unresolved("circular cell reference".into()),
    )]);
    let unknown = |column: usize, row: usize| {
        unknown_cells
            .get(&(column, row))
            .cloned()
            .unwrap_or(AcExprCell::Blank)
    };
    let unknown_context = AcExprContext {
        children: &[],
        self_index: None,
        in_table: true,
        cell: Some(&unknown as &dyn Fn(usize, usize) -> AcExprCell),

        nested: &[],
        object_refs: &[],
        tables: None,
    };
    let reason = unresolved(eval_with("\\AcExpr (A1+1)", &unknown_context));
    assert!(reason.contains("circular cell reference"), "{reason}");
}

#[test]
fn a_cell_reference_outside_a_table_is_unresolved() {
    let resolver = |_column: usize, _row: usize| AcExprCell::Number(1.0);
    let context = AcExprContext {
        children: &[],
        self_index: None,
        in_table: false,
        cell: Some(&resolver as &dyn Fn(usize, usize) -> AcExprCell),

        nested: &[],
        object_refs: &[],
        tables: None,
    };
    let reason = unresolved(eval_with("\\AcExpr (A1+1)", &context));
    assert!(reason.contains("needs a host table"), "{reason}");
    let reason = unresolved(eval("\\AcExpr (A1+1)"));
    assert!(reason.contains("needs a host table"), "{reason}");
}

#[test]
fn inline_format_pictures_with_explicit_precision_use_upstream_formatting() {
    assert_eq!(
        evaluated(eval("\\AcExpr (2.3456) \\f \"%lu2%pr2\"")),
        "2.35"
    );
    assert_eq!(evaluated(eval("\\AcExpr (7) \\f \"%lu2%pr0\"")), "7");
    assert_eq!(evaluated(eval("\\AcExpr (1+2) \\f \"%lu2%pr2\"")), "3.00");
    // zero that rounds to zero has no sign (upstream `signed`).
    assert_eq!(
        evaluated(eval("\\AcExpr (0-0.002) \\f \"%lu2%pr2\"")),
        "0.00"
    );
}

#[test]
fn format_pictures_that_read_the_drawing_header_are_rejected_by_name() {
    for code in [
        "\\AcExpr (1+2) \\f \"%lu6\"",
        "\\AcExpr (1+2) \\f \"%lu2\"",
        "\\AcExpr (1+2) \\f \"%au5%pr2\"",
    ] {
        let reason = unsupported(eval(code));
        assert!(
            reason.contains("$LUNITS/$LUPREC/$AUNITS header"),
            "{code}: {reason}"
        );
    }
}

#[test]
fn unformatted_real_keeps_six_decimals_and_negative_zero_is_unsigned() {
    assert_eq!(evaluated(eval("\\AcExpr (0-0.0000001)")), "0.000000");
    assert_eq!(evaluated(eval("\\AcExpr (0-0.25)")), "-0.250000");
}
