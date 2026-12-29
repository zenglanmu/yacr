//! The user profiles preference (root `profiles` leaf): default single
//! profile, strict parsing/rejection, whitelist/exclusion partition, action
//! semantics (`setCurrent`/`add`/`rename`/`delete`/`reset`), persistence,
//! rollback and honest partial application.
//!
//! Every test here is a synthetic contract on `HostCore`; none of them claims a
//! UI or platform run.

use super::settings::{core_with_settings, persisted, settings_core, SettingsConfig};
use super::*;
use crate::profiles::{DEFAULT_PROFILE_NAME, PROFILE_EXCLUDED_SETTING_KEYS, PROFILE_SETTING_KEYS};
include!("profiles_chunks/profiles_unnamed.rs");
include!("profiles_chunks/add_rename.rs");
