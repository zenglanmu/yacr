//! The typed argument forms of the 2026-11-07 layout / viewport batch.
//!
//! These tests pin the selector admission, the narrow grammar and the
//! normalized `-VPORTS` alias. The semantic write behaviour is pinned in
//! `cad-app`'s `layout_commands` tests; here the session must route the parsed
//! payload to the right `CommandId` and surface the real outcome (a successful
//! write, or the payload/space-level refusal such as `vpclip.no_viewport`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;

mod active_space;
mod page_setup_library;
mod pagesetup_pagesetupin_and_mview_dispatch_their_r;
pub(crate) use active_space::{
    active_space, layout_copy_is_a_typed_duplicate_and_template_is_a_named_refusal,
    layout_grammar_rejects_missing_options_and_illegal_names,
    layout_list_and_set_are_typed_forms_of_one_selector,
    layoutmerge_and_layoutwizard_apply_and_keep_their_name_grammar,
    layvpi_is_parsed_and_refused_without_ever_freezing_globally,
    pagesetup_area_option_maps_all_tokens_and_refuses_bad_shapes,
    pagesetup_grammar_parses_paper_and_optional_scale_and_rotation,
    psetupin_and_mview_grammars_are_exact, switch_to_sheet,
    vpclip_rect_is_the_only_grammar_and_degenerate_rects_are_named,
    vpmax_and_vpmin_are_payload_free_session_commands,
    vports_standard_configurations_are_typed_and_unmodelled_forms_refuse_by_name,
    vports_typed_form_and_the_dash_vports_alias_share_one_path,
    vpscale_refuses_zero_non_finite_and_unknown_before_the_write,
};
pub(crate) use page_setup_library::{
    a_layout_named_like_a_verb_is_still_addressable_when_quoted,
    malformed_library_forms_refuse_with_their_own_grammar_line,
    pagesetup_library_forms_parse_into_their_own_payloads,
    unquoted_two_token_names_are_read_positionally,
};
pub(crate) use pagesetup_pagesetupin_and_mview_dispatch_their_r::{
    bare_pagesetup_stays_a_report_while_bare_psetupin_and_mview_need_a_payload,
    dash_psetupin_copies_the_same_stored_record_in_one_step,
    pagesetup_area_dispatch_writes_the_kind_and_invalid_area_writes_nothing,
    pagesetup_pagesetupin_and_mview_dispatch_their_real_writes,
};
