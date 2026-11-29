#![allow(unused_imports, unused_macros)]
use super::*;

/// The `TableFieldEdit` a typed colour assignment names.
///
/// `BYLAYER`/`NONE` clear the stored override; an ACI index resolves through the
/// crate's one palette table, and an index without a palette entry (only the
/// symbolic `0`/`256`, which the parser excludes) is refused by name.
pub(crate) fn color_edit(choice: Option<TableColorValue>) -> CadResult<TableFieldEdit<[u8; 3]>> {
    match choice {
        None => Ok(TableFieldEdit::Keep),
        Some(TableColorValue::None) => Ok(TableFieldEdit::Clear),
        Some(TableColorValue::Aci(index)) => {
            aci_srgb(index).map(TableFieldEdit::Set).ok_or_else(|| {
                table_refusal(
                    "tabledit.format_color",
                    format!("ACI index {index} is not a colour (0/256 are the symbolic variants)"),
                )
            })
        }
    }
}
/// The `TableFieldEdit` a typed lineweight assignment names.
///
/// The typed value is millimetres; the stored value is the DXF 1/100 mm integer,
/// so only a **canonical** AutoCAD weight can be expressed exactly and anything
/// else is refused by name instead of being snapped to a neighbour.
pub(crate) fn lineweight_edit(
    choice: Option<TableLineweightValue>,
) -> CadResult<TableFieldEdit<u16>> {
    match choice {
        None => Ok(TableFieldEdit::Keep),
        Some(TableLineweightValue::ByLayer) => Ok(TableFieldEdit::Clear),
        Some(TableLineweightValue::Millimetres(millimetres)) => {
            canonical_lineweight_hundredths(millimetres)
                .map(TableFieldEdit::Set)
                .ok_or_else(|| {
                    table_refusal(
                        "tabledit.format_lineweight",
                        format!(
                            "{millimetres} mm is not a canonical AutoCAD lineweight; the DXF \
                             border groups carry 1/100 mm integers, so only the canonical list \
                             (0.00, 0.05, 0.09, 0.13, 0.15, 0.18, 0.20, 0.25, 0.30, 0.35, 0.40, \
                             0.50, 0.53, 0.60, 0.70, 0.80, 0.90, 1.00, 1.06, 1.20, 1.40, 1.58, \
                             2.00, 2.11) can be stored exactly"
                        ),
                    )
                })
        }
    }
}
/// A colour assignment resolved for a `TABLESTYLE` row value set (`None` clears
/// the row's value, matching the cell writer).
pub(crate) fn resolve_color_choice(choice: TableColorValue) -> CadResult<Option<[u8; 3]>> {
    match color_edit(Some(choice))? {
        TableFieldEdit::Clear => Ok(None),
        TableFieldEdit::Set(rgb) => Ok(Some(rgb)),
        TableFieldEdit::Keep => Ok(None),
    }
}
/// A border-lineweight assignment resolved for a `TABLESTYLE` row value set.
pub(crate) fn resolve_lineweight_choice(choice: TableLineweightValue) -> CadResult<Option<u16>> {
    match lineweight_edit(Some(choice))? {
        TableFieldEdit::Clear => Ok(None),
        TableFieldEdit::Set(hundredths) => Ok(Some(hundredths)),
        TableFieldEdit::Keep => Ok(None),
    }
}
/// The margin edit a typed `TABLEDIT FORMAT … MARGIN …` names.
///
/// `INHERIT` clears all four edges (back to the placement the cell had before
/// margins existed); four numbers set them. A negative or non-finite value is
/// refused here, before the write, with the field's own code.
pub(crate) fn margin_edit(choice: Option<TableMarginValue>) -> CadResult<TableCellMarginsEdit> {
    match choice {
        None => Ok(TableCellMarginsEdit::default()),
        Some(TableMarginValue::Inherit) => Ok(TableCellMarginsEdit::CLEAR),
        Some(TableMarginValue::Values(margins)) => {
            if !margins.is_valid() {
                return Err(table_refusal(
                    "tabledit.format_margin",
                    format!(
                        "the cell margins must be finite and non-negative, got {}",
                        margins.label()
                    ),
                ));
            }
            Ok(TableCellMarginsEdit {
                left: TableFieldEdit::Set(margins.left.unwrap_or(0.0)),
                top: TableFieldEdit::Set(margins.top.unwrap_or(0.0)),
                right: TableFieldEdit::Set(margins.right.unwrap_or(0.0)),
                bottom: TableFieldEdit::Set(margins.bottom.unwrap_or(0.0)),
            })
        }
    }
}
