//! The typed option lines of the interactive modify commands:
//! `PEDIT` (full line), `JOIN`, `OFFSET`, `MIRROR`, `CHAMFER`, `FILLET`,
//! plus the structured `QSELECT` / `FILTER` grammars.
//!
//! Every form is an **argument of its canonical selector** (never a new name)
//! and every malformed/unknown argument is refused by a stable reason. A bare
//! selector keeps its previous payload behaviour: `PEDIT` → `pedit.needs_option`,
//! `JOIN` → source-object/no-close, `MIRROR`/`OFFSET` → the interactive capture,
//! and the legacy `PROPERTY VALUE` filter line still works.

#![allow(unused_imports, unused_macros)]
use super::super::super::commands::{
    invalid_chamfer_argument_reason, invalid_fillet_argument_reason,
    invalid_filter_logic_argument_reason, invalid_join_argument_reason,
    invalid_mirror_argument_reason, invalid_offset_argument_reason,
    invalid_pedit_edit_argument_reason, invalid_qselect_argument_reason, parse_chamfer_argument,
    parse_explode_argument, parse_fillet_argument, parse_filter_request, parse_join_argument,
    parse_mirror_argument, parse_offset_argument, parse_pedit_argument, parse_pedit_edit_argument,
    parse_qselect_request, ChamferArgument, FilletArgument, MirrorArgument, OffsetArgument,
};
use super::super::super::*;
use super::super::test_support::*;

mod chamfer_options_route_to_the_stored_modes_and_po;
mod fresh_session;
pub(crate) use chamfer_options_route_to_the_stored_modes_and_po::{
    chamfer_options_route_to_the_stored_modes_and_polyline_form,
    fillet_options_route_to_the_stored_modes_and_polyline_form,
    filter_logic_grammar_is_reachable_with_parenthesised_groups,
    qselect_structured_request_is_reachable_and_legacy_line_still_works,
};
pub(crate) use fresh_session::{
    corner_modes, explode_mode_argument_parses_and_stores_the_session_explmode_switch,
    fresh_session, join_options_parse_and_bare_join_keeps_source_object_mode,
    mirror_options_parse_and_store_the_session_defaults,
    offset_options_parse_and_store_the_session_defaults,
    pedit_full_option_line_routes_the_edit_payload,
};
