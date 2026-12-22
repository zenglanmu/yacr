//! `DIMSTYLE MODIFY` grammar tests for the stored-only Batch A3 fields
//! (minor 75): Annotative, extension-line linetypes and sub-units — variable
//! names, stored-field names, DXF group-code aliases, strict ranges, the
//! annotative/DIMSCALE consistency rule and atomic refusal.

use super::*;

#[test]
fn dimstyle_modify_writes_the_batch_a3_variables_and_aliases() {
    let (mut app, mut session) = style_app();
    let start_revision = revision(&app);
    let start_depth = undo_depth(&app);
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("DIMANNO".into(), "OFF".into()),
                ("DIMLTEX1".into(), "ByLayer".into()),
                ("DIMLTEX2".into(), "ByBlock".into()),
                ("DIMTMZF".into(), "10".into()),
                ("DIMTMZS".into(), "cm".into()),
                ("DIMALTMZF".into(), "25.4".into()),
                ("DIMALTMZS".into(), "in".into()),
            ],
        },
    )
    .expect("all Batch A3 variables are writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(!row.annotative);
    assert_eq!(row.ext_line1_linetype, "ByLayer");
    assert_eq!(row.ext_line2_linetype, "ByBlock");
    assert!((row.sub_units_factor - 10.0).abs() < 1e-12);
    assert_eq!(row.sub_unit_suffix, "cm");
    assert!((row.alt_sub_units_factor - 25.4).abs() < 1e-12);
    assert_eq!(row.alt_sub_unit_suffix, "in");
    assert_eq!(revision(&app), Revision(start_revision.0 + 1));
    assert_eq!(undo_depth(&app), start_depth + 1);

    // Stored-field-name spelling. `annotative` ON also drives DIMSCALE to 0.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("annotative".into(), "ON".into()),
                ("ext_line1_linetype".into(), "ByBlock".into()),
                ("ext_line2_linetype".into(), "ByLayer".into()),
                ("sub_units_factor".into(), "100".into()),
                ("sub_unit_suffix".into(), "".into()),
                ("alt_sub_units_factor".into(), "100".into()),
                ("alt_sub_unit_suffix".into(), "".into()),
            ],
        },
    )
    .expect("field-name aliases are writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(row.annotative);
    assert_eq!(row.scale, 0.0, "annotative forces DIMSCALE 0");
    assert_eq!(row.ext_line1_linetype, "ByBlock");
    assert_eq!(row.ext_line2_linetype, "ByLayer");
    assert!((row.sub_units_factor - 100.0).abs() < 1e-12);
    assert_eq!(row.sub_unit_suffix, "");
    assert!((row.alt_sub_units_factor - 100.0).abs() < 1e-12);
    assert_eq!(row.alt_sub_unit_suffix, "");

    // DXF group-code aliases (346/347 for DIMLTEX1/2, 40 for DIMSCALE).
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("346".into(), "ByLayer".into()),
                ("347".into(), "ByBlock".into()),
                ("40".into(), "0".into()),
            ],
        },
    )
    .expect("DXF group-code aliases are writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert_eq!(row.ext_line1_linetype, "ByLayer");
    assert_eq!(row.ext_line2_linetype, "ByBlock");
    assert_eq!(row.scale, 0.0);

    // A named LTYPE token resolves to the drawing's canonical linetype name;
    // an unknown name is refused by name and writes nothing.
    let (mut app, mut session) = linetype_app();
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("DIMLTEX1".into(), "DASHED".into()),
                ("DIMLTEX2".into(), "dashed".into()),
            ],
        },
    )
    .expect("the drawing's linetype name is writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .cloned()
        .expect("Standard");
    assert_eq!(row.ext_line1_linetype, "DASHED");
    assert_eq!(row.ext_line2_linetype, "DASHED");
    let before = row.clone();
    let refusal_revision = revision(&app);
    let refusal_depth = undo_depth(&app);
    let error = dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMLTEX1".into(), "NOPE".into())],
        },
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimstyle.unknown_linetype"),
        "{error}"
    );
    assert_eq!(
        drawing(&app)
            .dim_style_by_name("Standard")
            .expect("Standard"),
        &before
    );
    assert_eq!(revision(&app), refusal_revision);
    assert_eq!(undo_depth(&app), refusal_depth);
}

#[test]
fn dimscale_zero_is_scale_to_layout_and_annotative_forces_zero() {
    let (mut app, mut session) = style_app();
    // DIMSCALE 0 is "scale dimensions to layout" and does not turn annotative
    // on. resolved() keeps its positive fallback of 1.0, so the display sizes
    // do not collapse.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMSCALE".into(), "0".into())],
        },
    )
    .expect("DIMSCALE 0 is allowed");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert_eq!(row.scale, 0.0);
    assert!(!row.annotative, "DIMSCALE 0 does not turn annotative on");
    let resolved = drawing(&app)
        .resolve_dim_style("Standard")
        .expect("resolved Standard");
    assert!(
        (resolved.text_height - 2.5).abs() < 1e-12,
        "DIMSCALE 0 falls back to the positive 1.0 scale for display"
    );

    // Setting DIMANNO ON on its own moves a non-zero DIMSCALE to 0.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMSCALE".into(), "2".into())],
        },
    )
    .expect("positive DIMSCALE without annotative");
    let depth = undo_depth(&app);
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMANNO".into(), "ON".into())],
        },
    )
    .expect("DIMANNO ON alone is consistent");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(row.annotative);
    assert_eq!(row.scale, 0.0, "annotative forces DIMSCALE to 0");
    assert_eq!(undo_depth(&app), depth + 1);

    // DIMANNO ON together with an explicit DIMSCALE 0 is consistent.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("DIMANNO".into(), "ON".into()),
                ("DIMSCALE".into(), "0".into()),
            ],
        },
    )
    .expect("annotative with DIMSCALE 0");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(row.annotative);
    assert_eq!(row.scale, 0.0);

    // Turning annotative off allows a positive DIMSCALE again.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("DIMANNO".into(), "OFF".into()),
                ("DIMSCALE".into(), "2".into()),
            ],
        },
    )
    .expect("non-annotative with positive DIMSCALE");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(!row.annotative);
    assert_eq!(row.scale, 2.0);
}

#[test]
fn annotative_with_nonzero_dimscale_is_refused_without_writes() {
    let (mut app, mut session) = style_app();
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMSCALE".into(), "2".into())],
        },
    )
    .expect("positive DIMSCALE baseline");
    let before = drawing(&app)
        .dim_style_by_name("Standard")
        .cloned()
        .expect("Standard");
    let refusal_revision = revision(&app);
    let refusal_depth = undo_depth(&app);
    for assignments in [
        vec![
            ("DIMANNO".into(), "ON".into()),
            ("DIMSCALE".into(), "2".into()),
        ],
        vec![
            ("DIMSCALE".into(), "2".into()),
            ("DIMANNO".into(), "ON".into()),
        ],
    ] {
        let error = dimstyle_command(
            &mut app,
            &mut session,
            DimStyleCommand::Modify {
                name: "Standard".into(),
                assignments,
            },
        )
        .unwrap_err();
        assert!(
            format!("{error}").contains("dimstyle.annotative_requires_zero_scale"),
            "{error}"
        );
        assert_eq!(
            drawing(&app)
                .dim_style_by_name("Standard")
                .expect("Standard"),
            &before,
            "a refused annotative/DIMSCALE conflict must not write"
        );
        assert_eq!(revision(&app), refusal_revision);
        assert_eq!(undo_depth(&app), refusal_depth);
    }

    // Once annotative is stored with DIMSCALE 0, a lone positive DIMSCALE is
    // refused rather than silently repairing the row.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMANNO".into(), "ON".into())],
        },
    )
    .expect("annotative with DIMSCALE 0");
    let before = drawing(&app)
        .dim_style_by_name("Standard")
        .cloned()
        .expect("Standard");
    let refusal_revision = revision(&app);
    let refusal_depth = undo_depth(&app);
    let error = dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMSCALE".into(), "2".into())],
        },
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimstyle.annotative_requires_zero_scale"),
        "{error}"
    );
    assert_eq!(
        drawing(&app)
            .dim_style_by_name("Standard")
            .expect("Standard"),
        &before
    );
    assert_eq!(revision(&app), refusal_revision);
    assert_eq!(undo_depth(&app), refusal_depth);
}

#[test]
fn batch_a3_refusals_write_nothing() {
    let (mut app, mut session) = style_app();
    let before = drawing(&app)
        .dim_style_by_name("Standard")
        .cloned()
        .expect("Standard");
    let refusal_revision = revision(&app);
    let refusal_depth = undo_depth(&app);
    for (field, value, code) in [
        ("DIMTMZF", "0", "dimstyle.value_range"),
        ("DIMTMZF", "-1", "dimstyle.value_range"),
        ("DIMTMZF", "abc", "dimstyle.value_number"),
        ("DIMALTMZF", "0", "dimstyle.value_range"),
        ("DIMALTMZF", "-2", "dimstyle.value_range"),
        ("DIMANNO", "maybe", "dimstyle.value_boolean"),
        ("DIMLTEX1", "MISSING", "dimstyle.unknown_linetype"),
        ("DIMLTEX2", "MISSING", "dimstyle.unknown_linetype"),
        ("DIMTMZS", "a\tb", "dimstyle.value_text"),
        ("DIMALTMZS", "a\nb", "dimstyle.value_text"),
        ("DIMBREAK", "1", "dimstyle.unknown_field"),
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
            "{field}={value:?}: expected {code}, got {error}"
        );
        assert_eq!(
            drawing(&app)
                .dim_style_by_name("Standard")
                .expect("Standard"),
            &before,
            "{field}={value:?} must not alter the stored row"
        );
        assert_eq!(
            revision(&app),
            refusal_revision,
            "refusal bumps no revision"
        );
        assert_eq!(undo_depth(&app), refusal_depth, "refusal records no undo");
    }
}
