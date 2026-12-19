//! Constant visibility matrix for the table cell format options.
//!
//! The table cell format dialog shows different fields for different data
//! types. This module encodes that contract as a single constant matrix so the
//! UI/model layer has one source of truth, and tests can assert every cell.
//!
//! Documented rules encoded here:
//!
//! * data type, preview and format list are present for every data type;
//! * **precision** is shown only for Angle, Decimal Number and Point;
//! * **zero suppression** (leading/trailing), the decimal and thousands
//!   separators, prefix/suffix and conversion factor live under Additional
//!   Format, shown for Angle, Decimal Number, Point and Whole Number;
//! * **list separator** is shown only for Point;
//! * **currency symbol** and **negative number** options are shown only for
//!   Currency;
//! * **symbol after** is shown for Currency and Percentage;
//! * the **date sample** is shown only for Date.
//!
//! The fields this model cannot render (Angle, Point, Currency, Percentage,
//! Date) are still included in the matrix because visibility is a UI/contract
//! fact independent of the render subset.

use super::format::TableCellDataType;

/// One field/option row of the table cell format dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CellFormatField {
    DataType,
    Preview,
    Format,
    Precision,
    ZeroSuppression,
    DecimalSeparator,
    ThousandsSeparator,
    PrefixSuffix,
    ConversionFactor,
    ListSeparator,
    CurrencySymbol,
    SymbolAfter,
    Negative,
    AdditionalFormat,
    DateSample,
}

impl CellFormatField {
    /// Every field in matrix column order.
    pub const ALL: [CellFormatField; 15] = [
        CellFormatField::DataType,
        CellFormatField::Preview,
        CellFormatField::Format,
        CellFormatField::Precision,
        CellFormatField::ZeroSuppression,
        CellFormatField::DecimalSeparator,
        CellFormatField::ThousandsSeparator,
        CellFormatField::PrefixSuffix,
        CellFormatField::ConversionFactor,
        CellFormatField::ListSeparator,
        CellFormatField::CurrencySymbol,
        CellFormatField::SymbolAfter,
        CellFormatField::Negative,
        CellFormatField::AdditionalFormat,
        CellFormatField::DateSample,
    ];

    /// Stable diagnostic/debug label.
    pub fn label(self) -> &'static str {
        match self {
            CellFormatField::DataType => "data_type",
            CellFormatField::Preview => "preview",
            CellFormatField::Format => "format",
            CellFormatField::Precision => "precision",
            CellFormatField::ZeroSuppression => "zero_suppression",
            CellFormatField::DecimalSeparator => "decimal_separator",
            CellFormatField::ThousandsSeparator => "thousands_separator",
            CellFormatField::PrefixSuffix => "prefix_suffix",
            CellFormatField::ConversionFactor => "conversion_factor",
            CellFormatField::ListSeparator => "list_separator",
            CellFormatField::CurrencySymbol => "currency_symbol",
            CellFormatField::SymbolAfter => "symbol_after",
            CellFormatField::Negative => "negative",
            CellFormatField::AdditionalFormat => "additional_format",
            CellFormatField::DateSample => "date_sample",
        }
    }

    /// Column index in [`VISIBILITY_MATRIX`].
    pub fn column(self) -> usize {
        CellFormatField::ALL
            .iter()
            .position(|field| *field == self)
            .unwrap_or(usize::MAX)
    }
}

/// The visibility row for one data type, in matrix order.
pub type VisibilityRow = [bool; 15];

/// Matrix columns, in the same order as [`CellFormatField::ALL`].
pub const VISIBILITY_COLUMNS: [CellFormatField; 15] = CellFormatField::ALL;

/// Matrix rows, in the same order as [`TableCellDataType::ALL`].
pub const VISIBILITY_ROWS: [TableCellDataType; 9] = TableCellDataType::ALL;

/// The constant visibility matrix: rows are [`VISIBILITY_ROWS`] and columns are
/// [`VISIBILITY_COLUMNS`]. `true` means the option is shown for that data type.
///
/// Order of rows: General, Text, Percentage, Currency, Date, Angle,
/// Decimal Number, Point, Whole Number.
pub const VISIBILITY_MATRIX: [VisibilityRow; 9] = [
    // General: all standard rows; no numeric extras.
    row(
        true, true, true, false, false, false, false, false, false, false, false, false, false,
        false, false,
    ),
    // Text: all standard rows; no numeric extras.
    row(
        true, true, true, false, false, false, false, false, false, false, false, false, false,
        false, false,
    ),
    // Percentage: symbol after only.
    row(
        true, true, true, false, false, false, false, false, false, false, false, true, false,
        false, false,
    ),
    // Currency: symbol, symbol after, negative.
    row(
        true, true, true, false, false, false, false, false, false, false, true, true, true, false,
        false,
    ),
    // Date: date sample only.
    row(
        true, true, true, false, false, false, false, false, false, false, false, false, false,
        false, true,
    ),
    // Angle: precision + additional format fields.
    row(
        true, true, true, true, true, true, true, true, true, false, false, false, false, true,
        false,
    ),
    // Decimal Number: precision + additional format fields.
    row(
        true, true, true, true, true, true, true, true, true, false, false, false, false, true,
        false,
    ),
    // Point: precision + additional format fields + list separator.
    row(
        true, true, true, true, true, true, true, true, true, true, false, false, false, true,
        false,
    ),
    // Whole Number: additional format fields, no precision.
    row(
        true, true, true, false, true, true, true, true, true, false, false, false, false, true,
        false,
    ),
];

const fn row(
    data_type: bool,
    preview: bool,
    format: bool,
    precision: bool,
    zero_suppression: bool,
    decimal_separator: bool,
    thousands_separator: bool,
    prefix_suffix: bool,
    conversion_factor: bool,
    list_separator: bool,
    currency_symbol: bool,
    symbol_after: bool,
    negative: bool,
    additional_format: bool,
    date_sample: bool,
) -> VisibilityRow {
    [
        data_type,
        preview,
        format,
        precision,
        zero_suppression,
        decimal_separator,
        thousands_separator,
        prefix_suffix,
        conversion_factor,
        list_separator,
        currency_symbol,
        symbol_after,
        negative,
        additional_format,
        date_sample,
    ]
}

/// Row index of a data type in [`VISIBILITY_MATRIX`].
pub fn data_type_row(data_type: TableCellDataType) -> usize {
    VISIBILITY_ROWS
        .iter()
        .position(|row| *row == data_type)
        .unwrap_or(usize::MAX)
}

/// The visibility row of one data type.
pub fn visibility_row(data_type: TableCellDataType) -> VisibilityRow {
    let row_index = data_type_row(data_type);
    if row_index < VISIBILITY_MATRIX.len() {
        VISIBILITY_MATRIX[row_index]
    } else {
        [false; 15]
    }
}

/// Whether a field is visible for a data type.
pub fn is_visible(data_type: TableCellDataType, field: CellFormatField) -> bool {
    let column = field.column();
    let row = visibility_row(data_type);
    column < row.len() && row[column]
}

/// Named view of one data type's visibility row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellFormatVisibility {
    pub data_type: TableCellDataType,
    pub row: VisibilityRow,
}

impl CellFormatVisibility {
    /// Whether `field` is visible.
    pub fn shows(&self, field: CellFormatField) -> bool {
        let column = field.column();
        column < self.row.len() && self.row[column]
    }

    /// All visible fields, in matrix order.
    pub fn visible_fields(&self) -> Vec<CellFormatField> {
        VISIBILITY_COLUMNS
            .iter()
            .copied()
            .filter(|field| self.shows(*field))
            .collect()
    }
}

/// The visibility row for a data type, in named form.
pub fn visibility(data_type: TableCellDataType) -> CellFormatVisibility {
    CellFormatVisibility {
        data_type,
        row: visibility_row(data_type),
    }
}
