//! DIMSTYLE MODIFY → new-dimension text composition (tolerances/limits,
//! alternate units, `DIMPOST`) and the official DIMTOL/DIMLIM mutual exclusion.

#![allow(unused_imports, unused_macros)]
use super::*;

/// Create a 10-unit linear dimension through the real command path and return
/// its measurement text child.
fn dimension_text(app: &mut Application, session: &mut SessionState) -> String {
    let outcome = execute(
        app,
        session,
        CommandId::DimLinear,
        CommandPayload::Points(vec![point(0.0, 0.0), point(10.0, 0.0), point(5.0, 12.0)]),
    )
    .expect("DIMLINEAR");
    let object = outcome.objects[0];
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(object.0))
        .expect("the created dimension entity");
    match &entity.geometry {
        SemanticGeometry::Dimension(dimension) => dimension
            .display()
            .iter()
            .rev()
            .find_map(|child| match child {
                SemanticGeometry::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .expect("a measurement Text child"),
        other => panic!("expected a dimension, got {other:?}"),
    }
}

fn modify(app: &mut Application, session: &mut SessionState, assignments: &[(&str, &str)]) {
    dimstyle_command(
        app,
        session,
        DimStyleCommand::Modify {
            name: "Standard".into(),
            assignments: assignments
                .iter()
                .map(|(field, value)| (field.to_string(), value.to_string()))
                .collect(),
        },
    )
    .expect("DIMSTYLE MODIFY");
}

#[test]
fn dimstyle_modify_tolerance_reaches_new_dimension_text() {
    let (mut app, mut session) = style_app();
    modify(
        &mut app,
        &mut session,
        &[
            ("DIMDEC", "4"),
            ("DIMZIN", "0"),
            ("DIMTOL", "ON"),
            ("DIMTP", "0.05"),
            ("DIMTM", "0.05"),
            ("DIMTDEC", "4"),
            ("DIMTZIN", "0"),
            ("DIMTFAC", "1"),
        ],
    );
    assert_eq!(dimension_text(&mut app, &mut session), "10.0000 ±0.0500");

    // Deviation: upper over lower, the lower is `-DIMTM`; a negative DIMTM
    // flips its sign to `+`.
    modify(&mut app, &mut session, &[("DIMTM", "0.02")]);
    assert_eq!(
        dimension_text(&mut app, &mut session),
        "10.0000 +0.0500\n-0.0200"
    );
    modify(&mut app, &mut session, &[("DIMTM", "-0.02")]);
    assert_eq!(
        dimension_text(&mut app, &mut session),
        "10.0000 +0.0500\n+0.0200"
    );

    // DIMPOST applies to the main measurement and to each tolerance value;
    // a `DIMPOST` with `<>` is a prefix/suffix template.
    modify(
        &mut app,
        &mut session,
        &[("DIMTM", "0.05"), ("DIMPOST", " mm")],
    );
    assert_eq!(
        dimension_text(&mut app, &mut session),
        "10.0000 mm ±0.0500 mm"
    );
    modify(&mut app, &mut session, &[("DIMPOST", "L=<> mm")]);
    assert_eq!(
        dimension_text(&mut app, &mut session),
        "L=10.0000 mm ±0.0500 mm"
    );
    modify(&mut app, &mut session, &[("DIMPOST", ".")]);
    assert_eq!(dimension_text(&mut app, &mut session), "10.0000 ±0.0500");
}

#[test]
fn dimstyle_modify_limits_and_mutual_exclusion_reach_text() {
    let (mut app, mut session) = style_app();
    modify(
        &mut app,
        &mut session,
        &[
            ("DIMDEC", "4"),
            ("DIMZIN", "0"),
            ("DIMTP", "0.05"),
            ("DIMTM", "0.05"),
            ("DIMTDEC", "4"),
            ("DIMTZIN", "0"),
            ("DIMTOL", "ON"),
            ("DIMLIM", "ON"),
        ],
    );
    // Setting DIMLIM on turned DIMTOL off; limits replace the measurement with
    // maximum over minimum.
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(row.tolerance_limits);
    assert!(!row.tolerance_generate, "DIMLIM ON turns DIMTOL off");
    assert_eq!(dimension_text(&mut app, &mut session), "10.0500\n9.9500");

    // Setting DIMTOL on turns DIMLIM off.
    modify(&mut app, &mut session, &[("DIMTOL", "ON")]);
    let row = drawing(&app)
        .dim_style_by_name("Standard")
        .expect("Standard");
    assert!(row.tolerance_generate);
    assert!(!row.tolerance_limits, "DIMTOL ON turns DIMLIM off");
    assert_eq!(dimension_text(&mut app, &mut session), "10.0000 ±0.0500");
}

#[test]
fn dimstyle_modify_alternate_units_reach_new_dimension_text() {
    let (mut app, mut session) = style_app();
    modify(
        &mut app,
        &mut session,
        &[
            ("DIMDEC", "4"),
            ("DIMZIN", "0"),
            ("DIMALT", "ON"),
            ("DIMALTF", "25.4"),
            ("DIMALTD", "4"),
            ("DIMALTZ", "0"),
            ("DIMAPOST", " mm"),
        ],
    );
    assert_eq!(
        dimension_text(&mut app, &mut session),
        "10.0000\n[254.0000 mm]"
    );

    // Alternate zero suppression and rounding: DIMALTRND rounds the converted
    // value, DIMALTZ 8 strips trailing zeros.
    modify(
        &mut app,
        &mut session,
        &[("DIMALTRND", "0.25"), ("DIMALTZ", "8"), ("DIMAPOST", "")],
    );
    assert_eq!(dimension_text(&mut app, &mut session), "10.0000\n[254]");

    // DIMALT + DIMTOL: the alternate block repeats the symmetric tolerance,
    // converted by DIMALTF and formatted with DIMALTTD/DIMALTTZ.
    modify(
        &mut app,
        &mut session,
        &[
            ("DIMALTZ", "0"),
            ("DIMALTRND", "0"),
            ("DIMAPOST", " mm"),
            ("DIMTOL", "ON"),
            ("DIMTP", "0.05"),
            ("DIMTM", "0.05"),
            ("DIMTDEC", "4"),
            ("DIMTZIN", "0"),
            ("DIMALTTD", "4"),
            ("DIMALTTZ", "0"),
        ],
    );
    assert_eq!(
        dimension_text(&mut app, &mut session),
        "10.0000 ±0.0500\n[254.0000 mm ±1.2700 mm]"
    );
}

#[test]
fn dimstyle_modify_dimatf_keeps_an_existing_dimensions_text() {
    let (mut app, mut session) = style_app();
    modify(
        &mut app,
        &mut session,
        &[
            ("DIMDEC", "4"),
            ("DIMZIN", "0"),
            ("DIMTOL", "ON"),
            ("DIMTP", "0.05"),
            ("DIMTM", "0.05"),
            ("DIMTDEC", "4"),
            ("DIMTZIN", "0"),
        ],
    );
    let first = execute(
        &mut app,
        &mut session,
        CommandId::DimLinear,
        CommandPayload::Points(vec![point(0.0, 0.0), point(10.0, 0.0), point(5.0, 12.0)]),
    )
    .expect("DIMLINEAR");
    let before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(first.objects[0].0))
        .cloned()
        .expect("dimension");
    modify(&mut app, &mut session, &[("DIMTOL", "OFF")]);
    let after = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(first.objects[0].0))
        .cloned()
        .expect("dimension");
    assert_eq!(
        before, after,
        "DIMSTYLE MODIFY is not retroactive: the stored dimension snapshot keeps its text"
    );
    // A dimension created after the edit resolves the new style.
    assert_eq!(dimension_text(&mut app, &mut session), "10.0000");
}

#[test]
fn dimstyle_set_current_style_selects_the_text_format_for_new_dimensions() {
    let (mut app, mut session) = style_app();
    // Configure the non-current `Fancy` style, then make it current through the
    // real DIMSTYLE SET path.
    dimstyle_command(
        &mut app,
        &mut session,
        DimStyleCommand::Modify {
            name: "Fancy".into(),
            assignments: vec![
                ("DIMDEC".into(), "4".into()),
                ("DIMZIN".into(), "0".into()),
                ("DIMTOL".into(), "ON".into()),
                ("DIMTP".into(), "0.05".into()),
                ("DIMTM".into(), "0.05".into()),
                ("DIMTDEC".into(), "4".into()),
                ("DIMTZIN".into(), "0".into()),
            ],
        },
    )
    .expect("DIMSTYLE MODIFY Fancy");
    dimstyle_command(&mut app, &mut session, DimStyleCommand::Set("Fancy".into()))
        .expect("DIMSTYLE SET Fancy");
    assert_eq!(session.current_dim_style_name(), "Fancy");
    assert_eq!(dimension_text(&mut app, &mut session), "10.0000 ±0.0500");
}

#[test]
fn dimstyle_modify_unit_format_fraction_and_tolerance_justification_reach_text() {
    let (mut app, mut session) = style_app();
    modify(
        &mut app,
        &mut session,
        &[
            ("DIMLUNIT", "4"), // architectural
            ("DIMDEC", "1"),   // 2^1 = 2: half-inch fractions
            ("DIMZIN", "0"),   // suppress zero feet
            ("DIMFRAC", "2"),  // not stacked
            ("DIMTOL", "ON"),
            ("DIMTP", "0.5"),
            ("DIMTM", "0.5"),
            ("DIMTDEC", "1"),
            ("DIMTZIN", "0"),
            ("DIMTOLJ", "1"),
        ],
    );
    // A 10-unit linear dimension reads as 10 inches; the symmetric tolerance
    // value is formatted in the same architectural unit format.
    assert_eq!(dimension_text(&mut app, &mut session), "10\" ±1/2\"");

    // DIMTOLJ 0 (bottom): the lower deviation shares the nominal's row.
    modify(
        &mut app,
        &mut session,
        &[("DIMTM", "0.25"), ("DIMTOLJ", "0")],
    );
    assert_eq!(
        dimension_text(&mut app, &mut session),
        "+1/2\"\n10\" -1/2\""
    );

    // DIMFRAC 0 selects the horizontal stacked fraction (MTEXT `\S` code).
    modify(
        &mut app,
        &mut session,
        &[("DIMTOLJ", "1"), ("DIMFRAC", "0")],
    );
    assert_eq!(
        dimension_text(&mut app, &mut session),
        "10\" +\\S1#2;\"\n-\\S1#2;\""
    );

    // DIMLUNIT 5 (fractional) drops the feet/inch marks; DIMFRAC 2 is plain.
    modify(
        &mut app,
        &mut session,
        &[("DIMLUNIT", "5"), ("DIMFRAC", "2")],
    );
    assert_eq!(dimension_text(&mut app, &mut session), "10 +1/2\n-1/2");
}
