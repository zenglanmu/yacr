//! The current table cell (`cad_app::table_cell`) and its session slot.
//!
//! The table model addresses a cell by a **1-based** `(row, column)` pair, but a
//! click names only the table entity. These contracts pin the resolution the host
//! performs at the click: the point is projected onto the table's own plane frame,
//! the half-open grid interval decides the cell, a merged span resolves to its
//! anchor, anything outside the grid is a **named refusal** (never a clamped
//! neighbour), a non-table target is refused, and replacing the selection drops
//! the stored cell.

use super::*;

use cad_domain::{
    TableCellBorders, TableCellGeometry, TableColumnGeometry, TableFrame, TableGeometry,
    TableParts, TableRowGeometry,
};

use crate::table_cell::{table_cell_at, TableCellSelection};

fn cell(text: &str) -> TableCellGeometry {
    TableCellGeometry {
        text: text.to_string(),
        text_height: 2.5,
        style_name: "Standard".into(),
        style: StyleId(0),
        font: None,
        alignment: cad_domain::TableCellAlignment::DEFAULT,
        rotation: 0.0,
        merge_width: 1,
        merge_height: 1,
        borders: TableCellBorders::default(),
        text_color: None,
        fill_color: None,
        format: cad_domain::TableCellFormat::default(),
        state: cad_domain::TableCellState::NONE,
    }
}

/// A 2 x 2 table at `origin`: 4-unit columns, 3-unit rows, cells `a`..`d`.
fn square_table(origin: Point3) -> TableGeometry {
    TableGeometry::new(TableParts {
        frame: TableFrame {
            origin,
            ..TableFrame::default()
        },
        columns: vec![
            TableColumnGeometry {
                width: 4.0,
                name: "A".into(),
            },
            TableColumnGeometry {
                width: 4.0,
                name: "B".into(),
            },
        ],
        rows: vec![
            TableRowGeometry {
                height: 3.0,
                cells: vec![cell("a"), cell("b")],
            },
            TableRowGeometry {
                height: 3.0,
                cells: vec![cell("c"), cell("d")],
            },
        ],
        style_name: "Standard".into(),
        name: "Data".into(),
        description: String::new(),
    })
    .expect("valid table")
}

/// A drawing holding exactly one table entity (`EntityId(1)`) plus a line (`2`).
fn drawing_with_table(table: TableGeometry) -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbTable".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Table(Box::new(table)),
        draw_order: 0,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(2),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(2),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: p3(100.0, 100.0, 0.0),
            end: p3(110.0, 100.0, 0.0),
        },
        draw_order: 1,
    })
    .unwrap();
    b.finish().unwrap()
}

fn table_ref(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn resolved(table: &TableGeometry, point: Point3) -> TableCellSelection {
    let drawing = drawing_with_table(table.clone());
    table_cell_at(&drawing, DocumentId(1), &table_ref(1), point).expect("the cell resolves")
}

fn refusal(table: &TableGeometry, point: Point3) -> String {
    let drawing = drawing_with_table(table.clone());
    let error = table_cell_at(&drawing, DocumentId(1), &table_ref(1), point)
        .expect_err("the point must be refused");
    error.to_string()
}

#[test]
fn a_point_inside_a_cell_resolves_its_1_based_address() {
    let table = square_table(p3(0.0, 0.0, 0.0));
    // The frame's rows run along +Y from the origin and read top to bottom
    // (`Down` is the default): stored row 0 is the top band (y = 3..6) and row
    // 2 the bottom band (y = 0..3), columns along +X.
    assert_eq!(
        resolved(&table, p3(1.0, 1.0, 0.0)),
        TableCellSelection::new(EntityId(1), 2, 1)
    );
    assert_eq!(
        resolved(&table, p3(7.0, 1.0, 0.0)),
        TableCellSelection::new(EntityId(1), 2, 2)
    );
    assert_eq!(
        resolved(&table, p3(1.0, 5.0, 0.0)),
        TableCellSelection::new(EntityId(1), 1, 1)
    );
    assert_eq!(
        resolved(&table, p3(7.0, 5.0, 0.0)),
        TableCellSelection::new(EntityId(1), 1, 2)
    );
    // The origin-relative rule also follows a moved table.
    let moved = square_table(p3(1000.0, -500.0, 0.0));
    assert_eq!(
        resolved(&moved, p3(1007.0, -495.0, 0.0)),
        TableCellSelection::new(EntityId(1), 1, 2)
    );
}

#[test]
fn an_interior_grid_line_belongs_to_the_cell_after_it() {
    let table = square_table(p3(0.0, 0.0, 0.0));
    // `u = 4` is the border between the two columns and `v = 3` the border
    // between the two rows: the half-open interval makes the answer the cell
    // after each line, deterministically, on both axes. Under the default
    // `Down` direction the band at `v = 1.5` is the bottom (last) reading row,
    // so the column line at `u = 4` resolves to row 2, column 2.
    assert_eq!(
        resolved(&table, p3(4.0, 1.5, 0.0)),
        TableCellSelection::new(EntityId(1), 2, 2)
    );
    // Under the default `Down` direction, the cell after the row line toward
    // the top is reading row 1 (the stored top row).
    assert_eq!(
        resolved(&table, p3(1.5, 3.0, 0.0)),
        TableCellSelection::new(EntityId(1), 1, 1)
    );
}

#[test]
fn a_point_inside_a_merged_span_resolves_to_its_anchor() {
    let table = square_table(p3(0.0, 0.0, 0.0))
        .with_merge(0, 0, 2, 2)
        .expect("the 2 x 2 span fits");
    // Every interior point of the merged block names the anchor, which is the
    // address the model stores the text on and the one `TABLEDIT UNMERGE` names.
    for point in [
        p3(1.0, 1.0, 0.0),
        p3(7.0, 1.0, 0.0),
        p3(1.0, 5.0, 0.0),
        p3(7.0, 5.0, 0.0),
    ] {
        assert_eq!(
            resolved(&table, point),
            TableCellSelection::new(EntityId(1), 1, 1),
            "{point:?}"
        );
    }
}

#[test]
fn a_point_outside_the_grid_is_refused_and_never_clamped() {
    let table = square_table(p3(0.0, 0.0, 0.0));
    for point in [
        // Past the last column, past the last row, before the origin, and the
        // outer frame's own far edge (the half-open grid does not include it).
        p3(8.5, 1.0, 0.0),
        p3(1.0, 6.5, 0.0),
        p3(-0.5, 1.0, 0.0),
        p3(8.0, 6.0, 0.0),
        p3(0.0, 6.0, 0.0),
    ] {
        let text = refusal(&table, point);
        assert!(text.contains("tablecell.out_of_range"), "{point:?}: {text}");
    }
}

#[test]
fn a_non_table_target_is_not_a_table_cell() {
    let drawing = drawing_with_table(square_table(p3(0.0, 0.0, 0.0)));
    // Entity 2 exists but is a line.
    let error = table_cell_at(
        &drawing,
        DocumentId(1),
        &table_ref(2),
        p3(105.0, 100.0, 0.0),
    )
    .expect_err("a line has no cells");
    assert!(error.to_string().contains("tablecell.not_table"), "{error}");
    // A missing entity is the same refusal (never an empty success).
    let missing = table_cell_at(&drawing, DocumentId(1), &table_ref(99), p3(1.0, 1.0, 0.0))
        .expect_err("a missing entity has no cells");
    assert!(
        missing.to_string().contains("tablecell.not_table"),
        "{missing}"
    );
    // A block member (instance path) is refused even though the table exists.
    let mut member = table_ref(1);
    member.instance = InstancePath(vec![EntityId(7)]);
    let nested = table_cell_at(&drawing, DocumentId(1), &member, p3(1.0, 1.0, 0.0))
        .expect_err("a block member is not directly addressable");
    assert!(
        nested.to_string().contains("tablecell.not_table"),
        "{nested}"
    );
    // A foreign document is refused before any geometry is read.
    let mut foreign = table_ref(1);
    foreign.document = DocumentId(9);
    let other = table_cell_at(&drawing, DocumentId(1), &foreign, p3(1.0, 1.0, 0.0))
        .expect_err("another document's entity is not this document's cell");
    assert!(other.to_string().contains("tablecell.not_table"), "{other}");
}

#[test]
fn a_zero_width_column_can_never_contain_the_point() {
    let parts = TableParts {
        frame: TableFrame::default(),
        columns: vec![
            TableColumnGeometry {
                width: 0.0,
                name: "A".into(),
            },
            TableColumnGeometry {
                width: 5.0,
                name: "B".into(),
            },
        ],
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: vec![cell("a"), cell("b")],
        }],
        style_name: "Standard".into(),
        name: "Data".into(),
        description: String::new(),
    };
    let table = TableGeometry::new(parts).expect("a zero-width column is still a valid grid");
    // The point at `u = 0` belongs to the first **positive** column, so the
    // empty one never wins a tie, and nothing is clamped onto it.
    assert_eq!(
        resolved(&table, p3(0.0, 1.0, 0.0)),
        TableCellSelection::new(EntityId(1), 1, 2)
    );
}

#[test]
fn the_session_cell_is_plain_session_state_and_survives_until_it_is_cleared() {
    let mut session = crate::SessionState::new(DocumentId(1), AppMode::Work);
    assert_eq!(session.table_cell(), None, "a fresh session has no cell");
    let cell = TableCellSelection::new(EntityId(1), 2, 1);
    session.set_table_cell(Some(cell));
    assert_eq!(session.table_cell(), Some(cell));
    session.set_table_cell(None);
    assert_eq!(session.table_cell(), None);
}

#[test]
fn replacing_the_selection_drops_the_current_cell() {
    let mut session = crate::SessionState::new(DocumentId(1), AppMode::Work);
    session.set_table_cell(Some(TableCellSelection::new(EntityId(1), 1, 1)));
    // `SELECTALL`-shaped replacement: the same table, but not a click, so the
    // address the user never pointed at must not survive.
    session.adopt_selection(crate::selection::SelectionSet::from_refs(vec![table_ref(
        1,
    )]));
    assert_eq!(session.table_cell(), None);
    // An empty selection clears it too.
    session.set_table_cell(Some(TableCellSelection::new(EntityId(1), 1, 2)));
    session.adopt_selection(crate::selection::SelectionSet::from_refs(Vec::new()));
    assert_eq!(session.table_cell(), None);
}
