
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
