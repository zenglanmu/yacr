//! `BOMROLLUP`: agreed extra-column values, shared-renderer derived columns and
//! row-value JSON persistence.

#![allow(unused_imports, unused_macros)]
use super::*;

use std::collections::BTreeMap;

use super::bom::{bom_app, column, derived, edit, execute, paper_texts, rollup};

fn active_layout(session: &SessionState) -> LayoutId {
    match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("a sheet is active"),
    }
}

fn layout_texts(app: &Application, layout: LayoutId) -> Vec<String> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn layout_text_positions(app: &Application, layout: LayoutId) -> Vec<(String, f64, f64)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } => {
                Some((text.clone(), position.x, position.y))
            }
            _ => None,
        })
        .collect()
}

fn rollup_table(session: &SessionState) -> &crate::DrawingBomTable {
    let layout = active_layout(session);
    session
        .drawing_bom
        .iter()
        .find(|table| table.sheet == layout)
        .expect("roll-up table")
}

fn set_value(
    app: &mut Application,
    session: &mut SessionState,
    item: u32,
    field: &str,
    value: &str,
) {
    edit(
        app,
        session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item,
            field: field.into(),
            value: value.into(),
        }),
    );
}

#[test]
pub(crate) fn bomrollup_rolls_up_agreed_extra_values_and_renders_derived_columns() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "WEIGHT", "WEIGHT").expect("weight");
    derived(&mut app, &mut session, "ADD", "TOTAL", "TOTAL", "WEIGHT").expect("derived");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    set_value(&mut app, &mut session, 1, "WEIGHT", "2.5");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "Shaft");
    edit(
        &mut app,
        &mut session,
        CommandId::BomInsert,
        CommandPayload::BomInsert(crate::BomInsertInput {
            part: "PART_C".into(),
            quantity: 1,
        }),
    );
    set_value(&mut app, &mut session, 3, "DESCRIPTION", "X");

    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "QTY", "3");
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    set_value(&mut app, &mut session, 1, "WEIGHT", "2.5");
    edit(
        &mut app,
        &mut session,
        CommandId::BomDelete,
        CommandPayload::BomDelete(2),
    );
    edit(
        &mut app,
        &mut session,
        CommandId::BomInsert,
        CommandPayload::BomInsert(crate::BomInsertInput {
            part: "PART_C".into(),
            quantity: 2,
        }),
    );
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "Y");

    execute(&mut app, &mut session, CommandId::NewSheet);
    let layout = active_layout(&session);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(revision_before.0 + 1)
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.bom_rollup_created")
        .expect("roll-up diagnostic");
    assert!(
        !diagnostic.message.contains("NOT IMPLEMENTED"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("2 extra column(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("1 derived column(s)"),
        "{}",
        diagnostic.message
    );

    let table = rollup_table(&session);
    assert!(table.rollup);
    assert_eq!(table.sources.len(), 2);
    assert_eq!(table.rows.len(), 3);
    let parts: Vec<&str> = table.rows.iter().map(|row| row.part.as_str()).collect();
    assert_eq!(parts, ["PART_A", "PART_B", "PART_C"]);
    assert_eq!(table.rows[0].quantity, 5, "2 + 3");
    assert_eq!(
        table.rows[0].values.get("DESCRIPTION").map(String::as_str),
        Some("Plate")
    );
    assert_eq!(
        table.rows[0].values.get("WEIGHT").map(String::as_str),
        Some("2.5")
    );
    assert_eq!(table.rows[1].quantity, 1, "only one source row has PART_B");
    assert_eq!(table.rows[1].values.len(), 1);
    assert_eq!(
        table.rows[1].values.get("DESCRIPTION").map(String::as_str),
        Some("Shaft")
    );
    assert!(!table.rows[1].values.contains_key("WEIGHT"));
    assert_eq!(table.rows[2].quantity, 3, "1 + 2");
    assert!(
        table.rows[2].values.is_empty(),
        "conflicting/missing extra values are dropped"
    );

    // Adding another derived column after the roll-up re-renders every table,
    // including the roll-up, through the shared renderer.
    derived(&mut app, &mut session, "ADD", "TOTAL2", "TOTAL2", "WEIGHT").expect("derived");
    let texts = layout_texts(&app, layout);
    for expected in [
        "ITEM",
        "PART",
        "QTY",
        "DESCRIPTION",
        "WEIGHT",
        "TOTAL",
        "TOTAL2",
        "PART_A",
        "PART_B",
        "PART_C",
        "Plate",
        "2.5",
        "12.50",
        "Shaft",
        "5",
        "3",
    ] {
        assert!(
            texts.iter().any(|text| text == expected),
            "missing {expected:?}: {texts:?}"
        );
    }
    assert!(!texts.iter().any(|text| text == "X"), "{texts:?}");
    assert!(!texts.iter().any(|text| text == "Y"), "{texts:?}");
    assert!(
        !texts.iter().any(|text| text == "7.50" || text == "2.50"),
        "PART_B/PART_C have no WEIGHT so their derived cell is empty: {texts:?}"
    );
    // With extra columns the base moves to BOM_Y_WIDE (50 mm): three rows give
    // height 32, so the header y is 50 + 32 - 8 + (8 - 3) / 2 = 76.5.
    let positions = layout_text_positions(&app, layout);
    let &(_, _, header_y) = positions
        .iter()
        .find(|(text, _, _)| text == "ITEM")
        .expect("ITEM header");
    assert!((header_y - 76.5).abs() < 1e-9, "{header_y}");
}

#[test]
pub(crate) fn bomrollup_drops_missing_blank_and_conflicting_extra_values() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "WEIGHT", "WEIGHT").expect("weight");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Common");
    set_value(&mut app, &mut session, 1, "WEIGHT", "2.5");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "Shaft");

    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    // A loaded document may carry an untrimmed value or whitespace in rows
    // (BOMSET itself trims and removes blanks). Simulate both directly: the
    // roll-up compares trimmed values and treats whitespace as missing.
    {
        let layout = active_layout(&session);
        let index = session
            .drawing_bom
            .iter()
            .position(|table| table.sheet == layout)
            .expect("sheet table");
        let row_a = &mut session.drawing_bom[index].rows[0];
        assert_eq!(row_a.part, "PART_A");
        row_a
            .values
            .insert("DESCRIPTION".into(), " Common ".into());
        row_a.values.insert("WEIGHT".into(), "  ".into());
        let row_b = &mut session.drawing_bom[index].rows[1];
        assert_eq!(row_b.part, "PART_B");
        // PART_B has DESCRIPTION "Shaft" on sheet 1 but none on sheet 2.
        assert!(!row_b.values.contains_key("DESCRIPTION"));
    }

    execute(&mut app, &mut session, CommandId::NewSheet);
    rollup(&mut app, &mut session).expect("roll-up");
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 4, "2 + 2");
    assert_eq!(
        table.rows[0].values.get("DESCRIPTION").map(String::as_str),
        Some("Common"),
        "trim-equal sources store the trimmed value"
    );
    assert!(
        !table.rows[0].values.contains_key("WEIGHT"),
        "a whitespace-only source value is treated as missing"
    );
    assert_eq!(table.rows[1].part, "PART_B");
    assert_eq!(table.rows[1].quantity, 2, "1 + 1");
    assert!(table.rows[1].values.is_empty());

    let layout = active_layout(&session);
    let texts = layout_texts(&app, layout);
    assert!(texts.iter().any(|text| text == "Common"));
    assert!(!texts.iter().any(|text| text == "Common "));
    assert!(!texts.iter().any(|text| text == "Shaft"));
    assert!(!texts.iter().any(|text| text == "2.5"));
}

#[test]
pub(crate) fn bomrollup_without_extra_columns_keeps_the_three_column_layout_and_undoes() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    execute(&mut app, &mut session, CommandId::NewSheet);
    let layout = active_layout(&session);
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.bom_rollup_created")
        .expect("roll-up diagnostic");
    assert!(
        !diagnostic.message.contains("NOT IMPLEMENTED"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("0 extra column(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("0 derived column(s)"),
        "{}",
        diagnostic.message
    );

    let texts = layout_texts(&app, layout);
    for expected in ["ITEM", "PART", "QTY", "PART_A", "PART_B"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "missing {expected:?}: {texts:?}"
        );
    }
    assert!(!texts.iter().any(|text| text == "DESCRIPTION"));
    // No extra columns: base stays BOM_Y (12 mm), two rows mean height 24 and
    // the header y is 12 + 24 - 8 + (8 - 3) / 2 = 30.5.
    let positions = layout_text_positions(&app, layout);
    let &(_, _, header_y) = positions
        .iter()
        .find(|(text, _, _)| text == "ITEM")
        .expect("ITEM header");
    assert!((header_y - 30.5).abs() < 1e-9, "{header_y}");

    // One undo removes the paper entities; the session row stays, matching the
    // existing BOM edit undo mechanism (only geometry is patched).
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
    assert!(!layout_texts(&app, layout).iter().any(|text| text == "ITEM"));
    assert!(session
        .drawing_bom
        .iter()
        .any(|table| table.sheet == layout && table.rollup));
}

#[test]
pub(crate) fn bomrollup_json_round_trips_extra_column_values_and_accepts_legacy_rows() {
    use crate::app_drawing_bom_rollup::{rollup_from_json, rollup_to_json};

    let mut values = BTreeMap::new();
    values.insert("DESCRIPTION".to_string(), "Plate".to_string());
    values.insert("WEIGHT".to_string(), "2.5".to_string());
    let mut table = crate::DrawingBomTable::new(
        LayoutId(3),
        vec![
            crate::BomRow {
                item: 1,
                part: "PART_A".into(),
                quantity: 5,
                values,
            },
            crate::BomRow {
                item: 2,
                part: "PART_C".into(),
                quantity: 3,
                values: Default::default(),
            },
        ],
    )
    .expect("table");
    table.rollup = true;
    table.sources = vec![LayoutId(1), LayoutId(2)];

    let json = rollup_to_json(&table);
    assert_eq!(json["rows"][0]["values"]["DESCRIPTION"], "Plate");
    assert_eq!(json["rows"][0]["values"]["WEIGHT"], "2.5");
    assert!(
        json["rows"][1].get("values").is_none(),
        "an empty values map is omitted: {json}"
    );
    let decoded = rollup_from_json(&json).expect("decode");
    assert!(decoded.rollup);
    assert_eq!(decoded.sources, vec![LayoutId(1), LayoutId(2)]);
    assert_eq!(decoded.rows[0].values, table.rows[0].values);
    assert!(decoded.rows[1].values.is_empty());

    // A legacy document row without `values` loads with an empty map.
    let mut legacy = json.clone();
    legacy["rows"][0]
        .as_object_mut()
        .expect("row object")
        .remove("values");
    let decoded = rollup_from_json(&legacy).expect("legacy decode");
    assert!(decoded.rows[0].values.is_empty());
    assert_eq!(decoded.rows[0].part, "PART_A");
    assert_eq!(decoded.rows[0].quantity, 5);

    // `values` must be an object of strings with valid column keys.
    let mut wrong_shape = json.clone();
    wrong_shape["rows"][0]["values"] = serde_json::json!(["Plate"]);
    let error = rollup_from_json(&wrong_shape).expect_err("array values");
    assert!(
        error.contains("drawing.bom_rollup_row: row 0 values is not an object"),
        "{error}"
    );

    let mut wrong_value = json.clone();
    wrong_value["rows"][0]["values"]["WEIGHT"] = serde_json::json!(2.5);
    let error = rollup_from_json(&wrong_value).expect_err("number value");
    assert!(
        error.contains("drawing.bom_rollup_row: row 0 value \"WEIGHT\" is not a string"),
        "{error}"
    );

    let mut bad_key = json.clone();
    bad_key["rows"][0]["values"] = serde_json::json!({ "weight": "2.5" });
    let error = rollup_from_json(&bad_key).expect_err("lowercase key");
    assert!(
        error.contains("drawing.bom_rollup_row: row 0 value \"weight\" is invalid"),
        "{error}"
    );
}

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
