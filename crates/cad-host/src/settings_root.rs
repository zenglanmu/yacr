//! The host-owned appearance/navigation/notice/display preferences and the UI theme.
//!
//! `theme`, `navbarVisible`, `navvcubeDisplay`, `viewCubeIn2d`,
//! `viewCubeIn3d`, `formatNoticeEnabled`, `toolPalettesView` and
//! `vplayerOverridesMode` are **root-level**
//! `preference.json` leaves outside the `ViewerConfig` schema (exactly like
//! `wgpu_backend`). This
//! module owns their in-memory shape, their extraction/merge helpers and the
//! writes that keep them durable; [`crate::settings`] owns the closed key table
//! and the projection into [`crate::settings::HostSettings`].

use super::*;

use crate::settings::{
    preference_persist_refusal, support_file_search_paths_from_value, CadSettingValue,
    ToolPalettesViewSettings, SETTINGS_INVALID_VALUE,
};

mod merge;
include!("theme_values.rs");
include!("merge_wgpu.rs");
