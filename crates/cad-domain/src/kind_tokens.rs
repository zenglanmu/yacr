
#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: MateKind, value: Option<f64>) -> MateRow {
        MateRow {
            kind,
            components: vec![1, 2],
            value,
            sub_elements: Vec::new(),
            flipped: false,
        }
    }

    #[test]
    fn the_kind_tokens_are_the_persisted_spelling() {
        assert_eq!(MateKind::Coincident.token(), "coincident");
        assert_eq!(MateKind::Distance.token(), "distance");
        assert_eq!(MateKind::Parallel.token(), "parallel");
        assert_eq!(MateKind::Angle.token(), "angle");
        assert_eq!(MateKind::Perpendicular.token(), "perpendicular");
        assert_eq!(MateKind::Lock.token(), "lock");
        assert_eq!(MateKind::LockRotation.token(), "lock_rotation");
        assert_eq!(MateKind::Concentric.token(), "concentric");
        assert_eq!(MateKind::Tangent.token(), "tangent");
        assert_eq!(MateKind::Symmetric.token(), "symmetric");
    }

    #[test]
    fn an_angle_row_needs_a_finite_value_in_degrees() {
        assert!(MateTable::from_rows(vec![row(MateKind::Angle, Some(0.0))]).is_ok());
        assert!(MateTable::from_rows(vec![row(MateKind::Angle, Some(45.0))]).is_ok());
        assert!(MateTable::from_rows(vec![row(MateKind::Angle, Some(180.0))]).is_ok());
        for value in [
            None,
            Some(-1.0),
            Some(180.5),
            Some(f64::NAN),
            Some(f64::INFINITY),
        ] {
            let error =
                MateTable::from_rows(vec![row(MateKind::Angle, value)]).expect_err("invalid angle");
            assert!(error.contains("assembly.mate.value"), "{error}");
        }
    }

    #[test]
    fn a_distance_row_needs_a_finite_non_negative_value() {
        assert!(MateTable::from_rows(vec![row(MateKind::Distance, Some(12.5))]).is_ok());
        assert!(MateTable::from_rows(vec![row(MateKind::Distance, Some(0.0))]).is_ok());
        for value in [None, Some(-1.0), Some(f64::NAN), Some(f64::INFINITY)] {
            let error = MateTable::from_rows(vec![row(MateKind::Distance, value)])
                .expect_err("invalid distance");
            assert!(error.contains("assembly.mate.value"), "{error}");
        }
    }

    #[test]
    fn orientation_mates_carry_no_scalar() {
        assert!(MateTable::from_rows(vec![row(MateKind::Coincident, None)]).is_ok());
        assert!(MateTable::from_rows(vec![row(MateKind::Parallel, None)]).is_ok());
        let error = MateTable::from_rows(vec![row(MateKind::Parallel, Some(3.0))])
            .expect_err("parallel cannot carry a value");
        assert!(error.contains("assembly.mate.value"), "{error}");
    }

    #[test]
    fn perpendicular_and_lock_are_orientation_mates_without_a_scalar() {
        for kind in [MateKind::Perpendicular, MateKind::Lock] {
            assert!(
                MateTable::from_rows(vec![row(kind, None)]).is_ok(),
                "{kind:?}"
            );
            let error = MateTable::from_rows(vec![row(kind, Some(90.0))])
                .expect_err("an orientation mate cannot carry a value");
            assert!(error.contains("assembly.mate.value"), "{kind:?}: {error}");
        }
        for (kind, token) in [
            (MateKind::Perpendicular, "perpendicular"),
            (MateKind::Lock, "lock"),
        ] {
            let json = serde_json::to_value(row(kind, None)).expect("row json");
            assert_eq!(json["kind"], token);
        }
    }

    #[test]
    fn a_lock_row_refuses_face_and_edge_references_by_name() {
        let mut lock = row(MateKind::Lock, None);
        lock.sub_elements = vec![Some("brep:face:0/2".into()), Some("brep:face:0/0".into())];
        let error =
            MateTable::from_rows(vec![lock]).expect_err("a lock mate is whole-component only");
        assert!(error.contains("assembly.mate.lock_reference"), "{error}");

        let mut perpendicular = row(MateKind::Perpendicular, None);
        perpendicular.sub_elements =
            vec![Some("brep:face:0/2".into()), Some("brep:face:0/0".into())];
        assert!(MateTable::from_rows(vec![perpendicular]).is_ok());
    }

    #[test]
    fn a_sub_element_row_needs_two_non_empty_keys() {
        let mut face = row(MateKind::Coincident, None);
        face.sub_elements = vec![Some("brep:face:0/2".into()), Some("brep:face:0/0".into())];
        assert!(MateTable::from_rows(vec![face]).is_ok());
        for bad in [
            vec![Some("brep:face:0/2".into())],
            vec![Some("a".into()), None],
            vec![Some("a".into()), Some("".into())],
            vec![None, None],
        ] {
            let mut row = row(MateKind::Coincident, None);
            row.sub_elements = bad;
            assert!(MateTable::from_rows(vec![row]).is_err());
        }
    }

    #[test]
    fn json_omits_the_absent_scalar_and_decodes_both_forms() {
        let table = MateTable::from_rows(vec![
            row(MateKind::Distance, Some(7.0)),
            row(MateKind::Parallel, None),
        ])
        .expect("table");
        let json = table.to_json();
        assert_eq!(json[0]["value"], serde_json::json!(7.0));
        assert!(json[1].get("value").is_none(), "{}", json[1]);
        assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        let legacy = serde_json::json!({ "kind": "parallel", "components": [3, 4] });
        let decoded = MateTable::from_json(&[legacy]).expect("legacy row");
        assert_eq!(decoded.rows()[0].kind, MateKind::Parallel);
        assert!(!decoded.rows()[0].flipped);
    }

    #[test]
    fn flipped_defaults_false_and_round_trips_when_true() {
        let legacy = serde_json::json!({
            "kind": "parallel",
            "components": [3, 4],
        });
        let decoded = MateTable::from_json(&[legacy]).expect("legacy row");
        assert!(!decoded.rows()[0].flipped);
        assert!(
            serde_json::to_value(&decoded.rows()[0])
                .expect("row json")
                .get("flipped")
                .is_none(),
            "a false flag is omitted"
        );

        let flipped = MateTable::from_rows(vec![MateRow {
            kind: MateKind::Parallel,
            components: vec![3, 4],
            value: None,
            sub_elements: Vec::new(),
            flipped: true,
        }])
        .expect("flipped row");
        let json = flipped.to_json();
        assert_eq!(json[0]["flipped"], serde_json::json!(true));
        assert_eq!(MateTable::from_json(&json).expect("decode"), flipped);
    }

    #[test]
    fn lock_rotation_token_and_kind_round_trip() {
        let row = MateRow {
            kind: MateKind::LockRotation,
            components: vec![5, 6],
            value: Some(-90.0),
            sub_elements: Vec::new(),
            flipped: false,
        };
        let table = MateTable::from_rows(vec![row]).expect("lock rotation row");
        let json = table.to_json();
        assert_eq!(json[0]["kind"], "lock_rotation");
        assert_eq!(json[0]["value"], serde_json::json!(-90.0));
        assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        assert_eq!(json[0]["kind"], MateKind::LockRotation.token());

        let mut sub = MateRow {
            kind: MateKind::LockRotation,
            components: vec![5, 6],
            value: Some(0.0),
            sub_elements: vec![Some("brep:face:0/1".into()), Some("brep:face:0/0".into())],
            flipped: false,
        };
        let error = MateTable::from_rows(vec![sub.clone()]).expect_err("origin only");
        assert!(
            error.contains("assembly.mate.lockrotation_origin_only"),
            "{error}"
        );
        sub.value = Some(180.5);
        sub.sub_elements = Vec::new();
        let error = MateTable::from_rows(vec![sub]).expect_err("angle range");
        assert!(error.contains("assembly.mate.value"), "{error}");
    }

    #[test]
    fn concentric_token_and_row_round_trip_with_and_without_flip() {
        for flipped in [false, true] {
            let row = MateRow {
                kind: MateKind::Concentric,
                components: vec![7, 8],
                value: None,
                sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/1".into())],
                flipped,
            };
            let table = MateTable::from_rows(vec![row]).expect("concentric row");
            let json = table.to_json();
            assert_eq!(json[0]["kind"], "concentric");
            assert_eq!(json[0]["kind"], MateKind::Concentric.token());
            assert!(
                json[0].get("value").is_none(),
                "a concentric mate carries no scalar"
            );
            if flipped {
                assert_eq!(json[0]["flipped"], serde_json::json!(true));
            } else {
                assert!(json[0].get("flipped").is_none(), "false flags are omitted");
            }
            assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        }
    }

    #[test]
    fn concentric_rejects_a_scalar_and_an_old_row_keeps_its_defaults() {
        let error = MateTable::from_rows(vec![row(MateKind::Concentric, Some(1.0))])
            .expect_err("concentric takes no value");
        assert!(error.contains("assembly.mate.value"), "{error}");
        assert!(MateTable::from_rows(vec![row(MateKind::Concentric, None)]).is_ok());

        let legacy = serde_json::json!({
            "kind": "concentric",
            "components": [3, 4],
        });
        let decoded = MateTable::from_json(&[legacy]).expect("legacy concentric row");
        assert_eq!(decoded.rows()[0].kind, MateKind::Concentric);
        assert_eq!(decoded.rows()[0].value, None);
        assert!(!decoded.rows()[0].flipped);
    }

    #[test]
    fn tangent_token_and_row_round_trip_with_and_without_flip() {
        for flipped in [false, true] {
            let row = MateRow {
                kind: MateKind::Tangent,
                components: vec![9, 10],
                value: None,
                sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/1".into())],
                flipped,
            };
            let table = MateTable::from_rows(vec![row]).expect("tangent row");
            let json = table.to_json();
            assert_eq!(json[0]["kind"], "tangent");
            assert_eq!(json[0]["kind"], MateKind::Tangent.token());
            assert!(
                json[0].get("value").is_none(),
                "a tangent mate carries no scalar"
            );
            if flipped {
                assert_eq!(json[0]["flipped"], serde_json::json!(true));
            } else {
                assert!(json[0].get("flipped").is_none(), "false flags are omitted");
            }
            assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        }
    }

    #[test]
    fn tangent_rejects_a_scalar() {
        let error = MateTable::from_rows(vec![row(MateKind::Tangent, Some(1.0))])
            .expect_err("tangent takes no value");
        assert!(error.contains("assembly.mate.value"), "{error}");
        assert!(MateTable::from_rows(vec![row(MateKind::Tangent, None)]).is_ok());
    }

    fn symmetric_row(flipped: bool) -> MateRow {
        MateRow {
            kind: MateKind::Symmetric,
            components: vec![11, 12, 13],
            value: None,
            sub_elements: vec![
                Some("brep:face:0/0".into()),
                Some("brep:face:0/1".into()),
                Some("brep:face:0/2".into()),
            ],
            flipped,
        }
    }

    #[test]
    fn symmetric_token_and_row_round_trip_with_and_without_flip() {
        for flipped in [false, true] {
            let table = MateTable::from_rows(vec![symmetric_row(flipped)]).expect("symmetric row");
            let json = table.to_json();
            assert_eq!(json[0]["kind"], "symmetric");
            assert_eq!(json[0]["kind"], MateKind::Symmetric.token());
            assert!(
                json[0].get("value").is_none(),
                "a symmetric mate carries no scalar"
            );
            assert_eq!(
                json[0]["sub_elements"],
                serde_json::json!(["brep:face:0/0", "brep:face:0/1", "brep:face:0/2"])
            );
            assert_eq!(json[0]["components"], serde_json::json!([11, 12, 13]));
            if flipped {
                assert_eq!(json[0]["flipped"], serde_json::json!(true));
            } else {
                assert!(json[0].get("flipped").is_none(), "false flags are omitted");
            }
            assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        }
    }

    #[test]
    fn symmetric_rejects_a_scalar_and_wrong_reference_counts() {
        let mut valued = symmetric_row(false);
        valued.value = Some(1.0);
        let error = MateTable::from_rows(vec![valued]).expect_err("symmetric takes no value");
        assert!(error.contains("assembly.mate.value"), "{error}");

        let mut three = symmetric_row(false);
        three.sub_elements.truncate(2);
        let error = MateTable::from_rows(vec![three]).expect_err("two keys");
        assert!(error.contains("assembly.mate.sub_element"), "{error}");

        let mut two_components = symmetric_row(false);
        two_components.components.truncate(2);
        let error = MateTable::from_rows(vec![two_components]).expect_err("two components");
        assert!(error.contains("assembly.mate.arity"), "{error}");

        let mut plane_on_second = symmetric_row(false);
        plane_on_second.components[2] = plane_on_second.components[1];
        let error =
            MateTable::from_rows(vec![plane_on_second]).expect_err("plane on the moved side");
        assert!(
            error.contains("assembly.mate.symmetric_reference"),
            "{error}"
        );
    }
}
