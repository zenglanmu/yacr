#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn column(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    key: &str,
    header: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::BomColumn,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::BomColumn(crate::BomColumnInput {
                action: action.into(),
                key: key.into(),
                header: header.into(),
            }),
        },
    )
}
#[test]
pub(crate) fn bomcolumn_adds_editable_description_and_material_columns() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    assert_eq!(session.bom_columns.len(), 2);
    assert_eq!(session.bom_columns[0].header, "DESCRIPTION");
    // The re-rendered table already prints both headers.
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "DESCRIPTION"));
    assert!(texts.iter().any(|text| text == "MATERIAL"));
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 1,
            field: "DESCRIPTION".into(),
            value: "BRACKET".into(),
        }),
    );
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 1,
            field: "MATERIAL".into(),
            value: "AL 6061".into(),
        }),
    );
    let table = session.drawing_bom.first().expect("table");
    assert_eq!(table.rows[0].values["DESCRIPTION"], "BRACKET");
    assert_eq!(table.rows[0].values["MATERIAL"], "AL 6061");
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "BRACKET"));
    assert!(texts.iter().any(|text| text == "AL 6061"));
    // Per-sheet width override for the extra column.
    edit(
        &mut app,
        &mut session,
        CommandId::BomTemplate,
        CommandPayload::BomTemplate(crate::BomTemplateInput {
            field: "WIDTH".into(),
            slot: Some("DESCRIPTION".into()),
            value: "40".into(),
        }),
    );
    assert_eq!(
        session
            .drawing_bom
            .first()
            .expect("table")
            .template
            .extra_widths["DESCRIPTION"],
        40.0
    );
    // Deleting the column hides the cell but keeps the dormant value.
    column(&mut app, &mut session, "DELETE", "MATERIAL", "").expect("delete");
    assert_eq!(session.bom_columns.len(), 1);
    let texts = paper_texts(&app);
    assert!(!texts.iter().any(|text| text == "MATERIAL"));
    assert!(!texts.iter().any(|text| text == "AL 6061"));
    assert_eq!(
        session.drawing_bom.first().expect("table").rows[0].values["MATERIAL"],
        "AL 6061"
    );
}
#[test]
pub(crate) fn bomcolumn_refuses_reserved_duplicate_and_unknown_keys() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    for (action, key, header, code) in [
        ("ADD", "PART", "PART", "drawing.bom_column"),
        ("ADD", "", "DESC", "drawing.bom_column"),
        ("DELETE", "MATERIAL", "", "drawing.bom_column_missing"),
        ("RENAME", "MATERIAL", "", "drawing.bom_column_action"),
    ] {
        let error = column(&mut app, &mut session, action, key, header).expect_err("refused");
        assert!(format!("{error}").contains(code), "{error}");
    }
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    let error = column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect_err("dup");
    assert!(
        format!("{error}").contains("drawing.bom_column_exists"),
        "{error}"
    );
    for key in ["DESC1", "DESC2", "DESC3"] {
        column(&mut app, &mut session, "ADD", key, key).expect("column");
    }
    let error = column(&mut app, &mut session, "ADD", "DESC4", "DESC4").expect_err("cap");
    assert!(format!("{error}").contains("drawing.bom_cap"), "{error}");
    // An undefined extra key is not a BOMSET field.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::BomSet,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::BomSet(crate::BomSetInput {
                    item: 1,
                    field: "WEIGHT".into(),
                    value: "2".into(),
                }),
            },
        )
        .expect_err("unknown column");
    assert!(format!("{error}").contains("drawing.bom_field"), "{error}");
}
pub(crate) fn rollup(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::BomRollup,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
}
#[test]
pub(crate) fn bomrollup_sums_every_sheet_into_one_read_only_table() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("column");
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 1,
            field: "DESCRIPTION".into(),
            value: "SHEET ONE".into(),
        }),
    );
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 1,
            field: "QTY".into(),
            value: "5".into(),
        }),
    );
    execute(&mut app, &mut session, CommandId::NewSheet);
    let outcome = rollup(&mut app, &mut session).expect("rollup");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.bom_rollup_created"));
    let layout = match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("a sheet is active"),
    };
    let table = session
        .drawing_bom
        .iter()
        .find(|table| table.sheet == layout)
        .expect("roll-up table");
    assert!(table.rollup);
    assert_eq!(table.sources.len(), 2);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 7, "2 + 5");
    assert_eq!(table.rows[1].part, "PART_B");
    assert_eq!(table.rows[1].quantity, 2, "1 + 1 across two sheets");
    // The roll-up prints the document's extra column, but PART_A's DESCRIPTION
    // is only filled on one source sheet, so no value is carried to the cell.
    let texts: Vec<String> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|text| text == "7"));
    assert!(texts.iter().any(|text| text == "DESCRIPTION"));
    assert!(!texts.iter().any(|text| text == "SHEET ONE"));
    // The roll-up table is read-only.
    for payload in [
        (
            CommandId::BomSet,
            CommandPayload::BomSet(crate::BomSetInput {
                item: 1,
                field: "QTY".into(),
                value: "9".into(),
            }),
        ),
        (CommandId::BomDelete, CommandPayload::BomDelete(1)),
        (
            CommandId::BomTemplate,
            CommandPayload::BomTemplate(crate::BomTemplateInput {
                field: "HEIGHT".into(),
                slot: None,
                value: "4".into(),
            }),
        ),
    ] {
        let error = app
            .execute(
                &mut session,
                Command {
                    schema_version: 1,
                    id: payload.0,
                    document: DocumentId(1),
                    viewport: ViewportId(1),
                    payload: payload.1,
                },
            )
            .expect_err("read-only");
        assert!(format!("{error}").contains("drawing.bom_rollup"), "{error}");
    }
}
#[test]
pub(crate) fn bomrollup_refuses_sheets_without_sources_or_with_an_existing_table() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let error = rollup(&mut app, &mut session).expect_err("no sources");
    assert!(
        format!("{error}").contains("drawing.bom_rollup_sources"),
        "{error}"
    );
    execute(&mut app, &mut session, CommandId::DrawBom);
    let error = rollup(&mut app, &mut session).expect_err("existing table");
    assert!(format!("{error}").contains("drawing.bom_exists"), "{error}");
}
pub(crate) fn derived(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    key: &str,
    header: &str,
    source: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::BomDerived,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::BomDerived(crate::BomDerivedInput {
                action: action.into(),
                key: key.into(),
                header: header.into(),
                source: source.into(),
            }),
        },
    )
}
#[test]
pub(crate) fn bomset_extra_column_values_trim_clear_and_refuse_invalid_text() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    // An undefined extra column is refused with the updated host wording and
    // writes nothing.
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::BomSet,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::BomSet(crate::BomSetInput {
                    item: 1,
                    field: "MATERIAL".into(),
                    value: "AL".into(),
                }),
            },
        )
        .expect_err("undefined column");
    let text = format!("{error}");
    assert!(text.contains("drawing.bom_field"), "{error}");
    assert!(
        text.contains("unknown BOM field")
            && text.contains("MATERIAL")
            && text.contains("expected QTY, PART or a defined extra column"),
        "{error}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert!(session.drawing_bom.first().expect("table").rows[0]
        .values
        .is_empty());

    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    // The host uppercases the field and trims the value; interior spaces stay.
    let outcome = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::BomSet,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::BomSet(crate::BomSetInput {
                    item: 1,
                    field: "material".into(),
                    value: "  AL 6061  ".into(),
                }),
            },
        )
        .expect("extra column value");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    assert_eq!(
        session.drawing_bom.first().expect("table").rows[0].values["MATERIAL"],
        "AL 6061"
    );
    assert!(paper_texts(&app).iter().any(|text| text == "AL 6061"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.bom_edited"));

    // Too-long and control-character values are refused without touching the row.
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for value in ["X".repeat(129), "A\u{1}B".to_string()] {
        let error = app
            .execute(
                &mut session,
                Command {
                    schema_version: 1,
                    id: CommandId::BomSet,
                    document: DocumentId(1),
                    viewport: ViewportId(1),
                    payload: CommandPayload::BomSet(crate::BomSetInput {
                        item: 1,
                        field: "MATERIAL".into(),
                        value,
                    }),
                },
            )
            .expect_err("invalid extra value");
        assert!(format!("{error}").contains("drawing.bom_column"), "{error}");
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before
        );
        assert_eq!(
            session.drawing_bom.first().expect("table").rows[0].values["MATERIAL"],
            "AL 6061"
        );
    }

    // An empty value clears the override and removes the printed cell.
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 1,
            field: "MATERIAL".into(),
            value: "   ".into(),
        }),
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert!(!session.drawing_bom.first().expect("table").rows[0]
        .values
        .contains_key("MATERIAL"));
    assert!(!paper_texts(&app).iter().any(|text| text == "AL 6061"));
    // Undo restores the paper cell; the row stays at the last edit, matching
    // BOMSET's documented row/geometry split.
    edit(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    );
    assert!(paper_texts(&app).iter().any(|text| text == "AL 6061"));
    assert!(!session.drawing_bom.first().expect("table").rows[0]
        .values
        .contains_key("MATERIAL"));
}
#[test]
pub(crate) fn bomderived_computes_qty_times_an_extra_column() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    column(&mut app, &mut session, "ADD", "WEIGHT", "WEIGHT").expect("weight column");
    for (item, value) in [(1, "2.5"), (2, "0.75")] {
        edit(
            &mut app,
            &mut session,
            CommandId::BomSet,
            CommandPayload::BomSet(crate::BomSetInput {
                item,
                field: "WEIGHT".into(),
                value: value.into(),
            }),
        );
    }
    derived(&mut app, &mut session, "ADD", "TOTAL", "TOTAL", "WEIGHT").expect("derived");
    assert_eq!(session.bom_derived.len(), 1);
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "TOTAL"), "header");
    assert!(texts.iter().any(|text| text == "5.00"), "2 x 2.5");
    assert!(texts.iter().any(|text| text == "0.75"), "1 x 0.75");
    // The derived cell is read-only and its source cannot be deleted.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::BomSet,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::BomSet(crate::BomSetInput {
                    item: 1,
                    field: "TOTAL".into(),
                    value: "9".into(),
                }),
            },
        )
        .expect_err("derived is read-only");
    assert!(
        format!("{error}").contains("drawing.bom_derived"),
        "{error}"
    );
    let error = column(&mut app, &mut session, "DELETE", "WEIGHT", "").expect_err("source");
    assert!(
        format!("{error}").contains("drawing.bom_source_in_use"),
        "{error}"
    );
    // Unknown sources, duplicates and missing deletes are refused.
    let error = derived(&mut app, &mut session, "ADD", "T2", "T2", "NOPE").expect_err("source");
    assert!(format!("{error}").contains("drawing.bom_source"), "{error}");
    let error =
        derived(&mut app, &mut session, "ADD", "TOTAL", "TOTAL", "WEIGHT").expect_err("duplicate");
    assert!(
        format!("{error}").contains("drawing.bom_column_exists"),
        "{error}"
    );
    let error = derived(&mut app, &mut session, "DELETE", "MISSING", "", "").expect_err("missing");
    assert!(
        format!("{error}").contains("drawing.bom_derived_missing"),
        "{error}"
    );
    derived(&mut app, &mut session, "DELETE", "TOTAL", "", "").expect("delete");
    assert!(session.bom_derived.is_empty());
    assert!(!paper_texts(&app).iter().any(|text| text == "TOTAL"));
}
pub(crate) fn preset(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    name: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::BomTemplateSave,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::BomTemplatePreset(crate::BomTemplatePresetInput {
                action: action.into(),
                name: name.into(),
            }),
        },
    )
}
