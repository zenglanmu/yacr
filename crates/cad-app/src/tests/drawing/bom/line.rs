#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn line(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    DbEntity {
        geometry: SemanticGeometry::Line {
            start: p3(a.0, a.1, 0.0),
            end: p3(b.0, b.1, 0.0),
        },
        ..ent(id, SemanticGeometry::Point(p3(0.0, 0.0, 0.0)), id as i64)
    }
}
pub(crate) fn insert(id: u128, block: u128, at: (f64, f64)) -> DbEntity {
    DbEntity {
        geometry: SemanticGeometry::Insert {
            block: cad_domain::BlockId(block),
            transform: cad_domain::Transform3::translation(p3(at.0, at.1, 0.0)),
            attributes: Vec::new(),
        },
        ..ent(id, SemanticGeometry::Point(p3(0.0, 0.0, 0.0)), id as i64)
    }
}
pub(crate) fn bom_app(with_components: bool) -> (Application, SessionState) {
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
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CommandOutcome {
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
pub(crate) fn paper_texts(app: &Application) -> Vec<String> {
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
pub(crate) fn drawbom_counts_block_components_and_writes_the_table_in_one_undo_step() {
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
pub(crate) fn drawbom_refuses_a_model_without_components() {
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
pub(crate) fn edit(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) {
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
pub(crate) fn bomset_edits_quantity_and_part_and_delete_renumbers_rows() {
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
pub(crate) fn text_positions(app: &Application) -> Vec<(String, f64, f64, f64)> {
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
pub(crate) fn bomtemplate_renames_headers_and_resizes_columns_in_one_revision() {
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
pub(crate) fn bomtemplate_rejects_unknown_slots_and_out_of_range_values() {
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
