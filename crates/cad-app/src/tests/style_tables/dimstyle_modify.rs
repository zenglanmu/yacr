
#[test]
fn dimstyle_modify_writes_the_extended_variables() {
    // `style_app` owns the `PART` block and both symbolic lineweight tokens.
    let (mut app, mut session) = style_app();
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("DIMLTYPE".into(), "ByLayer".into()),
                ("DIMLWD".into(), "0.35".into()),
                ("DIMLWE".into(), "ByBlock".into()),
                ("DIMTFAC".into(), "1.5".into()),
                ("DIMFRAC".into(), "2".into()),
                ("DIMARCSYM".into(), "1".into()),
                ("DIMBLK1".into(), "part".into()),
                ("DIMBLK2".into(), "".into()),
                ("DIMLDRBLK".into(), "PART".into()),
            ],
        },
    )
    .expect("DIMSTYLE MODIFY extended variables");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("the Standard row");
    assert_eq!(row.dim_line_linetype(), "ByLayer");
    assert_eq!(row.dim_line_lineweight(), "0.35");
    assert_eq!(row.ext_line_lineweight(), "ByBlock");
    assert_eq!(row.text_fraction_scale(), 1.5);
    assert_eq!(row.fraction_format(), 2);
    assert_eq!(row.arc_length_symbol(), 1);
    assert_eq!(row.arrow_block_1(), "PART");
    assert_eq!(
        row.arrow_block_2(),
        "",
        "the empty name is the built-in arrow"
    );
    assert_eq!(row.leader_arrow_block(), "PART");

    // A named linetype resolves through the drawing's real table and is stored
    // with the table's own spelling.
    let (mut app, mut session) = linetype_app();
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMLTYPE".into(), "dashed".into())],
        },
    )
    .expect("DIMLTYPE resolves a named linetype");
    assert_eq!(
        drawing(&app)
            .dim_style_by_name("Standard")
            .expect("Standard")
            .dim_line_linetype(),
        "DASHED"
    );
}

#[test]
fn extended_dimstyle_refusals_are_named_and_write_nothing() {
    let (mut app, mut session) = style_app();
    let before = drawing(&app)
        .dim_style_by_name("Standard")
        .cloned()
        .expect("Standard");
    let start = revision(&app);
    let depth = undo_depth(&app);
    for (field, value, code) in [
        ("DIMLTYPE", "NoSuchLinetype", "dimstyle.unknown_linetype"),
        ("DIMLWD", "0.37", "dimstyle.value_lineweight"),
        ("DIMLWE", "wide", "dimstyle.value_lineweight"),
        ("DIMTFAC", "0", "dimstyle.value_range"),
        ("DIMTFAC", "NaN", "dimstyle.value_number"),
        ("DIMFRAC", "5", "dimstyle.value_range"),
        ("DIMARCSYM", "3", "dimstyle.value_range"),
        ("DIMBLK1", "NoSuchBlock", "dimstyle.unknown_block"),
        ("DIMLDRBLK", "NoSuchBlock", "dimstyle.unknown_block"),
    ] {
        let error = dimstyle_command(
            &mut app,
            &mut session,
            DimStyleCommand::Modify {
                name: "Standard".into(),
                assignments: vec![(field.into(), value.into())],
            },
        )
        .expect_err("named refusal");
        assert!(
            format!("{error}").contains(code),
            "{field}={value} should refuse with {code}: {error}"
        );
        assert_eq!(revision(&app), start, "{field}: no revision");
        assert_eq!(undo_depth(&app), depth, "{field}: no undo step");
        assert_eq!(
            drawing(&app).dim_style_by_name("Standard").cloned(),
            Some(before.clone()),
            "{field}: the row is unchanged"
        );
    }
    // `DIMTFAC NaN` parses as a finite-check refusal, never as `f64::NAN`.
    let error = dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMTFAC".into(), "inf".into())],
        },
    )
    .expect_err("non-finite refusal");
    assert!(
        format!("{error}").contains("dimstyle.value_number"),
        "{error}"
    );
}

#[test]
fn dimstyle_modify_stores_negative_lfac_gap_and_all_dimzin_bits() {
    // The Dimension Style Modify form maps "Apply to layout dimensions only"
    // to a negative DIMLFAC, "Draw frame around text" to a negative DIMGAP,
    // the four zero-suppression checkboxes to the official DIMZIN values
    // (leading 4, trailing 8, and the 0..=3 feet/inch combination), and the
    // prefix/suffix pair to one `prefix<>suffix` DIMPOST template. The table
    // write accepts and preserves each of those stored forms.
    let (mut app, mut session) = style_app();
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("DIMLFAC".into(), "-2.5".into()),
                ("DIMGAP".into(), "-0.75".into()),
                ("DIMZIN".into(), "15".into()),
                ("DIMPOST".into(), "R<> mm".into()),
            ],
        },
    )
    .expect("negative DIMLFAC/DIMGAP and combined DIMZIN bits are stored");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("the Standard row");
    assert_eq!(row.linear_factor, -2.5);
    assert_eq!(row.text_gap, -0.75);
    assert_eq!(row.zero_suppression, 15);
    assert_eq!(row.postfix, "R<> mm");

    // Every individual bit combination the four checkboxes can produce is
    // admitted (0 feet = 1, 0 inches = 2, leading = 4, trailing = 8).
    for bits in [0_i16, 1, 2, 4, 8, 5, 12, 15] {
        dimstyle_command(
            &mut app,
            &mut session,
            DimStyleCommand::Modify {
                name: "Standard".into(),
                assignments: vec![("DIMZIN".into(), bits.to_string())],
            },
        )
        .expect("one DIMZIN bit combination");
        assert_eq!(
            drawing(&app)
                .dim_style_by_name("Standard")
                .expect("Standard")
                .zero_suppression,
            bits
        );
    }
}

#[test]
fn dimstyle_modify_writes_all_twelve_batch_a1_variables_and_aliases() {
    let (mut app, mut session) = style_app();
    let start_revision = revision(&app);
    let start_depth = undo_depth(&app);
    // Variable-name spelling for all 12 Batch A1 (minor 71) fields.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("DIMFXLON".into(), "ON".into()),
                ("DIMFXL".into(), "2.5".into()),
                ("DIMJOGANG".into(), "60".into()),
                ("DIMTFILL".into(), "2".into()),
                ("DIMTFILLCLR".into(), "3".into()),
                ("DIMTXTDIRECTION".into(), "ON".into()),
                ("DIMSOXD".into(), "ON".into()),
                ("DIMTMOVE".into(), "2".into()),
                ("DIMUPT".into(), "ON".into()),
                ("DIMAUNIT".into(), "3".into()),
                ("DIMADEC".into(), "-1".into()),
                ("DIMAZIN".into(), "3".into()),
            ],
        },
    )
    .expect("all 12 Batch A1 variables are writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(row.fixed_length_ext);
    assert!((row.fixed_length_ext_length - 2.5).abs() < 1e-12);
    assert!((row.radius_jog_angle - 60.0).abs() < 1e-12);
    assert_eq!(row.text_fill, 2);
    assert_eq!(row.text_fill_color, 3);
    assert!(row.text_direction);
    assert!(row.suppress_outside_arrows);
    assert_eq!(row.text_move, 2);
    assert!(row.place_text_manually);
    assert_eq!(row.angular_unit_format, 3);
    assert_eq!(row.angular_decimals, -1);
    assert_eq!(row.angular_zero_suppression, 3);
    assert_eq!(revision(&app), Revision(start_revision.0 + 1));
    assert_eq!(undo_depth(&app), start_depth + 1);

    // Stored-field-name spelling.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("fixed_length_ext".into(), "OFF".into()),
                ("fixed_length_ext_length".into(), "1.5".into()),
                ("radius_jog_angle".into(), "45".into()),
                ("text_fill".into(), "1".into()),
                ("text_fill_color".into(), "256".into()),
                ("text_direction".into(), "OFF".into()),
                ("suppress_outside_arrows".into(), "OFF".into()),
                ("text_move".into(), "0".into()),
                ("place_text_manually".into(), "OFF".into()),
                ("angular_unit_format".into(), "0".into()),
                ("angular_decimals".into(), "0".into()),
                ("angular_zero_suppression".into(), "0".into()),
            ],
        },
    )
    .expect("field-name aliases are writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(!row.fixed_length_ext);
    assert!((row.fixed_length_ext_length - 1.5).abs() < 1e-12);
    assert!((row.radius_jog_angle - 45.0).abs() < 1e-12);
    assert_eq!(row.text_fill, 1);
    assert_eq!(row.text_fill_color, 256);
    assert!(!row.text_direction);
    assert!(!row.suppress_outside_arrows);
    assert_eq!(row.text_move, 0);
    assert!(!row.place_text_manually);
    assert_eq!(row.angular_unit_format, 0);
    assert_eq!(row.angular_decimals, 0);
    assert_eq!(row.angular_zero_suppression, 0);

    // DXF group-code aliases (290/49/50/69/70/295/175/279/288/275/179/79).
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("290".into(), "ON".into()),
                ("49".into(), "3".into()),
                ("50".into(), "90".into()),
                ("69".into(), "2".into()),
                ("70".into(), "7".into()),
                ("295".into(), "ON".into()),
                ("175".into(), "ON".into()),
                ("279".into(), "1".into()),
                ("288".into(), "ON".into()),
                ("275".into(), "1".into()),
                ("179".into(), "8".into()),
                ("79".into(), "1".into()),
            ],
        },
    )
    .expect("DXF group-code aliases are writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(row.fixed_length_ext);
    assert!((row.fixed_length_ext_length - 3.0).abs() < 1e-12);
    assert!((row.radius_jog_angle - 90.0).abs() < 1e-12);
    assert_eq!(row.text_fill, 2);
    assert_eq!(row.text_fill_color, 7);
    assert!(row.text_direction);
    assert!(row.suppress_outside_arrows);
    assert_eq!(row.text_move, 1);
    assert!(row.place_text_manually);
    assert_eq!(row.angular_unit_format, 1);
    assert_eq!(row.angular_decimals, 8);
    assert_eq!(row.angular_zero_suppression, 1);

    // Out-of-range values are refused by name, never clamped, and write
    // nothing (no revision, no undo step).
    let before = row.clone();
    let refusal_revision = revision(&app);
    let refusal_depth = undo_depth(&app);
    for (field, value, code) in [
        ("DIMFXL", "0", "dimstyle.value_range"),
        ("DIMJOGANG", "4.9", "dimstyle.value_range"),
        ("DIMJOGANG", "90.1", "dimstyle.value_range"),
        ("DIMTFILL", "3", "dimstyle.value_range"),
        ("DIMTFILLCLR", "257", "dimstyle.value_range"),
        ("DIMTFILLCLR", "-1", "dimstyle.value_range"),
        ("DIMTMOVE", "3", "dimstyle.value_range"),
        ("DIMAUNIT", "4", "dimstyle.value_range"),
        ("DIMADEC", "-2", "dimstyle.value_range"),
        ("DIMADEC", "9", "dimstyle.value_range"),
        ("DIMAZIN", "4", "dimstyle.value_range"),
        ("DIMFXLON", "maybe", "dimstyle.value_boolean"),
        ("DIMUPT", "2", "dimstyle.value_boolean"),
    ] {
        let error = dimstyle_command(
            &mut app,
            &mut session,
            DimStyleCommand::Modify {
                name: "Standard".into(),
                assignments: vec![(field.into(), value.into())],
            },
        )
        .unwrap_err();
        assert!(
            format!("{error}").contains(code),
            "{field}={value}: expected {code}, got {error}"
        );
        assert_eq!(
            drawing(&app)
                .dim_style_by_name("Standard")
                .expect("Standard"),
            &before,
            "{field}={value} must not alter the stored row or clamp the value"
        );
        assert_eq!(
            revision(&app),
            refusal_revision,
            "refusal bumps no revision"
        );
        assert_eq!(undo_depth(&app), refusal_depth, "refusal records no undo");
    }
}
