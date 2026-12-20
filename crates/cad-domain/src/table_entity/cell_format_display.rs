//! Cell text rendered through the stored format for the derived display.
//!
//! The stored `TableCellGeometry::text` stays the raw value: the property
//! panel, `FIND`, CSV, `TABLEDIT` edits and every writer read and write that
//! string untouched. Only the derived display wants the formatted string, so
//! the conversion is this one pure function and [`super::display::build`] calls
//! it per drawing cell.
//!
//! # What is rendered
//!
//! The data types [`TableCellFormat::render`] has a defined rule for are used:
//!
//! * `Decimal Number` — the raw text is parsed to a finite number and rendered
//!   with the stored precision/separators/affix/conversion codes;
//! * `Whole Number` — the raw text is parsed to an integer (or an integral
//!   number) and rendered with the stored thousands separator and affix;
//! * `General` / `Text` — the raw text is passed through unchanged (the
//!   default `General` / `Unitless` / empty triple is a fast path so an
//!   ordinary table's display stays byte-for-byte what it was before the format
//!   was applied).
//!
//! `Percentage`, `Currency`, `Date`, `Angle` and `Point` are recognised data
//! types but have no rendering rule in this build: their cells keep the raw
//! text and are reported ([`TableGeometry::cell_format_fallbacks`]), never
//! formatted with invented rules.
//!
//! # Fallback (never a panic)
//!
//! An empty cell renders empty. A format that cannot be parsed, a unit/data
//! type conflict, an unsupported data type, a non-numeric value under a numeric
//! type, a fractional value under `Whole Number`, a non-finite number, or a
//! format string a data type does not accept all keep the raw text verbatim.
//! The refusal (the same [`TableFormatError`] [`TableCellFormat::render`]
//! returns, with the stable [`FORMAT_CONFLICT_CODE`](super::FORMAT_CONFLICT_CODE))
//! is carried by [`TableCellDisplayText::fallback`] so callers can report it.
//!
//! The stored format triple and the stored raw text are never rewritten by
//! this module; the lock state of a cell is edit policy and never enters the
//! display.

use super::{
    edit, TableCellDataType, TableCellFormat, TableCellGeometry, TableCellValue, TableFormatError,
    TableGeometry,
};

/// The display text one cell contributes, plus the format failure (if any) that
/// made the display fall back to the raw text.
///
/// `text` is the string the derived display draws. A cell whose stored format
/// was applied carries `fallback: None`; a cell drawn with its raw text because
/// the format could not render the value carries the refusal in `fallback`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableCellDisplayText {
    /// The string the derived display draws for this cell.
    pub text: String,
    /// The refusal that made the display keep the raw text; `None` when the
    /// stored format rendered the value (or the cell is empty).
    pub fallback: Option<TableFormatError>,
}

impl TableCellDisplayText {
    /// Whether the display kept the raw text because the format refused it.
    pub fn is_fallback(&self) -> bool {
        self.fallback.is_some()
    }
}

/// One drawing cell whose stored format could not render its content and whose
/// display therefore keeps the raw text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableCellFormatFallback {
    /// Zero-based row index.
    pub row: usize,
    /// Zero-based column index.
    pub column: usize,
    /// The stored raw cell text the display kept.
    pub raw_text: String,
    /// The stored format triple, verbatim.
    pub format: TableCellFormat,
    /// Why the format did not render the value.
    pub error: TableFormatError,
}

impl TableCellGeometry {
    /// The text this cell's derived display draws.
    ///
    /// The stored `text` is not modified: the display value is a derivation of
    /// `text` + `format`. See [`render_cell_display_text`].
    pub fn display_text(&self) -> TableCellDisplayText {
        render_cell_display_text(&self.text, &self.format)
    }
}

/// Render a cell's stored raw text through its stored format for display.
///
/// This is the single pure conversion the derived display uses. It never
/// panics and never rewrites `raw` or `format`; on a refusal it returns `raw`
/// unchanged with the refusal in `fallback`.
pub fn render_cell_display_text(raw: &str, format: &TableCellFormat) -> TableCellDisplayText {
    // The default triple is the pre-format state of every cell: `General`
    // passes text through, so skipping the parser keeps the old display path
    // allocation-for-allocation identical.
    if is_plain_general(format) {
        return TableCellDisplayText {
            text: raw.to_string(),
            fallback: None,
        };
    }
    let value = parsed_value(raw, format);
    match format.render(value) {
        Ok(text) => TableCellDisplayText {
            text,
            fallback: None,
        },
        Err(error) => TableCellDisplayText {
            text: raw.to_string(),
            fallback: Some(error),
        },
    }
}

impl TableGeometry {
    /// Every cell that contributes display and whose stored format fell back to
    /// the raw text, in row-major order.
    ///
    /// Covered cells of a merged range contribute no display and are not
    /// reported (matching [`super::display::build`]). An empty cell under an
    /// unsupported data type is not a fallback: there is no drawn text to
    /// format, and [`TableCellFormat::render`] renders an empty value as empty.
    pub fn cell_format_fallbacks(&self) -> Vec<TableCellFormatFallback> {
        let covered = edit::merge_coverage(&self.rows, self.columns.len());
        let mut fallbacks = Vec::new();
        for (row, row_geometry) in self.rows.iter().enumerate() {
            for (column, cell) in row_geometry.cells.iter().enumerate() {
                if covered.contains(&(row, column)) {
                    continue;
                }
                // The default triple always renders as the raw text; skipping
                // it keeps an ordinary table's build free of a second scan
                // over the cell strings.
                if is_plain_general(&cell.format) {
                    continue;
                }
                let rendered = cell.display_text();
                if let Some(error) = rendered.fallback {
                    fallbacks.push(TableCellFormatFallback {
                        row,
                        column,
                        raw_text: cell.text.clone(),
                        format: cell.format.clone(),
                        error,
                    });
                }
            }
        }
        fallbacks
    }
}

/// Whether `format` is the canonical pre-format triple (`General` / `Unitless`
/// / empty format string), which renders every value as its raw text.
fn is_plain_general(format: &TableCellFormat) -> bool {
    format.data_type == "General"
        && format.unit_type == "Unitless"
        && format.format_string.is_empty()
}

/// Choose the typed value [`TableCellFormat::render`] receives for `raw`.
///
/// Numeric data types parse the raw text (trimmed) to a number/integer so the
/// format engine can render it; everything else — including an unsupported
/// data type, whose non-empty value the engine refuses by name — is passed as
/// text so the raw string is never reinterpreted.
fn parsed_value<'a>(raw: &'a str, format: &TableCellFormat) -> TableCellValue<'a> {
    if raw.is_empty() {
        return TableCellValue::Empty;
    }
    match format.data_type_kind() {
        Ok(TableCellDataType::DecimalNumber) => {
            let trimmed = raw.trim();
            match trimmed.parse::<f64>() {
                Ok(number) => TableCellValue::Number(number),
                Err(_) => TableCellValue::Text(raw),
            }
        }
        Ok(TableCellDataType::WholeNumber) => {
            let trimmed = raw.trim();
            if let Ok(integer) = trimmed.parse::<i64>() {
                return TableCellValue::Integer(integer);
            }
            match trimmed.parse::<f64>() {
                Ok(number) => TableCellValue::Number(number),
                Err(_) => TableCellValue::Text(raw),
            }
        }
        _ => TableCellValue::Text(raw),
    }
}
