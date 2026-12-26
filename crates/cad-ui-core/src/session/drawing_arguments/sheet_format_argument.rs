#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::SheetFormat;

/// Parse the optional single sheet-format token shared by `MAKEDRAWING` and
/// `NEWSHEET`, and the required single token of `SHEETFORMAT`. The bare
/// selector never reaches this parser; an empty or multi-token argument is
/// refused with the stable `drawing.sheet_format` code.
pub(crate) fn parse_sheet_format_argument(
    selector: &str,
    argument: &str,
    text: &str,
) -> Result<SheetFormat, String> {
    SheetFormat::parse(argument.trim()).ok_or_else(|| {
        format!(
            "drawing.sheet_format: {selector} takes an optional sheet format A4, A3, A2, A1 or A0; got {text}"
        )
    })
}

/// Parse the required single sheet-format token of `SHEETFORMAT <format>`:
/// exactly one `A4|A3|A2|A1|A0` token (case-insensitive); an empty, multi-token
/// or unknown argument is refused with the same stable `drawing.sheet_format`
/// code the optional form uses.
pub(crate) fn parse_required_sheet_format_argument(
    selector: &str,
    argument: &str,
    text: &str,
) -> Result<SheetFormat, String> {
    SheetFormat::parse(argument.trim()).ok_or_else(|| {
        format!(
            "drawing.sheet_format: {selector} takes a sheet format A4, A3, A2, A1 or A0; got {text}"
        )
    })
}

impl super::super::CadSession {
    /// `MAKEDRAWING [A4|A3|A2|A1|A0]` / `NEWSHEET [A4|A3|A2|A1|A0]`: dispatch the
    /// existing drawing-sheet command with the selected paper format payload.
    pub(crate) fn sheet_format_argument(
        &self,
        selector: &'static str,
        id: CommandId,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_sheet_format_argument(selector, argument, text) {
            Ok(format) => {
                self.dispatch_typed_argument(selector, id, CommandPayload::SheetFormat(format))
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// `SHEETFORMAT <A4|A3|A2|A1|A0>`: dispatch the sheet-format migration
    /// command with the required paper-format payload.
    pub(crate) fn required_sheet_format_argument(
        &self,
        selector: &'static str,
        id: CommandId,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_required_sheet_format_argument(selector, argument, text) {
            Ok(format) => {
                self.dispatch_typed_argument(selector, id, CommandPayload::SheetFormat(format))
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
