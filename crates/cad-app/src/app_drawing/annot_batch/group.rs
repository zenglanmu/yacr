//! Persisted group commands: `GROUP` / `-GROUP`, `UNGROUP`, `GROUPEDIT`.
//!
//! The authoritative table is [`cad_db::DrawingDatabase::groups`]
//! (`tables/groups.json`). Every mutation:
//!
//! * validates the whole request against the document before touching anything;
//! * clones the drawing, applies one [`cad_db::GroupPatch`] batch through
//!   [`cad_db::DrawingDatabase::apply_group_changes`] (one revision, one
//!   [`cad_db::ChangeSet`], `ChangeScope::tables = {Groups}`), and only then
//!   publishes the candidate together with one undo record;
//! * records no history and bumps no revision for a read-only report or a
//!   named refusal.
//!
//! No command reads a session group store: `SessionState::textmask_groups` is
//! TEXTMASK's private text/mask association and is deliberately not consulted
//! here.

#![allow(unused_imports, unused_macros)]
use cad_db::{GroupPatch, GroupRow};

use super::*;

mod group_cap;
mod group_edit_command;
pub(crate) use group_cap::{group_report, valid_group_name, GROUP_CAP};
