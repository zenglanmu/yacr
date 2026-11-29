#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn seq(value: u64) -> ParamSeq {
    ParamSeq(value)
}
pub(crate) fn row(seq_value: u64, name: &str, kind: ParamKind, expr: Expr) -> ParamRow {
    ParamRow::new(seq(seq_value), name, kind, expr).expect("valid row")
}
pub(crate) fn table(rows: Vec<ParamRow>) -> ParamTable {
    ParamTable::from_rows(rows).expect("valid table")
}
pub(crate) fn circle(radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center: Point3::default(),
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        radius,
    }
}
pub(crate) fn polyline(width: f64) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![Point3::default()],
        bulges: Vec::new(),
        closed: false,
        width,
    }
}
pub(crate) fn text(height: f64) -> SemanticGeometry {
    SemanticGeometry::Text {
        text: "hello".into(),
        position: Point3::default(),
        style: StyleId(0),
        height,
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: TextLineSpacing::default(),
        mirrored: false,
    }
}
#[test]
pub(crate) fn a_bare_number_takes_the_row_kind() {
    let values = evaluate_table(&table(vec![row(
        1,
        "thickness",
        ParamKind::Length,
        Expr::num(12.5),
    )]))
    .unwrap();
    let value = values.get(seq(1)).unwrap();
    assert_eq!(value.value, 12.5);
    assert_eq!(value.kind, ParamKind::Length);
}
#[test]
pub(crate) fn references_and_arithmetic_evaluate_in_order() {
    let values = evaluate_table(&table(vec![
        row(1, "thickness", ParamKind::Length, Expr::num(12.5)),
        row(
            2,
            "hole",
            ParamKind::Length,
            Expr::binary(BinaryOp::Div, Expr::reference(seq(1)), Expr::num(2.0)),
        ),
        row(
            3,
            "offset",
            ParamKind::Length,
            Expr::binary(BinaryOp::Add, Expr::reference(seq(2)), Expr::num(1.0)),
        ),
    ]))
    .unwrap();
    assert_eq!(values.get(seq(2)).unwrap().value, 6.25);
    assert_eq!(values.get(seq(3)).unwrap().value, 7.25);
}
#[test]
pub(crate) fn pi_is_dimensionless_and_multiplies_a_length() {
    let values = evaluate_table(&table(vec![row(
        1,
        "circumference",
        ParamKind::Length,
        Expr::binary(BinaryOp::Mul, Expr::Const(ParamConst::Pi), Expr::num(2.0)),
    )]))
    .unwrap();
    assert!((values.get(seq(1)).unwrap().value - std::f64::consts::TAU).abs() < 1e-12);
}
#[test]
pub(crate) fn a_self_reference_is_a_cycle() {
    let error = evaluate_table(&table(vec![row(
        1,
        "a",
        ParamKind::Number,
        Expr::reference(seq(1)),
    )]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_CYCLE);
}
#[test]
pub(crate) fn an_indirect_cycle_is_detected() {
    let error = evaluate_table(&table(vec![
        row(1, "a", ParamKind::Number, Expr::reference(seq(2))),
        row(2, "b", ParamKind::Number, Expr::reference(seq(1))),
    ]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_CYCLE);
}
#[test]
pub(crate) fn a_dangling_reference_is_refused() {
    let error = evaluate_table(&table(vec![row(
        1,
        "a",
        ParamKind::Number,
        Expr::reference(seq(9)),
    )]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_UNKNOWN_REFERENCE);
}
#[test]
pub(crate) fn a_free_number_adopts_the_fixed_kind() {
    let values = evaluate_table(&table(vec![
        row(1, "length", ParamKind::Length, Expr::num(1.0)),
        row(
            2,
            "mixed",
            ParamKind::Length,
            Expr::binary(BinaryOp::Add, Expr::reference(seq(1)), Expr::num(1.0)),
        ),
    ]))
    .unwrap();
    assert_eq!(values.get(seq(2)).unwrap().value, 2.0);
}
#[test]
pub(crate) fn a_number_parameter_can_stand_in_for_a_length() {
    // A `number` parameter is dimensionless, so it adopts the row's kind like a
    // literal does; this is not a conversion.
    let values = evaluate_table(&table(vec![
        row(1, "count", ParamKind::Number, Expr::num(3.0)),
        row(2, "length", ParamKind::Length, Expr::reference(seq(1))),
    ]))
    .unwrap();
    assert_eq!(values.get(seq(2)).unwrap().value, 3.0);
    assert_eq!(values.get(seq(2)).unwrap().kind, ParamKind::Length);
}
#[test]
pub(crate) fn multiplying_two_lengths_is_a_unit_mismatch() {
    let error = evaluate_table(&table(vec![
        row(1, "a", ParamKind::Length, Expr::num(2.0)),
        row(2, "b", ParamKind::Length, Expr::num(3.0)),
        row(
            3,
            "area?",
            ParamKind::Length,
            Expr::binary(
                BinaryOp::Mul,
                Expr::reference(seq(1)),
                Expr::reference(seq(2)),
            ),
        ),
    ]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_UNIT_MISMATCH);
}
#[test]
pub(crate) fn dividing_two_lengths_is_dimensionless() {
    let values = evaluate_table(&table(vec![
        row(1, "a", ParamKind::Length, Expr::num(6.0)),
        row(2, "b", ParamKind::Length, Expr::num(3.0)),
        row(
            3,
            "ratio",
            ParamKind::Number,
            Expr::binary(
                BinaryOp::Div,
                Expr::reference(seq(1)),
                Expr::reference(seq(2)),
            ),
        ),
    ]))
    .unwrap();
    assert_eq!(values.get(seq(3)).unwrap().value, 2.0);
}
#[test]
pub(crate) fn a_reference_to_another_dimension_is_a_unit_mismatch() {
    let error = evaluate_table(&table(vec![
        row(1, "angle", ParamKind::Angle, Expr::num(0.5)),
        row(2, "length", ParamKind::Length, Expr::reference(seq(1))),
    ]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_UNIT_MISMATCH);
}
#[test]
pub(crate) fn a_number_parameter_scales_a_length() {
    let values = evaluate_table(&table(vec![
        row(1, "count", ParamKind::Number, Expr::num(3.0)),
        row(2, "length", ParamKind::Length, Expr::num(2.0)),
        row(
            3,
            "scaled",
            ParamKind::Length,
            Expr::binary(
                BinaryOp::Mul,
                Expr::reference(seq(1)),
                Expr::reference(seq(2)),
            ),
        ),
    ]))
    .unwrap();
    assert_eq!(values.get(seq(3)).unwrap().value, 6.0);
}
#[test]
pub(crate) fn two_number_parameters_multiply() {
    let values = evaluate_table(&table(vec![
        row(1, "a", ParamKind::Number, Expr::num(2.0)),
        row(2, "b", ParamKind::Number, Expr::num(4.0)),
        row(
            3,
            "product",
            ParamKind::Number,
            Expr::binary(
                BinaryOp::Mul,
                Expr::reference(seq(1)),
                Expr::reference(seq(2)),
            ),
        ),
    ]))
    .unwrap();
    assert_eq!(values.get(seq(3)).unwrap().value, 8.0);
}
#[test]
pub(crate) fn dividing_a_length_by_an_angle_is_refused() {
    let error = evaluate_table(&table(vec![
        row(1, "length", ParamKind::Length, Expr::num(6.0)),
        row(2, "angle", ParamKind::Angle, Expr::num(2.0)),
        row(
            3,
            "ratio",
            ParamKind::Number,
            Expr::binary(
                BinaryOp::Div,
                Expr::reference(seq(1)),
                Expr::reference(seq(2)),
            ),
        ),
    ]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_UNIT_MISMATCH);
}
#[test]
pub(crate) fn dividing_a_number_by_a_length_is_refused() {
    let error = evaluate_table(&table(vec![
        row(1, "count", ParamKind::Number, Expr::num(6.0)),
        row(2, "length", ParamKind::Length, Expr::num(2.0)),
        row(
            3,
            "ratio",
            ParamKind::Number,
            Expr::binary(
                BinaryOp::Div,
                Expr::reference(seq(1)),
                Expr::reference(seq(2)),
            ),
        ),
    ]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_UNIT_MISMATCH);
}
#[test]
pub(crate) fn division_by_zero_is_an_invalid_value() {
    let error = evaluate_table(&table(vec![row(
        1,
        "boom",
        ParamKind::Number,
        Expr::binary(BinaryOp::Div, Expr::num(1.0), Expr::num(0.0)),
    )]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_INVALID_VALUE);
}
#[test]
pub(crate) fn a_non_finite_literal_is_refused_at_row_validation() {
    let error =
        ParamRow::new(seq(1), "a", ParamKind::Number, Expr::num(f64::INFINITY)).unwrap_err();
    assert_eq!(error.code(), PARAM_INVALID_VALUE);
}
#[test]
pub(crate) fn duplicate_names_are_refused() {
    let mut table = table(vec![row(1, "a", ParamKind::Number, Expr::num(1.0))]);
    let error = table
        .insert(row(2, "a", ParamKind::Number, Expr::num(2.0)))
        .unwrap_err();
    assert_eq!(error.code(), PARAM_DUPLICATE_NAME);
}
#[test]
pub(crate) fn renaming_keeps_the_sequence_and_frees_the_old_name() {
    let mut table = table(vec![row(1, "a", ParamKind::Number, Expr::num(1.0))]);
    table
        .insert(row(1, "b", ParamKind::Number, Expr::num(2.0)))
        .unwrap();
    assert_eq!(table.get_by_name("a"), None);
    assert_eq!(table.get_by_name("b").unwrap().seq, seq(1));
    table
        .insert(row(2, "a", ParamKind::Number, Expr::num(3.0)))
        .unwrap();
}
#[test]
pub(crate) fn a_zero_sequence_or_empty_name_is_invalid() {
    assert_eq!(
        ParamRow::new(ParamSeq(0), "a", ParamKind::Number, Expr::num(1.0))
            .unwrap_err()
            .code(),
        PARAM_INVALID_VALUE
    );
    assert_eq!(
        ParamRow::new(seq(1), "  ", ParamKind::Number, Expr::num(1.0))
            .unwrap_err()
            .code(),
        PARAM_INVALID_VALUE
    );
}
#[test]
pub(crate) fn an_expression_over_the_depth_budget_is_refused() {
    let mut expr = Expr::num(1.0);
    for _ in 0..PARAM_MAX_EXPR_DEPTH {
        expr = Expr::binary(BinaryOp::Add, expr, Expr::num(1.0));
    }
    let error = ParamRow::new(seq(1), "a", ParamKind::Number, expr).unwrap_err();
    assert_eq!(error.code(), PARAM_BUDGET_EXCEEDED);
}
#[test]
pub(crate) fn an_expression_over_the_node_budget_is_refused() {
    let mut expr = Expr::num(1.0);
    for _ in 0..PARAM_MAX_EXPR_NODES {
        expr = Expr::binary(BinaryOp::Add, expr, Expr::num(1.0));
    }
    let error = ParamRow::new(seq(1), "a", ParamKind::Number, expr).unwrap_err();
    assert_eq!(error.code(), PARAM_BUDGET_EXCEEDED);
}
#[test]
pub(crate) fn too_many_rows_is_a_budget_refusal() {
    let mut table = ParamTable::new();
    for index in 1..=PARAM_MAX_ROWS as u64 {
        table
            .insert(row(
                index,
                &format!("p{index}"),
                ParamKind::Number,
                Expr::num(1.0),
            ))
            .unwrap();
    }
    let error = table
        .insert(row(
            PARAM_MAX_ROWS as u64 + 1,
            "one_too_many",
            ParamKind::Number,
            Expr::num(1.0),
        ))
        .unwrap_err();
    assert_eq!(error.code(), PARAM_BUDGET_EXCEEDED);
}
#[test]
pub(crate) fn bindings_resolve_against_the_type_slot_registry() {
    let values =
        evaluate_table(&table(vec![row(1, "r", ParamKind::Length, Expr::num(5.0))])).unwrap();
    let bindings =
        ParamBindings::from_entries([("radius".to_string(), Expr::reference(seq(1)))]).unwrap();
    let resolved = bindings.resolve("cad:Circle", &values).unwrap();
    assert_eq!(resolved.get("radius"), Some(&5.0));

    let unknown = ParamBindings::from_entries([("height".to_string(), Expr::num(2.0))]).unwrap();
    assert_eq!(
        unknown.resolve("cad:Circle", &values).unwrap_err().code(),
        PARAM_UNKNOWN_SLOT
    );
}
#[test]
pub(crate) fn a_binding_of_the_wrong_kind_is_refused() {
    let values = evaluate_table(&table(vec![row(
        1,
        "angle",
        ParamKind::Angle,
        Expr::num(0.5),
    )]))
    .unwrap();
    let bindings =
        ParamBindings::from_entries([("radius".to_string(), Expr::reference(seq(1)))]).unwrap();
    assert_eq!(
        bindings.resolve("cad:Circle", &values).unwrap_err().code(),
        PARAM_UNIT_MISMATCH
    );
}
