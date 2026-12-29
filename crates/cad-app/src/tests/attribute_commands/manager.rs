//! `BATTMAN EDIT` / `BATTMAN REMOVE` contracts (ADR-0055 P1).
//!
//! The Block Attribute Manager's Edit/Remove actions are definition-level
//! patches over the block's `ATTDEF` member. These tests pin:
//!
//! * one successful edit/removal = one revision / one `ChangeSet` / one undo
//!   step, with the block table dirtied beside the entity rows (ADR-0055 D3);
//! * a tag rename migrates every referencing `INSERT`'s stored `tag`, keeping
//!   the value and its placement/flags/layer, and reports unmatched stale values
//!   without dropping them;
//! * prompt/default/mode changes live on the definition only (existing
//!   references receive them through `ATTSYNC`);
//! * a `constant` attribute refuses a tag or mode change, the last attribute
//!   definition refuses removal, and an unknown block/tag refuses without any
//!   write.

#![allow(unused_imports, unused_macros)]
use super::*;
include!("battman_edit.rs");
include!("battman_edit_reports.rs");
