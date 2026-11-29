//! TEXT text channel: selector routing, `awaiting_text`, terminal submission and
//! the named refusal surface (ADR 0019 decisions A.1/A.2, P7a).

#![allow(unused_imports, unused_macros)]
use super::super::*;
use super::test_support::*;

mod fresh_session;
mod the_panel_channel_refuses_an_empty_or_multi_sele;
mod the_text_creation_parameters_reach_the_stored_en;
pub(crate) use fresh_session::{
    awaiting_text_is_projected_and_confirm_is_refused_by_name, click, fresh_session,
    mtext_entities, mtext_refuses_a_zero_width_rectangle_without_writing,
    mtext_two_corners_then_text_commit_one_acdbmtext,
    set_tool_text_is_terminal_and_completes_without_a_second_confirm, text_entities,
    textedit_selector_starts_the_edit_tool_with_no_prefill, the_created_text,
    the_mtext_selector_starts_the_two_corner_tool_with_the_documented_height,
    the_panel_channel_reports_the_round_trippable_text_and_edits_the_selection,
    the_text_height_parameter_is_present_only_for_the_text_tools,
    the_text_refusals_are_named_and_write_nothing,
    the_text_selector_starts_the_text_kind_with_the_documented_height,
};
pub(crate) use the_panel_channel_refuses_an_empty_or_multi_sele::{
    selected_text_edit_reports_only_a_single_editable_text_selection, text_layout,
    the_panel_channel_refuses_an_empty_or_multi_selection_by_name,
    the_selection_wire_name_is_text_multiline_not_camel_case,
    the_status_selection_block_projects_text_only_for_a_single_text,
    the_text_rotation_and_mtext_attachment_parameters_are_projected_for_their_own_tools,
    wire_field_names,
};
pub(crate) use the_text_creation_parameters_reach_the_stored_en::the_text_creation_parameters_reach_the_stored_entities_through_the_ui_session;
