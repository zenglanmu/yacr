#![allow(unused_imports, unused_macros)]
use super::*;

/// The empty grid a `TABLE` command creates.
///
/// Every cell is empty with the default text height, the `Standard` style and
/// single visible borders; no merge spans are set.
pub(crate) fn table_parts(
    rows: u32,
    cols: u32,
    col_width: f64,
    row_height: f64,
    origin: Point3,
) -> TableParts {
    let columns = (0..cols)
        .map(|_| TableColumnGeometry {
            width: col_width,
            name: String::new(),
        })
        .collect();
    let rows = (0..rows)
        .map(|_| TableRowGeometry {
            height: row_height,
            cells: (0..cols).map(|_| empty_cell()).collect(),
        })
        .collect();
    TableParts {
        frame: TableFrame {
            origin,
            horizontal: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        },
        columns,
        rows,
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    }
}
/// One empty cell with the created table's default appearance.
pub(crate) fn empty_cell() -> TableCellGeometry {
    TableCellGeometry {
        text: String::new(),
        text_height: DEFAULT_CELL_TEXT_HEIGHT,
        style_name: "Standard".into(),
        style: StyleId(0),
        font: None,
        alignment: cad_domain::TableCellAlignment::DEFAULT,
        rotation: 0.0,
        merge_width: 1,
        merge_height: 1,
        borders: TableCellBorders {
            top: TableBorder::VISIBLE,
            right: TableBorder::VISIBLE,
            bottom: TableBorder::VISIBLE,
            left: TableBorder::VISIBLE,
        },
        // No per-cell appearance: every cell draws in the entity's resolved
        // colour with no background, exactly like a table created before the
        // per-cell colours existed.
        text_color: None,
        fill_color: None,
        format: cad_domain::TableCellFormat::default(),
        state: cad_domain::TableCellState::NONE,
    }
}
/// The `tabledit.out_of_range` refusal for a 1-based address.
pub(crate) fn table_out_of_range(row: &u32, col: &u32, table: &TableGeometry) -> CadError {
    table_refusal(
        "tabledit.out_of_range",
        format!(
            "cell ({row}, {col}) is outside the table's {} rows x {} columns (row and column \
             are 1-based)",
            table.rows().len(),
            table.columns().len()
        ),
    )
}
/// One stable, code-prefixed refusal for a table command.
pub(crate) fn table_refusal(
    code: impl std::fmt::Display,
    detail: impl std::fmt::Display,
) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
