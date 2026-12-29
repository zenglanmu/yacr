
#[test]
pub(crate) fn bomrollup_reason_all_sources_missing_stay_silent() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.bom_rollup_created");
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert!(
        table.rows.iter().all(|row| row.values.is_empty()),
        "every source row is missing every extra column: silent blank"
    );
}

#[test]
pub(crate) fn bomrollup_reason_missing_and_blank_without_a_value_stay_silent() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        // Sheet 1: PART_A is blank; sheet 2 keeps PART_A missing.
        sheet_row_mut(&mut session, layout, "PART_A")
            .values
            .insert("DESCRIPTION".into(), "   ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_eq!(
        outcome.diagnostics.len(),
        1,
        "missing and blank rows with no value agree on no value: {:?}",
        outcome
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.message.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.bom_rollup_created");
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert!(
        table.rows.iter().all(|row| row.values.is_empty()),
        "a missing row and a blank row agree on no value and stay silent"
    );
}
