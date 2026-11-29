//! The `interaction.orbitSensitivityPercent` 3D orbit preference.
//!
//! Like the 2D `interaction.leftDragPans` scheme this is a plain preference: the
//! orbit gesture reads the effective config on every pointer event, so the
//! durable write *is* the live application and there is no session state to seed.
//! The contracts below cover the closed key table, the persisted leaf, the range
//! refusals, the startup/replace path, the write-failure rollback — and, because
//! the rate itself is the user-visible behaviour, the **measured** camera
//! rotation a real primary drag produces at 50/100/200 %.

#![allow(unused_imports, unused_macros)]
use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;

mod base_radians_per_pixel;
mod the_orbit_pole_mode_key_is_in_the_closed_table;
pub(crate) use base_radians_per_pixel::{
    a_failed_orbit_sensitivity_write_rolls_back,
    a_hundred_pixel_drag_at_100_percent_yaws_the_base_rate,
    a_startup_orbit_sensitivity_survives_without_seeding,
    an_invalid_persisted_value_falls_back_to_the_base_rate,
    an_orbit_sensitivity_write_persists_and_reloads, azimuth, measured_yaw,
    orbit_sensitivity_accepts_25_to_200_and_refuses_everything_else, pointer_request, primary,
    set_three_d, the_orbit_sensitivity_key_is_in_the_closed_table,
    the_percentage_scales_the_measured_rotation_linearly, tilt_view, RejectingPreferenceStore,
    BASE_RADIANS_PER_PIXEL,
};
pub(crate) use the_orbit_pole_mode_key_is_in_the_closed_table::{
    a_missing_orbit_pole_mode_defaults_to_clamp, an_orbit_pole_mode_write_persists_and_reloads,
    orbit_pole_mode_accepts_only_its_three_tokens, the_orbit_pole_mode_key_is_in_the_closed_table,
};
