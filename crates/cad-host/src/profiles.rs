//! User profiles preference (root `profiles` leaf).
//!
//! A profile is a **restricted snapshot of user preferences**: only keys from
//! [`PROFILE_SETTING_KEYS`] are captured, applied and persisted. Drawing-scoped,
//! machine/GPU and path settings are deliberately excluded
//! ([`PROFILE_EXCLUDED_SETTING_KEYS`]), and the `profiles` leaf itself is never
//! part of a snapshot, so switching profiles can never rewrite a drawing header
//! or restart a renderer.
//!
//! # Trust rule
//!
//! The persisted leaf is parsed strictly: unknown fields, unknown setting keys,
//! wrong value shapes, invalid/duplicate names and a current name that does not
//! name an entry reject the **whole** leaf. Startup falls back to the default
//! single profile (`<<Unnamed Profile>>` with the factory-default snapshot),
//! records a diagnostic and never partially salvages the leaf.
//!
//! # Actions
//!
//! Writes arrive through the closed settings table as
//! [`CadSettingKey::Profiles`] with one JSON-text action:
//! `setCurrent`, `add`, `rename`, `delete` or `reset`. Export/Import are not
//! implemented and are refused as `profiles.invalid_action`; the UI keeps those
//! buttons disabled. Every action is all-or-nothing for the preference leaf
//! (the in-memory leaf is restored when the write fails). Applying a profile to
//! live settings goes through the same [`HostCore::apply_setting`] path as an
//! individual Options write: when a key fails midway, the already-applied keys
//! stay real (honest partial application) and `current` is **not** switched;
//! the error names the failed key.

use super::*;

use std::collections::{BTreeMap, HashSet};

use crate::settings::{preference_persist_refusal, CadSettingKey, CadSettingValue};
include!("profile_name.rs");
include!("parse_profiles.rs");
