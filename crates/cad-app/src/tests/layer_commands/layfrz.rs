#![allow(unused_imports, unused_macros)]
use super::*;

// ---------------------------------------------------------------------------
// LAYFRZ
// ---------------------------------------------------------------------------

mod layfrz_freezes_every_distinct_selected_layer_and;
mod layfrz_viewports_form_treats_an_empty_list_as_ev;
pub(crate) use layfrz_freezes_every_distinct_selected_layer_and::{
    layfrz_accepts_a_paper_space_selection,
    layfrz_accepts_block_member_selections_and_follows_the_effective_layer,
    layfrz_freezes_every_distinct_selected_layer_and_preserves_other_attributes,
    layfrz_refuses_empty_and_non_addressable_selections,
    layfrz_refuses_the_whole_command_when_the_current_layer_is_selected,
    layfrz_reports_unchanged_when_every_layer_is_already_frozen,
    layfrz_viewports_form_freezes_only_the_named_viewports_and_undo_restores, viewports_scope,
};
pub(crate) use layfrz_viewports_form_treats_an_empty_list_as_ev::{
    layfrz_viewports_form_allows_the_current_layer_in_other_viewports,
    layfrz_viewports_form_ignores_a_marker_it_cannot_affect,
    layfrz_viewports_form_refuses_a_layout_without_viewports,
    layfrz_viewports_form_refuses_the_current_layer_in_the_current_viewport,
    layfrz_viewports_form_refuses_without_writing,
    layfrz_viewports_form_treats_an_empty_list_as_every_viewport,
};
