//! `DRAWBOM`: a derived bill-of-materials table on the active drawing sheet.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::BlockDefinition;

fn line(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    DbEntity {
        geometry: SemanticGeometry::Line {
            start: p3(a.0, a.1, 0.0),
            end: p3(b.0, b.1, 0.0),
        },
        ..ent(id, SemanticGeometry::Point(p3(0.0, 0.0, 0.0)), id as i64)
    }
}

fn insert(id: u128, block: u128, at: (f64, f64)) -> DbEntity {
    DbEntity {
        geometry: SemanticGeometry::Insert {
            block: cad_domain::BlockId(block),
            transform: cad_domain::Transform3::translation(p3(at.0, at.1, 0.0)),
            attributes: Vec::new(),
        },
        ..ent(id, SemanticGeometry::Point(p3(0.0, 0.0, 0.0)), id as i64)
    }
}

fn bom_app(with_components: bool) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (block, name, member) in [(10u128, "PART_A", 20u128), (11, "PART_B", 21)] {
        b.insert_block(BlockDefinition {
            id: cad_domain::BlockId(block),
            entities: vec![EntityId(member)],
            dynamic_visibility: None,
        })
        .unwrap();
        b.set_block_metadata(cad_domain::BlockId(block), name, p3(0.0, 0.0, 0.0))
            .unwrap();
        let mut child = line(member, (0.0, 0.0), (10.0, 0.0));
        child.space = SpaceId::Block(cad_domain::BlockId(block));
        b.insert_entity(child).unwrap();
    }
    for entity in [
        line(1, (0.0, 0.0), (100.0, 0.0)),
        line(2, (100.0, 0.0), (100.0, 60.0)),
        line(3, (100.0, 60.0), (0.0, 60.0)),
        line(4, (0.0, 60.0), (0.0, 0.0)),
    ] {
        b.insert_entity(entity).unwrap();
    }
    if with_components {
        for entity in [
            insert(30, 10, (0.0, 0.0)),
            insert(31, 10, (20.0, 0.0)),
            insert(32, 11, (40.0, 0.0)),
        ] {
            b.insert_entity(entity).unwrap();
        }
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) -> CommandOutcome {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("command")
}

fn paper_texts(app: &Application) -> Vec<String> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn drawbom_counts_block_components_and_writes_the_table_in_one_undo_step() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    let outcome = execute(&mut app, &mut session, CommandId::DrawBom);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.bom_created"));
    let texts = paper_texts(&app);
    for expected in ["ITEM", "PART", "QTY", "PART_A", "PART_B", "2", "1"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "missing {expected:?}: {texts:?}"
        );
    }
    // A second insert is refused instead of stacking a duplicate table.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::DrawBom,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("a second BOM is refused");
    assert!(format!("{error}").contains("drawing.bom_exists"), "{error}");
    // One undo removes the BOM rows with the table.
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("undo");
    assert!(!paper_texts(&app).iter().any(|text| text == "ITEM"));
}

#[test]
fn drawbom_refuses_a_model_without_components() {
    let (mut app, mut session) = bom_app(false);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::DrawBom,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("no components");
    assert!(format!("{error}").contains("drawing.bom_empty"), "{error}");
}

fn edit(app: &mut Application, session: &mut SessionState, id: CommandId, payload: CommandPayload) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
    .expect("BOM edit");
}

#[test]
fn bomset_edits_quantity_and_part_and_delete_renumbers_rows() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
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
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert_eq!(
        session.drawing_bom.first().expect("table").rows[0].quantity,
        5
    );
    assert!(paper_texts(&app).iter().any(|text| text == "5"));
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 2,
            field: "PART".into(),
            value: "RENAMED".into(),
        }),
    );
    assert_eq!(
        session.drawing_bom.first().expect("table").rows[1].part,
        "RENAMED"
    );
    edit(
        &mut app,
        &mut session,
        CommandId::BomDelete,
        CommandPayload::BomDelete(1),
    );
    let table = session.drawing_bom.first().expect("table");
    assert_eq!(table.rows.len(), 1);
    assert_eq!(table.rows[0].item, 1);
    assert_eq!(table.rows[0].part, "RENAMED");
    let texts = paper_texts(&app);
    assert!(!texts.iter().any(|text| text == "PART_A"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "RENAMED"));
    // Deleting the only remaining row is refused.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::BomDelete,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::BomDelete(1),
            },
        )
        .expect_err("last row");
    assert!(format!("{error}").contains("drawing.bom_empty"), "{error}");
}

fn text_positions(app: &Application) -> Vec<(String, f64, f64, f64)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text {
                text,
                position,
                height,
                ..
            } => Some((text.clone(), position.x, position.y, *height)),
            _ => None,
        })
        .collect()
}

#[test]
fn bomtemplate_renames_headers_and_resizes_columns_in_one_revision() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    let table = session.drawing_bom.first().cloned().expect("table");
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let part_before = text_positions(&app)
        .into_iter()
        .find(|(text, _, _, _)| text == "PART_A")
        .expect("part cell");
    edit(
        &mut app,
        &mut session,
        CommandId::BomTemplate,
        CommandPayload::BomTemplate(crate::BomTemplateInput {
            field: "HEADER".into(),
            slot: Some("PART".into()),
            value: "PART NAME".into(),
        }),
    );
    edit(
        &mut app,
        &mut session,
        CommandId::BomTemplate,
        CommandPayload::BomTemplate(crate::BomTemplateInput {
            field: "WIDTH".into(),
            slot: Some("ITEM".into()),
            value: "30".into(),
        }),
    );
    edit(
        &mut app,
        &mut session,
        CommandId::BomTemplate,
        CommandPayload::BomTemplate(crate::BomTemplateInput {
            field: "HEIGHT".into(),
            slot: None,
            value: "4".into(),
        }),
    );
    let updated = session.drawing_bom.first().cloned().expect("table");
    assert_eq!(updated.template.headers[1], "PART NAME");
    assert_eq!(updated.template.widths[0], 30.0);
    assert_eq!(updated.template.text_height, 4.0);
    // One revision per successful edit (three edits, three revisions).
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 3)
    );
    let positions = text_positions(&app);
    assert!(positions
        .iter()
        .any(|(text, _, _, height)| text == "PART NAME" && *height == 4.0));
    let part_after = positions
        .iter()
        .find(|(text, _, _, _)| text == "PART_A")
        .expect("part cell");
    // The PART column starts one ITEM width later, so every PART cell moved right.
    assert!(
        part_after.1 > part_before.1 + 10.0,
        "{part_after:?} vs {part_before:?}"
    );
    // Item/QTY cells keep the wider columns; the table is still owned by the sheet.
    assert_eq!(
        session.drawing_bom.first().expect("table").sheet,
        table.sheet
    );
    edit(
        &mut app,
        &mut session,
        CommandId::BomTemplate,
        CommandPayload::BomTemplate(crate::BomTemplateInput {
            field: "RESET".into(),
            slot: None,
            value: String::new(),
        }),
    );
    let reset = session.drawing_bom.first().cloned().expect("table");
    assert_eq!(reset.template, crate::BomTemplate::default());
    assert!(!paper_texts(&app).iter().any(|text| text == "PART NAME"));
}

#[test]
fn bomtemplate_rejects_unknown_slots_and_out_of_range_values() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    for (payload, code) in [
        (
            crate::BomTemplateInput {
                field: "FONT".into(),
                slot: None,
                value: "Arial".into(),
            },
            "drawing.bom_template_field",
        ),
        (
            crate::BomTemplateInput {
                field: "WIDTH".into(),
                slot: Some("DESC".into()),
                value: "40".into(),
            },
            "drawing.bom_slot",
        ),
        (
            crate::BomTemplateInput {
                field: "HEADER".into(),
                slot: Some("PART".into()),
                value: "   ".into(),
            },
            "drawing.bom_header",
        ),
        (
            crate::BomTemplateInput {
                field: "WIDTH".into(),
                slot: Some("PART".into()),
                value: "2".into(),
            },
            "drawing.bom_width",
        ),
        (
            crate::BomTemplateInput {
                field: "HEIGHT".into(),
                slot: None,
                value: "40".into(),
            },
            "drawing.bom_text_height",
        ),
    ] {
        let error = app
            .execute(
                &mut session,
                Command {
                    schema_version: 1,
                    id: CommandId::BomTemplate,
                    document: DocumentId(1),
                    viewport: ViewportId(1),
                    payload: CommandPayload::BomTemplate(payload),
                },
            )
            .expect_err("refused");
        assert!(format!("{error}").contains(code), "{error}");
    }
    assert_eq!(
        session.drawing_bom.first().expect("table").template,
        crate::BomTemplate::default()
    );
}

fn column(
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
fn bomcolumn_adds_editable_description_and_material_columns() {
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
fn bomcolumn_refuses_reserved_duplicate_and_unknown_keys() {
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

fn rollup(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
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
fn bomrollup_sums_every_sheet_into_one_read_only_table() {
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
    // Aggregate-only: the roll-up does not print the document's extra column.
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
    assert!(!texts.iter().any(|text| text == "DESCRIPTION"));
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
fn bomrollup_refuses_sheets_without_sources_or_with_an_existing_table() {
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

fn derived(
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
fn bomderived_computes_qty_times_an_extra_column() {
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

fn preset(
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

#[test]
fn bomtemplate_presets_save_apply_and_delete_a_column_format() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    for (field, slot, value) in [
        ("HEADER", Some("PART"), "PART NAME"),
        ("WIDTH", Some("ITEM"), "24"),
        ("HEIGHT", None, "4"),
    ] {
        edit(
            &mut app,
            &mut session,
            CommandId::BomTemplate,
            CommandPayload::BomTemplate(crate::BomTemplateInput {
                field: field.into(),
                slot: slot.map(str::to_string),
                value: value.into(),
            }),
        );
    }
    preset(&mut app, &mut session, "SAVE", "WELD-STD").expect("save");
    assert_eq!(session.bom_templates.len(), 1);
    assert_eq!(session.bom_templates[0].template.headers[1], "PART NAME");
    // Reset to the default, then apply the preset back.
    edit(
        &mut app,
        &mut session,
        CommandId::BomTemplate,
        CommandPayload::BomTemplate(crate::BomTemplateInput {
            field: "RESET".into(),
            slot: None,
            value: String::new(),
        }),
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "PART NAME"));
    preset(&mut app, &mut session, "APPLY", "WELD-STD").expect("apply");
    let table = session
        .drawing_bom
        .iter()
        .find(|table| !table.rollup)
        .expect("table");
    assert_eq!(table.template.headers[1], "PART NAME");
    assert_eq!(table.template.widths[0], 24.0);
    assert!((table.template.text_height - 4.0).abs() < 1e-9);
    assert!(paper_texts(&app).iter().any(|text| text == "PART NAME"));
    // Missing presets and invalid names are refused.
    let error = preset(&mut app, &mut session, "APPLY", "MISSING").expect_err("missing");
    assert!(
        format!("{error}").contains("drawing.bom_template_missing"),
        "{error}"
    );
    let error = preset(&mut app, &mut session, "SAVE", "bad name").expect_err("name");
    assert!(
        format!("{error}").contains("drawing.bom_template_name"),
        "{error}"
    );
    preset(&mut app, &mut session, "DELETE", "WELD-STD").expect("delete");
    assert!(session.bom_templates.is_empty());
    let error = preset(&mut app, &mut session, "DELETE", "WELD-STD").expect_err("missing");
    assert!(
        format!("{error}").contains("drawing.bom_template_missing"),
        "{error}"
    );
}
