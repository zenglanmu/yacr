//! `TABLEDIT LOCK|UNLOCK` and `TABLEDIT FORMAT … DATATYPE/UNIT/FMT` grammars.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::{TableCellAddress, TableCellLockScope, TableDataFormatCommand, TablePayload};
use cad_domain::{TableCellDataType, TableUnitType};

fn format_data(argument: &str) -> TableDataFormatCommand {
    match parse_tabledit_option_argument(argument).expect("a valid FORMAT line") {
        TablePayload::Format { data_format, .. } => data_format.expect("a data format"),
        other => panic!("expected a FORMAT payload, got {other:?}"),
    }
}

#[test]
pub(crate) fn tabledit_format_parses_datatype_unit_and_fmt_to_eol() {
    let data = format_data("FORMAT 2 3 DATATYPE Decimal Number UNIT Distance FMT %lu2%pr2%th44");
    assert_eq!(
        data,
        TableDataFormatCommand {
            data_type: Some(TableCellDataType::DecimalNumber),
            unit_type: Some(TableUnitType::Distance),
            format_string: Some("%lu2%pr2%th44".to_string()),
        }
    );
    // `FMT` takes the rest of the line verbatim, spaces included.
    let data = format_data("FORMAT 1 1 DATATYPE Text FMT pre %lu2 post");
    assert_eq!(data.data_type, Some(TableCellDataType::Text));
    assert_eq!(data.unit_type, None);
    assert_eq!(data.format_string.as_deref(), Some("pre %lu2 post"));
    // A single-token canonical name works too, and `FMT` alone clears the
    // format string.
    let data = format_data("FORMAT 1 1 DATATYPE WholeNumber UNIT Unitless FMT");
    assert_eq!(data.data_type, Some(TableCellDataType::WholeNumber));
    assert_eq!(data.unit_type, Some(TableUnitType::Unitless));
    assert_eq!(data.format_string.as_deref(), Some(""));
    // `UNIT No Units` is the two-word Unitless spelling.
    let data = format_data("FORMAT 1 1 UNIT No Units");
    assert_eq!(data.unit_type, Some(TableUnitType::Unitless));
    assert_eq!(data.data_type, None);
    assert_eq!(data.format_string, None);
}

#[test]
pub(crate) fn tabledit_format_refuses_unknown_or_repeated_data_format_fields() {
    for line in [
        "FORMAT 1 1 DATATYPE Bogus",
        "FORMAT 1 1 UNIT Bogus",
        "FORMAT 1 1 DATATYPE General DATATYPE Text",
        "FORMAT 1 1 UNIT Distance UNIT Area",
        "FORMAT 1 1 DATATYPE",
        "FORMAT 1 1 UNIT",
    ] {
        assert_eq!(parse_tabledit_option_argument(line), None, "{line}");
    }
}

#[test]
pub(crate) fn tabledit_lock_and_unlock_parse_the_cell_scope_and_default_all() {
    let locked = parse_tabledit_option_argument("LOCK 2 3 CONTENT").expect("LOCK");
    assert_eq!(
        locked,
        TablePayload::Lock {
            cell: TableCellAddress { row: 2, col: 3 },
            lock: true,
            scope: TableCellLockScope::Content,
        }
    );
    let unlocked = parse_tabledit_option_argument("unlock 1 1").expect("UNLOCK default");
    assert_eq!(
        unlocked,
        TablePayload::Lock {
            cell: TableCellAddress { row: 1, col: 1 },
            lock: false,
            scope: TableCellLockScope::All,
        }
    );
    let format = parse_tabledit_option_argument("LOCK 4 5 format").expect("LOCK FORMAT");
    assert_eq!(
        format,
        TablePayload::Lock {
            cell: TableCellAddress { row: 4, col: 5 },
            lock: true,
            scope: TableCellLockScope::Format,
        }
    );
    for line in [
        "LOCK 2 3 BOGUS",
        "LOCK 2",
        "LOCK 0 1 CONTENT",
        "LOCK 1 0",
        "LOCK 1 1 ALL EXTRA",
        "UNLOCK",
    ] {
        assert_eq!(parse_tabledit_option_argument(line), None, "{line}");
    }
}
