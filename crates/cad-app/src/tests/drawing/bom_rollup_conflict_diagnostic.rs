//! `BOMROLLUP`: a `drawing.bom_rollup_conflict` diagnostic lists the extra-column
//! cells left blank because source rows disagree (values differ, column missing
//! or blank cell), each annotated with its reason.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::bom::{bom_app, column, derived, edit, execute, rollup};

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

fn insert_part(app: &mut Application, session: &mut SessionState, part: &str, quantity: u64) {
    edit(
        app,
        session,
        CommandId::BomInsert,
        CommandPayload::BomInsert(crate::BomInsertInput {
            part: part.into(),
            quantity,
        }),
    );
}

/// Directly edit a non-roll-up sheet's row, simulating a loaded document that
/// may carry untrimmed or whitespace-only values (BOMSET itself trims/removes).
fn sheet_row_mut<'a>(
    session: &'a mut SessionState,
    layout: LayoutId,
    part: &str,
) -> &'a mut crate::BomRow {
    let index = session
        .drawing_bom
        .iter()
        .position(|table| table.sheet == layout && !table.rollup)
        .expect("sheet table");
    session.drawing_bom[index]
        .rows
        .iter_mut()
        .find(|row| row.part == part)
        .expect("part row")
}

fn assert_conflict_diagnostic(outcome: &CommandOutcome, expected_message: &str) {
    assert_eq!(
        outcome.diagnostics.len(),
        2,
        "{:?}",
        outcome
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        outcome.diagnostics[0].code, "drawing.bom_rollup_created",
        "the success diagnostic stays first"
    );
    assert_eq!(outcome.diagnostics[1].code, "drawing.bom_rollup_conflict");
    assert!(outcome.diagnostics[1].object.is_none());
    assert_eq!(outcome.diagnostics[1].message, expected_message);
}

#[test]
pub(crate) fn bomrollup_agreed_values_emit_only_the_created_diagnostic() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.bom_rollup_created");
    assert!(outcome.diagnostics[0].object.is_none());
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 4, "2 + 2");
    assert_eq!(
        table.rows[0].values.get("DESCRIPTION").map(String::as_str),
        Some("Plate")
    );
    assert!(
        table.rows[1].values.is_empty(),
        "PART_B is missing DESCRIPTION on every source row: silent blank"
    );
}

#[test]
pub(crate) fn bomrollup_differing_values_leave_the_cell_blank_and_report_the_conflict() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "LEFT");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "RIGHT");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 1 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (values differ)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(
        table.rows[0].quantity, 4,
        "2 + 2; the conflicting value changes no quantity"
    );
    assert!(
        !table.rows[0].values.contains_key("DESCRIPTION"),
        "the conflicting cell stays blank"
    );
    let layout = active_layout(&session);
    let texts = layout_texts(&app, layout);
    assert!(texts.iter().any(|text| text == "DESCRIPTION"), "{texts:?}");
    assert!(!texts.iter().any(|text| text == "LEFT"), "{texts:?}");
    assert!(!texts.iter().any(|text| text == "RIGHT"), "{texts:?}");
}

#[test]
pub(crate) fn bomrollup_missing_and_blank_values_conflict_with_a_present_value() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    set_value(&mut app, &mut session, 1, "MATERIAL", "AL");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        let row_a = sheet_row_mut(&mut session, layout, "PART_A");
        // DESCRIPTION is missing on sheet 2; MATERIAL is whitespace-only.
        assert!(!row_a.values.contains_key("DESCRIPTION"));
        row_a.values.insert("MATERIAL".into(), "   ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 2 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (column missing), PART_A/MATERIAL (blank cell)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 4);
    assert!(
        table.rows[0].values.is_empty(),
        "a missing or whitespace-only source value conflicts with a present value"
    );
    assert!(
        table.rows[1].values.is_empty(),
        "PART_B is missing both columns on every source row"
    );
}

#[test]
pub(crate) fn bomrollup_trim_equal_values_are_not_a_conflict() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        sheet_row_mut(&mut session, layout, "PART_A")
            .values
            .insert("DESCRIPTION".into(), "  Plate  ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.bom_rollup_created");
    let table = rollup_table(&session);
    assert_eq!(
        table.rows[0].values.get("DESCRIPTION").map(String::as_str),
        Some("Plate"),
        "trim-equal sources keep the trimmed value"
    );
}

#[test]
pub(crate) fn bomrollup_three_sources_keep_a_conflict_even_when_two_agree() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Other");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 1 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (values differ)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.sources.len(), 3);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 6, "2 + 2 + 2");
    assert!(
        !table.rows[0].values.contains_key("DESCRIPTION"),
        "a conflict is sticky even when a later source agrees with the first"
    );
}

#[test]
pub(crate) fn bomrollup_conflicts_are_sorted_by_part_and_column() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "A1");
    set_value(&mut app, &mut session, 1, "MATERIAL", "M1");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "B1");
    set_value(&mut app, &mut session, 2, "MATERIAL", "N1");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "A2");
    set_value(&mut app, &mut session, 1, "MATERIAL", "M2");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "B2");
    set_value(&mut app, &mut session, 2, "MATERIAL", "N2");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 4 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (values differ), PART_A/MATERIAL (values differ), \
         PART_B/DESCRIPTION (values differ), PART_B/MATERIAL (values differ)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 4);
    assert!(table.rows[0].values.is_empty());
    assert_eq!(table.rows[1].part, "PART_B");
    assert_eq!(table.rows[1].quantity, 2);
    assert!(table.rows[1].values.is_empty());
}

#[test]
pub(crate) fn bomrollup_conflict_list_truncates_after_eight_cells() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "LEFT");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "LEFT");
    let extra_parts = [
        "PART_C", "PART_D", "PART_E", "PART_F", "PART_G", "PART_H", "PART_I",
    ];
    for (offset, part) in extra_parts.iter().enumerate() {
        insert_part(&mut app, &mut session, part, 1);
        set_value(
            &mut app,
            &mut session,
            3 + offset as u32,
            "DESCRIPTION",
            "LEFT",
        );
    }
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    for (offset, part) in extra_parts.iter().enumerate() {
        insert_part(&mut app, &mut session, part, 1);
        set_value(
            &mut app,
            &mut session,
            3 + offset as u32,
            "DESCRIPTION",
            "RIGHT",
        );
    }
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "RIGHT");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "RIGHT");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 9 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (values differ), PART_B/DESCRIPTION (values differ), \
         PART_C/DESCRIPTION (values differ), PART_D/DESCRIPTION (values differ), \
         PART_E/DESCRIPTION (values differ), PART_F/DESCRIPTION (values differ), \
         PART_G/DESCRIPTION (values differ), PART_H/DESCRIPTION (values differ), \
         ... (+1 more)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 9);
    let parts: Vec<&str> = table.rows.iter().map(|row| row.part.as_str()).collect();
    assert_eq!(
        parts,
        [
            "PART_A", "PART_B", "PART_C", "PART_D", "PART_E", "PART_F", "PART_G", "PART_H",
            "PART_I"
        ]
    );
    assert_eq!(table.rows[8].quantity, 2, "1 + 1 on each source sheet");
    assert!(table.rows.iter().all(|row| row.values.is_empty()));
}

#[test]
pub(crate) fn bomrollup_columns_missing_and_blank_on_every_source_are_silent() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        sheet_row_mut(&mut session, layout, "PART_A")
            .values
            .insert("MATERIAL".into(), "  ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        sheet_row_mut(&mut session, layout, "PART_A")
            .values
            .insert("MATERIAL".into(), "  ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.bom_rollup_created");
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    for row in &table.rows {
        assert!(
            row.values.is_empty(),
            "{}: every source row is missing or blank for both columns",
            row.part
        );
    }
    assert_eq!(table.rows[0].quantity, 4);
    assert_eq!(table.rows[1].quantity, 2);
    let layout = active_layout(&session);
    let texts = layout_texts(&app, layout);
    assert!(texts.iter().any(|text| text == "DESCRIPTION"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "MATERIAL"), "{texts:?}");
}

#[test]
pub(crate) fn bomrollup_conflict_keeps_quantity_and_derived_columns_unchanged() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "WEIGHT", "WEIGHT").expect("weight");
    derived(&mut app, &mut session, "ADD", "TOTAL", "TOTAL", "WEIGHT").expect("derived");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    set_value(&mut app, &mut session, 1, "WEIGHT", "2.5");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    set_value(&mut app, &mut session, 1, "WEIGHT", "3.0");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 1 extra-column cell(s) left blank because source rows disagree: \
         PART_A/WEIGHT (values differ)",
    );
    let created = &outcome.diagnostics[0].message;
    assert!(created.contains("2 extra column(s) rolled up"), "{created}");
    assert!(
        created.contains("1 derived column(s) rendered"),
        "{created}"
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(
        table.rows[0].quantity, 4,
        "the conflict changes no quantity"
    );
    assert_eq!(
        table.rows[0].values.get("DESCRIPTION").map(String::as_str),
        Some("Plate"),
        "agreed columns still roll up"
    );
    assert!(
        !table.rows[0].values.contains_key("WEIGHT"),
        "the conflicting WEIGHT is dropped, so TOTAL has no source value"
    );
    let layout = active_layout(&session);
    let texts = layout_texts(&app, layout);
    for expected in [
        "ITEM",
        "PART",
        "QTY",
        "DESCRIPTION",
        "WEIGHT",
        "TOTAL",
        "Plate",
    ] {
        assert!(
            texts.iter().any(|text| text == expected),
            "missing {expected:?}: {texts:?}"
        );
    }
    for absent in ["2.5", "3.0", "10.00", "12.00"] {
        assert!(
            !texts.iter().any(|text| text == absent),
            "conflicting WEIGHT-derived cell must stay blank, found {absent:?}: {texts:?}"
        );
    }
}

#[test]
pub(crate) fn bomrollup_repeated_rollup_reports_conflicts_from_the_current_sources() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "WEIGHT", "WEIGHT").expect("weight");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "WEIGHT", "2.5");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "WEIGHT", "3.0");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let first = rollup(&mut app, &mut session).expect("first roll-up");
    assert_conflict_diagnostic(
        &first,
        "BOMROLLUP: 1 extra-column cell(s) left blank because source rows disagree: \
         PART_A/WEIGHT (values differ)",
    );
    assert!(rollup_table(&session).rows[0].values.is_empty());

    let sheet_one = session
        .drawing_bom
        .iter()
        .find(|table| !table.rollup)
        .expect("source table")
        .sheet;
    session.active_space = SpaceId::Paper(sheet_one);
    set_value(&mut app, &mut session, 1, "WEIGHT", "3.0");
    execute(&mut app, &mut session, CommandId::NewSheet);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    let second = rollup(&mut app, &mut session).expect("refreshed roll-up");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(revision_before.0 + 1)
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    assert_eq!(second.diagnostics.len(), 1);
    assert_eq!(second.diagnostics[0].code, "drawing.bom_rollup_created");
    let table = rollup_table(&session);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 4);
    assert_eq!(
        table.rows[0].values.get("WEIGHT").map(String::as_str),
        Some("3.0"),
        "the refreshed roll-up keeps the now-agreed value"
    );
}

#[test]
pub(crate) fn bomrollup_conflict_cells_are_omitted_from_persisted_rows() {
    use crate::app_drawing_bom_rollup::{rollup_from_json, rollup_to_json};

    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "LEFT");
    set_value(&mut app, &mut session, 1, "MATERIAL", "AL");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "RIGHT");
    set_value(&mut app, &mut session, 1, "MATERIAL", "AL");
    execute(&mut app, &mut session, CommandId::NewSheet);

    rollup(&mut app, &mut session).expect("roll-up");
    let table = rollup_table(&session).clone();
    let json = rollup_to_json(&table);
    assert_eq!(
        json["rows"][0]["values"]["MATERIAL"], "AL",
        "an agreed value is still persisted: {json}"
    );
    assert!(
        json["rows"][0]["values"].get("DESCRIPTION").is_none(),
        "a conflicting value is not persisted: {json}"
    );
    let decoded = rollup_from_json(&json).expect("decode");
    assert!(decoded.rollup);
    assert_eq!(
        decoded.rows[0].values.get("MATERIAL").map(String::as_str),
        Some("AL")
    );
    assert!(
        !decoded.rows[0].values.contains_key("DESCRIPTION"),
        "the reopened row keeps the conflicted cell blank"
    );
}
