#![allow(unused_imports, unused_macros)]
use super::*;

mod settings_report_the_configured_fonts_dir_read_on;
mod the_pickbox_and_aperture_settings_survive_a_rest;
mod view_scale_of;
pub(crate) use settings_report_the_configured_fonts_dir_read_on::{
    display_settings_default_to_black_backgrounds_and_a_five_percent_crosshair,
    install_paper_layout, invalid_display_values_are_refused_without_writing,
    out_of_range_pickbox_and_aperture_writes_are_refused_without_writing,
    settings_report_the_configured_fonts_dir_read_only,
    the_display_keys_are_persisted_and_reported, the_display_settings_apply_to_the_next_frame_live,
    the_display_settings_survive_a_restart,
    the_pickbox_and_aperture_default_to_the_historical_values,
    the_pickbox_and_aperture_keys_are_persisted_and_reported,
};
pub(crate) use the_pickbox_and_aperture_settings_survive_a_rest::{
    the_configured_aperture_drives_the_snap_tolerance_live,
    the_configured_pickbox_drives_the_pick_tolerance_live,
    the_pickbox_and_aperture_settings_survive_a_restart,
    the_pickbox_and_aperture_survive_a_document_replacement,
};
pub(crate) use view_scale_of::{
    core_with_settings, crosshair_width, each_writable_key_is_persisted_and_reported,
    overlay_settings_change_the_values_the_render_path_reads, persisted, pickbox_side,
    place_cursor, plot_format_pdf_changes_the_suggested_save_extension, settings_core,
    settings_default_to_the_effective_host_config,
    startup_preference_seeds_the_live_session_switches,
    startup_seeding_survives_a_document_replacement, view_scale_of, view_span_x,
    write_rejections_are_explicit_and_leave_the_preference_untouched,
    write_then_reload_returns_the_same_effective_settings, NameRecordingFiles, SettingsConfig,
};
