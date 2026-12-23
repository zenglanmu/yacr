#![allow(unused_imports, unused_macros)]
use super::super::*;
use super::test_support::*;

mod plain_session;
mod profiles;
mod ref_path_type;
mod session_settings_omit_the_font_directory_fields;
mod support_file_search_paths;
mod tool_palettes_view;
pub(crate) use plain_session::{
    plain_session, session_apply_setting_reports_new_values_and_changes_the_live_state,
    session_display_settings_reach_the_live_render_inputs,
    session_drafting_settings_round_trip_and_are_idempotent,
    session_left_drag_pans_round_trips_and_reads_the_startup_preference,
    session_orbit_sensitivity_round_trips_and_reads_the_startup_preference,
    session_refuses_invalid_drafting_values_with_stable_codes,
    session_rejects_bad_values_with_stable_codes, session_settings_report_the_effective_defaults,
    session_startup_preference_seeds_status_and_interaction,
    session_startup_preference_seeds_the_drafting_values,
};
pub(crate) use ref_path_type::{
    session_ref_path_type_refuses_bad_values_and_reads_startup_preference,
    session_ref_path_type_reports_the_default_and_round_trips,
};
pub(crate) use session_settings_omit_the_font_directory_fields::{
    session_backend_setting_reports_and_accepts_only_the_wire_tokens,
    session_msaa_mode_round_trips_only_its_tokens, session_orbit_pole_mode_reaches_the_camera,
    session_orbit_pole_mode_round_trips_and_reads_the_startup_preference,
    session_settings_omit_the_font_directory_fields_when_unknown,
    session_unknown_keys_are_outside_the_closed_table,
};
pub(crate) use support_file_search_paths::{
    session_support_file_search_paths_defaults_and_round_trips,
    session_support_file_search_paths_refuses_bad_values_and_reads_preference,
};
pub(crate) use tool_palettes_view::{
    session_tool_palettes_view_refuses_bad_payloads_and_reads_startup_preference,
    session_tool_palettes_view_reports_the_default_and_round_trips,
};
