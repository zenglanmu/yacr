#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::SheetFormat;

/// Parse the optional single sheet-format token shared by `MAKEDRAWING` and
/// `NEWSHEET`. The bare selector never reaches this parser; an empty or
/// multi-token argument is refused with the stable `drawing.sheet_format` code.
pub(crate) fn parse_sheet_format_argument(
    selector: &str,
    argument: &str,
    text: &str,
) -> Result<SheetFormat, String> {
    SheetFormat::parse(argument.trim()).ok_or_else(|| {
        format!(
            "drawing.sheet_format: {selector} takes an optional sheet format A4, A3, A2, A1 or A0; \
             ANSI_A, ANSI_B, ANSI_C, ANSI_D or ANSI_E; got {text}"
        )
    })
}

/// Parse `SHEETFORMAT <format> [ALL]`: one required
/// `A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E` token (case-insensitive)
/// followed by an optional case-insensitive `ALL` keyword that applies the
/// migration to every drawing layout. An empty argument, an unknown format, or
/// any other extra token is refused with the same stable `drawing.sheet_format`
/// code the optional form uses. `NEWSHEET` and `MAKEDRAWING` share only
/// [`parse_sheet_format_argument`], so they never accept `ALL`.
pub(crate) fn parse_required_sheet_format_argument(
    selector: &str,
    argument: &str,
    text: &str,
) -> Result<(SheetFormat, bool), String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let refuse = || {
        format!(
            "drawing.sheet_format: {selector} takes a sheet format A4, A3, A2, A1 or A0 [ALL]; \
             ANSI_A, ANSI_B, ANSI_C, ANSI_D or ANSI_E [ALL]; got {text}"
        )
    };
    match tokens.as_slice() {
        [format] => SheetFormat::parse(format)
            .map(|format| (format, false))
            .ok_or_else(refuse),
        [format, keyword] if keyword.eq_ignore_ascii_case("ALL") => SheetFormat::parse(format)
            .map(|format| (format, true))
            .ok_or_else(refuse),
        _ => Err(refuse()),
    }
}

impl super::super::CadSession {
    /// `MAKEDRAWING [A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E]` /
    /// `NEWSHEET [A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E]`: dispatch
    /// the existing drawing-sheet command with the selected paper format payload.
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

    /// `SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> [ALL]`:
    /// dispatch the sheet-format migration command; `ALL` targets every drawing
    /// layout instead of the active sheet.
    pub(crate) fn required_sheet_format_argument(
        &self,
        selector: &'static str,
        id: CommandId,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_required_sheet_format_argument(selector, argument, text) {
            Ok((format, false)) => {
                self.dispatch_typed_argument(selector, id, CommandPayload::SheetFormat(format))
            }
            Ok((format, true)) => {
                self.dispatch_typed_argument(selector, id, CommandPayload::SheetFormatAll(format))
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
