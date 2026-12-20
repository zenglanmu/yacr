//! The click → current-table-cell contract at the host boundary.
//!
//! A click on a table names only the table **entity**; the 1-based cell address
//! comes from resolving the same pick hit (identity *and* the model-space point
//! the ray resolved) against the table's own plane frame and grid. These contracts
//! pin that the host stores exactly the address the one pick funnel resolves, that
//! leaving the table (a miss, or another object) clears it, and that the address
//! never survives a selection the click did not produce.

use super::*;

use cad_app::table_cell::TableCellSelection;
use cad_app::{ExtendedCommandId, TableCreateCommand};

/// The table's origin corner: it is drawn grid geometry, so it is pickable. Under
/// the default `Down` direction rows are stored top to bottom, so the corner
/// nearest the origin is the last stored row (reading row 2 of a 2 x 2 table).
const TABLE_ORIGIN: cad_domain::Point3 = cad_domain::Point3 {
    x: 1000.0,
    y: 1000.0,
    z: 0.0,
};

/// Insert one 2 x 2 table (4-unit columns, 3-unit rows) away from the demo geometry.
fn create_table(core: &HostCore) -> cad_domain::EntityId {
    EngineClient::dispatch(
        core,
        EngineRequest::Command(command(
            core,
            CommandId::Extended(ExtendedCommandId::TableCreate),
            CommandPayload::TableCreate(Box::new(TableCreateCommand {
                rows: 2,
                cols: 2,
                col_width: 4.0,
                row_height: 3.0,
                origin: TABLE_ORIGIN,
            })),
        )),
    )
    .expect("the table creation is admitted");
    let c = core.controller.borrow();
    let drawing = c.drawing().expect("the open document");
    drawing
        .model_space()
        .iter()
        .find(|entity| matches!(&entity.geometry, cad_domain::SemanticGeometry::Table(_)))
        .map(|entity| entity.id)
        .expect("the created table is in the document")
}

/// The address the one pick funnel resolves at `pixel`, computed independently of
/// the host's own stamp: this is the reference the click must reproduce.
fn expected_cell(core: &HostCore, pixel: [f64; 2]) -> Option<TableCellSelection> {
    let hit = core.pick_hit_at(pixel).expect("the pixel picks")?;
    let c = core.controller.borrow();
    let drawing = c.drawing().expect("the open document");
    cad_app::table_cell::table_cell_at(drawing.as_ref(), c.document_id, &hit.source, hit.point).ok()
}

fn stored_cell(core: &HostCore) -> Option<TableCellSelection> {
    core.controller.borrow().session.table_cell()
}

fn click(core: &HostCore, pixel: [f64; 2], mode: SelectionMode) {
    let revision = core.request_context().metrics_revision.unwrap();
    dispatch_pointer(
        core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: pixel,
                metrics_revision: revision,
            },
            mode,
        },
    );
}

#[test]
fn a_click_on_a_table_stamps_the_cell_the_pick_funnel_resolves() {
    let core = core();
    let table = create_table(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the document fits");
    let pixel = screen_of(&core, TABLE_ORIGIN);
    let expected = expected_cell(&core, pixel).expect("the table corner resolves a cell");
    assert_eq!(
        expected,
        TableCellSelection::new(table, 2, 1),
        "the origin corner is the last reading row's first column of the created table"
    );
    assert_eq!(
        stored_cell(&core),
        None,
        "nothing is picked before the click"
    );
    click(&core, pixel, SelectionMode::Replace);
    assert_eq!(
        stored_cell(&core),
        Some(expected),
        "the click stores the address resolved through the same pick funnel"
    );
}

#[test]
fn a_click_on_empty_space_clears_the_current_cell() {
    let core = core();
    create_table(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the document fits");
    click(
        &core,
        screen_of(&core, TABLE_ORIGIN),
        SelectionMode::Replace,
    );
    assert!(
        stored_cell(&core).is_some(),
        "the table click stamps a cell"
    );

    let corner = [1.0, 1.0];
    assert!(
        picks_nothing(&core, corner),
        "the chosen corner must really be empty space"
    );
    click(&core, corner, SelectionMode::Replace);
    assert_eq!(
        stored_cell(&core),
        None,
        "leaving the table clears the cell"
    );
    assert!(
        core.controller.borrow().session.selection.is_empty(),
        "the same click also cleared the selection, as before"
    );
}

#[test]
fn a_click_on_another_object_clears_the_current_cell() {
    let core = core();
    create_table(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the document fits");
    click(
        &core,
        screen_of(&core, TABLE_ORIGIN),
        SelectionMode::Replace,
    );
    let table_cell = stored_cell(&core).expect("the table click stamps a cell");

    // The demo document's circle rim: a different object, so no table cell is
    // current any more — a stale address would let the ribbon edit a hidden table.
    let other = screen_of(&core, demo_circle_rim(&core));
    click(&core, other, SelectionMode::Replace);
    assert!(
        !core.controller.borrow().session.selection.is_empty(),
        "the click selected the other object"
    );
    assert_ne!(stored_cell(&core), Some(table_cell));
    assert_eq!(
        stored_cell(&core),
        None,
        "a non-table selection has no cell"
    );
}
