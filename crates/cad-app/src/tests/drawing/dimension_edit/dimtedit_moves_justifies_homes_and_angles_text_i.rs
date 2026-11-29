#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dimtedit_moves_justifies_homes_and_angles_text_in_one_undo_each() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A]);
    let before = revision(&app);

    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Move { x: 3.0, y: 4.0 }),
    )
    .unwrap();
    assert_eq!(out.objects, vec![ObjectId(DIM_A)]);
    let dimension = stored(&app, DIM_A);
    assert_eq!(dimension.definition().text_middle, point(3.0, 4.0));
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), 1);

    // ANGLE keeps the text centre where MOVE put it and stores radians about the
    // UCS X axis; 0 is the "derive" sentinel.
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Angle { degrees: 30.0 }),
    )
    .unwrap();
    let dimension = stored(&app, DIM_A);
    assert_eq!(dimension.definition().text_middle, point(3.0, 4.0));
    assert!(approx(
        dimension.definition().text_rotation,
        std::f64::consts::PI / 6.0
    ));
    assert_eq!(undo_depth(&app), 2);

    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Angle { degrees: 0.0 }),
    )
    .unwrap();
    assert!(approx(stored(&app, DIM_A).definition().text_rotation, 0.0));
    assert_eq!(undo_depth(&app), 3);

    // LEFT/RIGHT/CENTER place the text anchor at the low/high/mid projection of
    // the two extension-line origins on the dimension line (y = -5 here).
    for (option, expected_x) in [
        (DimTextEditCommand::Left, 0.0),
        (DimTextEditCommand::Right, 10.0),
        (DimTextEditCommand::Center, 5.0),
    ] {
        execute(
            &mut app,
            &mut session,
            CommandId::DimTextEdit,
            text_edit_payload(option),
        )
        .unwrap();
        let middle = stored(&app, DIM_A).definition().text_middle;
        assert!(approx(middle.x, expected_x), "{option:?}: {middle:?}");
        assert!(approx(middle.y, -5.0), "{option:?}: {middle:?}");
    }
    let after_justify = undo_depth(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Center),
    )
    .unwrap();
    assert_eq!(out.diagnostics[0].code, "dimtedit.unchanged");
    assert_eq!(undo_depth(&app), after_justify);

    // HOME restores the derived position only; the rotation stays as set.
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Angle { degrees: 15.0 }),
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Home),
    )
    .unwrap();
    let dimension = stored(&app, DIM_A);
    assert_eq!(dimension.definition().text_middle, point(0.0, 0.0));
    assert!(approx(
        dimension.definition().text_rotation,
        15.0f64.to_radians()
    ));
}
#[test]
pub(crate) fn dimtedit_justifies_glyph_alignment_and_undo_redo_restore_it() {
    let (mut app, mut session) = dimension_edit_app();
    select(&mut session, &[DIM_A]);
    let text_align = |app: &Application, id: u128| -> TextAlignH {
        stored(app, id)
            .display()
            .iter()
            .find_map(|child| match child {
                SemanticGeometry::Text { h_align, .. } => Some(*h_align),
                _ => None,
            })
            .expect("the dimension has a text child")
    };
    // Synthesis centres the glyphs and the fixture stores the default anchor.
    assert_eq!(stored(&app, DIM_A).text_h_align(), TextAlignH::Center);
    assert_eq!(text_align(&app, DIM_A), TextAlignH::Center);
    assert_eq!(undo_depth(&app), 0);

    // LEFT/RIGHT/CENTER set both the anchor and the glyph alignment.
    for (option, expected_align, expected_x) in [
        (DimTextEditCommand::Left, TextAlignH::Left, 0.0),
        (DimTextEditCommand::Right, TextAlignH::Right, 10.0),
        (DimTextEditCommand::Center, TextAlignH::Center, 5.0),
    ] {
        execute(
            &mut app,
            &mut session,
            CommandId::DimTextEdit,
            text_edit_payload(option),
        )
        .unwrap();
        let dimension = stored(&app, DIM_A);
        assert_eq!(dimension.text_h_align(), expected_align, "{option:?}");
        assert_eq!(text_align(&app, DIM_A), expected_align, "{option:?}");
        let middle = dimension.definition().text_middle;
        assert!(approx(middle.x, expected_x), "{option:?}: {middle:?}");
        assert!(approx(middle.y, -5.0), "{option:?}: {middle:?}");
    }

    // Move/Home/Angle preserve the current alignment (here LEFT).
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Left),
    )
    .unwrap();
    for (option, expected_middle) in [
        (DimTextEditCommand::Move { x: 3.0, y: 4.0 }, point(3.0, 4.0)),
        (DimTextEditCommand::Home, point(0.0, 0.0)),
        (DimTextEditCommand::Angle { degrees: 15.0 }, point(0.0, 0.0)),
    ] {
        execute(
            &mut app,
            &mut session,
            CommandId::DimTextEdit,
            text_edit_payload(option),
        )
        .unwrap();
        let dimension = stored(&app, DIM_A);
        assert_eq!(dimension.text_h_align(), TextAlignH::Left, "{option:?}");
        assert_eq!(text_align(&app, DIM_A), TextAlignH::Left, "{option:?}");
        assert_eq!(
            dimension.definition().text_middle,
            expected_middle,
            "{option:?}"
        );
    }

    // One undo step per justify; UNDO restores the previous anchor *and*
    // alignment, REDO reapplies both.
    let before_undo = undo_depth(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Center),
    )
    .unwrap();
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(stored(&app, DIM_A).text_h_align(), TextAlignH::Center);
    assert!(approx(stored(&app, DIM_A).definition().text_middle.x, 5.0));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let undone = stored(&app, DIM_A);
    assert_eq!(undone.text_h_align(), TextAlignH::Left);
    assert_eq!(text_align(&app, DIM_A), TextAlignH::Left);
    assert_eq!(undone.definition().text_middle, point(0.0, 0.0));
    assert_eq!(undo_depth(&app), before_undo);

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    let redone = stored(&app, DIM_A);
    assert_eq!(redone.text_h_align(), TextAlignH::Center);
    assert_eq!(text_align(&app, DIM_A), TextAlignH::Center);
    assert!(approx(redone.definition().text_middle.x, 5.0));
    assert_eq!(undo_depth(&app), before_undo + 1);
}
#[test]
pub(crate) fn dimtedit_justifies_radius_aligned_angular_and_ordinate_along_their_dimension_lines() {
    let (mut app, mut session) = dimension_edit_app();
    // Radius: LEFT is the centre-side end of the leader, RIGHT the arc-side.
    select(&mut session, &[DIM_RADIAL]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Left),
    )
    .unwrap();
    assert_eq!(
        stored(&app, DIM_RADIAL).definition().text_middle,
        point(500.0, 0.0)
    );
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Right),
    )
    .unwrap();
    assert_eq!(
        stored(&app, DIM_RADIAL).definition().text_middle,
        point(505.0, 0.0)
    );

    // Aligned is part of the linear family and is admitted.
    select(&mut session, &[DIMROTATED_ID]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Right),
    )
    .unwrap();
    let middle = stored(&app, DIMROTATED_ID).definition().text_middle;
    assert!(
        approx(middle.x, 42.5) && approx(middle.y, 17.5),
        "{middle:?}"
    );

    // Ordinate: the leader is the dimension line, so LEFT is the feature end,
    // RIGHT the leader end and CENTER the midpoint between them.
    select(&mut session, &[DIM_ORDINATE]);
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Left),
    )
    .unwrap();
    assert_eq!(
        stored(&app, DIM_ORDINATE).definition().text_middle,
        point(600.0, 0.0)
    );
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Right),
    )
    .unwrap();
    assert_eq!(
        stored(&app, DIM_ORDINATE).definition().text_middle,
        point(600.0, 5.0)
    );
    execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Center),
    )
    .unwrap();
    assert_eq!(
        stored(&app, DIM_ORDINATE).definition().text_middle,
        point(600.0, 2.5)
    );

    // Angular: the dimension arc is the dimension line. The fixture arc runs
    // from 0 to 90 degrees about (700, 0) at radius sqrt(50).
    select(&mut session, &[DIM_ANGULAR]);
    let radius = 50.0_f64.sqrt();
    for (option, expected) in [
        (DimTextEditCommand::Left, point(700.0 + radius, 0.0)),
        (DimTextEditCommand::Right, point(700.0, radius)),
        (
            DimTextEditCommand::Center,
            point(
                700.0 + radius * std::f64::consts::FRAC_1_SQRT_2,
                radius * std::f64::consts::FRAC_1_SQRT_2,
            ),
        ),
    ] {
        execute(
            &mut app,
            &mut session,
            CommandId::DimTextEdit,
            text_edit_payload(option),
        )
        .unwrap();
        let middle = stored(&app, DIM_ANGULAR).definition().text_middle;
        assert!(
            approx(middle.x, expected.x) && approx(middle.y, expected.y),
            "{option:?}: {middle:?} != {expected:?}"
        );
    }
}
#[test]
pub(crate) fn dimtedit_refuses_oblique_and_a_picture_arc_by_name() {
    let (mut app, mut session) = dimension_edit_app();
    let before = revision(&app);
    let undo_before = undo_depth(&app);

    // OBLIQUE needs a glyph-level slant angle this build's text model has no
    // field for: a named capability refusal that writes nothing.
    select(&mut session, &[DIM_A]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Oblique { degrees: 15.0 }),
    )
    .unwrap_err();
    let text = format!("{error}");
    assert!(text.contains("dimtedit.oblique_unsupported"), "{text}");
    assert!(text.contains("oblique"), "{text}");

    // An imported picture-branch angular dimension has no arc to justify along.
    select(&mut session, &[DIM_ANGULAR_PICTURE]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Left),
    )
    .unwrap_err();
    let text = format!("{error}");
    assert!(text.contains("dimtedit.justify_unsupported"), "{text}");
    assert!(text.contains("angular dimension"), "{text}");
    assert!(text.contains("no dimension arc"), "{text}");

    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), undo_before);
}
#[test]
pub(crate) fn dimtedit_refuses_the_wrong_selection_count_and_non_dimensions() {
    let (mut app, mut session) = dimension_edit_app();
    let before = revision(&app);

    for ids in [&[][..], &[DIM_A, DIM_B][..]] {
        select(&mut session, ids);
        let error = execute(
            &mut app,
            &mut session,
            CommandId::DimTextEdit,
            text_edit_payload(DimTextEditCommand::Home),
        )
        .unwrap_err();
        assert!(format!("{error}").contains("dimtedit.selection"), "{error}");
    }

    select(&mut session, &[LINE_A]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimTextEdit,
        text_edit_payload(DimTextEditCommand::Home),
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("dimtedit.not_dimension"),
        "{error}"
    );

    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
