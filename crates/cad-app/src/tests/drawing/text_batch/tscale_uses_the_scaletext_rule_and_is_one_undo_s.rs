#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn tscale_uses_the_scaletext_rule_and_is_one_undo_step() {
    let tscale_source = text_entity(
        1,
        "hello",
        p3(3.0, 4.0, 0.0),
        2.5,
        TextAlignH::Center,
        TextAlignV::Middle,
        1,
        "AcDbMText",
    );
    let mut mtext = tscale_source.clone();
    if let SemanticGeometry::Text { wrap_width, .. } = &mut mtext.geometry {
        *wrap_width = Some(10.0);
    }
    let mut scaletext_source = mtext.clone();
    scaletext_source.id = EntityId(1);
    scaletext_source.object.id = ObjectId(1);

    // The SCALETEXT twin, driven by the session factor.
    let (mut reference_app, mut reference_session) = app_with(vec![scaletext_source.clone()]);
    reference_session
        .set_tool_parameter(ToolParameter::ScaleTextFactor, ToolValue::Number(2.0))
        .expect("factor 2");
    execute(
        &mut reference_app,
        &mut reference_session,
        CommandId::ScaleText,
        CommandPayload::ScaleText {
            refs: vec![ref_of(1)],
        },
    )
    .expect("SCALETEXT");

    // The TSCALE command, driven by the typed factor.
    let (mut app, mut session) = app_with(vec![mtext]);
    select(&mut session, &[1]);
    let before_revision = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::TextScale,
        CommandPayload::TextScale(TextScaleCommand { factor: 2.0 }),
    )
    .expect("TSCALE");

    assert_eq!(
        entity(&app, 1).unwrap().geometry,
        entity(&reference_app, 1).unwrap().geometry,
        "TSCALE and SCALETEXT share the one scaled_text rule"
    );
    let SemanticGeometry::Text {
        height,
        wrap_width,
        position,
        ..
    } = &entity(&app, 1).unwrap().geometry
    else {
        panic!("expected Text");
    };
    assert!(near(*height, 5.0), "2.5 × 2 = 5");
    assert_eq!(*wrap_width, Some(20.0), "the MTEXT wrap width scales too");
    assert_eq!(*position, p3(3.0, 4.0, 0.0), "position is untouched");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let SemanticGeometry::Text { height, .. } = &entity(&app, 1).unwrap().geometry else {
        panic!("expected Text");
    };
    assert!(near(*height, 2.5));
}
#[test]
pub(crate) fn tscale_refuses_a_non_positive_factor_and_a_mixed_selection() {
    let (mut app, mut session) = app_with(vec![
        simple_text(1, "a", p3(0.0, 0.0, 0.0), 0),
        line_entity(2),
    ]);
    select(&mut session, &[1]);
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextScale,
        CommandPayload::TextScale(TextScaleCommand { factor: 0.0 }),
    )
    .expect_err("zero is refused");
    assert_invalid(error, "tscale.invalid_factor");
    assert_eq!(revision(&app), before_revision);

    select(&mut session, &[1, 2]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextScale,
        CommandPayload::TextScale(TextScaleCommand { factor: 2.0 }),
    )
    .expect_err("a mixed selection is refused whole");
    assert_unsupported(error, "Text and MText only");
    assert_eq!(undo_depth(&app), 0);
}

// --- TEXTALIGN ---------------------------------------------------------------
#[test]
pub(crate) fn textalign_moves_to_the_common_left_edge_and_undo_restores_the_positions() {
    let (mut app, mut session) = app_with(vec![
        simple_text(1, "ab", p3(0.0, 0.0, 0.0), 0),
        simple_text(2, "abcd", p3(10.0, 5.0, 0.0), 1),
    ]);
    select(&mut session, &[1, 2]);
    let before_revision = revision(&app);

    execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignEdges(TextAlignCommand {
            edge: TextAlignEdge::Left,
        }),
    )
    .expect("TEXTALIGN LEFT");

    let first = entity(&app, 1).unwrap();
    let second = entity(&app, 2).unwrap();
    let SemanticGeometry::Text { position: a, .. } = &first.geometry else {
        panic!("expected Text");
    };
    let SemanticGeometry::Text { position: b, .. } = &second.geometry else {
        panic!("expected Text");
    };
    assert!(near(a.x, 0.0), "the left-most text does not move");
    assert!(
        near(b.x, 0.0),
        "the second text moves to the common left edge"
    );
    assert!(near(b.y, 5.0), "the other axis is untouched");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let SemanticGeometry::Text { position, .. } = &entity(&app, 2).unwrap().geometry else {
        panic!("expected Text");
    };
    assert!(near(position.x, 10.0), "undo restores the position");
}
#[test]
pub(crate) fn textalign_refuses_fewer_than_two_targets() {
    let (mut app, mut session) = app_with(vec![simple_text(1, "a", p3(0.0, 0.0, 0.0), 0)]);
    select(&mut session, &[1]);
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::TextAlignEdges,
        CommandPayload::TextAlignEdges(TextAlignCommand {
            edge: TextAlignEdge::Top,
        }),
    )
    .expect_err("one target cannot align");
    assert_invalid(error, "textalign.needs_two");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}

// --- TCOUNT ------------------------------------------------------------------
#[test]
pub(crate) fn tcount_numbers_in_reading_order_with_prefix_and_suffix() {
    let (mut app, mut session) = app_with(vec![
        simple_text(1, "x", p3(5.0, 10.0, 0.0), 0),
        simple_text(2, "x", p3(1.0, 10.0, 0.0), 1),
        simple_text(3, "x", p3(0.0, 0.0, 0.0), 2),
    ]);
    select(&mut session, &[1, 2, 3]);
    let before_revision = revision(&app);

    execute(
        &mut app,
        &mut session,
        CommandId::TextCount,
        CommandPayload::TextCount(TCountCommand {
            start: 10,
            step: 5,
            prefix: "A".into(),
            suffix: "-".into(),
        }),
    )
    .expect("TCOUNT");

    // Top-to-bottom, then left-to-right: (1,10) is #1, (5,10) is #2, (0,0) is #3.
    assert_eq!(text_of(&app, 2), "A10-");
    assert_eq!(text_of(&app, 1), "A15-");
    assert_eq!(text_of(&app, 3), "A20-");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(text_of(&app, 1), "x");
    assert_eq!(text_of(&app, 2), "x");
    assert_eq!(text_of(&app, 3), "x");
}
#[test]
pub(crate) fn tcount_refuses_a_non_positive_step() {
    let (mut app, mut session) = app_with(vec![simple_text(1, "x", p3(0.0, 0.0, 0.0), 0)]);
    select(&mut session, &[1]);
    let before_revision = revision(&app);
    for step in [0, -1] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::TextCount,
            CommandPayload::TextCount(TCountCommand {
                start: 1,
                step,
                prefix: String::new(),
                suffix: String::new(),
            }),
        )
        .expect_err("a non-positive step is refused");
        assert_invalid(error, "tcount.invalid_step");
    }
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}

// --- TEXTMASK / TEXTUNMASK ---------------------------------------------------
#[test]
pub(crate) fn textmask_inserts_an_independent_wipeout_behind_the_text() {
    let (mut app, mut session) = app_with(vec![simple_text(1, "abcd", p3(0.0, 0.0, 0.0), 5)]);
    select(&mut session, &[1]);
    let before_count = entity_count(&app);

    execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        CommandPayload::None,
    )
    .expect("TEXTMASK");

    assert_eq!(entity_count(&app), before_count + 1);
    let mask = find_by_type(&app, "AcDbWipeout").expect("the AcDbWipeout mask");
    assert_eq!(mask.layer, LayerId(7), "the text's layer");
    assert_eq!(mask.draw_order, 4, "just below the text's draw order");
    let SemanticGeometry::Mask { boundary, inverted } = &mask.geometry else {
        panic!("expected a Mask");
    };
    assert_eq!(boundary.len(), 4, "the estimated bounds rectangle");
    assert!(!*inverted);
    // Height 2.0, offset 0.35 -> 0.7 world units on every side.
    assert_eq!(boundary[0], p3(-0.7, -0.7, 0.0));
    assert_eq!(boundary[1], p3(8.7, -0.7, 0.0));
    assert_eq!(boundary[2], p3(8.7, 2.7, 0.0));
    assert_eq!(boundary[3], p3(-0.7, 2.7, 0.0));
    assert!(entity(&app, 1).is_some(), "the text is retained");
    assert_eq!(
        session.textmask_groups.len(),
        1,
        "text and mask are grouped"
    );
    let group = session.textmask_groups.groups().next().unwrap();
    assert!(group.name.starts_with("*TEXTMASK-"));
    assert_eq!(group.members.len(), 2);
    assert_eq!(group.members[0].entity, EntityId(1));
    assert_eq!(group.members[1].entity, mask.id);
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn textunmask_deletes_the_selected_mask_inside_the_text_bounds() {
    let (mut app, mut session) = app_with(vec![simple_text(1, "abcd", p3(0.0, 0.0, 0.0), 5)]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        CommandPayload::None,
    )
    .expect("TEXTMASK");
    let mask = find_by_type(&app, "AcDbWipeout").expect("mask");
    select(&mut session, &[1, mask.id.0]);

    execute(
        &mut app,
        &mut session,
        CommandId::TextUnmask,
        CommandPayload::None,
    )
    .expect("TEXTUNMASK");

    assert!(
        find_by_type(&app, "AcDbWipeout").is_none(),
        "the mask is deleted"
    );
    assert!(entity(&app, 1).is_some(), "the text is kept");
    assert_eq!(undo_depth(&app), 2, "mask create + unmask");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        find_by_type(&app, "AcDbWipeout").is_some(),
        "undo restores the mask"
    );
}
#[test]
pub(crate) fn textunmask_with_only_masks_selected_deletes_them() {
    let (mut app, mut session) = app_with(vec![simple_text(1, "abcd", p3(0.0, 0.0, 0.0), 5)]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        CommandPayload::None,
    )
    .expect("TEXTMASK");
    let mask = find_by_type(&app, "AcDbWipeout").expect("mask");
    select(&mut session, &[mask.id.0]);

    execute(
        &mut app,
        &mut session,
        CommandId::TextUnmask,
        CommandPayload::None,
    )
    .expect("TEXTUNMASK with only a mask selected");
    assert!(find_by_type(&app, "AcDbWipeout").is_none());
}
#[test]
pub(crate) fn textunmask_with_only_text_selected_removes_its_grouped_mask() {
    let (mut app, mut session) = app_with(vec![simple_text(1, "abcd", p3(0.0, 0.0, 0.0), 5)]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::TextMask,
        CommandPayload::None,
    )
    .expect("TEXTMASK");
    assert_eq!(session.textmask_groups.len(), 1);
    let depth = undo_depth(&app);
    // The group names the exact mask, so selecting only the text removes it.
    execute(
        &mut app,
        &mut session,
        CommandId::TextUnmask,
        CommandPayload::None,
    )
    .expect("TEXTUNMASK follows the group");
    assert!(
        find_by_type(&app, "AcDbWipeout").is_none(),
        "the grouped mask is removed without scanning unrelated masks"
    );
    assert!(
        session.textmask_groups.is_empty(),
        "the TEXTMASK group is cleaned up"
    );
    assert_eq!(undo_depth(&app), depth + 1);
}
pub(crate) fn textmask_payload(options: crate::command_payload::TextMaskOptions) -> CommandPayload {
    CommandPayload::Annotation(Box::new(AnnotationBatchPayload::Utility(Box::new(
        crate::command_payload::UtilityPayload::TextMask(options),
    ))))
}
