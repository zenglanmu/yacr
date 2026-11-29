#![allow(unused_imports, unused_macros)]
use super::*;
use crate::{host::HostController, AppMode, CommandPayload, DrawToolKind, ToolState};
use cad_db::{BlockDefinition, DrawingDatabaseBuilder, Layer};
use cad_domain::{BlockId, InstancePath, TransactionId};

mod command_trace_shares_arc_and_failed_draw_confirm;
mod core;
pub(crate) use command_trace_shares_arc_and_failed_draw_confirm::{
    command_trace_shares_arc_and_failed_draw_confirmation_keeps_capture,
    degenerate_polyline_and_text_inserts_are_refused_before_commit,
    polyline_and_text_inserts_create_real_geometry,
    traced_confirm_history_rejection_preserves_capture_database_allocator_and_redo,
    traced_create_line_history_rejection_preserves_database_allocator_and_redo,
};
pub(crate) use core::{
    batch_commit_is_one_transaction_and_one_undo_redo_step, commit, core,
    empty_and_zero_translation_do_not_bump_revision_or_history,
    failed_late_edit_keeps_authoritative_db_allocator_history_and_redo_unchanged, insert_line,
    point, prepare_pending_undo_with_redo,
    selection_validates_entire_batch_and_toggle_deduplicates_once,
    stale_identity_revision_and_viewer_write_are_refused, target, top_ref,
    valid_block_instance_reference_selects_but_object_id_leaf_is_rejected,
};
