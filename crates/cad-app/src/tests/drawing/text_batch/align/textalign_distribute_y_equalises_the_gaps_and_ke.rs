#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn textalign_distribute_y_equalises_the_gaps_and_keeps_the_ends_fixed() {
    // Tops 20/12/6/1, heights 1/2/4/1: free span 12 over three gaps ⇒ gap 4.
    let (mut app, mut session) = app_with(vec![
        text_entity(
            1,
            "aa",
            p3(0.0, 19.0, 0.0),
            1.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            0,
            "AcDbText",
        ),
        text_entity(
            2,
            "ab",
            p3(10.0, 10.0, 0.0),
            2.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            1,
            "AcDbText",
        ),
        text_entity(
            3,
            "abcd",
            p3(5.0, 2.0, 0.0),
            4.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            2,
            "AcDbText",
        ),
        text_entity(
            4,
            "a",
            p3(0.0, 0.0, 0.0),
            1.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            3,
            "AcDbText",
        ),
    ]);
    select(&mut session, &[1, 2, 3, 4]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::Distribute(TextAlignAxis::Y),
        }),
    )
    .expect("TEXTALIGN DISTRIBUTE Y");
    // First/last fixed; the two interiors land so every gap is 4 units.
    assert_position(&app, 1, 0.0, 19.0);
    assert_position(&app, 2, 10.0, 13.0);
    assert_position(&app, 3, 5.0, 5.0);
    assert_position(&app, 4, 0.0, 0.0);
    // X never moves in a Y distribution.
    assert_eq!(outcome.objects.len(), 2, "only the two interiors moved");
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_position(&app, 2, 10.0, 10.0);
    assert_position(&app, 3, 5.0, 2.0);
}
#[test]
pub(crate) fn textalign_distribute_x_equalises_width_gaps_in_reading_order() {
    // Widths 4/2/6/1 at left edges 0/10/14/21: free span 9 ⇒ gap 3.
    let (mut app, mut session) = app_with(vec![
        text_entity(
            1,
            "abcd",
            p3(0.0, 0.0, 0.0),
            1.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            0,
            "AcDbText",
        ),
        text_entity(
            2,
            "ab",
            p3(10.0, 1.0, 0.0),
            1.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            1,
            "AcDbText",
        ),
        text_entity(
            3,
            "abcdef",
            p3(14.0, 2.0, 0.0),
            1.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            2,
            "AcDbText",
        ),
        text_entity(
            4,
            "a",
            p3(21.0, 3.0, 0.0),
            1.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            3,
            "AcDbText",
        ),
    ]);
    select(&mut session, &[1, 2, 3, 4]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::Distribute(TextAlignAxis::X),
        }),
    )
    .expect("TEXTALIGN DISTRIBUTE X");
    assert_position(&app, 1, 0.0, 0.0);
    assert_position(&app, 2, 7.0, 1.0);
    assert_position(&app, 3, 12.0, 2.0);
    assert_position(&app, 4, 21.0, 3.0);
    assert_eq!(outcome.objects.len(), 2, "only the two interiors moved");
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn textalign_distribute_refuses_two_targets_and_reports_already_even_as_unchanged() {
    // Two targets: no interior text exists.
    let (mut app, mut session) = app_with(vec![
        simple_text(1, "a", p3(0.0, 0.0, 0.0), 0),
        simple_text(2, "a", p3(0.0, 10.0, 0.0), 1),
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::Distribute(TextAlignAxis::Y),
        }),
    )
    .expect_err("two targets cannot be distributed");
    assert_invalid(error, "textalign.distribute_needs_three");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // Four already-even texts: no write, no transaction, no undo entry.
    let (mut app, mut session) = four_distributed_texts();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::Distribute(TextAlignAxis::Y),
        }),
    )
    .expect("already even");
    assert!(outcome.changes.is_none(), "no ChangeSet");
    assert!(outcome.objects.is_empty(), "nothing was rewritten");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "textalign.unchanged"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn textalign_setspacing_places_extents_at_a_fixed_gap() {
    // Reading order top-to-bottom: 3, 2, 1. Entity 3 stays; each later extent's
    // top lands 3 units below the previous extent's bottom.
    let (mut app, mut session) = three_texts();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::SetSpacing {
                distance: Some(3.0),
                axis: TextAlignAxis::Y,
            },
        }),
    )
    .expect("TEXTALIGN SETSPACING 3 Y");
    assert_position(&app, 3, 20.0, 20.0);
    assert_position(&app, 2, 10.0, 15.0);
    assert_position(&app, 1, 0.0, 10.0);
    assert_eq!(outcome.objects.len(), 2, "only later extents moved");
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1);

    // Horizontal spacing walks left-to-right; entity 1 stays.
    let (mut app, mut session) = three_texts();
    execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::SetSpacing {
                distance: Some(3.0),
                axis: TextAlignAxis::X,
            },
        }),
    )
    .expect("TEXTALIGN SETSPACING 3 X");
    assert_position(&app, 1, 0.0, 0.0);
    assert_position(&app, 2, 7.0, 10.0);
    assert_position(&app, 3, 18.0, 20.0);
}
#[test]
pub(crate) fn textalign_current_options_use_each_texts_own_justification() {
    // Mixed vertical justification: 1 is Top, 2 is Middle, 3 is Baseline.
    let (mut app, mut session) = app_with(vec![
        text_entity(
            1,
            "ab",
            p3(0.0, 0.0, 0.0),
            2.0,
            TextAlignH::Left,
            TextAlignV::Top,
            0,
            "AcDbText",
        ),
        text_entity(
            2,
            "abcd",
            p3(10.0, 10.0, 0.0),
            2.0,
            TextAlignH::Left,
            TextAlignV::Middle,
            1,
            "AcDbText",
        ),
        text_entity(
            3,
            "abc",
            p3(20.0, 20.0, 0.0),
            2.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            2,
            "AcDbText",
        ),
    ]);
    select(&mut session, &[1, 2, 3]);
    let before = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::CurrentVertical,
        }),
    )
    .expect("TEXTALIGN CURRENTVERTICAL");
    // The first text's Top edge is y = 0. Entity 2's Middle anchor (10) moves to
    // 0 (position y 0); entity 3's Baseline anchor (20) moves to 0 too.
    assert_position(&app, 1, 0.0, 0.0);
    assert_position(&app, 2, 10.0, 0.0);
    assert_position(&app, 3, 20.0, 0.0);
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    // Mixed horizontal justification: 1 Left, 2 Center, 3 Right.
    let (mut app, mut session) = app_with(vec![
        text_entity(
            1,
            "ab",
            p3(0.0, 0.0, 0.0),
            2.0,
            TextAlignH::Left,
            TextAlignV::Baseline,
            0,
            "AcDbText",
        ),
        text_entity(
            2,
            "abcd",
            p3(10.0, 10.0, 0.0),
            2.0,
            TextAlignH::Center,
            TextAlignV::Baseline,
            1,
            "AcDbText",
        ),
        text_entity(
            3,
            "abc",
            p3(20.0, 20.0, 0.0),
            2.0,
            TextAlignH::Right,
            TextAlignV::Baseline,
            2,
            "AcDbText",
        ),
    ]);
    select(&mut session, &[1, 2, 3]);
    execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::CurrentHorizontal,
        }),
    )
    .expect("TEXTALIGN CURRENTHORIZONTAL");
    // The first text's Left edge is x = 0; the others' own anchors move to it.
    assert_position(&app, 1, 0.0, 0.0);
    assert_position(&app, 2, 0.0, 10.0);
    assert_position(&app, 3, 0.0, 20.0);
}
#[test]
pub(crate) fn textalign_setspacing_without_a_distance_and_negative_spacing_write_nothing() {
    let (mut app, mut session) = three_texts();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::SetSpacing {
                distance: None,
                axis: TextAlignAxis::Y,
            },
        }),
    )
    .expect_err("a bare SETSPACING has no distance");
    assert_invalid(error, "textalign.set_spacing_needs_value");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignSpacing(TextAlignSpacingCommand {
            spacing: TextAlignSpacing::SetSpacing {
                distance: Some(-1.0),
                axis: TextAlignAxis::Y,
            },
        }),
    )
    .expect_err("a negative spacing is refused");
    assert_invalid(error, "textalign.invalid_spacing");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_position(&app, 1, 0.0, 0.0);
}
