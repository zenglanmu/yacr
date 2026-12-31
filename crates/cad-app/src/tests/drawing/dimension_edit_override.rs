//! Contract tests for the dimension **override** and no-op half of the
//! 2026-11-07 batch: `DIMOVERRIDE`, `DIMREGEN`, `DIMDISASSOCIATE`, `DIMJOGLINE`,
//! `DIMBREAK` and the Viewer-mode refusal.
//!
//! Split out of [`super::dimension_edit`] to keep that file inside the code-size
//! limit; the fixture (the drawing, the selection helpers) stays there.

use super::dimension_edit::{
    approx, dimension_edit_app, edit_payload, select, stored, style_payload, text_edit_payload,
    undo_depth, DIM_A, DIM_ANGULAR, DIM_B,
};
use super::*;

fn override_payload(variable: &str, value: &str) -> CommandPayload {
    CommandPayload::Dimension(Box::new(DimensionBatchPayload::Override(
        DimOverrideCommand {
            variable: variable.to_string(),
            value: value.to_string(),
        },
    )))
}

/// The measurement text child of a stored dimension (the last `Text` child,
/// matching the DIMSTYLE text helper).
fn dimension_text(app: &Application, id: u128) -> String {
    stored(app, id)
        .display()
        .iter()
        .rev()
        .find_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .expect("the dimension has a measurement Text child")
}

/// Run one `DIMOVERRIDE <variable> <value>` through the command path.
fn override_variable(
    app: &mut Application,
    session: &mut SessionState,
    variable: &str,
    value: &str,
) {
    execute(
        app,
        session,
        CommandId::DimOverride,
        override_payload(variable, value),
    )
    .unwrap_or_else(|error| panic!("DIMOVERRIDE {variable} {value}: {error}"));
}

/// The stored `Standard` DIMSTYLE row (cloned so a test can pin that
/// `DIMOVERRIDE` never writes the table).
fn standard_dimstyle(app: &Application) -> cad_db::DimStyle {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .dim_style_by_name("Standard")
        .expect("Standard")
        .clone()
}

fn jog_payload(command: DimJogLineCommand) -> CommandPayload {
    CommandPayload::Dimension(Box::new(DimensionBatchPayload::JogLine(command)))
}

#[test]
fn dimoverride_applies_the_closed_snapshot_set_and_refuses_the_rest() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A, DIM_B]);
    let before = revision(&app);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimOverride,
        override_payload("DIMTXT", "5"),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 2);
    assert!(approx(stored(&app, DIM_A).style().text_height, 5.0));
    assert!(approx(stored(&app, DIM_B).style().text_height, 5.0));
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::DimOverride,
        override_payload("DIMDEC", "3"),
    )
    .unwrap();
    assert_eq!(stored(&app, DIM_A).style().decimals, 3);
    assert_eq!(undo_depth(&app), 2);

    // The DIMSTYLE table itself is untouched: the change is the entity snapshot.
    let table_height = app.workspace.documents[&DocumentId(1)]
        .drawing
        .dim_style_by_name("Standard")
        .expect("Standard")
        .text_height;
    assert!(approx(table_height, 2.5));

    let checks = [
        ("DIMFOO", "1", "dimoverride.unknown_variable"),
        ("DIMCLRD", "1", "dimoverride.unsupported_variable"),
        ("DIMJUST", "1", "dimoverride.unsupported_variable"),
        ("DIMTIH", "1", "dimoverride.unsupported_variable"),
        ("DIMTOH", "1", "dimoverride.unsupported_variable"),
        ("DIMLWD", "0.25", "dimoverride.unsupported_variable"),
        ("DIMLWE", "0.25", "dimoverride.unsupported_variable"),
        ("DIMSCALE", "2", "dimoverride.unsupported_variable"),
        ("DIMTXT", "0", "dimoverride.bad_value"),
        ("DIMLUNIT", "0", "dimoverride.bad_value"),
        ("DIMLUNIT", "6", "dimoverride.bad_value"),
        ("DIMZIN", "-1", "dimoverride.bad_value"),
        ("DIMZIN", "16", "dimoverride.bad_value"),
        ("DIMALTU", "0", "dimoverride.bad_value"),
        ("DIMALTU", "8", "dimoverride.bad_value"),
        ("DIMALTZ", "16", "dimoverride.bad_value"),
        ("DIMTZIN", "16", "dimoverride.bad_value"),
        ("DIMALTTZ", "16", "dimoverride.bad_value"),
        ("DIMFRAC", "5", "dimoverride.bad_value"),
        ("DIMTOLJ", "3", "dimoverride.bad_value"),
        ("DIMALTD", "9", "dimoverride.bad_value"),
        ("DIMALTTD", "9", "dimoverride.bad_value"),
        ("DIMTDEC", "9", "dimoverride.bad_value"),
        ("DIMAUNIT", "4", "dimoverride.bad_value"),
        ("DIMADEC", "-2", "dimoverride.bad_value"),
        ("DIMADEC", "9", "dimoverride.bad_value"),
        ("DIMAZIN", "4", "dimoverride.bad_value"),
        ("DIMTFAC", "0", "dimoverride.bad_value"),
        ("DIMALTF", "-1", "dimoverride.bad_value"),
        ("DIMALTRND", "-0.5", "dimoverride.bad_value"),
        ("DIMTP", "NaN", "dimoverride.bad_value"),
        ("DIMTM", "inf", "dimoverride.bad_value"),
        ("DIMALT", "maybe", "dimoverride.bad_value"),
        ("DIMTOL", "2", "dimoverride.bad_value"),
        ("DIMLIM", "yes", "dimoverride.bad_value"),
    ];
    for (variable, value, code) in checks {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::DimOverride,
            override_payload(variable, value),
        )
        .unwrap_err();
        assert!(format!("{error}").contains(code), "{variable}: {error}");
    }
    assert_eq!(revision(&app).0, before.0 + 2);
    assert_eq!(undo_depth(&app), 2);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimOverride,
        override_payload("DIMTXT", "5"),
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimoverride.unchanged");
    assert!(out.changes.is_none());
    assert_eq!(undo_depth(&app), 2);
}

#[test]
fn dimoverride_dimtxsty_swaps_the_text_style_from_the_style_table() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A]);

    execute(
        &mut app,
        &mut session,
        CommandId::DimOverride,
        override_payload("DIMTXSTY", "Note"),
    )
    .unwrap();
    let dimension = stored(&app, DIM_A);
    assert_eq!(dimension.style().text_style_name, "Note");
    assert_eq!(dimension.style().text_style, StyleId(4));
    assert_eq!(dimension.style().text_font.as_deref(), Some("arial.ttf"));
    // The measurement text child carries the resolved style and font, so the
    // override is honoured by the display rather than only stored.
    let (text_style, text_font) = dimension
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Text { style, font, .. } => Some((*style, font.clone())),
            _ => None,
        })
        .expect("the dimension has a text child");
    assert_eq!(text_style, StyleId(4));
    assert_eq!(text_font.as_deref(), Some("arial.ttf"));

    // An unknown style name is a value refusal, never a silent fallback.
    let revision_before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimOverride,
        override_payload("DIMTXSTY", "Nope"),
    )
    .unwrap_err();
    let text = format!("{error}");
    assert!(text.contains("dimoverride.bad_value"), "{text}");
    assert!(text.contains("no text style named 'Nope'"), "{text}");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(stored(&app, DIM_A).style().text_style_name, "Note");
}

#[test]
fn dimregen_without_associations_is_a_named_noop_and_dimdisassociate_needs_a_selection() {
    let (mut app, mut session) = dimension_edit_app();
    let before = revision(&app);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRegen,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimregen.none");
    assert!(out.changes.is_none());
    assert!(out.objects.is_empty());

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimDisassociate,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimdisassociate.selection"),
        "{error}"
    );

    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimRegen,
        CommandPayload::Points(Vec::new()),
    )
    .unwrap_err();
    assert!(format!("{error}").contains("dimregen.payload"), "{error}");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimDisassociate,
        CommandPayload::Points(Vec::new()),
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimdisassociate.payload"),
        "{error}"
    );
}

#[test]
fn dimjogline_and_dimbreak_are_real_writes_with_named_refusals() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A]);
    let before = stored(&app, DIM_A);
    let undo_before = undo_depth(&app);

    // DIMJOGLINE ADD projects the typed point onto DIM_A's dimension line
    // (x 0..10 at y = -5) and records the jog.
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Add { x: 1.0, y: 2.0 }),
    )
    .unwrap();
    assert!(
        out.diagnostics
            .iter()
            .any(|d| d.code == "dimjogline.applied"),
        "{:?}",
        out.diagnostics
    );
    let jogged = stored(&app, DIM_A);
    assert!(jogged.jog().is_some());
    assert_eq!(jogged.measurement(), before.measurement());
    assert_eq!(undo_depth(&app), undo_before + 1);

    // DIMJOGLINE REMOVE clears the record.
    execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        jog_payload(DimJogLineCommand::Remove),
    )
    .unwrap();
    assert!(stored(&app, DIM_A).jog().is_none());

    // Neither command ever deletes or trims the dimension entity.
    match &stored(&app, DIM_A).definition().points {
        DimensionPoints::Linear {
            first,
            second,
            dimension_line,
        } => {
            assert_eq!(*first, point(0.0, 0.0));
            assert_eq!(*second, point(10.0, 0.0));
            assert_eq!(*dimension_line, point(5.0, -5.0));
        }
        other => panic!("expected Linear points, got {other:?}"),
    }

    // A bare DIMJOGLINE has no typed option.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimJogLine,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimjogline.needs_option"),
        "{error}"
    );

    // DIMBREAK with only the dimension selected removes every break; none to
    // remove is the named no-op.
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimBreak,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimbreak.unchanged");
    assert!(out.changes.is_none());
}

#[test]
fn viewer_mode_refuses_the_work_only_dimension_edits() {
    let (mut app, mut session) = dimension_edit_app();
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    select(&mut session, &[DIM_A]);

    for (id, payload) in [
        (
            CommandId::DimTextEdit,
            text_edit_payload(DimTextEditCommand::Home),
        ),
        (CommandId::DimEdit, edit_payload(DimEditCommand::Reset)),
        (CommandId::DimOverride, override_payload("DIMTXT", "5")),
    ] {
        let error = execute(&mut app, &mut session, id, payload).unwrap_err();
        assert!(
            matches!(error, CadError::PermissionDenied),
            "{id:?}: {error:?}"
        );
    }
    let error = execute(
        &mut app,
        &mut session,
        CommandId::QDim,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
}

#[test]
fn dimoverride_tolerance_variables_reach_the_synthesized_text() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A]);
    let table_before = standard_dimstyle(&app);
    assert_eq!(dimension_text(&app, DIM_A), "10");

    // Symmetric tolerance: DIMTOL/DIMTP/DIMTM/DIMTDEC/DIMTZIN are snapshot
    // variables the synthesis composes into the measurement text.
    for (variable, value) in [
        ("DIMDEC", "4"),
        ("DIMZIN", "0"),
        ("DIMTOL", "ON"),
        ("DIMTP", "0.05"),
        ("DIMTM", "0.05"),
        ("DIMTDEC", "4"),
        ("DIMTZIN", "0"),
    ] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(dimension_text(&app, DIM_A), "10.0000 ±0.0500");

    // Unequal allowances switch to the deviation stack; DIMTOLJ 0 puts the
    // lower deviation on the nominal's row, the default (1) keeps two rows.
    override_variable(&mut app, &mut session, "DIMTM", "0.02");
    assert_eq!(dimension_text(&app, DIM_A), "10.0000 +0.0500\n-0.0200");
    override_variable(&mut app, &mut session, "DIMTOLJ", "0");
    assert_eq!(dimension_text(&app, DIM_A), "+0.0500\n10.0000 -0.0200");
    override_variable(&mut app, &mut session, "DIMTOLJ", "1");
    assert_eq!(dimension_text(&app, DIM_A), "10.0000 +0.0500\n-0.0200");

    // DIMLIM ON turns DIMTOL off (official mutual exclusion) and renders the
    // maximum over the minimum.
    override_variable(&mut app, &mut session, "DIMTM", "0.05");
    override_variable(&mut app, &mut session, "DIMLIM", "ON");
    let format = stored(&app, DIM_A).style().text_format.clone();
    assert!(format.tolerance_limits);
    assert!(!format.tolerance_generate, "DIMLIM ON turns DIMTOL off");
    assert_eq!(dimension_text(&app, DIM_A), "10.0500\n9.9500");

    // DIMTOL ON turns DIMLIM off again; DIMTFAC 0.5 scopes the ± allowance.
    override_variable(&mut app, &mut session, "DIMTOL", "ON");
    override_variable(&mut app, &mut session, "DIMTFAC", "0.5");
    let format = stored(&app, DIM_A).style().text_format.clone();
    assert!(format.tolerance_generate);
    assert!(!format.tolerance_limits, "DIMTOL ON turns DIMLIM off");
    assert_eq!(dimension_text(&app, DIM_A), "10.0000 {\\H0.5x;±0.0500}");

    // The DIMSTYLE table was never written: the override lives in the snapshot.
    assert_eq!(
        standard_dimstyle(&app),
        table_before,
        "DIMOVERRIDE must not change the DIMSTYLE table"
    );
}

#[test]
fn dimoverride_unit_fraction_and_zero_suppression_variables_reach_the_text() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A]);
    let table_before = standard_dimstyle(&app);

    // DIMLUNIT 1 (scientific) and the decimal DIMZIN bits.
    for (variable, value) in [("DIMLUNIT", "1"), ("DIMDEC", "2"), ("DIMZIN", "0")] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(dimension_text(&app, DIM_A), "1.00E+01");

    // Engineering (DIMLUNIT 3): DIMZIN 1 includes zero feet, DIMZIN 3 suppresses
    // zero feet while keeping zero inches — the low two bits the previous
    // DIMOVERRIDE refused.
    override_variable(&mut app, &mut session, "DIMLUNIT", "3");
    override_variable(&mut app, &mut session, "DIMZIN", "1");
    assert_eq!(dimension_text(&app, DIM_A), "0'-10.00\"");
    override_variable(&mut app, &mut session, "DIMZIN", "3");
    assert_eq!(dimension_text(&app, DIM_A), "10.00\"");

    // Architectural (DIMLUNIT 4) with DIMFRAC 2 (not stacked), DIMDEC 1 →
    // 2^1 = 2 (half-inch fractions), DIMZIN 0 suppresses the zero feet.
    for (variable, value) in [
        ("DIMLUNIT", "4"),
        ("DIMDEC", "1"),
        ("DIMZIN", "0"),
        ("DIMFRAC", "2"),
    ] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(dimension_text(&app, DIM_A), "10\"");

    for (variable, value) in [
        ("DIMTOL", "ON"),
        ("DIMTP", "0.5"),
        ("DIMTM", "0.5"),
        ("DIMTDEC", "1"),
        ("DIMTZIN", "0"),
        ("DIMTOLJ", "1"),
    ] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(dimension_text(&app, DIM_A), "10\" ±1/2\"");

    override_variable(&mut app, &mut session, "DIMTM", "0.25");
    override_variable(&mut app, &mut session, "DIMTOLJ", "0");
    assert_eq!(dimension_text(&app, DIM_A), "+1/2\"\n10\" -1/2\"");

    // DIMFRAC 0 selects the horizontal stacked fraction (MTEXT `\S` code).
    override_variable(&mut app, &mut session, "DIMTOLJ", "1");
    override_variable(&mut app, &mut session, "DIMFRAC", "0");
    assert_eq!(dimension_text(&app, DIM_A), "10\" +\\S1#2;\"\n-\\S1#2;\"");

    // DIMLUNIT 5 (fractional) drops the feet/inch marks; DIMFRAC 2 is plain.
    override_variable(&mut app, &mut session, "DIMLUNIT", "5");
    override_variable(&mut app, &mut session, "DIMFRAC", "2");
    assert_eq!(dimension_text(&app, DIM_A), "10 +1/2\n-1/2");

    assert_eq!(standard_dimstyle(&app), table_before);
}

#[test]
fn dimoverride_alternate_unit_variables_reach_the_synthesized_text() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A]);
    let table_before = standard_dimstyle(&app);

    for (variable, value) in [
        ("DIMDEC", "4"),
        ("DIMZIN", "0"),
        ("DIMALT", "ON"),
        ("DIMALTF", "25.4"),
        ("DIMALTD", "4"),
        ("DIMALTZ", "0"),
        ("DIMAPOST", "<> mm"),
    ] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(dimension_text(&app, DIM_A), "10.0000\n[254.0000 mm]");

    // DIMALTRND rounds the converted value, DIMALTZ 8 strips trailing zeros,
    // and DIMAPOST `.` resets the alternate template.
    override_variable(&mut app, &mut session, "DIMALTRND", "0.25");
    override_variable(&mut app, &mut session, "DIMALTZ", "8");
    override_variable(&mut app, &mut session, "DIMAPOST", ".");
    assert_eq!(dimension_text(&app, DIM_A), "10.0000\n[254]");

    // DIMALT + DIMTOL: the alternate block repeats the symmetric tolerance with
    // DIMALTTD/DIMALTTZ.
    for (variable, value) in [
        ("DIMALTZ", "0"),
        ("DIMALTRND", "0"),
        ("DIMAPOST", "<> mm"),
        ("DIMTOL", "ON"),
        ("DIMTP", "0.05"),
        ("DIMTM", "0.05"),
        ("DIMTDEC", "4"),
        ("DIMTZIN", "0"),
        ("DIMALTTD", "4"),
        ("DIMALTTZ", "0"),
    ] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(
        dimension_text(&app, DIM_A),
        "10.0000 ±0.0500\n[254.0000 mm ±1.2700 mm]"
    );

    // DIMALTU 1 (scientific) with a neutral multiplier and the reset template.
    for (variable, value) in [
        ("DIMTOL", "OFF"),
        ("DIMALTF", "1"),
        ("DIMALTD", "2"),
        ("DIMALTU", "1"),
        ("DIMALTZ", "0"),
        ("DIMAPOST", "."),
    ] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(dimension_text(&app, DIM_A), "10.0000\n[1.00E+01]");

    assert_eq!(standard_dimstyle(&app), table_before);
}

#[test]
fn dimoverride_angular_format_variables_reach_the_synthesized_text() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_ANGULAR]);
    let table_before = standard_dimstyle(&app);
    assert_eq!(dimension_text(&app, DIM_ANGULAR), "90°");

    // DIMADEC and DIMAZIN (decimal degrees). DIMAZIN 2 suppresses trailing
    // zeros, DIMAZIN 0 includes them again.
    override_variable(&mut app, &mut session, "DIMADEC", "2");
    assert_eq!(dimension_text(&app, DIM_ANGULAR), "90.00°");
    override_variable(&mut app, &mut session, "DIMAZIN", "2");
    assert_eq!(dimension_text(&app, DIM_ANGULAR), "90°");
    override_variable(&mut app, &mut session, "DIMAZIN", "0");
    assert_eq!(dimension_text(&app, DIM_ANGULAR), "90.00°");

    // DIMAUNIT 1: degrees/minutes/seconds with DIMADEC fractional seconds.
    override_variable(&mut app, &mut session, "DIMAUNIT", "1");
    assert_eq!(dimension_text(&app, DIM_ANGULAR), "90°0'0.00\"");

    // DIMADEC -1 follows DIMDEC in decimal degrees.
    override_variable(&mut app, &mut session, "DIMAUNIT", "0");
    override_variable(&mut app, &mut session, "DIMADEC", "-1");
    override_variable(&mut app, &mut session, "DIMDEC", "3");
    assert_eq!(dimension_text(&app, DIM_ANGULAR), "90.000°");

    // Angular tolerance/limit use the angular unit format; DIMTOLJ 0 applies to
    // the deviation stack too.
    for (variable, value) in [
        ("DIMADEC", "2"),
        ("DIMTOL", "ON"),
        ("DIMTP", "0.05"),
        ("DIMTM", "0.05"),
        ("DIMTDEC", "2"),
        ("DIMTZIN", "0"),
    ] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(dimension_text(&app, DIM_ANGULAR), "90.00° ±0.05°");
    override_variable(&mut app, &mut session, "DIMTM", "0.02");
    override_variable(&mut app, &mut session, "DIMTOLJ", "0");
    assert_eq!(dimension_text(&app, DIM_ANGULAR), "+0.05°\n90.00° -0.02°");

    assert_eq!(standard_dimstyle(&app), table_before);
}

#[test]
fn dimoverride_text_format_undo_redo_restores_the_snapshot_pairwise() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A, DIM_B]);
    let table_before = standard_dimstyle(&app);

    // Architectural half-inch fractions with a deviation stack.
    for (variable, value) in [
        ("DIMLUNIT", "4"),
        ("DIMDEC", "1"),
        ("DIMZIN", "0"),
        ("DIMFRAC", "2"),
        ("DIMTOL", "ON"),
        ("DIMTP", "0.5"),
        ("DIMTM", "0.25"),
        ("DIMTDEC", "1"),
        ("DIMTZIN", "0"),
    ] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(dimension_text(&app, DIM_A), "10\" +1/2\"\n-1/2\"");
    assert_eq!(dimension_text(&app, DIM_B), "10\" +1/2\"\n-1/2\"");
    let before = undo_depth(&app);

    // One override is one transaction / one undo step across both dimensions.
    override_variable(&mut app, &mut session, "DIMTOLJ", "0");
    assert_eq!(undo_depth(&app), before + 1);
    for id in [DIM_A, DIM_B] {
        assert_eq!(stored(&app, id).style().text_format.tolerance_vertical, 0);
        assert_eq!(dimension_text(&app, id), "+1/2\"\n10\" -1/2\"");
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(undo_depth(&app), before);
    for id in [DIM_A, DIM_B] {
        assert_eq!(stored(&app, id).style().text_format.tolerance_vertical, 1);
        assert_eq!(dimension_text(&app, id), "10\" +1/2\"\n-1/2\"");
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(undo_depth(&app), before + 1);
    for id in [DIM_A, DIM_B] {
        assert_eq!(stored(&app, id).style().text_format.tolerance_vertical, 0);
        assert_eq!(dimension_text(&app, id), "+1/2\"\n10\" -1/2\"");
    }

    assert_eq!(standard_dimstyle(&app), table_before);
}

#[test]
fn dimoverride_and_dimstyle_modify_stay_independent() {
    let (mut app, mut session) = dimension_edit_app();

    // DIMSTYLE MODIFY writes the table row; it is non-retroactive, so the
    // existing dimension keeps its resolved snapshot and text.
    execute(
        &mut app,
        &mut session,
        CommandId::DimStyle,
        style_payload(DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: vec![("DIMLUNIT".into(), "4".into())],
        }),
    )
    .unwrap();
    assert_eq!(standard_dimstyle(&app).linear_unit_format, 4);
    assert_eq!(dimension_text(&app, DIM_A), "10");

    // DIMOVERRIDE writes only the selected dimension's snapshot.
    select(&mut session, &[DIM_A]);
    for (variable, value) in [
        ("DIMLUNIT", "4"),
        ("DIMDEC", "1"),
        ("DIMZIN", "0"),
        ("DIMFRAC", "2"),
    ] {
        override_variable(&mut app, &mut session, variable, value);
    }
    assert_eq!(dimension_text(&app, DIM_A), "10\"");
    let table = standard_dimstyle(&app);
    assert_eq!(table.linear_unit_format, 4);
    assert_eq!(table.decimals, 2, "DIMOVERRIDE must not write DIMDEC");
    assert_eq!(
        table.zero_suppression, 8,
        "DIMOVERRIDE must not write DIMZIN"
    );
    assert_eq!(
        table.fraction_format, 0,
        "DIMOVERRIDE must not write DIMFRAC"
    );
    // The unselected dimension keeps its own (unchanged) snapshot.
    assert_eq!(dimension_text(&app, DIM_B), "10");
}
