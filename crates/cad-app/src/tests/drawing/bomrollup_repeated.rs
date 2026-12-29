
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
