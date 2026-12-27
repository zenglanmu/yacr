//! `BOMROLLUP`: each `drawing.bom_rollup_conflict` entry names why the cell was
//! left blank: `values differ` (different non-empty values), `column missing`
//! (a source row has no entry for the column) or `blank cell` (a source row has
//! the column but its text is whitespace-only).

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
/// may carry whitespace-only values (BOMSET itself trims/removes).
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
pub(crate) fn bomrollup_reason_values_differ_when_two_sources_disagree() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "MATERIAL", "AL");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "MATERIAL", "CU");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 1 extra-column cell(s) left blank because source rows disagree: \
         PART_A/MATERIAL (values differ)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 4);
    assert!(
        !table.rows[0].values.contains_key("MATERIAL"),
        "the conflicting cell stays blank"
    );
}

#[test]
pub(crate) fn bomrollup_reason_column_missing_and_blank_cell_when_a_source_lacks_the_value() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "Sheet");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        // PART_A is missing DESCRIPTION on sheet 2; PART_B is whitespace-only.
        let row_a = sheet_row_mut(&mut session, layout, "PART_A");
        assert!(!row_a.values.contains_key("DESCRIPTION"));
        let row_b = sheet_row_mut(&mut session, layout, "PART_B");
        row_b.values.insert("DESCRIPTION".into(), "   ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 2 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (column missing), PART_B/DESCRIPTION (blank cell)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert!(
        table.rows.iter().all(|row| row.values.is_empty()),
        "a missing or whitespace-only source value conflicts with a present value"
    );
}

#[test]
pub(crate) fn bomrollup_reason_column_missing_when_the_first_source_lacks_the_column() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    // PART_A has no DESCRIPTION on sheet 1; sheet 2 carries the only value.
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 1 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (column missing)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows[0].part, "PART_A");
    assert!(!table.rows[0].values.contains_key("DESCRIPTION"));
}

#[test]
pub(crate) fn bomrollup_reason_agreed_values_emit_only_the_created_diagnostic() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "MATERIAL", "AL");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "MATERIAL", "AL");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.bom_rollup_created");
    let table = rollup_table(&session);
    assert_eq!(
        table.rows[0].values.get("MATERIAL").map(String::as_str),
        Some("AL"),
        "agreed values roll up without a conflict diagnostic"
    );
    assert!(
        table.rows[1].values.is_empty(),
        "PART_B is missing MATERIAL on every source row: silent blank"
    );
}

#[test]
pub(crate) fn bomrollup_reason_all_sources_blank_stay_silent() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        sheet_row_mut(&mut session, layout, "PART_A")
            .values
            .insert("DESCRIPTION".into(), "  ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        sheet_row_mut(&mut session, layout, "PART_A")
            .values
            .insert("DESCRIPTION".into(), "   ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.bom_rollup_created");
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert!(
        table.rows.iter().all(|row| row.values.is_empty()),
        "every source row is missing or blank for every extra column"
    );
}

#[test]
pub(crate) fn bomrollup_reason_multiple_conflicts_are_sorted_with_their_reasons() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "A1");
    set_value(&mut app, &mut session, 1, "MATERIAL", "M1");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "B1");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "A2");
    // PART_A MATERIAL is missing on sheet 2; PART_B DESCRIPTION is missing.
    // PART_B MATERIAL is missing on both sources and stays silent.
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 3 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (values differ), PART_A/MATERIAL (column missing), \
         PART_B/DESCRIPTION (column missing)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.rows[0].part, "PART_A");
    assert_eq!(table.rows[0].quantity, 4);
    assert_eq!(table.rows[1].part, "PART_B");
    assert_eq!(table.rows[1].quantity, 2);
    assert!(table.rows.iter().all(|row| row.values.is_empty()));
}

#[test]
pub(crate) fn bomrollup_reason_conflict_list_truncates_after_eight_cells_with_reasons() {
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
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "RIGHT");
    set_value(&mut app, &mut session, 2, "DESCRIPTION", "RIGHT");
    for (offset, part) in extra_parts.iter().enumerate() {
        insert_part(&mut app, &mut session, part, 1);
        if *part == "PART_H" {
            // PART_H has no DESCRIPTION on sheet 2: missing, not different.
            continue;
        }
        set_value(
            &mut app,
            &mut session,
            3 + offset as u32,
            "DESCRIPTION",
            "RIGHT",
        );
    }
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 9 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (values differ), PART_B/DESCRIPTION (values differ), \
         PART_C/DESCRIPTION (values differ), PART_D/DESCRIPTION (values differ), \
         PART_E/DESCRIPTION (values differ), PART_F/DESCRIPTION (values differ), \
         PART_G/DESCRIPTION (values differ), PART_H/DESCRIPTION (column missing), \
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
pub(crate) fn bomrollup_reason_conflict_leaves_blank_but_agreed_derived_columns_still_render() {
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
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Steel");
    set_value(&mut app, &mut session, 1, "WEIGHT", "2.5");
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
        "the conflict changes no quantity"
    );
    assert_eq!(
        table.rows[0].values.get("WEIGHT").map(String::as_str),
        Some("2.5"),
        "an agreed column still rolls up next to the conflict"
    );
    assert!(
        !table.rows[0].values.contains_key("DESCRIPTION"),
        "only the conflicting cell stays blank"
    );
    let layout = active_layout(&session);
    let texts = layout_texts(&app, layout);
    assert!(
        texts.iter().any(|text| text == "10.00"),
        "the derived column still renders from the agreed value: {texts:?}"
    );
    for absent in ["Plate", "Steel"] {
        assert!(
            !texts.iter().any(|text| text == absent),
            "the conflicting DESCRIPTION cell stays blank, found {absent:?}: {texts:?}"
        );
    }
}

#[test]
pub(crate) fn bomrollup_reason_diagnostics_keep_created_first_and_conflict_second() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "MATERIAL", "MATERIAL").expect("material");
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "MATERIAL", "AL");
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "MATERIAL", "CU");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert_eq!(
        codes,
        ["drawing.bom_rollup_created", "drawing.bom_rollup_conflict"]
    );
    assert!(
        outcome.diagnostics[0]
            .message
            .starts_with("BOMROLLUP: aggregated 2 source sheet(s)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.diagnostics[1].message,
        "BOMROLLUP: 1 extra-column cell(s) left blank because source rows disagree: \
         PART_A/MATERIAL (values differ)"
    );
}

#[test]
pub(crate) fn bomrollup_reason_first_none_kind_is_column_missing_when_missing_precedes_blank() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    // Sheet 1: PART_A has no DESCRIPTION entry (missing).
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        // Sheet 2: PART_A has the column but its text is whitespace-only.
        sheet_row_mut(&mut session, layout, "PART_A")
            .values
            .insert("DESCRIPTION".into(), "   ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 1 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (column missing)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert!(
        !table.rows[0].values.contains_key("DESCRIPTION"),
        "missing and blank rows agree on no value, so the first kind (missing) is kept"
    );
}

#[test]
pub(crate) fn bomrollup_reason_first_none_kind_is_blank_cell_when_blank_precedes_missing() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "DESCRIPTION").expect("description");
    execute(&mut app, &mut session, CommandId::DrawBom);
    {
        let layout = active_layout(&session);
        // Sheet 1: PART_A has the column but its text is whitespace-only.
        sheet_row_mut(&mut session, layout, "PART_A")
            .values
            .insert("DESCRIPTION".into(), "   ".into());
    }
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    // Sheet 2: PART_A has no DESCRIPTION entry (missing).
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    set_value(&mut app, &mut session, 1, "DESCRIPTION", "Plate");
    execute(&mut app, &mut session, CommandId::NewSheet);

    let outcome = rollup(&mut app, &mut session).expect("roll-up");
    assert_conflict_diagnostic(
        &outcome,
        "BOMROLLUP: 1 extra-column cell(s) left blank because source rows disagree: \
         PART_A/DESCRIPTION (blank cell)",
    );
    let table = rollup_table(&session);
    assert_eq!(table.rows.len(), 2);
    assert!(
        !table.rows[0].values.contains_key("DESCRIPTION"),
        "incoming missing does not replace the first blank kind"
    );
}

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
