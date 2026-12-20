//! `REFEDIT` / `-REFEDIT` / `REFSET` / `REFCLOSE` contracts: the bounded 2D
//! in-place block-reference edit session.
//!
//! Every test asserts the **actual database effect** (extracted clones, hidden
//! source reference, rewritten block definition), exactly one transaction / one
//! undo step per write, and that every named refusal writes nothing. The block
//! table stays the single authority throughout.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, EntityColor,
    EntityRenderAttributes, Layer,
};

mod p3;
mod refclose_discard_deletes_the_clones_and_keeps_th;
mod writeback;
mod xref_guard;
pub(crate) use p3::{
    begin, build, circle, drawing_of, execute, insert, line, model_count,
    one_member_app_with_host_line, p3, part, placement,
    refclose_save_rewrites_the_block_once_and_undo_restores_it,
    refedit_extracts_members_hides_the_insert_and_selects_the_clones,
    refedit_preserves_member_display_attributes, revision, select, two_member_app, undo_depth,
    undo_of_refedit_drops_the_stale_session_and_unhides_the_source,
};
pub(crate) use refclose_discard_deletes_the_clones_and_keeps_th::{
    a_second_refedit_is_refused_while_a_session_is_active,
    bare_refclose_needs_an_option_and_keeps_the_session_open,
    refclose_discard_deletes_the_clones_and_keeps_the_block,
    refedit_refuses_a_bad_selection_and_a_non_insert_without_writing,
    refedit_refuses_a_non_uniform_placement_without_writing,
    refset_add_moves_a_host_object_into_the_block_on_save,
    refset_and_refclose_refuse_without_a_session_and_write_nothing,
    refset_needs_a_non_empty_selection, refset_refuses_a_reference_to_the_edited_block_itself,
    refset_remove_deletes_the_original_and_keeps_the_host_copy,
    viewer_mode_refuses_all_four_commands,
};
