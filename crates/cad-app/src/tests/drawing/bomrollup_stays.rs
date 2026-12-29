
#[test]
pub(crate) fn bomrollup_stays_read_only_and_a_new_rollup_picks_up_changed_sources() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "WEIGHT", "WEIGHT").expect("weight");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    set_value(&mut app, &mut session, 1, "WEIGHT", "2.5");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "Shaft");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    set_value(&mut app, &mut session, 1, "WEIGHT", "2.5");
    execute(&mut app, &mut session, CommandId::NewSheet);
    rollup(&mut app, &mut session).expect("first roll-up");

    for (id, payload) in [
        (
            CommandId::BomSet,
            CommandPayload::BomSet(crate::BomSetInput {
                item: 1,
                field: "WEIGHT".into(),
                value: "9".into(),
            }),
        ),
        (CommandId::BomDelete, CommandPayload::BomDelete(1)),
        (CommandId::BomClear, CommandPayload::None),
        (CommandId::BomRenumber, CommandPayload::None),
        (
            CommandId::BomInsert,
            CommandPayload::BomInsert(crate::BomInsertInput {
                part: "PART_Z".into(),
                quantity: 1,
            }),
        ),
        (
            CommandId::BomTemplate,
            CommandPayload::BomTemplate(crate::BomTemplateInput {
                field: "HEIGHT".into(),
                slot: None,
                value: "4".into(),
            }),
        ),
        (
            CommandId::BomTemplateSave,
            CommandPayload::BomTemplatePreset(crate::BomTemplatePresetInput {
                action: "SAVE".into(),
                name: "STD".into(),
            }),
        ),
    ] {
        let error = app
            .execute(
                &mut session,
                Command {
                    schema_version: 1,
                    id,
                    document: DocumentId(1),
                    viewport: ViewportId(1),
                    payload,
                },
            )
            .expect_err("read-only");
        assert!(
            format!("{error}").contains("drawing.bom_rollup"),
            "{id:?}: {error}"
        );
    }

    // Change a source value on sheet 1 so PART_A's WEIGHT now conflicts with
    // sheet 2, then roll up onto a fresh empty sheet: WEIGHT is dropped.
    let sheet_one = session
        .drawing_bom
        .iter()
        .find(|table| !table.rollup)
        .expect("source table")
        .sheet;
    session.active_space = SpaceId::Paper(sheet_one);
    set_value(&mut app, &mut session, 1, "WEIGHT", "3.0");
    execute(&mut app, &mut session, CommandId::NewSheet);
    let new_layout = active_layout(&session);
    rollup(&mut app, &mut session).expect("refreshed roll-up");
    let table = rollup_table(&session);
    assert_eq!(table.sheet, new_layout);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 4, "2 + 2");
    assert_eq!(
        table.rows[0].values.get("DESCRIPTION").map(String::as_str),
        Some("Plate")
    );
    assert!(!table.rows[0].values.contains_key("WEIGHT"));
    let texts = layout_texts(&app, new_layout);
    assert!(texts.iter().any(|text| text == "Plate"));
    assert!(texts.iter().any(|text| text == "WEIGHT"), "header only");
    assert!(!texts.iter().any(|text| text == "2.5"));
    assert!(!texts.iter().any(|text| text == "3.0"));
}
