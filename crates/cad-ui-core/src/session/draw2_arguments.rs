//! Typed-argument dispatch for the 2026-11-07 draw/modify batch.
//!
//! Pure parsing lives in [`super::commands::draw2`]; this module maps one
//! admitted selector to its [`CommandId`] and dispatches the payload through the
//! same `HostCore::command` funnel every other typed form uses. An argument
//! outside a selector's grammar is refused before IPC with a stable reason.

#![allow(unused_imports, unused_macros)]
use cad_app::interaction::InteractionRequest;
use cad_app::{
    CommandId, CommandPayload, ExtendedCommandId, TablePayload, ToolParameter, ToolValue,
};

use super::commands::{
    array_argument_refusal, array_payload, invalid_arraypath_argument_reason,
    invalid_matchcell_argument_reason, invalid_tablestyle_argument_reason, parse_array_argument,
    parse_arraypath_argument, parse_clip_argument, parse_donut_argument, parse_draworder_argument,
    parse_helix_argument, parse_imageadjust_argument, parse_imageattach_argument,
    parse_imageclip_argument, parse_matchcell_argument, parse_mline_argument,
    parse_mlstyle_argument, parse_mpedit_argument, parse_solid_argument,
    parse_table_create_argument, parse_tabledit_argument, parse_tabledit_option_argument,
    parse_tablestyle_argument, parse_trex_argument, parse_xclip_argument, tabledit_format_refusal,
    ArrayArgument, ARRAYCLASSIC_SELECTOR, ARRAYPATH_SELECTOR, ARRAY_SELECTOR, CLIP_SELECTOR,
    DASH_ARRAY_SELECTOR, DASH_IMAGEADJUST_SELECTOR, DASH_TABLE_SELECTOR, DONUT_SELECTOR,
    HELIX_SELECTOR, IMAGEATTACH_SELECTOR, IMAGECLIP_SELECTOR, MATCHCELL_SELECTOR, MLINE_SELECTOR,
    MLSTYLE_SELECTOR, MPEDIT_SELECTOR, SOLID_SELECTOR, TABLEDIT_SELECTOR, TABLESTYLE_SELECTOR,
    TABLE_SELECTOR, TREX_SELECTOR, XCLIP_SELECTOR,
};
use super::diagnostics::cad_error_text;
use super::CadSession;

mod draw2_argument;
mod invalid_draw2_argument_reason;
pub use invalid_draw2_argument_reason::invalid_draw2_argument_reason;
pub(crate) use invalid_draw2_argument_reason::{
    array_command_id, invalid_clip_argument_reason, invalid_image_argument_reason,
    invalid_table_argument_reason, invalid_xclip_argument_reason,
};
