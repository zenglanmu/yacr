//! The typed argument grammars of the interactive modify commands:
//! `PEDIT`, `JOIN`, `OFFSET`, `MIRROR`, `CHAMFER`, `FILLET`.
//!
//! These are **argument forms of canonical selectors**, never new commands and
//! never a second IPC. The current selection (and, for the two-point captures,
//! the captured picks) stays the input; these parsers only decide what the typed
//! option says. Every refusal is stable and names the accepted grammar, so an
//! unknown word is never silently ignored or defaulted.

#![allow(unused_imports, unused_macros)]
use cad_app::{
    ChamferMethod, JoinMode, JoinOptions, PeditEditCommand, PeditEditOption, PeditVertexAction,
    PeditVertexCommand, SelectionProperty,
};

mod join_selector;
mod parse_qselect_request;
pub use join_selector::{
    invalid_chamfer_argument_reason, invalid_fillet_argument_reason, invalid_join_argument_reason,
    invalid_mirror_argument_reason, invalid_offset_argument_reason,
    invalid_pedit_edit_argument_reason, parse_chamfer_argument, parse_explode_argument,
    parse_fillet_argument, parse_join_argument, parse_mirror_argument, parse_offset_argument,
    parse_pedit_edit_argument, ChamferArgument, FilletArgument, MirrorArgument, OffsetArgument,
    CHAMFER_SELECTOR, EXPLODE_SELECTOR, FILLET_SELECTOR, JOIN_SELECTOR, MIRROR_SELECTOR,
    OFFSET_SELECTOR,
};
pub(crate) use join_selector::{parse_pedit_option, parse_pedit_vertex, parse_yes_no};
pub use parse_qselect_request::{
    invalid_filter_logic_argument_reason, invalid_qselect_argument_reason,
    looks_like_filter_expression, looks_like_structured_query, parse_filter_request,
    parse_qselect_request,
};
pub(crate) use parse_qselect_request::{
    parse_filter_expression, parse_selection_operator, split_tokens,
};
