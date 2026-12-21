//! `DIMSTYLE MODIFY` grammar tests for the stored-only Batch A2 fields
//! (minor 73; Alternate Units + Tolerances): variable names, stored-field
//! names, DXF group-code aliases, strict ranges and atomic refusal.

use super::*;

#[test]
fn dimstyle_modify_writes_all_sixteen_batch_a2_variables_and_aliases() {
    let (mut app, mut session) = style_app();
    let start_revision = revision(&app);
    let start_depth = undo_depth(&app);
    // Variable-name spelling for all 16 Batch A2 (minor 73) fields.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("DIMALT".into(), "ON".into()),
                ("DIMALTU".into(), "3".into()),
                ("DIMALTD".into(), "4".into()),
                ("DIMALTF".into(), "25.4".into()),
                ("DIMALTRND".into(), "0.25".into()),
                ("DIMAPOST".into(), "mm".into()),
                ("DIMALTZ".into(), "12".into()),
                ("DIMTOL".into(), "ON".into()),
                ("DIMLIM".into(), "OFF".into()),
                ("DIMTDEC".into(), "4".into()),
                ("DIMTP".into(), "0.2".into()),
                ("DIMTM".into(), "0.1".into()),
                ("DIMTOLJ".into(), "2".into()),
                ("DIMTZIN".into(), "15".into()),
                ("DIMALTTD".into(), "5".into()),
                ("DIMALTTZ".into(), "8".into()),
            ],
        },
    )
    .expect("all 16 Batch A2 variables are writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(row.display_alternate_units);
    assert_eq!(row.alt_unit_format, 3);
    assert_eq!(row.alt_decimals, 4);
    assert!((row.alt_multiplier - 25.4).abs() < 1e-12);
    assert!((row.alt_round - 0.25).abs() < 1e-12);
    assert_eq!(row.alt_post, "mm");
    assert_eq!(row.alt_zero_suppression, 12);
    assert!(row.tolerance_generate);
    assert!(!row.tolerance_limits);
    assert_eq!(row.tolerance_decimals, 4);
    assert!((row.tolerance_upper - 0.2).abs() < 1e-12);
    assert!((row.tolerance_lower - 0.1).abs() < 1e-12);
    assert_eq!(row.tolerance_vertical, 2);
    assert_eq!(row.tolerance_zero_suppression, 15);
    assert_eq!(row.alt_tolerance_decimals, 5);
    assert_eq!(row.alt_tolerance_zero_suppression, 8);
    assert_eq!(revision(&app), Revision(start_revision.0 + 1));
    assert_eq!(undo_depth(&app), start_depth + 1);

    // Stored-field-name spelling.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("display_alternate_units".into(), "OFF".into()),
                ("alt_unit_format".into(), "2".into()),
                ("alt_decimals".into(), "3".into()),
                ("alt_multiplier".into(), "0.0394".into()),
                ("alt_round".into(), "0".into()),
                ("alt_post".into(), "".into()),
                ("alt_zero_suppression".into(), "0".into()),
                ("tolerance_generate".into(), "OFF".into()),
                ("tolerance_limits".into(), "ON".into()),
                ("tolerance_decimals".into(), "2".into()),
                ("tolerance_upper".into(), "0".into()),
                ("tolerance_lower".into(), "0".into()),
                ("tolerance_vertical".into(), "1".into()),
                ("tolerance_zero_suppression".into(), "8".into()),
                ("alt_tolerance_decimals".into(), "3".into()),
                ("alt_tolerance_zero_suppression".into(), "0".into()),
            ],
        },
    )
    .expect("field-name aliases are writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(!row.display_alternate_units);
    assert_eq!(row.alt_unit_format, 2);
    assert_eq!(row.alt_decimals, 3);
    assert!((row.alt_multiplier - 0.0394).abs() < 1e-12);
    assert_eq!(row.alt_round, 0.0);
    assert_eq!(row.alt_post, "");
    assert_eq!(row.alt_zero_suppression, 0);
    assert!(!row.tolerance_generate);
    assert!(row.tolerance_limits);
    assert_eq!(row.tolerance_decimals, 2);
    assert_eq!(row.tolerance_upper, 0.0);
    assert_eq!(row.tolerance_lower, 0.0);
    assert_eq!(row.tolerance_vertical, 1);
    assert_eq!(row.tolerance_zero_suppression, 8);
    assert_eq!(row.alt_tolerance_decimals, 3);
    assert_eq!(row.alt_tolerance_zero_suppression, 0);

    // DXF group-code aliases (170/273/171/143/148/4/285/71/72/272/47/48/
    // 283/284/274/286).
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![
                ("170".into(), "ON".into()),
                ("273".into(), "7".into()),
                ("171".into(), "6".into()),
                ("143".into(), "2.5".into()),
                ("148".into(), "0.5".into()),
                ("4".into(), "suffix".into()),
                ("285".into(), "4".into()),
                ("71".into(), "ON".into()),
                ("72".into(), "OFF".into()),
                ("272".into(), "5".into()),
                ("47".into(), "0.3".into()),
                ("48".into(), "0.05".into()),
                ("283".into(), "0".into()),
                ("284".into(), "3".into()),
                ("274".into(), "7".into()),
                ("286".into(), "9".into()),
            ],
        },
    )
    .expect("DXF group-code aliases are writable");
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(row.display_alternate_units);
    assert_eq!(row.alt_unit_format, 7);
    assert_eq!(row.alt_decimals, 6);
    assert!((row.alt_multiplier - 2.5).abs() < 1e-12);
    assert!((row.alt_round - 0.5).abs() < 1e-12);
    assert_eq!(row.alt_post, "suffix");
    assert_eq!(row.alt_zero_suppression, 4);
    assert!(row.tolerance_generate);
    assert!(!row.tolerance_limits);
    assert_eq!(row.tolerance_decimals, 5);
    assert!((row.tolerance_upper - 0.3).abs() < 1e-12);
    assert!((row.tolerance_lower - 0.05).abs() < 1e-12);
    assert_eq!(row.tolerance_vertical, 0);
    assert_eq!(row.tolerance_zero_suppression, 3);
    assert_eq!(row.alt_tolerance_decimals, 7);
    assert_eq!(row.alt_tolerance_zero_suppression, 9);

    // Out-of-range values are refused by name, never clamped, and write
    // nothing (no revision, no undo step).
    let before = row.clone();
    let refusal_revision = revision(&app);
    let refusal_depth = undo_depth(&app);
    for (field, value, code) in [
        ("DIMALTU", "0", "dimstyle.value_range"),
        ("DIMALTU", "9", "dimstyle.value_range"),
        ("DIMALTD", "-1", "dimstyle.value_range"),
        ("DIMALTD", "9", "dimstyle.value_range"),
        ("DIMALTF", "0", "dimstyle.value_range"),
        ("DIMALTF", "-1", "dimstyle.value_range"),
        ("DIMALTRND", "-0.1", "dimstyle.value_range"),
        ("DIMALTZ", "16", "dimstyle.value_range"),
        ("DIMALTZ", "-1", "dimstyle.value_range"),
        ("DIMTDEC", "9", "dimstyle.value_range"),
        ("DIMTOLJ", "3", "dimstyle.value_range"),
        ("DIMTOLJ", "-1", "dimstyle.value_range"),
        ("DIMTZIN", "16", "dimstyle.value_range"),
        ("DIMALTTD", "9", "dimstyle.value_range"),
        ("DIMALTTZ", "16", "dimstyle.value_range"),
        ("DIMALT", "maybe", "dimstyle.value_boolean"),
        ("DIMTOL", "2", "dimstyle.value_boolean"),
        ("DIMTP", "abc", "dimstyle.value_number"),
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
