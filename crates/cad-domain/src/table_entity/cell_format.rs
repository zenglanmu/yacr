//! Pure model of a table cell's stored format triple (moved down from
//! `cad-app` so `TableCellGeometry` can carry it: the format triple is document
//! data, not a command-layer view).
//!
//! A cell's format is the three source fields **verbatim**:
//! `data_type` / `unit_type` / `format_string`. Nothing here normalises or
//! rewrites the stored strings; parsing happens on a copy and only decides
//! whether the triple is one this model can render.
//!
//! # What `render` covers (and what it refuses)
//!
//! The only numeric subset this model renders is the one whose format codes
//! have a documented meaning:
//!
//! * `%lu2` — decimal linear-unit format (the other `%lu` values: scientific
//!   `1`, engineering `3`, architectural `4`, fractional `5`, current `6` are
//!   refused rather than guessed);
//! * `%pr0`..`%pr8` — precision in decimal places;
//! * `%zs4` / `%zs8` / `%zs12` — suppress leading zeros / trailing zeros /
//!   both (the architectural-only `1` / `2` / `3` are refused);
//! * `%ds<code>` — decimal separator, a printable ASCII code;
//! * `%th<code>` — thousands separator, a printable ASCII code;
//! * `%ps[<prefix>,<suffix>]` — prefix and suffix (`%ps[,<suffix>]` is suffix
//!   only and `%ps[<prefix>]` is prefix only);
//! * `%ct8[<factor>]` — a finite, non-zero conversion multiplier.
//!
//! A literal character outside a `%` code, an unknown code, a duplicate code,
//! a missing `%lu2` / required `%pr`, or a code that does not belong to the
//! selected data type is a conflict and is refused with the stable code
//! [`FORMAT_CONFLICT_CODE`] (`tabledit.format_conflict`).
//!
//! `Decimal Number` renders with `%lu2`, a required `%pr`, and any of the
//! remaining codes above. `Whole Number` renders with `%lu2` plus `%th` and
//! `%ps` only: precision, decimal separation, zero suppression and conversion
//! are not applicable to whole numbers and are refused. `General` renders
//! unformatted text/numbers with an empty format string, and `Text` renders
//! text only. `Percentage`, `Currency`, `Date`, `Angle` and `Point` are
//! recognised data types and are stored verbatim, but this model renders them
//! explicitly unsupported (same `tabledit.format_conflict` code) rather than
//! inventing their formatting rules.
//!
//! The supported unit types are the value unit kinds (`Unitless`, `Distance`,
//! `Angle`, `Area`, `Volume`, `Currency`, `Percentage`); a data type only
//! accepts the unit kinds listed in [`TableCellDataType::allows_unit`].
//!
//! Rounding for `%pr` uses Rust's standard fixed-point formatting. Prefixes and
//! suffixes wrap the formatted number; the conversion factor multiplies the
//! value before precision formatting; trailing-zero suppression runs before
//! leading-zero suppression (so `0.0000` with both stays `0`).

use std::fmt;

/// The stable refusal code for every format conflict or unsupported subset.
pub const FORMAT_CONFLICT_CODE: &str = "tabledit.format_conflict";

/// The data types the table cell format dialog offers (canonical spellings).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableCellDataType {
    General,
    Text,
    Percentage,
    Currency,
    Date,
    Angle,
    DecimalNumber,
    Point,
    WholeNumber,
}

impl TableCellDataType {
    /// Every data type in visibility-matrix row order.
    pub const ALL: [TableCellDataType; 9] = [
        TableCellDataType::General,
        TableCellDataType::Text,
        TableCellDataType::Percentage,
        TableCellDataType::Currency,
        TableCellDataType::Date,
        TableCellDataType::Angle,
        TableCellDataType::DecimalNumber,
        TableCellDataType::Point,
        TableCellDataType::WholeNumber,
    ];

    /// The canonical dialog name (also the stored spelling this model writes).
    pub fn canonical_name(self) -> &'static str {
        match self {
            TableCellDataType::General => "General",
            TableCellDataType::Text => "Text",
            TableCellDataType::Percentage => "Percentage",
            TableCellDataType::Currency => "Currency",
            TableCellDataType::Date => "Date",
            TableCellDataType::Angle => "Angle",
            TableCellDataType::DecimalNumber => "Decimal Number",
            TableCellDataType::Point => "Point",
            TableCellDataType::WholeNumber => "Whole Number",
        }
    }

    /// Parse a stored token case-insensitively, tolerating the spaceless
    /// `DecimalNumber` / `WholeNumber` spellings. Unknown tokens are `None`.
    pub fn parse(token: &str) -> Option<Self> {
        let key = token
            .trim()
            .to_ascii_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        match key.as_str() {
            "general" => Some(TableCellDataType::General),
            "text" => Some(TableCellDataType::Text),
            "percentage" => Some(TableCellDataType::Percentage),
            "currency" => Some(TableCellDataType::Currency),
            "date" => Some(TableCellDataType::Date),
            "angle" => Some(TableCellDataType::Angle),
            "decimal number" | "decimalnumber" | "decimal" => {
                Some(TableCellDataType::DecimalNumber)
            }
            "point" => Some(TableCellDataType::Point),
            "whole number" | "wholenumber" | "whole" => Some(TableCellDataType::WholeNumber),
            _ => None,
        }
    }

    /// Whether this data type accepts the given unit kind.
    pub fn allows_unit(self, unit: TableUnitType) -> bool {
        use TableCellDataType as D;
        use TableUnitType as U;
        match self {
            D::General | D::Text | D::Date | D::Point => unit == U::Unitless,
            D::Percentage => matches!(unit, U::Unitless | U::Percentage),
            D::Currency => matches!(unit, U::Unitless | U::Currency),
            D::Angle => matches!(unit, U::Unitless | U::Angle),
            D::DecimalNumber | D::WholeNumber => {
                matches!(unit, U::Unitless | U::Distance | U::Area | U::Volume)
            }
        }
    }

    /// Whether [`TableCellFormat::render`] has a defined rule for this type.
    pub fn renders_here(self) -> bool {
        matches!(
            self,
            TableCellDataType::General
                | TableCellDataType::Text
                | TableCellDataType::DecimalNumber
                | TableCellDataType::WholeNumber
        )
    }
}

/// The value unit kinds a cell format can carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableUnitType {
    Unitless,
    Distance,
    Angle,
    Area,
    Volume,
    Currency,
    Percentage,
}

impl TableUnitType {
    /// Every unit kind in canonical order.
    pub const ALL: [TableUnitType; 7] = [
        TableUnitType::Unitless,
        TableUnitType::Distance,
        TableUnitType::Angle,
        TableUnitType::Area,
        TableUnitType::Volume,
        TableUnitType::Currency,
        TableUnitType::Percentage,
    ];

    /// The canonical name.
    pub fn canonical_name(self) -> &'static str {
        match self {
            TableUnitType::Unitless => "Unitless",
            TableUnitType::Distance => "Distance",
            TableUnitType::Angle => "Angle",
            TableUnitType::Area => "Area",
            TableUnitType::Volume => "Volume",
            TableUnitType::Currency => "Currency",
            TableUnitType::Percentage => "Percentage",
        }
    }

    /// Parse a stored token. An empty unit token means "no units"
    /// ([`TableUnitType::Unitless`]); `NoUnits` is accepted as the source API
    /// spelling of the same value. Unknown tokens are `None`.
    pub fn parse(token: &str) -> Option<Self> {
        let key = token
            .trim()
            .to_ascii_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        match key.as_str() {
            "" | "unitless" | "no units" | "nounits" | "none" => Some(TableUnitType::Unitless),
            "distance" => Some(TableUnitType::Distance),
            "angle" => Some(TableUnitType::Angle),
            "area" => Some(TableUnitType::Area),
            "volume" => Some(TableUnitType::Volume),
            "currency" => Some(TableUnitType::Currency),
            "percentage" => Some(TableUnitType::Percentage),
            _ => None,
        }
    }
}

/// A cell format's three stored strings, exactly as the source carries them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableCellFormat {
    /// Data type token, verbatim.
    pub data_type: String,
    /// Unit type token, verbatim.
    pub unit_type: String,
    /// Format string, verbatim.
    pub format_string: String,
}

impl Default for TableCellFormat {
    fn default() -> Self {
        TableCellFormat::general()
    }
}

impl TableCellFormat {
    /// Store a triple verbatim; no validation or trimming happens here.
    pub fn new(
        data_type: impl Into<String>,
        unit_type: impl Into<String>,
        format_string: impl Into<String>,
    ) -> Self {
        TableCellFormat {
            data_type: data_type.into(),
            unit_type: unit_type.into(),
            format_string: format_string.into(),
        }
    }

    /// The default unformatted triple: `General` / `Unitless` / empty.
    pub fn general() -> Self {
        TableCellFormat {
            data_type: TableCellDataType::General.canonical_name().to_string(),
            unit_type: TableUnitType::Unitless.canonical_name().to_string(),
            format_string: String::new(),
        }
    }

    /// The stored triple in field order.
    pub fn triple(&self) -> (&str, &str, &str) {
        (&self.data_type, &self.unit_type, &self.format_string)
    }

    /// Parse the stored data-type token.
    pub fn data_type_kind(&self) -> Result<TableCellDataType, TableFormatError> {
        TableCellDataType::parse(&self.data_type).ok_or_else(|| {
            format_error(
                TableFormatReason::UnknownDataType,
                format!("unknown table cell data type `{}`", self.data_type),
            )
        })
    }

    /// Parse the stored unit-type token.
    pub fn unit_type_kind(&self) -> Result<TableUnitType, TableFormatError> {
        TableUnitType::parse(&self.unit_type).ok_or_else(|| {
            format_error(
                TableFormatReason::UnknownUnitType,
                format!("unknown table cell unit type `{}`", self.unit_type),
            )
        })
    }

    /// Validate the data-type/unit-type pair against the compatibility table.
    pub fn resolve_kinds(&self) -> Result<(TableCellDataType, TableUnitType), TableFormatError> {
        let data_type = self.data_type_kind()?;
        let unit_type = self.unit_type_kind()?;
        if !data_type.allows_unit(unit_type) {
            return Err(format_error(
                TableFormatReason::DataTypeUnitMismatch,
                format!(
                    "data type `{}` does not accept unit type `{}`",
                    data_type.canonical_name(),
                    unit_type.canonical_name()
                ),
            ));
        }
        Ok((data_type, unit_type))
    }

    /// Render a raw value through this format.
    ///
    /// Every refusal uses [`FORMAT_CONFLICT_CODE`]; `TableFormatError` carries
    /// the reason and a human-readable detail.
    pub fn render(&self, value: TableCellValue<'_>) -> Result<String, TableFormatError> {
        let (data_type, _unit_type) = self.resolve_kinds()?;
        match data_type {
            TableCellDataType::General => {
                self.require_no_format_string("General")?;
                match value {
                    TableCellValue::Empty => Ok(String::new()),
                    TableCellValue::Text(text) => Ok(text.to_string()),
                    TableCellValue::Integer(value) => Ok(value.to_string()),
                    TableCellValue::Number(value) => render_general_number(value),
                }
            }
            TableCellDataType::Text => {
                self.require_no_format_string("Text")?;
                match value {
                    TableCellValue::Empty => Ok(String::new()),
                    TableCellValue::Text(text) => Ok(text.to_string()),
                    TableCellValue::Integer(_) | TableCellValue::Number(_) => Err(format_error(
                        TableFormatReason::ValueNotRenderableForDataType,
                        "Text data type can only render text or an empty cell".to_string(),
                    )),
                }
            }
            TableCellDataType::DecimalNumber => {
                let spec = NumericSpec::parse(data_type, &self.format_string)?;
                match value {
                    TableCellValue::Empty => Ok(String::new()),
                    TableCellValue::Text(_) => Err(format_error(
                        TableFormatReason::ValueNotRenderableForDataType,
                        "Decimal Number data type needs a numeric value".to_string(),
                    )),
                    TableCellValue::Number(number) => spec.render_decimal(number),
                    TableCellValue::Integer(integer) => spec.render_decimal(integer as f64),
                }
            }
            TableCellDataType::WholeNumber => {
                let spec = NumericSpec::parse(data_type, &self.format_string)?;
                match value {
                    TableCellValue::Empty => Ok(String::new()),
                    TableCellValue::Text(_) => Err(format_error(
                        TableFormatReason::ValueNotRenderableForDataType,
                        "Whole Number data type needs an integer value".to_string(),
                    )),
                    TableCellValue::Integer(integer) => Ok(spec.render_integer(integer)),
                    TableCellValue::Number(number) => spec.render_whole_number(number),
                }
            }
            unsupported => {
                if matches!(value, TableCellValue::Empty) {
                    Ok(String::new())
                } else {
                    Err(format_error(
                        TableFormatReason::UnsupportedDataType,
                        format!(
                            "data type `{}` is stored verbatim but not rendered by this model",
                            unsupported.canonical_name()
                        ),
                    ))
                }
            }
        }
    }

    fn require_no_format_string(&self, label: &str) -> Result<(), TableFormatError> {
        if self.format_string.is_empty() {
            Ok(())
        } else {
            Err(format_error(
                TableFormatReason::FormatNotAllowed,
                format!(
                    "{label} data type does not accept a format string, got `{}`",
                    self.format_string
                ),
            ))
        }
    }
}

/// A raw cell value offered to [`TableCellFormat::render`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TableCellValue<'a> {
    Empty,
    Text(&'a str),
    Number(f64),
    Integer(i64),
}

/// Why a triple could not be rendered. All variants share the stable code
/// [`FORMAT_CONFLICT_CODE`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableFormatReason {
    UnknownDataType,
    UnknownUnitType,
    DataTypeUnitMismatch,
    FormatNotAllowed,
    UnknownFormatCode,
    UnsupportedFormatCode,
    FormatCodeNotAllowedForDataType,
    MalformedFormatCode,
    DuplicateFormatCode,
    UnexpectedLiteral,
    MissingLinearCode,
    MissingPrecisionCode,
    InvalidPrecision,
    InvalidZeroSuppression,
    InvalidSeparator,
    InvalidConversionFactor,
    NonFiniteValue,
    ValueNotRenderableForDataType,
    UnsupportedDataType,
}

/// A refused format/render, always carrying the stable conflict code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableFormatError {
    pub reason: TableFormatReason,
    pub detail: String,
}

impl TableFormatError {
    /// The stable refusal code (`tabledit.format_conflict`).
    pub const CODE: &'static str = FORMAT_CONFLICT_CODE;

    /// The stable refusal code.
    pub fn code(&self) -> &'static str {
        Self::CODE
    }
}

impl fmt::Display for TableFormatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", Self::CODE, self.detail)
    }
}

impl std::error::Error for TableFormatError {}

fn format_error(reason: TableFormatReason, detail: String) -> TableFormatError {
    TableFormatError { reason, detail }
}

fn render_general_number(value: f64) -> Result<String, TableFormatError> {
    if !value.is_finite() {
        return Err(format_error(
            TableFormatReason::NonFiniteValue,
            format!("cannot render non-finite number {value}"),
        ));
    }
    Ok(format!("{value}"))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct ZeroSuppression {
    leading: bool,
    trailing: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct NumericSpec {
    precision: Option<u8>,
    zero_suppression: ZeroSuppression,
    decimal_separator: Option<char>,
    thousands_separator: Option<char>,
    prefix: String,
    suffix: String,
    conversion: Option<f64>,
}

impl NumericSpec {
    fn parse(data_type: TableCellDataType, format_string: &str) -> Result<Self, TableFormatError> {
        let mut spec = NumericSpec {
            precision: None,
            zero_suppression: ZeroSuppression::default(),
            decimal_separator: None,
            thousands_separator: None,
            prefix: String::new(),
            suffix: String::new(),
            conversion: None,
        };
        let mut seen_linear = false;
        let mut seen_precision = false;
        let mut seen_zero = false;
        let mut seen_decimal = false;
        let mut seen_thousands = false;
        let mut seen_affix = false;
        let mut seen_conversion = false;

        let bytes = format_string.as_bytes();
        let mut index = 0usize;
        while index < bytes.len() {
            if bytes[index] != b'%' {
                return Err(format_error(
                    TableFormatReason::UnexpectedLiteral,
                    format!(
                        "format string has literal text at byte {index}: `{}`; text must be in %ps[...]",
                        format_string
                    ),
                ));
            }
            index += 1;
            let code_start = index;
            while index < bytes.len()
                && bytes[index].is_ascii_alphabetic()
                && index - code_start < 3
            {
                index += 1;
            }
            let code = &format_string[code_start..index];
            match code {
                "lu" => {
                    if seen_linear {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    if digits != "2" {
                        return Err(format_error(
                            TableFormatReason::UnsupportedFormatCode,
                            format!(
                                "linear unit format %lu{digits} is not part of the rendered subset; only %lu2 (decimal) is"
                            ),
                        ));
                    }
                    seen_linear = true;
                }
                "pr" => {
                    if data_type != TableCellDataType::DecimalNumber {
                        return Err(not_allowed("%pr", data_type));
                    }
                    if seen_precision {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    let value = digits.parse::<u8>().map_err(|_| {
                        format_error(
                            TableFormatReason::InvalidPrecision,
                            format!("invalid precision `{digits}`"),
                        )
                    })?;
                    if value > 8 {
                        return Err(format_error(
                            TableFormatReason::InvalidPrecision,
                            format!("precision {value} is outside the documented 0..=8 range"),
                        ));
                    }
                    spec.precision = Some(value);
                    seen_precision = true;
                }
                "zs" => {
                    if data_type != TableCellDataType::DecimalNumber {
                        return Err(not_allowed("%zs", data_type));
                    }
                    if seen_zero {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    let value = digits.parse::<u16>().map_err(|_| {
                        format_error(
                            TableFormatReason::InvalidZeroSuppression,
                            format!("invalid zero-suppression value `{digits}`"),
                        )
                    })?;
                    spec.zero_suppression = match value {
                        4 => ZeroSuppression {
                            leading: true,
                            trailing: false,
                        },
                        8 => ZeroSuppression {
                            leading: false,
                            trailing: true,
                        },
                        12 => ZeroSuppression {
                            leading: true,
                            trailing: true,
                        },
                        1 | 2 | 3 => {
                            return Err(format_error(
                                TableFormatReason::UnsupportedFormatCode,
                                format!(
                                    "zero suppression %zs{value} applies to architectural feet/inches only and is not rendered here"
                                ),
                            ));
                        }
                        _ => {
                            return Err(format_error(
                                TableFormatReason::InvalidZeroSuppression,
                                format!(
                                    "zero suppression %zs{value} is not one of 4 (leading), 8 (trailing) or 12 (both)"
                                ),
                            ));
                        }
                    };
                    seen_zero = true;
                }
                "ds" => {
                    if data_type != TableCellDataType::DecimalNumber {
                        return Err(not_allowed("%ds", data_type));
                    }
                    if seen_decimal {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    spec.decimal_separator = Some(parse_separator("%ds", &digits)?);
                    seen_decimal = true;
                }
                "th" => {
                    if seen_thousands {
                        return Err(duplicate_code(code));
                    }
                    let digits = take_digits(format_string, &mut index)?;
                    spec.thousands_separator = Some(parse_separator("%th", &digits)?);
                    seen_thousands = true;
                }
                "ps" => {
                    if seen_affix {
                        return Err(duplicate_code(code));
                    }
                    if index >= bytes.len() || bytes[index] != b'[' {
                        return Err(malformed("%ps", "expected `[prefix,suffix]`"));
                    }
                    index += 1;
                    let content_start = index;
                    while index < bytes.len() && bytes[index] != b']' {
                        index += 1;
                    }
                    if index >= bytes.len() {
                        return Err(malformed("%ps", "missing closing `]`"));
                    }
                    let content = &format_string[content_start..index];
                    index += 1;
                    match content.split_once(',') {
                        Some((prefix, suffix)) => {
                            spec.prefix = prefix.to_string();
                            spec.suffix = suffix.to_string();
                        }
                        None => spec.prefix = content.to_string(),
                    }
                    seen_affix = true;
                }
                "ct" => {
                    if data_type != TableCellDataType::DecimalNumber {
                        return Err(not_allowed("%ct", data_type));
                    }
                    if seen_conversion {
                        return Err(duplicate_code(code));
                    }
                    if index < bytes.len() && bytes[index].is_ascii_digit() {
                        let digits = take_digits(format_string, &mut index)?;
                        if digits != "8" {
                            return Err(format_error(
                                TableFormatReason::UnsupportedFormatCode,
                                format!(
                                    "conversion %ct{digits} is not part of the rendered subset; only %ct8[factor] is"
                                ),
                            ));
                        }
                        if index >= bytes.len() || bytes[index] != b'[' {
                            return Err(malformed("%ct8", "expected `[factor]`"));
                        }
                        index += 1;
                        let factor_start = index;
                        while index < bytes.len() && bytes[index] != b']' {
                            index += 1;
                        }
                        if index >= bytes.len() {
                            return Err(malformed("%ct8", "missing closing `]`"));
                        }
                        let factor_text = &format_string[factor_start..index];
                        index += 1;
                        let factor = factor_text.parse::<f64>().map_err(|_| {
                            format_error(
                                TableFormatReason::InvalidConversionFactor,
                                format!("invalid conversion factor `{factor_text}`"),
                            )
                        })?;
                        if !factor.is_finite() || factor == 0.0 {
                            return Err(format_error(
                                TableFormatReason::InvalidConversionFactor,
                                format!(
                                    "conversion factor `{factor_text}` must be finite and non-zero"
                                ),
                            ));
                        }
                        spec.conversion = Some(factor);
                        seen_conversion = true;
                    } else {
                        return Err(malformed("%ct", "expected `8[factor]`"));
                    }
                }
                other => {
                    return Err(format_error(
                        TableFormatReason::UnknownFormatCode,
                        format!("unknown format code `%{other}` in `{format_string}`"),
                    ));
                }
            }
        }
        if !seen_linear {
            return Err(format_error(
                TableFormatReason::MissingLinearCode,
                format!("format string `{format_string}` has no %lu2 code"),
            ));
        }
        if data_type == TableCellDataType::DecimalNumber && spec.precision.is_none() {
            return Err(format_error(
                TableFormatReason::MissingPrecisionCode,
                format!("Decimal Number format `{format_string}` has no %pr precision code"),
            ));
        }
        Ok(spec)
    }

    fn render_decimal(&self, value: f64) -> Result<String, TableFormatError> {
        if !value.is_finite() {
            return Err(format_error(
                TableFormatReason::NonFiniteValue,
                format!("cannot render non-finite number {value}"),
            ));
        }
        let mut value = value;
        if let Some(factor) = self.conversion {
            value *= factor;
            if !value.is_finite() {
                return Err(format_error(
                    TableFormatReason::NonFiniteValue,
                    format!("conversion of {value} produced a non-finite value"),
                ));
            }
        }
        if value == 0.0 {
            value = 0.0;
        }
        let precision = usize::from(self.precision.unwrap_or(0));
        let fixed = format!("{value:.precision$}");
        let negative = fixed.starts_with('-');
        let body = if negative { &fixed[1..] } else { &fixed[..] };
        let (integer_part, fraction_part) = body.split_once('.').unwrap_or((body, ""));
        let mut fraction = fraction_part.to_string();
        if self.zero_suppression.trailing {
            while fraction.ends_with('0') {
                fraction.pop();
            }
        }
        let suppress_integer_zero =
            self.zero_suppression.leading && integer_part == "0" && !fraction.is_empty();
        let integer = if suppress_integer_zero {
            String::new()
        } else {
            group_digits(integer_part, self.thousands_separator)
        };
        let mut out = String::new();
        if negative {
            out.push('-');
        }
        out.push_str(&integer);
        if !fraction.is_empty() {
            out.push(self.decimal_separator.unwrap_or('.'));
            out.push_str(&fraction);
        }
        Ok(format!("{}{}{}", self.prefix, out, self.suffix))
    }

    fn render_integer(&self, value: i64) -> String {
        self.render_integer_text(value < 0, &value.unsigned_abs().to_string())
    }

    fn render_whole_number(&self, value: f64) -> Result<String, TableFormatError> {
        if !value.is_finite() {
            return Err(format_error(
                TableFormatReason::NonFiniteValue,
                format!("cannot render non-finite number {value}"),
            ));
        }
        if value.fract() != 0.0 {
            return Err(format_error(
                TableFormatReason::ValueNotRenderableForDataType,
                format!("Whole Number data type cannot render fractional value {value}"),
            ));
        }
        let integer = value as i64;
        if integer as f64 != value {
            return Err(format_error(
                TableFormatReason::ValueNotRenderableForDataType,
                format!("value {value} is outside the exact integer range of this model"),
            ));
        }
        Ok(self.render_integer(integer))
    }

    fn render_integer_text(&self, negative: bool, digits: &str) -> String {
        let grouped = group_digits(digits, self.thousands_separator);
        let mut out = String::new();
        if negative {
            out.push('-');
        }
        out.push_str(&grouped);
        format!("{}{}{}", self.prefix, out, self.suffix)
    }
}

fn take_digits(format_string: &str, index: &mut usize) -> Result<String, TableFormatError> {
    let bytes = format_string.as_bytes();
    let start = *index;
    while *index < bytes.len() && bytes[*index].is_ascii_digit() {
        *index += 1;
    }
    if *index == start {
        return Err(format_error(
            TableFormatReason::MalformedFormatCode,
            format!("expected a numeric argument at byte {start} of `{format_string}`"),
        ));
    }
    Ok(format_string[start..*index].to_string())
}

fn parse_separator(code: &str, digits: &str) -> Result<char, TableFormatError> {
    let value = digits.parse::<u32>().map_err(|_| {
        format_error(
            TableFormatReason::InvalidSeparator,
            format!("invalid ASCII code `{digits}` for {code}"),
        )
    })?;
    if !(32..=126).contains(&value) {
        return Err(format_error(
            TableFormatReason::InvalidSeparator,
            format!("{code}{digits} must be a printable ASCII code (32..=126)"),
        ));
    }
    Ok(char::from_u32(value).unwrap_or('?'))
}

fn group_digits(digits: &str, separator: Option<char>) -> String {
    let Some(separator) = separator else {
        return digits.to_string();
    };
    if digits.len() <= 3 {
        return digits.to_string();
    }
    let mut out = String::new();
    let head = digits.len() % 3;
    if head != 0 {
        out.push_str(&digits[..head]);
    }
    let mut index = head;
    while index < digits.len() {
        if !out.is_empty() {
            out.push(separator);
        }
        out.push_str(&digits[index..index + 3]);
        index += 3;
    }
    out
}

fn duplicate_code(code: &str) -> TableFormatError {
    format_error(
        TableFormatReason::DuplicateFormatCode,
        format!("format code `%{code}` appears more than once"),
    )
}

fn not_allowed(code: &str, data_type: TableCellDataType) -> TableFormatError {
    format_error(
        TableFormatReason::FormatCodeNotAllowedForDataType,
        format!(
            "format code `{code}` does not apply to data type `{}`",
            data_type.canonical_name()
        ),
    )
}

fn malformed(code: &str, what: &str) -> TableFormatError {
    format_error(
        TableFormatReason::MalformedFormatCode,
        format!("malformed `{code}`: {what}"),
    )
}
