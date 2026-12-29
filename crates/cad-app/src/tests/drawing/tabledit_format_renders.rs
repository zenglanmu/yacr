
#[test]
fn tabledit_format_renders_the_formatted_value_and_keeps_the_raw_text_and_property_value() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 1);
    text_edit(&mut app, &mut session, 1, 1, "1234.5");
    // Prime the revision-tagged bounds memo with the raw text's extent.
    let bounds_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .bounds()
        .expect("the table has an extent");
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);
    let outcome = table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::DecimalNumber),
                unit_type: Some(TableUnitType::Unitless),
                format_string: Some("%lu2%pr2".to_string()),
            },
        ),
    )
    .expect("FORMAT DATATYPE/UNIT/FMT writes");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    // The update announces the table as a changed representation, so any scene
    // cache built from the old revision is invalidated by the revision bump.
    let changes = outcome.changes.as_ref().expect("a change set");
    let announced = changes
        .changes
        .iter()
        .find_map(|change| match change {
            cad_db::ObjectChange::Update(object, mask) if object.0 == id.0 => {
                Some(mask.invalidates_representation())
            }
            _ => None,
        })
        .expect("the table entity is announced");
    assert!(
        announced,
        "a format edit must invalidate the entity's derived representation"
    );
    assert_eq!(changes.before, before_revision);
    assert_eq!(changes.after, revision(&app));
    // The formatted text ("1234.50", one character wider than "1234.5") must
    // be reflected by the next bounds read, not served from the old memo.
    let bounds_after = app.workspace.documents[&DocumentId(1)]
        .drawing
        .bounds()
        .expect("the table has an extent");
    assert!(
        bounds_after.1.x > bounds_before.1.x,
        "the formatted display extent must replace the stale memo: before {:?}, after {:?}",
        bounds_before,
        bounds_after
    );

    let table = stored_table_of(&app, id);
    let cell = table.cell(0, 0).expect("cell");
    assert_eq!(cell.text, "1234.5", "the stored raw value is untouched");
    assert_eq!(
        cell.format,
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2")
    );
    assert_eq!(
        cell.state,
        TableCellState::NONE,
        "the state stays unchanged"
    );
    // Properties / FIND / CSV read the stored raw text, never the derived
    // display string.
    assert_eq!(table.texts(), vec!["1234.5".to_string()]);
    assert_eq!(
        display_texts(&table),
        vec!["1234.50".to_string()],
        "the derived display shows the formatted value"
    );
    assert!(table.cell_format_fallbacks().is_empty());

    // Editing the raw text re-renders through the same stored format; the
    // stored value is still exactly what was typed.
    text_edit(&mut app, &mut session, 1, 1, "7.256");
    let table = stored_table_of(&app, id);
    assert_eq!(table.cell(0, 0).expect("cell").text, "7.256");
    assert_eq!(display_texts(&table), vec!["7.26".to_string()]);
}

#[test]
fn unsupported_format_and_locks_leave_the_display_raw_or_formatted_as_appropriate() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 1);
    text_edit(&mut app, &mut session, 1, 1, "50");
    table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::Percentage),
                unit_type: Some(TableUnitType::Percentage),
                format_string: Some(String::new()),
            },
        ),
    )
    .expect("Percentage format is stored verbatim");
    let table = stored_table_of(&app, id);
    assert_eq!(table.cell(0, 0).expect("cell").text, "50");
    assert_eq!(
        table.cell(0, 0).expect("cell").format.data_type,
        "Percentage"
    );
    assert_eq!(
        display_texts(&table),
        vec!["50".to_string()],
        "an unsupported data type keeps the raw text"
    );
    let fallbacks = table.cell_format_fallbacks();
    assert_eq!(fallbacks.len(), 1, "{fallbacks:?}");
    assert_eq!(
        fallbacks[0].error.reason,
        cad_domain::TableFormatReason::UnsupportedDataType
    );

    // A lock is edit policy only: it changes neither the stored value nor the
    // display.
    let before = display_texts(&table);
    lock(
        &mut app,
        &mut session,
        address(1, 1),
        true,
        TableCellLockScope::All,
    )
    .expect("LOCK ALL writes");
    let table = stored_table_of(&app, id);
    assert_eq!(
        table.cell(0, 0).expect("cell").state,
        TableCellState::CONTENT_LOCKED.union(TableCellState::FORMAT_LOCKED)
    );
    assert_eq!(table.cell(0, 0).expect("cell").text, "50");
    assert_eq!(display_texts(&table), before);
}
