
#[test]
fn layout_delete_renumbers_remaining_sheets_and_undo_restores_them() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("second sheet");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("third sheet");
    let first = layout_named(&app, "Sheet1");
    let second = layout_named(&app, "Sheet2");
    let third = layout_named(&app, "Sheet3");
    assert_sheet_numbers(
        &app,
        &[Some("SHEET 1/3"), Some("SHEET 2/3"), Some("SHEET 3/3")],
    );
    let before = drawing(&app).revision();
    let depth = undo_depth(&app);

    // Delete a non-active middle sheet: sheet 3 moves to position 2.
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Set {
            name: "Sheet1".into(),
        }),
    )
    .expect("switch to sheet 1");
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Delete {
            name: "Sheet2".into(),
        }),
    )
    .expect("LAYOUT DELETE");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "layout.deleted"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "layout.delete.paper_entities"));
    assert_eq!(layout_ids(&app), vec![first, third]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert!(matches!(session.active_space, SpaceId::Paper(id) if id == first));
    assert!(
        drawing(&app)
            .entities()
            .all(|entity| entity.space != SpaceId::Paper(second)),
        "the deleted sheet's paper entities go with it"
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo LAYOUT DELETE");
    assert_eq!(layout_ids(&app), vec![first, second, third]);
    assert_sheet_numbers(
        &app,
        &[Some("SHEET 1/3"), Some("SHEET 2/3"), Some("SHEET 3/3")],
    );
    assert_eq!(
        drawing(&app)
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(second))
            .count(),
        19,
        "undo restores the deleted sheet's entities"
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 2),
        "the delete and its undo are one revision each"
    );

    // Deleting the active sheet falls back to the first remaining layout and
    // still renumbers the survivors.
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Set {
            name: "Sheet2".into(),
        }),
    )
    .expect("switch to sheet 2");
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Delete {
            name: "Sheet2".into(),
        }),
    )
    .expect("delete the active sheet");
    assert_eq!(layout_ids(&app), vec![first, third]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert!(matches!(session.active_space, SpaceId::Paper(id) if id == first));
}

#[test]
fn layout_delete_last_sheet_refuses_without_renumbering() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("only sheet");
    let first = layout_named(&app, "Sheet1");
    let before = drawing(&app).revision();
    let depth = undo_depth(&app);
    let error = run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Delete {
            name: "Sheet1".into(),
        }),
    )
    .expect_err("the last layout is refused");
    let message = format!("{error}");
    assert!(message.contains("layout.last_layout"), "{message}");
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(undo_depth(&app), depth);
    assert_sheet_numbers(&app, &[Some("SHEET 1/1")]);
    assert_eq!(sheet_text_position(&app, first), Some((233.0, 33.0)));
    assert_eq!(
        drawing(&app)
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(first))
            .count(),
        19
    );
}

#[test]
fn missing_title_blocks_are_skipped_and_stale_numbers_are_corrected() {
    // Three hand-made layouts: 1 and 3 carry the stale "SHEET 1/1" default
    // page text, 2 has no title block at all.
    let mut b = base_builder();
    for (id, name) in [(1u128, "Manual1"), (2, "Manual2"), (3, "Manual3")] {
        b.insert_layout(Layout {
            id: LayoutId(id),
            name: name.into(),
            viewports: Vec::new(),
        })
        .unwrap();
    }
    let anchor = crate::drawing_title::DrawingTitleField::Sheet.anchor_on(297.0);
    for (id, layout) in [(10u128, 1u128), (11, 3)] {
        b.insert_entity(crate::drawing_title::paper_text(
            EntityId(id),
            LayoutId(layout),
            anchor,
            "SHEET 1/1".into(),
            4.0,
            0,
        ))
        .unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(b);
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET with hand-made layouts");
    assert_sheet_numbers(
        &app,
        &[
            Some("SHEET 1/4"),
            None,
            Some("SHEET 3/4"),
            Some("SHEET 4/4"),
        ],
    );
}
