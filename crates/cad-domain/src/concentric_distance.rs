
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concentric_and_distance_rows_round_trip_through_json() {
        let table = ConstraintTable::from_rows(vec![
            ConstraintRow {
                kind: ConstraintKind::Concentric,
                entities: vec![11, 12],
                value: None,
                fixed: vec![],
            },
            ConstraintRow {
                kind: ConstraintKind::Distance,
                entities: vec![21, 22],
                value: Some(7.5),
                fixed: vec![],
            },
        ])
        .expect("the new kinds validate");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "concentric");
        assert_eq!(json[1]["kind"], "distance");
        assert_eq!(json[1]["value"], 7.5);

        let decoded = ConstraintTable::from_json(&json).expect("the rows decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Concentric);
        assert_eq!(decoded.rows()[1].kind, ConstraintKind::Distance);
    }

    #[test]
    fn concentric_rejects_a_value_and_distance_requires_a_positive_one() {
        let valued = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Concentric,
            entities: vec![1, 2],
            value: Some(1.0),
            fixed: vec![],
        }]);
        assert!(
            matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
            "{valued:?}"
        );

        for value in [None, Some(0.0), Some(-3.0), Some(f64::NAN)] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Distance,
                entities: vec![1, 2],
                value,
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.value:")),
                "{value:?}: {table:?}"
            );
        }
    }

    #[test]
    fn the_new_kinds_keep_two_entity_arity() {
        for kind in [ConstraintKind::Concentric, ConstraintKind::Distance] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind,
                entities: vec![1],
                value: (kind == ConstraintKind::Distance).then_some(1.0),
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.arity:")),
                "{kind:?}: {table:?}"
            );
        }
    }

    #[test]
    fn tangent_row_round_trips_through_json_without_a_value() {
        let table = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Tangent,
            entities: vec![31, 32],
            value: None,
            fixed: vec![],
        }])
        .expect("a tangent row needs no driving value");
        assert_eq!(table.rows()[0].kind.token(), "tangent");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "tangent");
        assert_eq!(json[0]["entities"], serde_json::json!([31, 32]));
        assert!(
            json[0].get("value").is_none(),
            "a legacy row stores no side: {json:?}"
        );

        let decoded = ConstraintTable::from_json(&json).expect("the tangent row decodes");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Tangent);
    }

    #[test]
    fn tangent_stores_either_side_and_round_trips_through_json() {
        for side in [1.0, -1.0] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Tangent,
                entities: vec![31, 32],
                value: Some(side),
                fixed: vec![],
            }])
            .expect("a tangent row stores +1 or -1 as its side");
            let json = table.to_json();
            assert_eq!(json[0]["kind"], "tangent");
            assert_eq!(json[0]["value"], serde_json::json!(side));
            let decoded = ConstraintTable::from_json(&json).expect("the side row decodes");
            assert_eq!(decoded, table);
            assert_eq!(decoded.rows()[0].value, Some(side));
        }
    }

    #[test]
    fn tangent_rejects_a_side_other_than_plus_or_minus_one() {
        for value in [0.0, 2.0, -2.0, 0.5, f64::NAN, f64::INFINITY] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Tangent,
                entities: vec![1, 2],
                value: Some(value),
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.value:")),
                "{value:?}: {table:?}"
            );
        }
    }

    #[test]
    fn tangent_needs_two_entities() {
        let short = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Tangent,
            entities: vec![1],
            value: None,
            fixed: vec![],
        }]);
        assert!(
            matches!(&short, Err(error) if error.starts_with("constraint.arity:")),
            "{short:?}"
        );
    }

    #[test]
    fn midpoint_and_symmetric_rows_round_trip_through_json_without_a_value() {
        let table = ConstraintTable::from_rows(vec![
            ConstraintRow {
                kind: ConstraintKind::Midpoint,
                entities: vec![41, 42],
                value: None,
                fixed: vec![],
            },
            ConstraintRow {
                kind: ConstraintKind::Symmetric,
                entities: vec![51, 52, 53],
                value: None,
                fixed: vec![],
            },
        ])
        .expect("midpoint and symmetric rows need no driving value");
        assert_eq!(table.rows()[0].kind.token(), "midpoint");
        assert_eq!(table.rows()[1].kind.token(), "symmetric");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "midpoint");
        assert_eq!(json[0]["entities"], serde_json::json!([41, 42]));
        assert!(json[0].get("value").is_none(), "{json:?}");
        assert_eq!(json[1]["kind"], "symmetric");
        assert_eq!(json[1]["entities"], serde_json::json!([51, 52, 53]));
        assert!(json[1].get("value").is_none(), "{json:?}");

        let decoded = ConstraintTable::from_json(&json).expect("the rows decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Midpoint);
        assert_eq!(decoded.rows()[1].kind, ConstraintKind::Symmetric);
    }

    #[test]
    fn midpoint_needs_two_entities_and_symmetric_needs_three_distinct_ones() {
        for (kind, entities) in [
            (ConstraintKind::Midpoint, vec![1]),
            (ConstraintKind::Midpoint, vec![1, 2, 3]),
            (ConstraintKind::Symmetric, vec![1, 2]),
            (ConstraintKind::Symmetric, vec![1, 2, 3, 4]),
        ] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind,
                entities,
                value: None,
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.arity:")),
                "{kind:?}: {table:?}"
            );
        }

        // A symmetric row may not name the same entity twice anywhere in its
        // three slots (two points and the axis are three distinct rows).
        for entities in [vec![1, 1, 2], vec![1, 2, 1], vec![2, 1, 1]] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Symmetric,
                entities,
                value: None,
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.duplicate_entity:")),
                "{table:?}"
            );
        }
    }

    #[test]
    fn midpoint_and_symmetric_reject_a_value() {
        for (kind, entities) in [
            (ConstraintKind::Midpoint, vec![1, 2]),
            (ConstraintKind::Symmetric, vec![1, 2, 3]),
        ] {
            let valued = ConstraintTable::from_rows(vec![ConstraintRow {
                kind,
                entities,
                value: Some(1.0),
                fixed: vec![],
            }]);
            assert!(
                matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
                "{kind:?}: {valued:?}"
            );
        }
    }

    #[test]
    fn fix_row_round_trips_through_json_with_its_fixed_targets() {
        let table = ConstraintTable::from_rows(vec![
            ConstraintRow {
                kind: ConstraintKind::Fix,
                entities: vec![7],
                value: None,
                fixed: vec![1.0, 2.0, 3.0, 4.0],
            },
            ConstraintRow {
                kind: ConstraintKind::Horizontal,
                entities: vec![8],
                value: None,
                fixed: vec![],
            },
        ])
        .expect("the fix row validates");
        assert_eq!(table.rows()[0].kind.token(), "fix");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "fix");
        assert_eq!(json[0]["entities"], serde_json::json!([7]));
        assert_eq!(json[0]["fixed"], serde_json::json!([1.0, 2.0, 3.0, 4.0]));
        assert!(json[0].get("value").is_none(), "{json:?}");
        assert!(
            json[1].get("fixed").is_none(),
            "a non-fix row omits the fixed array: {json:?}"
        );

        let decoded = ConstraintTable::from_json(&json).expect("the rows decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Fix);
        assert_eq!(decoded.rows()[0].fixed, vec![1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn a_fix_row_without_fixed_values_is_refused_by_validation() {
        let missing = serde_json::json!({ "kind": "fix", "entities": [7] });
        let error = ConstraintTable::from_json(&[missing]).expect_err("no fixed target");
        assert!(error.starts_with("constraint.fixed:"), "{error}");
    }

    #[test]
    fn fix_rejects_a_value_and_non_fix_kinds_reject_fixed_values() {
        let valued = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Fix,
            entities: vec![1],
            value: Some(1.0),
            fixed: vec![1.0, 2.0],
        }]);
        assert!(
            matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
            "{valued:?}"
        );

        let stray = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Horizontal,
            entities: vec![1],
            value: None,
            fixed: vec![1.0, 2.0],
        }]);
        assert!(
            matches!(&stray, Err(error) if error.starts_with("constraint.fixed:")),
            "{stray:?}"
        );
    }

    #[test]
    fn fix_rejects_bad_fixed_lengths_and_non_finite_values() {
        for fixed in [
            vec![],
            vec![1.0],
            vec![1.0, 2.0, 3.0, 4.0, 5.0],
            vec![f64::NAN, 2.0],
            vec![1.0, f64::INFINITY, 3.0],
        ] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Fix,
                entities: vec![1],
                value: None,
                fixed,
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.fixed:")),
                "{table:?}"
            );
        }
    }

    #[test]
    fn fix_keeps_one_entity_and_rejects_zero_or_duplicate_ids() {
        // The arity check runs before the duplicate check, so a repeated id is
        // refused as a wrong entity count for this one-entity relation.
        for entities in [vec![], vec![1, 2], vec![1, 1]] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Fix,
                entities,
                value: None,
                fixed: vec![1.0, 2.0],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.arity:")),
                "{table:?}"
            );
        }
    }

    #[test]
    fn pierce_row_round_trips_through_json_without_a_value_or_fixed_array() {
        let table = ConstraintTable::from_rows(vec![
            ConstraintRow {
                kind: ConstraintKind::Pierce,
                entities: vec![61, 62],
                value: None,
                fixed: vec![],
            },
            ConstraintRow {
                kind: ConstraintKind::Pierce,
                entities: vec![71, 72],
                value: None,
                fixed: vec![],
            },
        ])
        .expect("a pierce row needs no driving value");
        assert_eq!(table.rows()[0].kind.token(), "pierce");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "pierce");
        assert_eq!(json[0]["entities"], serde_json::json!([61, 62]));
        assert!(json[0].get("value").is_none(), "{json:?}");
        assert!(
            json[0].get("fixed").is_none(),
            "a pierce row carries no fixed target array: {json:?}"
        );
        assert_eq!(json[1]["kind"], "pierce");
        assert_eq!(json[1]["entities"], serde_json::json!([71, 72]));

        let decoded = ConstraintTable::from_json(&json).expect("the rows decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Pierce);
        assert_eq!(decoded.rows()[1].kind, ConstraintKind::Pierce);
    }

    #[test]
    fn pierce_rejects_a_value_and_needs_two_entities() {
        let valued = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Pierce,
            entities: vec![1, 2],
            value: Some(1.0),
            fixed: vec![],
        }]);
        assert!(
            matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
            "{valued:?}"
        );

        for entities in [vec![], vec![1], vec![1, 2, 3]] {
            let short = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Pierce,
                entities,
                value: None,
                fixed: vec![],
            }]);
            assert!(
                matches!(&short, Err(error) if error.starts_with("constraint.arity:")),
                "{short:?}"
            );
        }
    }

    #[test]
    fn pierce_rejects_fixed_values_and_duplicate_entities() {
        let stray = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Pierce,
            entities: vec![1, 2],
            value: None,
            fixed: vec![1.0, 2.0],
        }]);
        assert!(
            matches!(&stray, Err(error) if error.starts_with("constraint.fixed:")),
            "{stray:?}"
        );

        let duplicate = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Pierce,
            entities: vec![1, 1],
            value: None,
            fixed: vec![],
        }]);
        assert!(
            matches!(&duplicate, Err(error) if error.starts_with("constraint.duplicate_entity:")),
            "{duplicate:?}"
        );
    }
}
