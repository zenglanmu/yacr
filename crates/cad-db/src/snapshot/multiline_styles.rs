
    #[test]
    fn multiline_styles_round_trip_and_are_opt_in() {
        let database = DrawingDatabaseBuilder::new(DatabaseId(9))
            .finish()
            .expect("an empty database");
        let default_snapshot = snapshot_of(&database, Revision(0));
        let variables = default_snapshot
            .header
            .variables
            .as_object()
            .expect("variables object");
        assert!(
            !variables.contains_key("multiline_styles"),
            "the default STANDARD table writes no block"
        );
        let loaded = DrawingDatabase::from_snapshot(&default_snapshot).expect("default decode");
        assert_eq!(
            loaded.multiline_styles(),
            &crate::DocumentMultilineStyles::default()
        );
        assert_eq!(loaded.multiline_styles().current().name, "STANDARD");
        assert_eq!(loaded.multiline_styles().current().spacing, 1.0);

        let table = crate::DocumentMultilineStyles::new(
            vec![
                crate::MultilineStyleEntry {
                    name: "STANDARD".into(),
                    spacing: 1.0,
                },
                crate::MultilineStyleEntry {
                    name: "WALL".into(),
                    spacing: 2.5,
                },
            ],
            1,
        )
        .expect("table");
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
        builder
            .set_multiline_styles(table.clone())
            .expect("style seed");
        let database = builder.finish().expect("database");
        let snapshot = snapshot_of(&database, Revision(2));
        let block = snapshot
            .header
            .variables
            .get("multiline_styles")
            .and_then(Value::as_object)
            .expect("multiline_styles block");
        assert_eq!(block["current"], Value::from("WALL"));
        let rows = block["styles"].as_array().expect("style rows");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["name"], Value::from("STANDARD"));
        assert_eq!(rows[1]["name"], Value::from("WALL"));
        assert_eq!(rows[1]["spacing"], encode_f64_value(2.5));

        let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
        assert_eq!(loaded.multiline_styles(), &table);
        assert_eq!(loaded.multiline_styles().current().name, "WALL");
    }

    #[test]
    fn multiline_styles_decode_strictly_and_default_the_current_row() {
        let mut partial = snapshot_of(&fixture(), Revision(1));
        // No `current` key: the first stored row is the current one.
        partial.header.variables["multiline_styles"] = serde_json::json!({
            "styles": [
                {"name": "STANDARD", "spacing": 1.0},
                {"name": "WALL", "spacing": 2.5}
            ]
        });
        let loaded = DrawingDatabase::from_snapshot(&partial).expect("rows without current");
        assert_eq!(loaded.multiline_styles().styles().len(), 2);
        assert_eq!(loaded.multiline_styles().current().name, "STANDARD");
        // `null` is the same as an absent block (a hand-written archive).
        let mut nulled = snapshot_of(&fixture(), Revision(1));
        nulled.header.variables["multiline_styles"] = Value::Null;
        let loaded = DrawingDatabase::from_snapshot(&nulled).expect("null block");
        assert_eq!(
            loaded.multiline_styles(),
            &crate::DocumentMultilineStyles::default()
        );

        let base = snapshot_of(&fixture(), Revision(1));
        let too_many: Vec<Value> = (0..=crate::MULTILINE_STYLE_CAP)
            .map(|index| serde_json::json!({"name": format!("S{index}"), "spacing": 1.0}))
            .collect();
        let cases: Vec<(&str, Value)> = vec![
            (
                "unknown key in multiline_styles",
                serde_json::json!({
                    "styles": [{"name": "A", "spacing": 1.0}],
                    "future_field": 1
                }),
            ),
            ("empty table", serde_json::json!({"styles": []})),
            ("missing styles", serde_json::json!({"current": "A"})),
            (
                "duplicate name",
                serde_json::json!({
                    "styles": [
                        {"name": "A", "spacing": 1.0},
                        {"name": "a", "spacing": 2.0}
                    ]
                }),
            ),
            (
                "empty name",
                serde_json::json!({"styles": [{"name": "  ", "spacing": 1.0}]}),
            ),
            (
                "untrimmed name",
                serde_json::json!({"styles": [{"name": " A", "spacing": 1.0}]}),
            ),
            (
                "non-positive spacing",
                serde_json::json!({"styles": [{"name": "A", "spacing": 0.0}]}),
            ),
            (
                "unknown current name",
                serde_json::json!({
                    "current": "NONE",
                    "styles": [{"name": "A", "spacing": 1.0}]
                }),
            ),
            ("row is not an object", serde_json::json!({"styles": ["A"]})),
            ("over the cap", serde_json::json!({"styles": too_many})),
        ];
        for (description, block) in cases {
            let mut snapshot = base.clone();
            snapshot.header.variables["multiline_styles"] = block;
            let error = DrawingDatabase::from_snapshot(&snapshot)
                .expect_err(&format!("{description} must be refused"));
            assert_eq!(
                error.marker,
                cad_domain::ymodel::markers::INVALID_DOCUMENT,
                "{description}: {}",
                error.detail
            );
        }
    }

    #[test]
    fn an_absent_field_or_key_inside_the_settings_blocks_is_the_default() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
        builder
            .set_file_settings(crate::DocumentFileSettings::default())
            .expect("default seed");
        let database = builder.finish().expect("database");
        let mut snapshot = snapshot_of(&database, Revision(1));
        // A hand-written / partial block carries only the non-default field
        // and still decodes with every other field at its default.
        snapshot.header.variables["file_settings"] =
            serde_json::json!({"grid": true, "snap_unit": 2.5});
        snapshot.header.variables["named_ucs"] = Value::Null;
        let loaded = DrawingDatabase::from_snapshot(&snapshot).expect("partial block decodes");
        assert!(loaded.file_settings().grid);
        assert_eq!(loaded.file_settings().snap_unit, 2.5);
        assert_eq!(loaded.file_settings().text_size, crate::DEFAULT_TEXT_SIZE);
        assert_eq!(
            loaded.file_settings().wipeout_frame,
            crate::DEFAULT_WIPEOUT_FRAME
        );
        assert_eq!(loaded.file_settings().current_color, 256);
        assert!(loaded.named_ucs().is_empty());
    }

    #[test]
    fn file_settings_and_named_ucs_are_strict_in_both_directions() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
        builder
            .set_file_settings(crate::DocumentFileSettings {
                snap_unit: 2.5,
                ..crate::DocumentFileSettings::default()
            })
            .expect("seed");
        let database = builder.finish().expect("database");
        let base = snapshot_of(&database, Revision(1));

        type HeaderMutation = Box<dyn Fn(&mut DocumentHeader)>;
        let cases: Vec<(&str, HeaderMutation)> = vec![
            (
                "unknown key in file_settings",
                Box::new(|header| {
                    header.variables["file_settings"]["future_field"] = Value::from(1);
                }),
            ),
            (
                "wrong type in file_settings",
                Box::new(|header| {
                    header.variables["file_settings"]["grid"] = Value::from("yes");
                }),
            ),
            (
                "invalid snap_unit",
                Box::new(|header| {
                    header.variables["file_settings"]["snap_unit"] = Value::from(0.0);
                }),
            ),
            (
                "invalid wipeout_frame",
                Box::new(|header| {
                    header.variables["file_settings"]["wipeout_frame"] = Value::from(3);
                }),
            ),
            (
                "invalid cecolor",
                Box::new(|header| {
                    header.variables["file_settings"]["cecolor"] = Value::from(300);
                }),
            ),
            (
                "malformed named_ucs plane",
                Box::new(|header| {
                    header.variables["named_ucs"] = serde_json::json!([{
                        "name": "Bad",
                        "origin": {"x": 0.0, "y": 0.0, "z": 0.0},
                        "x_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                        "y_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                        "z_axis": {"x": 0.0, "y": 0.0, "z": 1.0}
                    }]);
                }),
            ),
            (
                "named_ucs z_axis mismatch",
                Box::new(|header| {
                    header.variables["named_ucs"] = serde_json::json!([{
                        "name": "Bad",
                        "origin": {"x": 0.0, "y": 0.0, "z": 0.0},
                        "x_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                        "y_axis": {"x": 0.0, "y": 1.0, "z": 0.0},
                        "z_axis": {"x": 0.0, "y": 0.0, "z": -1.0}
                    }]);
                }),
            ),
            (
                "duplicate named_ucs",
                Box::new(|header| {
                    header.variables["named_ucs"] = serde_json::json!([
                        {
                            "name": "Wall",
                            "origin": {"x": 0.0, "y": 0.0, "z": 0.0},
                            "x_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                            "y_axis": {"x": 0.0, "y": 1.0, "z": 0.0},
                            "z_axis": {"x": 0.0, "y": 0.0, "z": 1.0}
                        },
                        {
                            "name": "wall",
                            "origin": {"x": 0.0, "y": 0.0, "z": 0.0},
                            "x_axis": {"x": 1.0, "y": 0.0, "z": 0.0},
                            "y_axis": {"x": 0.0, "y": 1.0, "z": 0.0},
                            "z_axis": {"x": 0.0, "y": 0.0, "z": 1.0}
                        }
                    ]);
                }),
            ),
            (
                "flow_layout identifier in cvport",
                Box::new(|header| {
                    header.variables["file_settings"]["cvport"] =
                        serde_json::json!([{"layout": 7, "index": 0}]);
                }),
            ),
        ];
        for (description, mutate) in cases {
            let mut snapshot = base.clone();
            mutate(&mut snapshot.header);
            let error = DrawingDatabase::from_snapshot(&snapshot)
                .expect_err(&format!("{description} must be refused"));
            assert_eq!(
                error.marker,
                cad_domain::ymodel::markers::INVALID_DOCUMENT,
                "{description}: {}",
                error.detail
            );
        }
    }
