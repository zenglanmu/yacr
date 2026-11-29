//! The 2026-11-07 utility/named-object batch: `PURGE`, `RENAME`, `SETVAR`,
//! `TIME`, `DBLIST`, `TREESTAT`, `MREDO` and `MULTIPLE`.
//!
//! # Honest boundaries
//!
//! * **PURGE** removes unused rows from four tables. Layers ride the existing
//!   `DELETELAYER` command path (which is also why a layer in use is refused: the
//!   database never re-points an entity's layer) and, as before, stay outside the
//!   undo lane. Block definitions, text styles and linetypes go through the
//!   database's single-purpose delete APIs
//!   ([`cad_db::DrawingDatabase::delete_block`] / `delete_style` /
//!   `delete_linetype`) and are staged as **one batch / one transaction / one undo
//!   step** per invocation, so undo restores every purged row and every purged
//!   block member. Each in-use object is a named per-object refusal
//!   (`block.in_use`, `style.in_use`, `style.standard_undeletable`,
//!   `linetype.in_use`, `linetype.continuous_undeletable`) reported as
//!   `purge.<kind>_refused`; a refusal removes nothing.
//! * **RENAME** addresses every kind that has a post-import write API: `LAYER`
//!   rides the existing `RENAMELAYER` command, the three style tables use the
//!   shared style-table batch, `BLOCK` renames the block definition, and
//!   `LINETYPE` renames the linetype row plus every stored name reference to it
//!   (see [`Self::rename_linetype_command`]). No `RENAME` kind is silently
//!   ignored; an unknown/duplicate/illegal name is a stable named refusal.
//! * **SETVAR** only *reports* here. The typed write form is parsed in
//!   `cad-ui-core` and dispatched to the existing `PDMODE`/`PDSIZE`/`LTSCALE`/
//!   `SNAPUNIT`/`GRID`/`SNAP`/`ORTHO` handlers, so this module never becomes a
//!   second write path. `TEXTSIZE` writes use the existing session
//!   `set_tool_parameter` API.
//! * **TIME** reports the document revision, entity count and the current UTC
//!   clock. Drawing creation/edit timestamps are **NOT TRACKED** (the database
//!   stores no timestamps) and session uptime is **NOT TRACKED**; both are named
//!   diagnostics, never invented dates. Local-time rendering is also NOT TRACKED
//!   (this build has no local-offset dependency); only UTC is printed.
//! * **DBLIST** lists top-level (model/paper) entities. Block-definition members
//!   are not top-level and are counted separately as skipped, never silently
//!   mixed into the list.
//! * **TREESTAT** reports the spatial index as **NOT TRACKED**: the application
//!   session does not retain a persistent index, and `cad-spatial`'s
//!   `GridSpatialIndex` is built per pick query. No fake entry count is emitted.
//! * **MREDO** applies independent existing redo records (`CommandId::Redo`), one
//!   history move per step. It refuses an empty redo stack and reports a partial
//!   run when fewer steps are available than requested.
//! * **MULTIPLE** arms the bounded repeat loop. The armed interactive
//!   draw/edit capture command repeats through the one confirmation funnel
//!   (`HostController::confirm_draw`) until `Esc`/`CANCEL`, a failed re-start or
//!   the `MULTIPLE_MAX_REPEATS` guard. A one-shot command is refused by name
//!   (`multiple.not_repeatable`) without arming; the command never claims a
//!   repetition it did not perform.
//!
//! `RENAME LAYER` reuses the ordinary `RENAMELAYER` command, so it records the
//! same one-step layer patch; `PURGE` still publishes its layer deletes without
//! history (out of scope for the layer-undo lane), while its block/style/linetype
//! deletes are one undo step. Every report path writes nothing, bumps no revision
//! and records no history.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::app_drawing::next_transaction_id;
use std::time::{SystemTime, UNIX_EPOCH};

mod time_report;
mod utility_command;
pub(crate) use time_report::{
    civil_from_days, document_drawing, format_utc, layer_label, purge_table_kinds,
    require_none_payload, space_label_with_names, space_ordinal, space_rank, stored_time_line,
    with_payload,
};
