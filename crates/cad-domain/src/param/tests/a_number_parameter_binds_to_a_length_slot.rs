#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_number_parameter_binds_to_a_length_slot() {
    let values = evaluate_table(&table(vec![row(
        1,
        "count",
        ParamKind::Number,
        Expr::num(3.0),
    )]))
    .unwrap();
    let bindings =
        ParamBindings::from_entries([("radius".to_string(), Expr::reference(seq(1)))]).unwrap();
    assert_eq!(
        bindings
            .resolve("cad:Circle", &values)
            .unwrap()
            .get("radius"),
        Some(&3.0)
    );
}
#[test]
pub(crate) fn apply_slot_rewrites_only_the_named_field() {
    match apply_slot(&circle(2.0), "radius", 7.0).unwrap() {
        SemanticGeometry::Circle { radius, .. } => assert_eq!(radius, 7.0),
        other => panic!("unexpected geometry {other:?}"),
    }
    match apply_slot(&polyline(0.0), "width", 1.5).unwrap() {
        SemanticGeometry::Polyline { width, .. } => assert_eq!(width, 1.5),
        other => panic!("unexpected geometry {other:?}"),
    }
    match apply_slot(&text(2.0), "height", 4.0).unwrap() {
        SemanticGeometry::Text { height, .. } => assert_eq!(height, 4.0),
        other => panic!("unexpected geometry {other:?}"),
    }
}
#[test]
pub(crate) fn a_degenerate_slot_value_is_a_geometry_failure_not_a_unit_error() {
    assert_eq!(
        apply_slot(&circle(2.0), "radius", 0.0).unwrap_err().code(),
        PARAM_GEOMETRY_FAILED
    );
    assert_eq!(
        apply_slot(&polyline(1.0), "width", -1.0)
            .unwrap_err()
            .code(),
        PARAM_GEOMETRY_FAILED
    );
    assert_eq!(
        apply_slot(&text(1.0), "height", 0.0).unwrap_err().code(),
        PARAM_GEOMETRY_FAILED
    );
}
#[test]
pub(crate) fn an_unknown_slot_or_type_has_a_distinct_marker() {
    assert_eq!(
        apply_slot(&circle(1.0), "diameter", 2.0)
            .unwrap_err()
            .code(),
        PARAM_UNKNOWN_SLOT
    );
    assert_eq!(
        apply_slot(
            &SemanticGeometry::Line {
                start: Point3::default(),
                end: Point3::default(),
            },
            "radius",
            1.0
        )
        .unwrap_err()
        .code(),
        PARAM_NO_EVALUATOR
    );
}
#[test]
pub(crate) fn geometry_type_keys_are_the_descriptor_spellings() {
    assert_eq!(geometry_type_key(&circle(1.0)), Some("cad:Circle"));
    assert_eq!(geometry_type_key(&polyline(1.0)), Some("cad:Polyline"));
    assert_eq!(geometry_type_key(&text(1.0)), Some("cad:Text"));
    assert_eq!(
        geometry_type_key(&SemanticGeometry::Point(Point3::default())),
        None
    );
}
#[test]
pub(crate) fn affected_params_follow_references_transitively() {
    let table = table(vec![
        row(1, "a", ParamKind::Number, Expr::num(1.0)),
        row(
            2,
            "b",
            ParamKind::Number,
            Expr::binary(BinaryOp::Add, Expr::reference(seq(1)), Expr::num(1.0)),
        ),
        row(
            3,
            "c",
            ParamKind::Number,
            Expr::binary(BinaryOp::Add, Expr::reference(seq(2)), Expr::num(1.0)),
        ),
        row(4, "d", ParamKind::Number, Expr::num(9.0)),
    ]);
    let affected = affected_params(&table, &BTreeSet::from([seq(1)]));
    assert_eq!(affected, BTreeSet::from([seq(1), seq(2), seq(3)]));
}
#[test]
pub(crate) fn affected_entities_include_direct_edits_and_referencing_bindings() {
    let mut bindings = BTreeMap::new();
    bindings.insert(
        EntityId(1),
        ParamBindings::from_entries([("radius".to_string(), Expr::reference(seq(1)))]).unwrap(),
    );
    bindings.insert(
        EntityId(2),
        ParamBindings::from_entries([("radius".to_string(), Expr::num(3.0))]).unwrap(),
    );
    let affected = affected_entities(
        &bindings,
        &BTreeSet::from([seq(1)]),
        &BTreeSet::from([EntityId(7)]),
    )
    .unwrap();
    assert_eq!(affected, BTreeSet::from([EntityId(1), EntityId(7)]));
}
#[test]
pub(crate) fn p1_unary_pow_neg_and_if_evaluate() {
    let values = evaluate_table(&table(vec![
        row(1, "base", ParamKind::Number, Expr::num(9.0)),
        row(
            2,
            "root",
            ParamKind::Number,
            Expr::unary(UnaryOp::Sqrt, Expr::reference(seq(1))),
        ),
        row(
            3,
            "square",
            ParamKind::Number,
            Expr::pow(Expr::reference(seq(2)), Expr::num(2.0)),
        ),
        row(
            4,
            "negated",
            ParamKind::Number,
            Expr::negated(Expr::reference(seq(3))),
        ),
        row(
            5,
            "chosen",
            ParamKind::Number,
            Expr::if_then(
                Expr::binary(BinaryOp::Sub, Expr::reference(seq(1)), Expr::num(9.0)),
                Expr::num(111.0),
                Expr::reference(seq(4)),
            ),
        ),
        row(
            6,
            "rounded",
            ParamKind::Number,
            Expr::unary(UnaryOp::Round, Expr::num(2.6)),
        ),
    ]))
    .unwrap();
    assert_eq!(values.get(seq(2)).unwrap().value, 3.0);
    assert_eq!(values.get(seq(3)).unwrap().value, 9.0);
    assert_eq!(values.get(seq(4)).unwrap().value, -9.0);
    assert_eq!(values.get(seq(5)).unwrap().value, -9.0);
    assert_eq!(values.get(seq(6)).unwrap().value, 3.0);
}
#[test]
pub(crate) fn trigonometry_accepts_an_angle_and_rejects_a_length() {
    let values = evaluate_table(&table(vec![
        row(1, "theta", ParamKind::Angle, Expr::num(0.0)),
        row(
            2,
            "sine",
            ParamKind::Number,
            Expr::unary(UnaryOp::Sin, Expr::reference(seq(1))),
        ),
    ]))
    .unwrap();
    assert_eq!(values.get(seq(2)).unwrap().value, 0.0);

    let error = evaluate_table(&table(vec![
        row(1, "length", ParamKind::Length, Expr::num(1.0)),
        row(
            2,
            "sine",
            ParamKind::Number,
            Expr::unary(UnaryOp::Sin, Expr::reference(seq(1))),
        ),
    ]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_UNIT_MISMATCH);
}
#[test]
pub(crate) fn a_power_of_a_dimensioned_value_is_refused() {
    let error = evaluate_table(&table(vec![
        row(1, "length", ParamKind::Length, Expr::num(2.0)),
        row(
            2,
            "area?",
            ParamKind::Number,
            Expr::pow(Expr::reference(seq(1)), Expr::num(2.0)),
        ),
    ]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_UNIT_MISMATCH);
}
#[test]
pub(crate) fn an_if_branch_can_adopt_a_free_literal() {
    let values = evaluate_table(&table(vec![
        row(1, "length", ParamKind::Length, Expr::num(2.0)),
        row(
            2,
            "chosen",
            ParamKind::Length,
            Expr::if_then(Expr::num(1.0), Expr::reference(seq(1)), Expr::num(9.0)),
        ),
    ]))
    .unwrap();
    assert_eq!(values_of(&values, 2), 2.0);
}
#[test]
pub(crate) fn an_if_with_two_fixed_branch_kinds_is_refused() {
    let error = evaluate_table(&table(vec![
        row(1, "length", ParamKind::Length, Expr::num(2.0)),
        row(2, "angle", ParamKind::Angle, Expr::num(1.0)),
        row(
            3,
            "mixed",
            ParamKind::Length,
            Expr::if_then(
                Expr::num(1.0),
                Expr::reference(seq(1)),
                Expr::reference(seq(2)),
            ),
        ),
    ]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_UNIT_MISMATCH);
}
pub(crate) fn values_of(values: &ParamValues, seq_value: u64) -> f64 {
    values.get(seq(seq_value)).unwrap().value
}
#[test]
pub(crate) fn sqrt_of_a_length_is_refused() {
    let error = evaluate_table(&table(vec![
        row(1, "length", ParamKind::Length, Expr::num(9.0)),
        row(
            2,
            "root",
            ParamKind::Number,
            Expr::unary(UnaryOp::Sqrt, Expr::reference(seq(1))),
        ),
    ]))
    .unwrap_err();
    assert_eq!(error.code(), PARAM_UNIT_MISMATCH);
}
#[test]
pub(crate) fn an_if_does_not_evaluate_the_untaken_branch() {
    let values = evaluate_table(&table(vec![row(
        1,
        "chosen",
        ParamKind::Number,
        Expr::if_then(
            Expr::num(1.0),
            Expr::num(7.0),
            Expr::binary(BinaryOp::Div, Expr::num(1.0), Expr::num(0.0)),
        ),
    )]))
    .unwrap();
    assert_eq!(values_of(&values, 1), 7.0);
}
#[test]
pub(crate) fn p1_nodes_are_flagged_for_the_minor_tier() {
    assert!(!Expr::num(1.0).is_p1());
    assert!(!Expr::binary(BinaryOp::Add, Expr::num(1.0), Expr::reference(seq(1))).is_p1());
    assert!(Expr::negated(Expr::num(1.0)).is_p1());
    assert!(Expr::pow(Expr::num(1.0), Expr::num(2.0)).is_p1());
    assert!(Expr::unary(UnaryOp::Abs, Expr::num(1.0)).is_p1());
    assert!(Expr::if_then(Expr::num(1.0), Expr::num(2.0), Expr::num(3.0)).is_p1());
}
#[test]
pub(crate) fn evaluation_is_deterministic() {
    let table = table(vec![
        row(1, "a", ParamKind::Length, Expr::num(2.0)),
        row(
            2,
            "b",
            ParamKind::Length,
            Expr::binary(BinaryOp::Mul, Expr::reference(seq(1)), Expr::num(3.0)),
        ),
    ]);
    let first = evaluate_table(&table).unwrap();
    let second = evaluate_table(&table).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.iter().count(), 2);
}
