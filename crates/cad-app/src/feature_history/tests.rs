    use super::*;
    use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
    use cad_domain::{
        Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, LayerId,
        Mesh, ObjectId, Point3, Precision, Revision, SpaceId,
    };

    fn body(id: u128, z: f64) -> DbEntity {
        DbEntity {
            object: DbObject {
                id: ObjectId(id),
                type_key: "AcDb3dSolid".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(id),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Body3d(Box::new(Body3d {
                kind: BodyKind::Solid,
                exact: BodyExact::Unavailable {
                    reason: "test".into(),
                },
                display: BodyDisplay {
                    mesh: Mesh {
                        vertices: vec![
                            Point3 {
                                x: 0.0,
                                y: 0.0,
                                z: 0.0,
                            },
                            Point3 { x: 1.0, y: 0.0, z },
                        ],
                        triangles: Vec::new(),
                        normals: Vec::new(),
                        face_sources: Vec::new(),
                        colors: Vec::new(),
                        uvs: Vec::new(),
                        texture: None,
                        pbr: None,
                    },
                    edges: Vec::new(),
                    tolerance: None,
                    precision: Precision::Unknown,
                    completeness: Completeness::Unverified,
                },
            })),
            draw_order: 0,
        }
    }

    #[test]
    fn an_undone_extrude_value_is_rederived_from_the_body() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .expect("layer");
        builder.insert_entity(body(9, 5.0)).expect("body");
        let drawing = builder.finish().expect("database");
        let mut rows = vec![FeatureHistoryRow {
            order: 0,
            operation: FeatureOperation::Extrude,
            target: EntityId(9),
            inputs: Vec::new(),
            value: Some(18.0),
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        }];
        reconcile_extrude_values(&mut rows, &drawing);
        assert_eq!(rows[0].value, Some(5.0));
    }

    fn drawing_with_body() -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .expect("layer");
        builder.insert_entity(body(9, 5.0)).expect("body");
        builder.finish().expect("database")
    }

    fn shell_row(target: u128, opening: Option<&str>) -> FeatureHistoryRow {
        FeatureHistoryRow {
            order: 0,
            operation: FeatureOperation::Shell,
            target: EntityId(target),
            inputs: Vec::new(),
            value: Some(2.0),
            suppressed: false,
            symmetric: false,
            opening: opening.map(str::to_owned),
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        }
    }

    #[test]
    fn record_shell_stores_the_opening_label_and_leaves_the_default_empty() {
        let mut rows = Vec::new();
        record_shell(&mut rows, EntityId(9), 2.0, Some("+X"));
        record_shell(&mut rows, EntityId(9), 2.0, None);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].operation, FeatureOperation::Shell);
        assert_eq!(rows[0].value, Some(2.0));
        assert!(rows[0].inputs.is_empty());
        assert_eq!(rows[0].opening.as_deref(), Some("+X"));
        assert_eq!(rows[0].order, 0);
        assert_eq!(rows[1].order, 1);
        assert!(rows[1].opening.is_none());
    }

    #[test]
    fn an_opening_key_is_written_only_for_a_shell_row_that_carries_one() {
        let drawing = drawing_with_body();
        let with_opening = vec![shell_row(9, Some("+X"))];
        let encoded = to_json(&with_opening, &drawing);
        assert_eq!(encoded.len(), 1);
        assert_eq!(encoded[0]["operation"], "shell");
        assert_eq!(encoded[0]["opening"], "+X");
        let decoded = from_json(&encoded).expect("decode shell opening");
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].opening.as_deref(), Some("+X"));
        assert_eq!(decoded[0].value, Some(2.0));
        assert_eq!(decoded[0].operation, FeatureOperation::Shell);
        let live = live_rows(&with_opening, &drawing);
        assert_eq!(live[0].opening.as_deref(), Some("+X"));

        let default_opening = vec![shell_row(9, None)];
        let encoded = to_json(&default_opening, &drawing);
        assert!(
            encoded[0].get("opening").is_none(),
            "the default +Z opening is omitted"
        );
        let decoded = from_json(&encoded).expect("decode shell without opening");
        assert!(decoded[0].opening.is_none());

        let mut extrude = shell_row(9, Some("+X"));
        extrude.operation = FeatureOperation::Extrude;
        let encoded = to_json(&[extrude], &drawing);
        assert!(
            encoded[0].get("opening").is_none(),
            "a non-shell row never writes an opening"
        );
    }

    #[test]
    fn from_json_accepts_every_canonical_opening_label() {
        for label in ["+X", "-X", "+Y", "-Y", "+Z", "-Z"] {
            let encoded = vec![serde_json::json!({
                "order": 0,
                "operation": "shell",
                "target": 9,
                "inputs": [],
                "value": 2.0,
                "opening": label,
            })];
            let decoded = from_json(&encoded).unwrap_or_else(|error| panic!("{label}: {error}"));
            assert_eq!(decoded[0].opening.as_deref(), Some(label), "{label}");
        }
    }

    #[test]
    fn from_json_rejects_a_noncanonical_or_non_shell_opening() {
        for bad in ["+W", "+x", "x", "+Z ", "", "X+", "sideways"] {
            let encoded = vec![serde_json::json!({
                "order": 0,
                "operation": "shell",
                "target": 9,
                "inputs": [],
                "value": 2.0,
                "opening": bad,
            })];
            let error = from_json(&encoded).expect_err("a noncanonical label is refused");
            assert!(
                error.starts_with("feature_history.opening:"),
                "{bad}: {error}"
            );
        }
        let non_shell = vec![serde_json::json!({
            "order": 0,
            "operation": "extrude",
            "target": 9,
            "inputs": [1],
            "value": 5.0,
            "opening": "+X",
        })];
        let error = from_json(&non_shell).expect_err("a non-shell opening is refused");
        assert!(error.starts_with("feature_history.opening:"), "{error}");
        for bad in [
            serde_json::json!(1),
            serde_json::json!(true),
            serde_json::json!(null),
        ] {
            let encoded = vec![serde_json::json!({
                "order": 0,
                "operation": "shell",
                "target": 9,
                "inputs": [],
                "value": 2.0,
                "opening": bad,
            })];
            let error = from_json(&encoded).expect_err("a non-string opening is refused");
            assert!(
                error.starts_with("feature_history.opening:"),
                "{bad}: {error}"
            );
        }
    }

    #[test]
    fn an_old_shell_row_without_an_opening_decodes_as_the_default() {
        let encoded = vec![serde_json::json!({
            "order": 0,
            "operation": "shell",
            "target": 9,
            "inputs": [],
            "value": 2.0,
        })];
        let decoded = from_json(&encoded).expect("decode legacy shell row");
        assert_eq!(decoded.len(), 1);
        assert!(decoded[0].opening.is_none());
        assert_eq!(decoded[0].operation, FeatureOperation::Shell);
        assert_eq!(decoded[0].value, Some(2.0));
    }

    fn loft_row(target: u128, closed: Option<bool>) -> FeatureHistoryRow {
        FeatureHistoryRow {
            order: 0,
            operation: FeatureOperation::Loft,
            target: EntityId(target),
            inputs: Vec::new(),
            value: None,
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: closed,
            sweep_twist: None,
            sweep_twist_law: None,
        }
    }

    #[test]
    fn record_loft_stores_the_closed_flag_and_no_value() {
        let mut rows = Vec::new();
        record_loft(
            &mut rows,
            EntityId(9),
            vec![EntityId(1), EntityId(2)],
            false,
        );
        record_loft(&mut rows, EntityId(9), vec![EntityId(1), EntityId(2)], true);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].operation, FeatureOperation::Loft);
        assert!(rows[0].value.is_none());
        assert_eq!(rows[0].loft_closed, Some(false));
        assert_eq!(rows[1].loft_closed, Some(true));
        assert_eq!(rows[0].order, 0);
        assert_eq!(rows[1].order, 1);
    }

    #[test]
    fn a_loft_closed_key_is_written_only_for_a_loft_row_that_carries_one() {
        let drawing = drawing_with_body();
        for closed in [false, true] {
            let rows = vec![loft_row(9, Some(closed))];
            let encoded = to_json(&rows, &drawing);
            assert_eq!(encoded.len(), 1);
            assert_eq!(encoded[0]["operation"], "loft");
            assert_eq!(encoded[0]["loft_closed"], serde_json::json!(closed));
            assert!(encoded[0].get("value").is_none());
            let decoded = from_json(&encoded).expect("decode loft_closed");
            assert_eq!(decoded[0].loft_closed, Some(closed));
            assert_eq!(decoded[0].operation, FeatureOperation::Loft);
            let live = live_rows(&rows, &drawing);
            assert_eq!(live[0].loft_closed, Some(closed));
        }

        let legacy = vec![loft_row(9, None)];
        let encoded = to_json(&legacy, &drawing);
        assert!(
            encoded[0].get("loft_closed").is_none(),
            "a legacy loft row omits the key"
        );
        let decoded = from_json(&encoded).expect("decode legacy loft row");
        assert_eq!(decoded[0].loft_closed, None);

        let mut extrude = loft_row(9, Some(true));
        extrude.operation = FeatureOperation::Extrude;
        let encoded = to_json(&[extrude], &drawing);
        assert!(
            encoded[0].get("loft_closed").is_none(),
            "a non-loft row never writes loft_closed"
        );
    }

    #[test]
    fn from_json_rejects_a_non_loft_or_non_boolean_loft_closed() {
        let non_loft = vec![serde_json::json!({
            "order": 0,
            "operation": "extrude",
            "target": 9,
            "inputs": [1],
            "value": 5.0,
            "loft_closed": true,
        })];
        let error = from_json(&non_loft).expect_err("a non-loft loft_closed is refused");
        assert!(error.starts_with("feature_history.loft_closed:"), "{error}");
        for bad in [
            serde_json::json!(1),
            serde_json::json!("true"),
            serde_json::json!(null),
        ] {
            let encoded = vec![serde_json::json!({
                "order": 0,
                "operation": "loft",
                "target": 9,
                "inputs": [1, 2],
                "loft_closed": bad,
            })];
            let error = from_json(&encoded).expect_err("a non-boolean loft_closed is refused");
            assert!(
                error.starts_with("feature_history.loft_closed:"),
                "{bad}: {error}"
            );
        }
    }

    #[test]
    fn an_old_loft_row_without_loft_closed_decodes_as_none() {
        let encoded = vec![serde_json::json!({
            "order": 0,
            "operation": "loft",
            "target": 9,
            "inputs": [1, 2],
        })];
        let decoded = from_json(&encoded).expect("decode legacy loft row");
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].operation, FeatureOperation::Loft);
        assert_eq!(decoded[0].loft_closed, None);
        assert!(decoded[0].value.is_none());
    }

    fn sweep_row(target: u128, twist: Option<f64>, law: Option<f64>) -> FeatureHistoryRow {
        FeatureHistoryRow {
            order: 0,
            operation: FeatureOperation::Sweep,
            target: EntityId(target),
            inputs: vec![EntityId(1), EntityId(2)],
            value: Some(5.0),
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
            sweep_twist: twist,
            sweep_twist_law: law,
        }
    }

    #[test]
    fn record_sweep_stores_the_twist_settings_and_value() {
        let mut rows = Vec::new();
        record_sweep(
            &mut rows,
            EntityId(9),
            vec![EntityId(1), EntityId(2)],
            Some(5.0),
            90.0,
            2.0,
        );
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.order, 0);
        assert_eq!(row.operation, FeatureOperation::Sweep);
        assert_eq!(row.target, EntityId(9));
        assert_eq!(row.inputs, vec![EntityId(1), EntityId(2)]);
        assert_eq!(row.value, Some(5.0));
        assert_eq!(row.sweep_twist, Some(90.0));
        assert_eq!(row.sweep_twist_law, Some(2.0));
        assert!(!row.symmetric);
        assert!(row.opening.is_none());
        assert!(row.loft_closed.is_none());
    }

    #[test]
    fn sweep_keys_are_written_only_for_a_sweep_row_that_carries_them() {
        let drawing = drawing_with_body();
        let rows = vec![sweep_row(9, Some(45.0), Some(1.0))];
        let encoded = to_json(&rows, &drawing);
        assert_eq!(encoded.len(), 1);
        assert_eq!(encoded[0]["operation"], "sweep");
        assert_eq!(encoded[0]["sweep_twist"], serde_json::json!(45.0));
        assert_eq!(encoded[0]["sweep_twist_law"], serde_json::json!(1.0));
        assert_eq!(encoded[0]["value"], serde_json::json!(5.0));
        let decoded = from_json(&encoded).expect("decode sweep settings");
        assert_eq!(decoded[0].sweep_twist, Some(45.0));
        assert_eq!(decoded[0].sweep_twist_law, Some(1.0));
        let live = live_rows(&rows, &drawing);
        assert_eq!(live[0].sweep_twist, Some(45.0));
        assert_eq!(live[0].sweep_twist_law, Some(1.0));

        let legacy = vec![sweep_row(9, None, None)];
        let encoded = to_json(&legacy, &drawing);
        assert!(encoded[0].get("sweep_twist").is_none());
        assert!(encoded[0].get("sweep_twist_law").is_none());
        let decoded = from_json(&encoded).expect("decode legacy sweep row");
        assert_eq!(decoded[0].sweep_twist, None);
        assert_eq!(decoded[0].sweep_twist_law, None);

        let mut extrude = sweep_row(9, Some(45.0), Some(1.0));
        extrude.operation = FeatureOperation::Extrude;
        let encoded = to_json(&[extrude], &drawing);
        assert!(encoded[0].get("sweep_twist").is_none());
        assert!(encoded[0].get("sweep_twist_law").is_none());
    }

    #[test]
    fn from_json_rejects_non_sweep_or_non_number_sweep_settings() {
        for key in ["sweep_twist", "sweep_twist_law"] {
            let mut row = serde_json::json!({
                "order": 0,
                "operation": "extrude",
                "target": 9,
                "inputs": [1],
                "value": 5.0,
            });
            row[key] = serde_json::json!(1.0);
            let error = from_json(&[row]).expect_err("a non-sweep setting is refused");
            assert!(
                error.starts_with(&format!("feature_history.{key}:")),
                "{key}: {error}"
            );
        }
        for bad in [
            serde_json::json!("90"),
            serde_json::json!(true),
            serde_json::json!(null),
            serde_json::json!([90]),
        ] {
            for key in ["sweep_twist", "sweep_twist_law"] {
                let mut row = serde_json::json!({
                    "order": 0,
                    "operation": "sweep",
                    "target": 9,
                    "inputs": [1, 2],
                    "value": 5.0,
                });
                row[key] = bad.clone();
                let error = from_json(&[row]).expect_err("a non-number setting is refused");
                assert!(
                    error.starts_with(&format!("feature_history.{key}:")),
                    "{key} {bad}: {error}"
                );
            }
        }
    }

    #[test]
    fn an_old_sweep_row_without_twist_settings_decodes_as_none() {
        let encoded = vec![serde_json::json!({
            "order": 0,
            "operation": "sweep",
            "target": 9,
            "inputs": [1, 2],
            "value": 5.0,
        })];
        let decoded = from_json(&encoded).expect("decode legacy sweep row");
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].operation, FeatureOperation::Sweep);
        assert_eq!(decoded[0].sweep_twist, None);
        assert_eq!(decoded[0].sweep_twist_law, None);
        assert_eq!(decoded[0].value, Some(5.0));
    }
