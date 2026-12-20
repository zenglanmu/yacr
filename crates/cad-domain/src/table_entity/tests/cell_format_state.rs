//! The cell data-format triple and state byte in the domain model: default
//! identity, the two lock classes' separation, and MATCHCELL's copy rules.

#![allow(unused_imports, unused_macros)]
use super::*;

fn table() -> TableGeometry {
    TableGeometry::new(parts()).expect("valid table")
}

#[test]
fn a_fresh_cell_carries_the_general_format_and_no_state() {
    let table = table();
    for cell in table.rows().iter().flat_map(|row| row.cells.iter()) {
        assert_eq!(cell.format, TableCellFormat::general());
        assert_eq!(cell.format.triple(), ("General", "Unitless", ""));
        assert_eq!(cell.state, TableCellState::NONE);
        assert!(cell.state.is_empty());
    }
}

#[test]
fn the_data_format_writer_stores_the_triple_verbatim_and_refuses_bad_addresses() {
    let table = table();
    let before_display = table.display().to_vec();
    let format = TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2%ps[m,]");
    let updated = table
        .with_cell_data_format(0, 0, format.clone())
        .expect("in range");
    assert_eq!(updated.cell(0, 0).expect("cell").format, format);
    assert_eq!(
        updated.cell(0, 1).expect("cell").format,
        TableCellFormat::general(),
        "the neighbour keeps its default"
    );
    assert_eq!(
        updated.display(),
        before_display.as_slice(),
        "`id` is not numeric, so the Decimal Number format falls back to the raw text"
    );
    assert_eq!(updated.cell(0, 0).expect("cell").text, "id");
    let fallbacks = updated.cell_format_fallbacks();
    assert_eq!(fallbacks.len(), 1, "{fallbacks:?}");
    assert_eq!((fallbacks[0].row, fallbacks[0].column), (0, 0));
    assert_eq!(fallbacks[0].raw_text, "id");
    assert!(table.with_cell_data_format(9, 0, format).is_err());
    assert!(table
        .with_cell_data_format(0, 9, TableCellFormat::general())
        .is_err());
}

#[test]
fn content_lock_blocks_text_edits_but_not_format_edits() {
    let locked = table()
        .with_cell_state(
            0,
            0,
            TableCellState::CONTENT_LOCKED.union(TableCellState::LINKED),
        )
        .expect("in range");
    let error = locked
        .with_cell_text(0, 0, "changed")
        .expect_err("content lock blocks the edit");
    assert!(
        format!("{error:?}").contains("cell_content_locked"),
        "{error:?}"
    );
    assert_eq!(locked.cell(0, 0).expect("cell").text, "id");
    // Format edits are the other class and stay allowed.
    let updated = locked
        .with_cell_format(
            0,
            0,
            Some(TableCellAlignment::from_label("TL").unwrap()),
            None,
        )
        .expect("format edit on content-locked cell");
    assert_eq!(updated.cell(0, 0).expect("cell").alignment.label(), "TL");
    let updated = updated
        .with_cell_data_format(0, 0, TableCellFormat::new("Text", "Unitless", ""))
        .expect("data format edit on content-locked cell");
    assert_eq!(updated.cell(0, 0).expect("cell").format.data_type, "Text");
}

#[test]
fn format_lock_blocks_format_edits_but_not_text_edits() {
    let locked = table()
        .with_cell_state(0, 0, TableCellState::FORMAT_LOCKED)
        .expect("in range");
    for error in [
        locked
            .with_cell_format(
                0,
                0,
                Some(TableCellAlignment::from_label("BR").unwrap()),
                None,
            )
            .expect_err("alignment blocked"),
        locked
            .with_cell_data_format(0, 0, TableCellFormat::new("Text", "Unitless", ""))
            .expect_err("data format blocked"),
        locked
            .with_cell_margins(
                0,
                0,
                TableCellMarginsEdit {
                    left: super::super::TableFieldEdit::Set(0.5),
                    top: super::super::TableFieldEdit::Keep,
                    right: super::super::TableFieldEdit::Keep,
                    bottom: super::super::TableFieldEdit::Keep,
                },
            )
            .expect_err("margins blocked"),
    ] {
        assert!(
            format!("{error:?}").contains("cell_format_locked"),
            "{error:?}"
        );
    }
    let updated = locked
        .with_cell_text(0, 0, "changed")
        .expect("content edit on format-locked cell");
    assert_eq!(updated.cell(0, 0).expect("cell").text, "changed");
    assert_eq!(
        updated.cell(0, 0).expect("cell").state,
        TableCellState::FORMAT_LOCKED,
        "the content write keeps the state"
    );
}

#[test]
fn unlock_clears_only_the_lock_bit_and_a_read_only_cell_stays_blocked() {
    let state = TableCellState::CONTENT_LOCKED
        .union(TableCellState::CONTENT_READ_ONLY)
        .union(TableCellState::FORMAT_LOCKED)
        .union(TableCellState::FORMAT_READ_ONLY)
        .union(TableCellState::LINKED);
    let table = table().with_cell_state(0, 0, state).expect("in range");
    let unlocked = table
        .with_cell_state(
            0,
            0,
            state.with_content_locked(false).with_format_locked(false),
        )
        .expect("in range");
    let cell = unlocked.cell(0, 0).expect("cell");
    assert!(!cell.state.contains(TableCellState::CONTENT_LOCKED));
    assert!(!cell.state.contains(TableCellState::FORMAT_LOCKED));
    assert!(cell.state.contains(TableCellState::CONTENT_READ_ONLY));
    assert!(cell.state.contains(TableCellState::FORMAT_READ_ONLY));
    assert!(cell.state.contains(TableCellState::LINKED));
    assert!(unlocked.with_cell_text(0, 0, "x").is_err());
    assert!(unlocked
        .with_cell_data_format(0, 0, TableCellFormat::general())
        .is_err());
}

#[test]
fn matchcell_copies_the_data_format_but_not_the_state_and_refuses_a_locked_target() {
    let table = table()
        .with_cell_data_format(
            0,
            0,
            TableCellFormat::new("Whole Number", "Area", "%lu2%th44"),
        )
        .expect("format source")
        .with_cell_state(0, 0, TableCellState::CONTENT_LOCKED)
        .expect("source state")
        .with_cell_state(0, 1, TableCellState::LINKED)
        .expect("target state");
    let updated = table
        .with_cell_styles((0, 0), &[(0, 1)])
        .expect("match copy");
    assert_eq!(
        updated.cell(0, 1).expect("target").format,
        updated.cell(0, 0).expect("source").format,
        "the data format is part of the copied format"
    );
    assert_eq!(
        updated.cell(0, 1).expect("target").state,
        TableCellState::LINKED,
        "the target state is not copied"
    );
    assert_eq!(
        updated.cell(0, 0).expect("source").state,
        TableCellState::CONTENT_LOCKED
    );

    let locked_target = table
        .with_cell_state(0, 1, TableCellState::FORMAT_LOCKED)
        .expect("target state");
    let error = locked_target
        .with_cell_styles((0, 0), &[(0, 1)])
        .expect_err("a format-locked target refuses MATCHCELL");
    assert!(
        format!("{error:?}").contains("matchcell_format_locked"),
        "{error:?}"
    );
    assert_eq!(
        locked_target.cell(0, 1).expect("target").format,
        TableCellFormat::general(),
        "the refused write leaves the target unchanged"
    );
}

#[test]
fn a_similarity_transform_keeps_the_format_and_state() {
    let table = table()
        .with_cell_data_format(0, 0, TableCellFormat::new("Text", "Unitless", ""))
        .expect("format")
        .with_cell_state(0, 0, TableCellState::FORMAT_LOCKED)
        .expect("state");
    let transform = crate::Transform3::translation(crate::Point3 {
        x: 1.0,
        y: 2.0,
        z: 0.0,
    });
    let moved = table.transformed(&transform).expect("transform");
    let cell = moved.cell(0, 0).expect("cell");
    assert_eq!(cell.format, TableCellFormat::new("Text", "Unitless", ""));
    assert_eq!(cell.state, TableCellState::FORMAT_LOCKED);
}
