//! Write-back contracts for `REFCLOSE SAVE` and the `REFSET` work-set semantics.
//!
//! Split out of `tests/refedit.rs` so both files stay inside the 1000-line code
//! gate. The shared fixtures and helpers live in the parent module; `use
//! super::*` is the same crate-root prelude those fixtures use.

#![allow(unused_imports, unused_macros)]
use super::*;

mod assert_matrix_close;
mod refclose_save_writes_back_member_layer_and_draw;
pub(crate) use assert_matrix_close::{
    assert_matrix_close, refclose_save_refuses_an_exhausted_draw_order_before_writing,
    refedit_and_refset_refuse_a_nested_instance_selection_without_writing,
    refedit_preserves_a_nested_insert_member_as_a_reference,
    refset_add_and_remove_are_session_state_only_and_add_is_a_move_on_save,
};
pub(crate) use refclose_save_writes_back_member_layer_and_draw::{
    dynamic_visibility_app, nested_member_app,
    refclose_discard_writes_neither_layer_nor_draw_order,
    refclose_save_preserves_a_hidden_dynamic_visibility_member_and_its_descriptor,
    refclose_save_writes_back_member_layer_and_draw_order,
    refclose_save_writes_back_render_attributes_and_keeps_visibility_membership,
    refset_remove_prunes_a_deleted_member_from_the_visibility_descriptor,
};
