
/// The Batch A3 DIMSTYLE fields (minor 75) are additive row keys: a default row
/// omits them, a pre-75 row decodes to the pinned defaults, and a present value
/// is strictly validated (positive finite factors, sane linetype tokens and
/// suffixes) instead of being laundered into range.
#[test]
fn dim_style_batch_a3_fields_are_additive_and_strictly_validated() {
    const A3: [&str; 7] = [
        "annotative",
        "ext_line1_linetype",
        "ext_line2_linetype",
        "sub_units_factor",
        "sub_unit_suffix",
        "alt_sub_units_factor",
        "alt_sub_unit_suffix",
    ];
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(9));
    let mut style = DimStyle::standard_metric(DimStyleId(1));
    style.name = "A3".into();
    style.annotative = true;
    style.ext_line1_linetype = "DASHED".into();
    style.ext_line2_linetype = "CENTER".into();
    style.sub_units_factor = 10.0;
    style.sub_unit_suffix = "cm".into();
    style.alt_sub_units_factor = 25.4;
    style.alt_sub_unit_suffix = "in".into();
    b.insert_dim_style(style).unwrap();
    let db = b.finish().unwrap();
    let tables = encode(&db).unwrap();
    let rows = tables.get(TableKind::DimStyles).expect("dimstyle rows");
    let row_named = |name: &str| {
        rows.iter()
            .find(|row| row["name"] == name)
            .expect("the named dimstyle row")
            .as_object()
            .expect("a row object")
    };
    let row_a3 = row_named("A3");
    for key in A3 {
        assert!(row_a3.contains_key(key), "{key} is written for a non-default row");
    }
    let row_standard = row_named("Standard");
    for key in A3 {
        assert!(!row_standard.contains_key(key), "{key} is omitted at its default");
    }
    let decoded = decode(&tables).unwrap();
    let back = decoded.dim_styles.get(&DimStyleId(1)).expect("A3");
    assert!(back.annotative);
    assert_eq!(back.ext_line1_linetype, "DASHED");
    assert_eq!(back.ext_line2_linetype, "CENTER");
    assert_eq!(back.sub_units_factor, 10.0);
    assert_eq!(back.sub_unit_suffix, "cm");
    assert_eq!(back.alt_sub_units_factor, 25.4);
    assert_eq!(back.alt_sub_unit_suffix, "in");

    // An archive written before the A3 keys existed decodes to the defaults.
    let mut older = tables.clone();
    let mut older_rows = older.get(TableKind::DimStyles).expect("rows").to_vec();
    for row in &mut older_rows {
        let object = row.as_object_mut().expect("a row object");
        if object.get("name").and_then(Value::as_str) == Some("A3") {
            for key in A3 {
                object.remove(key);
            }
        }
    }
    older.set(TableKind::DimStyles, older_rows);
    let decoded = decode(&older).expect("a pre-75 row decodes");
    let back = decoded.dim_styles.get(&DimStyleId(1)).expect("A3");
    assert!(!back.annotative);
    assert_eq!(back.ext_line1_linetype, "ByBlock");
    assert_eq!(back.ext_line2_linetype, "ByBlock");
    assert_eq!(back.sub_units_factor, 100.0);
    assert_eq!(back.sub_unit_suffix, "");
    assert_eq!(back.alt_sub_units_factor, 100.0);
    assert_eq!(back.alt_sub_unit_suffix, "");

    // A present A3 value must satisfy the stored range/grammar.
    for (key, bad, needle) in [
        ("sub_units_factor", Value::from(0.0), "sub_units_factor"),
        ("sub_units_factor", Value::from(-1.0), "sub_units_factor"),
        (
            "sub_units_factor",
            serde_json::json!({"$f64": "nan"}),
            "sub_units_factor",
        ),
        (
            "alt_sub_units_factor",
            Value::from(0.0),
            "alt_sub_units_factor",
        ),
        ("ext_line1_linetype", Value::from(""), "ext_line1_linetype"),
        (
            "ext_line1_linetype",
            Value::from(" ByBlock"),
            "ext_line1_linetype",
        ),
        (
            "ext_line2_linetype",
            Value::from("line\nbreak"),
            "ext_line2_linetype",
        ),
        ("sub_unit_suffix", Value::from("cm\t"), "sub_unit_suffix"),
    ] {
        let mut broken = tables.clone();
        let mut broken_rows = broken.get(TableKind::DimStyles).expect("rows").to_vec();
        broken_rows
            .iter_mut()
            .find(|row| row["name"] == "A3")
            .expect("the A3 row")
            .as_object_mut()
            .expect("a row object")
            .insert(key.to_string(), bad);
        broken.set(TableKind::DimStyles, broken_rows);
        let error = decode(&broken).expect_err("an invalid A3 value is refused");
        assert!(error.detail.contains(needle), "{}", error.detail);
    }
}

#[test]
fn plot_device_and_style_names_are_sparse_optional_row_fields() {
    let record = |device: Option<&str>, style: Option<&str>| PlotSettingsRecord {
        layout: LayoutId(1),
        paper_size_name: "ISO_A4".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: PlotMargins::default(),
        rotation: PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: PlotType::Layout,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: device.map(str::to_string),
        plot_style_sheet: style.map(str::to_string),
        page_setup_name: None,
        provenance: PlotProvenance::Imported,
    };
    let encode_one = |record: PlotSettingsRecord| {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports: vec![],
        })
        .unwrap();
        b.set_plot_settings(record).unwrap();
        encode(&b.finish().unwrap()).unwrap()
    };

    // Non-default names are written and round-trip verbatim.
    let tables = encode_one(record(Some("DWG To PDF.pc3"), Some("monochrome.ctb")));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert_eq!(rows[0]["device_name"], "DWG To PDF.pc3");
    assert_eq!(rows[0]["plot_style_sheet"], "monochrome.ctb");
    let decoded = decode(&tables).unwrap();
    let plot = &decoded.plot_settings[&LayoutId(1)];
    assert_eq!(plot.device_name.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(plot.plot_style_sheet.as_deref(), Some("monochrome.ctb"));

    // One name alone writes only its own key.
    let tables = encode_one(record(None, Some("acad.ctb")));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert!(rows[0].get("device_name").is_none());
    assert_eq!(rows[0]["plot_style_sheet"], "acad.ctb");

    // Defaults omit both keys (a pre-66 row decodes to None, never a guess).
    let tables = encode_one(record(None, None));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert!(rows[0].get("device_name").is_none());
    assert!(rows[0].get("plot_style_sheet").is_none());
    let decoded = decode(&tables).unwrap();
    let plot = &decoded.plot_settings[&LayoutId(1)];
    assert_eq!(plot.device_name, None);
    assert_eq!(plot.plot_style_sheet, None);

    // A present name must be a non-empty string: an empty one and a non-string
    // are malformed rows, refused instead of silently dropped.
    for (key, value) in [("device_name", Value::from("")), ("plot_style_sheet", Value::from("  "))] {
        let mut bad = tables.clone();
        let mut rows = bad.get(TableKind::PlotSettings).unwrap().to_vec();
        rows[0].as_object_mut().unwrap().insert(key.into(), value);
        bad.set(TableKind::PlotSettings, rows);
        decode(&bad).expect_err("empty plot name must be refused");
    }
    for (key, value) in [("device_name", Value::from(7)), ("plot_style_sheet", Value::Bool(true))] {
        let mut bad = tables.clone();
        let mut rows = bad.get(TableKind::PlotSettings).unwrap().to_vec();
        rows[0].as_object_mut().unwrap().insert(key.into(), value);
        bad.set(TableKind::PlotSettings, rows);
        decode(&bad).expect_err("non-string plot name must be refused");
    }
}

#[test]
fn the_page_setup_binding_is_a_sparse_strictly_validated_plot_row_field() {
    let record = |bound: Option<&str>| PlotSettingsRecord {
        layout: LayoutId(1),
        paper_size_name: "ISO_A4".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: PlotMargins::default(),
        rotation: PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: PlotType::Layout,
        paper_units: PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: bound.map(str::to_string),
        provenance: PlotProvenance::Imported,
    };
    let encode_one = |record: PlotSettingsRecord| {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet".into(),
            viewports: vec![],
        })
        .unwrap();
        b.set_plot_settings(record).unwrap();
        encode(&b.finish().unwrap()).unwrap()
    };

    // A binding is written and round-trips verbatim.
    let tables = encode_one(record(Some("Plot A3")));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert_eq!(rows[0]["page_setup_name"], "Plot A3");
    let decoded = decode(&tables).unwrap();
    assert_eq!(
        decoded.plot_settings[&LayoutId(1)].page_setup_name.as_deref(),
        Some("Plot A3")
    );

    // Default omits the key (a pre-75 row decodes to no binding).
    let tables = encode_one(record(None));
    let rows = tables.get(TableKind::PlotSettings).unwrap();
    assert!(rows[0].get("page_setup_name").is_none());
    let decoded = decode(&tables).unwrap();
    assert_eq!(decoded.plot_settings[&LayoutId(1)].page_setup_name, None);

    // Empty, untrimmed, control-bearing and non-string values are refused.
    for value in [
        Value::from(""),
        Value::from("  "),
        Value::from(" Plot A3"),
        Value::from("Plot\tA3"),
        Value::from(7),
    ] {
        let mut bad = tables.clone();
        let mut rows = bad.get(TableKind::PlotSettings).unwrap().to_vec();
        rows[0]
            .as_object_mut()
            .unwrap()
            .insert("page_setup_name".into(), value);
        bad.set(TableKind::PlotSettings, rows);
        decode(&bad).expect_err("a malformed page_setup_name is refused");
    }
}
