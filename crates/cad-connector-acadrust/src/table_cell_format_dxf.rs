//! The DXF encoding of a table cell's stored format triple and state byte.
//!
//! The domain model stores a cell's format **verbatim** as three strings
//! (`data_type` / `unit_type` / `format_string`) and its state as one byte
//! ([`cad_domain::TableCellState`]). DXF carries the same information as:
//!
//! * group 92 `format_value_data_type` — the `CellValueType` code of the value
//!   (General `0x200`, Text `4`, Date `8`, Point `0x10`/`0x20`, Long `1`,
//!   Double `2`);
//! * group 93 `format_value_unit_type` — the `ValueUnitType` code (NoUnits `0`,
//!   Distance `1`, Angle `2`, Area `4`, Volume `8`, Currency `0x10`,
//!   Percentage `0x20`);
//! * group 300 `value_format` — the format string verbatim;
//! * the cell state group 90 — the `CellStateFlags` bit set, which is the same
//!   seven-bit layout as [`TableCellState`].
//!
//! # The declared mapping (and its lossy corners)
//!
//! The 9 dialog data types do not have 9 DXF codes: `Angle`, `Currency` and
//! `Percentage` are a **Double** data type carrying an `Angle`/`Currency`/
//! `Percentage` unit type, while `WholeNumber` is the `Long` code and
//! `DecimalNumber` the `Double` code. `Point` maps to `Point2D` on export and
//! accepts either point code on import. `Data code 0` with an empty format
//! string is the unwritten default and resolves to `General`.
//!
//! The mapping is canonicalised through this table:
//!
//! * `General` / `Text` / `Date` / `Point` round-trip exactly with `Unitless`;
//! * `DecimalNumber` / `WholeNumber` with `Unitless` / `Distance` / `Area` /
//!   `Volume` round-trip exactly;
//! * `Angle` + `Angle`, `Currency` + `Currency`, `Percentage` + `Percentage`
//!   round-trip exactly; those types with a `Unitless` unit type are written as
//!   Double + the matching unit type and read back as the typed pair (the
//!   writer's conversion reason names the canonicalisation when it changes the
//!   stored triple);
//! * an unrecognised stored token (e.g. one imported from a raw numeric DXF
//!   code) is written as its integer value, and any DXF code outside the table
//!   is stored as its decimal token so it round-trips verbatim; the importer
//!   reports such a code as an unmodelled format instead of guessing.
//!
//! The state byte is the low eight bits of the DXF state flags; a source flag
//! above `0x7f` is outside the modelled byte and the importer reports it.

use cad_domain::{TableCellDataType, TableCellFormat, TableCellState, TableUnitType};

/// DXF `CellValueType` codes used by the cell content format.
const DATA_LONG: i32 = 1;
const DATA_DOUBLE: i32 = 2;
const DATA_STRING: i32 = 4;
const DATA_DATE: i32 = 8;
const DATA_POINT_2D: i32 = 0x10;
const DATA_POINT_3D: i32 = 0x20;
const DATA_GENERAL: i32 = 0x200;

/// DXF `ValueUnitType` codes.
const UNIT_NONE: i32 = 0;
const UNIT_DISTANCE: i32 = 1;
const UNIT_ANGLE: i32 = 2;
const UNIT_AREA: i32 = 4;
const UNIT_VOLUME: i32 = 8;
const UNIT_CURRENCY: i32 = 0x10;
const UNIT_PERCENTAGE: i32 = 0x20;

/// The state byte the model stores (bits above `0xff` cannot be stored).
const STATE_BYTE_MASK: u32 = 0xFF;

/// A stored format triple encoded as its three DXF values.
pub(crate) struct DxfCellFormat {
    pub(crate) data_type: i32,
    pub(crate) unit_type: i32,
    pub(crate) format_string: String,
}

/// Encode one stored format triple into the DXF codes.
pub(crate) fn cell_format_to_dxf(format: &TableCellFormat) -> DxfCellFormat {
    let data_type = match TableCellDataType::parse(&format.data_type) {
        Some(kind) => data_type_code(kind),
        None => format
            .data_type
            .trim()
            .parse::<i32>()
            .unwrap_or(DATA_GENERAL),
    };
    let unit_type = match TableUnitType::parse(&format.unit_type) {
        Some(kind) => unit_type_code(kind),
        None => format.unit_type.trim().parse::<i32>().unwrap_or(UNIT_NONE),
    };
    DxfCellFormat {
        data_type,
        unit_type,
        format_string: format.format_string.clone(),
    }
}

/// Decode the DXF codes into the stored triple and whether the code pair is
/// part of the declared table (a `false` result is an unmodelled code stored as
/// its decimal token, or the default zero triple resolved to `General`).
pub(crate) fn cell_format_from_dxf(
    data_type: i32,
    unit_type: i32,
    format_string: &str,
) -> (TableCellFormat, bool) {
    if data_type == 0 && unit_type == 0 && format_string.is_empty() {
        return (TableCellFormat::general(), true);
    }
    if data_type == DATA_GENERAL && unit_type == UNIT_NONE {
        return (
            TableCellFormat::new("General", "Unitless", format_string),
            true,
        );
    }
    let unit = unit_kind(unit_type);
    let data = data_kind(data_type, unit);
    match (data, unit) {
        (Some(data), Some(unit)) => (
            TableCellFormat::new(data.canonical_name(), unit.canonical_name(), format_string),
            true,
        ),
        _ => (
            TableCellFormat::new(data_type.to_string(), unit_type.to_string(), format_string),
            false,
        ),
    }
}

/// The DXF data-type code for one dialog data type.
fn data_type_code(kind: TableCellDataType) -> i32 {
    match kind {
        TableCellDataType::General => DATA_GENERAL,
        TableCellDataType::Text => DATA_STRING,
        TableCellDataType::Percentage => DATA_DOUBLE,
        TableCellDataType::Currency => DATA_DOUBLE,
        TableCellDataType::Date => DATA_DATE,
        TableCellDataType::Angle => DATA_DOUBLE,
        TableCellDataType::DecimalNumber => DATA_DOUBLE,
        TableCellDataType::Point => DATA_POINT_2D,
        TableCellDataType::WholeNumber => DATA_LONG,
    }
}

/// The DXF unit-type code for one unit kind.
fn unit_type_code(kind: TableUnitType) -> i32 {
    match kind {
        TableUnitType::Unitless => UNIT_NONE,
        TableUnitType::Distance => UNIT_DISTANCE,
        TableUnitType::Angle => UNIT_ANGLE,
        TableUnitType::Area => UNIT_AREA,
        TableUnitType::Volume => UNIT_VOLUME,
        TableUnitType::Currency => UNIT_CURRENCY,
        TableUnitType::Percentage => UNIT_PERCENTAGE,
    }
}

/// The modelled unit kind for a DXF unit-type code (`None` for an unknown code).
fn unit_kind(code: i32) -> Option<TableUnitType> {
    match code {
        UNIT_NONE => Some(TableUnitType::Unitless),
        UNIT_DISTANCE => Some(TableUnitType::Distance),
        UNIT_ANGLE => Some(TableUnitType::Angle),
        UNIT_AREA => Some(TableUnitType::Area),
        UNIT_VOLUME => Some(TableUnitType::Volume),
        UNIT_CURRENCY => Some(TableUnitType::Currency),
        UNIT_PERCENTAGE => Some(TableUnitType::Percentage),
        _ => None,
    }
}

/// The modelled data type for a DXF data-type code (plus the unit kind, which
/// disambiguates the angle/currency/percentage rows).
fn data_kind(code: i32, unit: Option<TableUnitType>) -> Option<TableCellDataType> {
    match code {
        DATA_GENERAL => Some(TableCellDataType::General),
        DATA_STRING => Some(TableCellDataType::Text),
        DATA_DATE => Some(TableCellDataType::Date),
        DATA_POINT_2D | DATA_POINT_3D => Some(TableCellDataType::Point),
        DATA_LONG => Some(TableCellDataType::WholeNumber),
        DATA_DOUBLE => match unit {
            Some(TableUnitType::Angle) => Some(TableCellDataType::Angle),
            Some(TableUnitType::Currency) => Some(TableCellDataType::Currency),
            Some(TableUnitType::Percentage) => Some(TableCellDataType::Percentage),
            Some(TableUnitType::Unitless)
            | Some(TableUnitType::Distance)
            | Some(TableUnitType::Area)
            | Some(TableUnitType::Volume) => Some(TableCellDataType::DecimalNumber),
            None => None,
        },
        _ => None,
    }
}

/// Decode the DXF cell state flags into the stored state byte, and whether the
/// source carried bits above the modelled byte.
pub(crate) fn state_from_dxf(flags: u32) -> (TableCellState, bool) {
    (
        TableCellState::from_bits((flags & 0xFF) as u8),
        flags & !STATE_BYTE_MASK != 0,
    )
}

/// Encode the stored state byte as the DXF state flags.
pub(crate) fn state_to_dxf(state: TableCellState) -> u32 {
    u32::from(state.bits())
}

/// Whether writing `format` and reading it back changes the stored triple
/// through the declared canonicalisation (the exporter reports this rather
/// than claiming a silent exact round trip).
pub(crate) fn dxf_round_trip_changes(format: &TableCellFormat) -> bool {
    let encoded = cell_format_to_dxf(format);
    let (decoded, _) =
        cell_format_from_dxf(encoded.data_type, encoded.unit_type, &encoded.format_string);
    decoded != *format
}
