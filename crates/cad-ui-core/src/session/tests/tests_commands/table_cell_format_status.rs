//! The current table cell's stored data-format projection
//! (`cad_status.tableCell.format`).
//!
//! The block is a verbatim copy of the database cell's `TableCellFormat`
//! triple, never a UI-side default: the default cell reports
//! `General` / `Unitless` / empty, a `TABLEDIT FORMAT DATATYPE … UNIT … FMT …`
//! write is reflected on the next snapshot, and a format-locked cell still
//! reports its stored triple (the lock guards edits, not reading).

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;

fn table_cell_session() -> (
    CadSession,
    EntityId,
    cad_app::table_cell::TableCellSelection,
) {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session
        .command("TABLE 3 2 5 2 10 20")
        .expect("the typed TABLE creates one table");
    let table_id = {
        let c = session.core.controller.borrow();
        let drawing = c.drawing().expect("a drawing is open");
        drawing
            .model_space()
            .iter()
            .find(|entity| matches!(entity.geometry, SemanticGeometry::Table(_)))
            .map(|entity| entity.id)
            .expect("the created table")
    };
    session
        .select_entities(&[table_id])
        .expect("select the single table");
    let cell = cad_app::table_cell::TableCellSelection::new(table_id, 2, 2);
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_table_cell(Some(cell));
    (session, table_id, cell)
}

#[test]
fn table_cell_projects_the_stored_data_format_triple_verbatim() {
    let (session, table_id, _) = table_cell_session();

    // A freshly created cell carries the model's default triple, and the
    // projection says so instead of omitting the block.
    let status = session.snapshot(None, None, 0);
    let block = status
        .table_cell
        .as_ref()
        .expect("the picked cell is projected");
    assert_eq!(block.entity_id, table_id.0.to_string());
    assert_eq!(block.format.data_type, "General");
    assert_eq!(block.format.unit_type, "Unitless");
    assert_eq!(block.format.format_string, "");
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["tableCell"]["format"]["dataType"], "General");
    assert_eq!(value["tableCell"]["format"]["unitType"], "Unitless");
    assert_eq!(value["tableCell"]["format"]["formatString"], "");

    // The typed data-format write reaches the database cell and is reported
    // verbatim on the next snapshot.
    session
        .command("TABLEDIT FORMAT 2 2 DATATYPE Decimal Number UNIT Distance FMT %lu2%pr2%th44")
        .expect("TABLEDIT FORMAT writes the data format");
    let status = session.snapshot(None, None, 0);
    let block = status
        .table_cell
        .as_ref()
        .expect("the picked cell is still projected");
    assert_eq!(block.format.data_type, "Decimal Number");
    assert_eq!(block.format.unit_type, "Distance");
    assert_eq!(block.format.format_string, "%lu2%pr2%th44");
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["tableCell"]["format"]["dataType"], "Decimal Number");
    assert_eq!(value["tableCell"]["format"]["unitType"], "Distance");
    assert_eq!(
        value["tableCell"]["format"]["formatString"],
        "%lu2%pr2%th44"
    );
}

#[test]
fn table_cell_format_stays_readable_while_the_format_is_locked() {
    let (session, _, _) = table_cell_session();
    session
        .command("TABLEDIT FORMAT 2 2 DATATYPE Whole Number UNIT Unitless FMT %lu2%th46")
        .expect("store a whole-number format");
    session
        .command("TABLEDIT LOCK 2 2 FORMAT")
        .expect("lock the cell format");

    let status = session.snapshot(None, None, 0);
    let block = status
        .table_cell
        .as_ref()
        .expect("the locked cell is still projected");
    assert_eq!(block.state, Some(0x10), "only the format lock bit is set");
    assert_eq!(block.format.data_type, "Whole Number");
    assert_eq!(block.format.unit_type, "Unitless");
    assert_eq!(
        block.format.format_string, "%lu2%th46",
        "a format lock guards edits; the stored triple is still reported"
    );

    // The host keeps refusing the edit by name while the status stays readable.
    let error = session
        .command("TABLEDIT FORMAT 2 2 FMT %lu2%pr2")
        .expect_err("a format-locked cell refuses TABLEDIT FORMAT");
    assert!(
        error.contains("tabledit.format_locked"),
        "unexpected refusal: {error}"
    );
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status
            .table_cell
            .as_ref()
            .expect("the cell is still projected")
            .format
            .format_string
            .as_str(),
        "%lu2%th46",
        "the refused write left the stored format unchanged"
    );
}
