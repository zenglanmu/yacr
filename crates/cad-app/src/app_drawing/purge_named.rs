//! `PURGE` / `-PURGE`: remove unused named objects through the sanctioned delete
//! paths (split out of `app_utility` so that file stays inside the code-size
//! gate).
//!
//! Two forms share this handler:
//!
//! * the whole-category form (`PURGE`,
//!   `PURGE LAYER|BLOCK|STYLE|LINETYPE|DIMSTYLE|MLEADERSTYLE|MATERIAL|GROUP`)
//!   attempts every row of the targeted tables;
//! * the named form (`PURGE <KIND> <name>...`) targets only the queried rows;
//!   an unknown, ambiguous, in-use or undeletable name becomes a named
//!   per-object refusal that removes nothing, while the remaining names of the
//!   same invocation are still processed.
//!
//! Layer rows go through the ordinary `DELETELAYER` command path, so PURGE keeps
//! its documented non-undoable layer behaviour (it is out of scope for the
//! one-step layer lane). Block definitions, text styles, linetypes, dimension
//! styles and multileader styles go through the database's validated style/block
//! batches and are staged as **one batch / one transaction / one undo step** per
//! invocation, so undo restores every purged row and every purged block member.
//! Material rows live in the document material table, which has its own commit
//! lane: they are staged as their own one-transaction/one-undo-step write when
//! the invocation targets materials. Persisted groups (`tables/groups.json`)
//! use the group table's own commit lane: an **empty** group is unused and is
//! removed in its own one-transaction/one-undo-step batch, while a group that
//! still holds members is in use (`group.in_use`) and stays. Each in-use,
//! default or current object is a named per-object refusal that removes nothing.
//!
//! **Pending categories**: named layer states and multiline styles live in the
//! session-owned header blocks (`document.json` → `variables.layer_states` /
//! `variables.multiline_styles`), not in a drawing table with a validated delete
//! batch and history lane. Their "unused" rule cannot be confirmed (a layer
//! state is a deliberate snapshot rather than a reference, and the live session
//! store is the authority), so `PURGE` does not touch them and the Purge dialog
//! keeps them as explicit unmodelled rows.
//!
//! **Declared limits**: an unnamed block-definition row (import-only, not
//! addressable by name) is not a purge candidate; and a block freed only by
//! this same invocation deleting the block that referenced it stays until the
//! next `PURGE` (nested items are not modelled).

use super::*;

use crate::app_drawing::next_transaction_id;
use crate::app_utility::{document_drawing, purge_table_kinds, with_payload};
use cad_db::{DEFAULT_DIM_STYLE_NAME, DEFAULT_LAYER_NAME};
use cad_history::DrawingUndoRecord;

impl Application {}
include!("purge.rs");
include!("purge_named_tables.rs");
include!("purge_groups.rs");
include!("refusal_text.rs");
