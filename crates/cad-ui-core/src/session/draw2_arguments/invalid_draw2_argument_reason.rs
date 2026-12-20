#![allow(unused_imports, unused_macros)]
use super::*;

/// The stable refusal for an argument outside a selector's grammar.
pub fn invalid_draw2_argument_reason(selector: &str, text: &str) -> String {
    format!(
        "unsupported or malformed {selector} argument in `{}`: the typed form is {selector} \
         <argument> (see the command contract); nothing was changed",
        text.trim()
    )
}
/// The `CommandId` one typed `ARRAY` family line dispatches.
///
/// `ARRAY`, `-ARRAY` and `ARRAYCLASSIC` are three spellings of the same router
/// (`array_router`), so the selector the user typed is the selector that runs and
/// the payload is the ordinary `ArrayRect`/`ArrayPolar` one.
pub(crate) fn array_command_id(selector: &str) -> CommandId {
    if selector == ARRAY_SELECTOR {
        CommandId::Extended(ExtendedCommandId::Array)
    } else if selector == DASH_ARRAY_SELECTOR {
        CommandId::Extended(ExtendedCommandId::DashArray)
    } else {
        debug_assert_eq!(selector, ARRAYCLASSIC_SELECTOR);
        CommandId::Extended(ExtendedCommandId::ArrayClassic)
    }
}
/// The stable refusal for an `IMAGEATTACH` / `IMAGECLIP` / `IMAGEADJUST`
/// argument outside the documented grammar.
pub(crate) fn invalid_image_argument_reason(selector: &str, text: &str) -> String {
    // String `const`s are not pattern literals in Rust, so this is an if/else
    // chain rather than a `match` (a `match` arm would bind, not compare).
    let (code, forms) = if selector == IMAGEATTACH_SELECTOR {
        (
            "imageattach.argument",
            "`IMAGEATTACH <file> <x> <y> <width_px> <height_px> <units_per_pixel> \
             [<rotation_deg>]`",
        )
    } else if selector == IMAGECLIP_SELECTOR {
        (
            "imageclip.argument",
            "`IMAGECLIP <minx> <miny> <maxx> <maxy>`, `IMAGECLIP POLY <x1> <y1> <x2> <y2> <x3> \
             <y3> …` or `IMAGECLIP OFF`",
        )
    } else {
        (
            "imageadjust.argument",
            "`IMAGEADJUST <brightness> <contrast> <fade> [MONO|COLOR]` and `IMAGEADJUST RESET`",
        )
    };
    format!(
        "{code}: unsupported or malformed {selector} argument in `{}`: the typed form is \
         {forms}; nothing was changed",
        text.trim()
    )
}
/// The stable refusal for an `XCLIP` argument outside the documented grammar.
pub(crate) fn invalid_xclip_argument_reason(text: &str) -> String {
    format!(
        "xclip.argument: unsupported or malformed XCLIP argument in `{}`: the typed forms are \
         `XCLIP RECT <minx> <miny> <maxx> <maxy>`, `XCLIP POLY <x1> <y1> <x2> <y2> <x3> <y3> …`, \
         `XCLIP ON|OFF|DELETE|INVERT` and `XCLIP ?`; nothing was changed",
        text.trim()
    )
}
/// The stable refusal for a `CLIP` argument outside the documented grammar.
pub(crate) fn invalid_clip_argument_reason(text: &str) -> String {
    format!(
        "clip.argument: unsupported or malformed CLIP argument in `{}`: the typed forms are \
         `CLIP RECT <minx> <miny> <maxx> <maxy>`, `CLIP POLY <x1> <y1> <x2> <y2> <x3> <y3> …` \
         and `CLIP ON|OFF|DELETE`; nothing was changed",
        text.trim()
    )
}
/// The stable refusal for a `TABLE` / `-TABLE` / `TABLEDIT` argument outside the
/// documented grammar.
pub(crate) fn invalid_table_argument_reason(selector: &str, text: &str) -> String {
    let code = match selector {
        TABLE_SELECTOR | DASH_TABLE_SELECTOR => "table.argument",
        _ => "tabledit.argument",
    };
    format!(
        "{code}: unsupported or malformed {selector} argument in `{}`: the typed forms are \
         `TABLE <rows> <cols> <col_width> <row_height> <x> <y>` (`-TABLE` accepts the same \
         grammar), `TABLEDIT <row> <col> [text...]` with a 1-based cell address, \
         `TABLEDIT MERGE <row> <col> <height> <width>`, `TABLEDIT UNMERGE <row> <col>` and \
         `TABLEDIT FORMAT <row> <col> [ALIGN <TL|TC|TR|ML|MC|MR|BL|BC|BR>] [ROTATION <degrees>] \
         [DATATYPE <type> [UNIT <unit>] [FMT <text>]]`, \
         `TABLEDIT LOCK|UNLOCK <row> <col> [CONTENT|FORMAT|ALL]`, \
         the current-cell row/column edits `TABLEDIT INSERTROW ABOVE|BELOW`, \
         `TABLEDIT DELETEROW`, `TABLEDIT INSERTCOL LEFT|RIGHT` and `TABLEDIT DELETECOL`; \
         nothing was changed",
        text.trim()
    )
}
