#[test]
pub(crate) fn a_tablestyle_border_state_write_keeps_each_edges_own_appearance() {
    let (mut app, mut session) = table_with_divergent_style_app();
    let id = EntityId(1);
    let before = revision(&app);
    let undo_before = undo_depth(&app);

    // Hide every edge; each edge keeps its own colour, lineweight and spacing.
    let command = TableStyleCommand {
        rows: vec![TableRowStyleCommand {
            scope: Some(TableStyleRowScope::One(TableRowKind::Data)),
            borders: vec![(TableStyleEdge::All, false, None)],
            ..TableRowStyleCommand::default()
        }],
        ..TableStyleCommand::default()
    };
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableStyleList),
        CommandPayload::Table(Box::new(TablePayload::Style(Box::new(command)))),
    )
    .expect("BORDER ALL OFF writes");
    assert!(revision(&app).0 > before.0, "the write bumps the revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let hidden = stored_table_of(&app, id).style().borders.clone();
    for (edge, border) in [
        ("top", &hidden.top),
        ("right", &hidden.right),
        ("bottom", &hidden.bottom),
        ("left", &hidden.left),
    ] {
        assert!(!border.visible, "{edge} is hidden");
    }
    assert_eq!(hidden.top.color, Some([255, 0, 0]));
    assert_eq!(hidden.top.lineweight_hundredths, Some(25));
    assert!(
        (hidden.top.double_spacing - 0.25).abs() < 1e-9,
        "OFF keeps top spacing"
    );
    assert_eq!(hidden.right.color, Some([0, 255, 0]));
    assert_eq!(hidden.right.lineweight_hundredths, Some(50));
    assert_eq!(hidden.bottom.color, Some([0, 0, 255]));
    assert_eq!(hidden.bottom.lineweight_hundredths, Some(70));
    assert!(
        (hidden.bottom.double_spacing - 0.1).abs() < 1e-9,
        "OFF keeps bottom spacing"
    );
    assert_eq!(hidden.left.color, Some([255, 255, 0]));
    assert_eq!(hidden.left.lineweight_hundredths, Some(25));

    // Show every edge again: `BORDER ALL ON` keeps each edge's own appearance
    // and spacing instead of copying the top edge onto all four.
    let command = TableStyleCommand {
        rows: vec![TableRowStyleCommand {
            scope: Some(TableStyleRowScope::One(TableRowKind::Data)),
            borders: vec![(TableStyleEdge::All, true, None)],
            ..TableRowStyleCommand::default()
        }],
        ..TableStyleCommand::default()
    };
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableStyleList),
        CommandPayload::Table(Box::new(TablePayload::Style(Box::new(command)))),
    )
    .expect("BORDER ALL ON writes");
    assert_eq!(undo_depth(&app), undo_before + 2, "one more undo step");
    let shown = stored_table_of(&app, id).style().borders.clone();
    for (edge, border) in [
        ("top", &shown.top),
        ("right", &shown.right),
        ("bottom", &shown.bottom),
        ("left", &shown.left),
    ] {
        assert!(border.visible, "{edge} is shown");
    }
    assert_eq!(shown.top.color, Some([255, 0, 0]));
    assert_eq!(shown.top.lineweight_hundredths, Some(25));
    assert!(
        (shown.top.double_spacing - 0.25).abs() < 1e-9,
        "ON keeps top spacing"
    );
    assert_eq!(shown.right.color, Some([0, 255, 0]));
    assert_eq!(shown.right.lineweight_hundredths, Some(50));
    assert_eq!(shown.bottom.color, Some([0, 0, 255]));
    assert_eq!(shown.bottom.lineweight_hundredths, Some(70));
    assert!(
        (shown.bottom.double_spacing - 0.1).abs() < 1e-9,
        "ON keeps bottom spacing"
    );
    assert_eq!(shown.left.color, Some([255, 255, 0]));
    assert_eq!(shown.left.lineweight_hundredths, Some(25));
    // The write keeps the table's derived display: the border re-resolution
    // still renders (a style write must not drop the table geometry).
    let table = stored_table_of(&app, id);
    assert!(
        table.display().iter().count() > 0,
        "the table still derives a display after the border-state write"
    );
}
