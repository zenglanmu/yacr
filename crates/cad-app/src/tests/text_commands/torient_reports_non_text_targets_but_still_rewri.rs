#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn torient_reports_non_text_targets_but_still_rewrites_the_text() {
    let (mut app, mut session) = app_with(vec![
        text_entity(
            1,
            "hi",
            p3(0.0, 0.0, 0.0),
            225f64.to_radians(),
            0,
            "AcDbText",
        ),
        line_entity(2, 1),
    ]);
    select(&mut session, &[1, 2]);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Torient,
        CommandPayload::None,
    )
    .expect("a non-text neighbour never fails the command");
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "torient.not_reset"),
        "the LINE is reported: {:?}",
        outcome.diagnostics
    );
    assert!(near(rotation_of(&app, 1).to_degrees(), 45.0));
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn torient_with_only_non_text_or_upright_text_is_unchanged_and_writes_nothing() {
    // Only a LINE: no Text can change.
    let (mut app, mut session) = app_with(vec![line_entity(2, 0)]);
    select(&mut session, &[2]);
    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Torient,
        CommandPayload::None,
    )
    .expect("nothing to orient is a successful no-op");
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "torient.unchanged"));
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);

    // An already-upright Text is the same no-op.
    let (mut app, mut session) = app_with(vec![text_entity(
        1,
        "up",
        p3(0.0, 0.0, 0.0),
        0.25,
        0,
        "AcDbText",
    )]);
    select(&mut session, &[1]);
    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Torient,
        CommandPayload::None,
    )
    .expect("an upright text is unchanged");
    assert!(outcome.objects.is_empty());
    assert_eq!(outcome.diagnostics[0].code, "torient.unchanged");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
    assert!(near(rotation_of(&app, 1), 0.25));
}
#[test]
pub(crate) fn torient_refuses_an_empty_selection_and_viewer_mode() {
    let (mut app, mut session) = app_with(vec![]);
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Torient,
        CommandPayload::None,
    )
    .expect_err("empty selection");
    assert_invalid(error, "torient.needs_selection");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);

    let (mut app, mut viewer) = build(vec![line_entity(1, 0)], AppMode::Viewer);
    let error = execute(
        &mut app,
        &mut viewer,
        CommandId::Torient,
        CommandPayload::None,
    )
    .expect_err("Viewer cannot write");
    assert!(matches!(error, CadError::PermissionDenied));
}

// --- TCASE -------------------------------------------------------------------
#[test]
pub(crate) fn tcase_applies_all_five_modes_and_undo_restores_the_string() {
    for (mode, expected) in [
        (TextCaseMode::Upper, "HELLO WORLD"),
        (TextCaseMode::Lower, "hello world"),
        (TextCaseMode::Title, "Hello World"),
        (TextCaseMode::Sentence, "Hello world"),
        (TextCaseMode::Toggle, "HellO world"),
    ] {
        let (mut app, mut session) = app_with(vec![text_entity(
            1,
            "hELLo WORLD",
            p3(0.0, 0.0, 0.0),
            0.0,
            0,
            "AcDbText",
        )]);
        select(&mut session, &[1]);
        execute(
            &mut app,
            &mut session,
            CommandId::TCase,
            CommandPayload::TCase { mode },
        )
        .unwrap_or_else(|error| panic!("{mode:?} refused: {error:?}"));
        assert_eq!(text_of(&app, 1), expected, "{mode:?}");
        assert_eq!(undo_depth(&app), 1, "{mode:?}: one undo step");
        execute(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(text_of(&app, 1), "hELLo WORLD", "{mode:?}: undo restores");
    }
}
#[test]
pub(crate) fn tcase_bare_defaults_to_title() {
    let (mut app, mut session) = app_with(vec![text_entity(
        1,
        "the quick BROWN fox",
        p3(0.0, 0.0, 0.0),
        0.0,
        0,
        "AcDbText",
    )]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::TCase,
        CommandPayload::None,
    )
    .expect("bare TCASE");
    assert_eq!(text_of(&app, 1), "The Quick Brown Fox");
}
#[test]
pub(crate) fn tcase_preserves_every_mtext_escape_sequence_verbatim() {
    let source = r"{\fArial|b0|i0;Hello \H2.5x;WORLD}\Pnext \C1;LINE \~and \\ done";
    let expected = r"{\fArial|b0|i0;Hello \H2.5x;World}\PNext \C1;Line \~And \\ Done";
    let (mut app, mut session) = app_with(vec![text_entity(
        1,
        source,
        p3(0.0, 0.0, 0.0),
        0.0,
        0,
        "AcDbMText",
    )]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::TCase,
        CommandPayload::TCase {
            mode: TextCaseMode::Title,
        },
    )
    .expect("MTEXT title case");
    assert_eq!(text_of(&app, 1), expected);
    // The stored type key stays MTEXT: this is a string edit, not a retype.
    assert_eq!(entity(&app, 1).unwrap().object.type_key, "AcDbMText");
}
#[test]
pub(crate) fn the_pure_case_transformer_handles_grouping_toggles_and_punctuation() {
    // A toggle code has no `;`; a generic "consume to ;" rule would eat the
    // visible text after it. `\L`/`\l` are copied pair-wise.
    assert_eq!(
        crate::app_drawing::apply_text_case(r"\Lunder\l text", TextCaseMode::Title),
        r"\LUnder\l Text"
    );
    // Punctuation does not start a new word; whitespace does.
    assert_eq!(
        crate::app_drawing::apply_text_case(
            "(hello) o'neill state-of-the-art",
            TextCaseMode::Title
        ),
        "(Hello) O'neill State-of-the-art"
    );
    // Sentence case only upper-cases the first alphabetic character overall.
    assert_eq!(
        crate::app_drawing::apply_text_case("  (hello) WORLD", TextCaseMode::Sentence),
        "  (Hello) world"
    );
    // Grouping braces are copied and never count as visible text.
    assert_eq!(
        crate::app_drawing::apply_text_case("{hello} {WORLD}", TextCaseMode::Title),
        "{Hello} {World}"
    );
    // Toggle is per alphabetic character and leaves codes/digits alone.
    assert_eq!(
        crate::app_drawing::apply_text_case(r"aBc \P123 \fArial;xY", TextCaseMode::Toggle),
        r"AbC \P123 \fArial;Xy"
    );
}
#[test]
pub(crate) fn tcase_reports_non_text_targets_and_never_partially_claims_them() {
    let (mut app, mut session) = app_with(vec![
        text_entity(1, "note", p3(0.0, 0.0, 0.0), 0.0, 0, "AcDbText"),
        line_entity(2, 1),
        line_entity(3, 2),
    ]);
    select(&mut session, &[1, 2, 3]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TCase,
        CommandPayload::TCase {
            mode: TextCaseMode::Upper,
        },
    )
    .expect("a non-text neighbour is reported, not fatal");
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    let skipped: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "tcase.not_reset")
        .collect();
    assert_eq!(skipped.len(), 2, "both LINEs are reported: {skipped:?}");
    assert_eq!(text_of(&app, 1), "NOTE");
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn tcase_without_a_change_is_unchanged_and_opens_no_transaction() {
    let (mut app, mut session) = app_with(vec![text_entity(
        1,
        "ALREADY",
        p3(0.0, 0.0, 0.0),
        0.0,
        0,
        "AcDbText",
    )]);
    select(&mut session, &[1]);
    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TCase,
        CommandPayload::TCase {
            mode: TextCaseMode::Upper,
        },
    )
    .expect("an already-upper text is unchanged");
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());
    assert_eq!(outcome.diagnostics[0].code, "tcase.unchanged");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn tcase_refuses_an_empty_selection() {
    let (mut app, mut session) = app_with(vec![]);
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::TCase,
        CommandPayload::None,
    )
    .expect_err("empty selection");
    assert_invalid(error, "tcase.needs_selection");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}

// --- TXT2MTXT ----------------------------------------------------------------
#[test]
pub(crate) fn txt2mtxt_sorts_top_down_then_left_right_and_joins_raw_strings() {
    // Y=9: B(0), C(5); Y=5: A(10); Y=2: D(0). The first sorted source is B.
    let b = text_entity(1, r"B\fArial;", p3(0.0, 9.0, 0.0), 0.25, 7, "AcDbText");
    let c = text_entity(2, "C", p3(5.0, 9.0, 0.0), 0.0, 1, "AcDbMText");
    let a = text_entity(3, "A", p3(10.0, 5.0, 0.0), 0.0, 2, "AcDbText");
    let d = text_entity(4, "D", p3(0.0, 2.0, 0.0), 0.0, 3, "AcDbText");
    let (mut app, mut session) = app_with(vec![b.clone(), c, a, d]);
    select(&mut session, &[1, 2, 3, 4]);
    let before_revision = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        CommandPayload::None,
    )
    .expect("TXT2MTXT combines the four texts");
    assert_eq!(outcome.objects.len(), 1, "exactly one new MTEXT");
    let new_id = outcome.objects[0].0;
    let combined = entity(&app, new_id).expect("the new entity exists");
    assert_eq!(combined.object.type_key, "AcDbMText");
    let SemanticGeometry::Text {
        text,
        position,
        style,
        height,
        rotation,
        font,
        h_align,
        v_align,
        wrap_width,
        width_factor,
        line_spacing,
        mirrored: false,
    } = &combined.geometry
    else {
        panic!("expected Text geometry");
    };
    assert_eq!(
        text, r"B\fArial;\PC\PA\PD",
        "raw strings are joined with \\P and never re-processed"
    );
    // The first sorted source (B) supplies every style/placement field.
    let SemanticGeometry::Text {
        position: b_position,
        style: b_style,
        height: b_height,
        rotation: b_rotation,
        font: b_font,
        h_align: b_h,
        v_align: b_v,
        wrap_width: b_wrap,
        width_factor: b_factor,
        line_spacing: b_spacing,
        ..
    } = &b.geometry
    else {
        panic!("expected Text");
    };
    assert_eq!(position, b_position, "position comes from the first source");
    assert_eq!(style, b_style);
    assert_eq!(height, b_height);
    assert_eq!(rotation, b_rotation);
    assert_eq!(font, b_font);
    assert_eq!(h_align, b_h);
    assert_eq!(v_align, b_v);
    assert_eq!(wrap_width, b_wrap, "None stays None; no width is invented");
    assert_eq!(width_factor, b_factor, "the neutral factor is preserved");
    assert_eq!(line_spacing, b_spacing, "no uniform spacing was requested");
    assert_eq!(combined.layer, LayerId(7), "first source's layer");
    assert_eq!(combined.draw_order, 7, "first source's draw order");
    // All sources are gone, in the same transaction.
    for id in [1u128, 2, 3, 4] {
        assert!(entity(&app, id).is_none(), "source {id} must be deleted");
    }
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.txt2mtxt"));

    // One undo restores every source and removes the new MTEXT.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(entity(&app, new_id).is_none(), "the new MTEXT is removed");
    for id in [1u128, 2, 3, 4] {
        assert!(entity(&app, id).is_some(), "source {id} is restored");
    }
    assert_eq!(text_of(&app, 1), r"B\fArial;");
    assert_eq!(undo_depth(&app), 0);
}
