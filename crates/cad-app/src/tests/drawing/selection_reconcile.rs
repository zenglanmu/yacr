//! Selection reconciliation after an edit that removes entities.
//!
//! Real-host evidence: after `ERASE` of the selected entity the session
//! selection still held a ref to the deleted entity, so the status projection
//! reported a `status: unresolved` row and the render overlay raised a
//! `highlight.unresolved` "… is not present in the document" error. These tests
//! pin that an edit drops exactly the removed refs, keeps the rest, and leaves a
//! selection the status/overlay projections can resolve.

#![allow(unused_imports, unused_macros)]
use super::*;

mod assert_selection_resolves;
mod pasting_after_a_cut_does_not_retarget_the_emptie;
pub(crate) use assert_selection_resolves::{
    a_copy_keeps_the_source_selection_and_does_not_select_the_copies,
    a_foreign_document_ref_is_not_retained_by_a_coinciding_entity_id,
    a_transform_keeps_a_still_resolving_selection, assert_selection_resolves,
    cutting_the_selection_drops_every_removed_ref,
    erase_of_one_selected_entity_of_a_three_entity_drawing_clears_the_selection,
    erase_of_one_selected_entity_of_two_leaves_the_other_selected,
    erase_of_the_whole_selection_leaves_it_empty,
    undo_of_a_create_drops_the_removed_ref_and_keeps_the_rest,
};
pub(crate) use pasting_after_a_cut_does_not_retarget_the_emptie::{
    pasting_after_a_cut_does_not_retarget_the_emptied_selection,
    redo_of_a_delete_drops_the_reselected_refs,
};
