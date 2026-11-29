//! `SETENTITYPROPERTY` over a dynamic BIM PSet slot
//! (`bim.pset.{set}.{property}`).
//!
//! These pin the write half of ADR-0042 D4: the same property command and the
//! same one-transaction / one-undo-step granularity as the display-property
//! path, but the value is resolved against each selected element's own stored
//! variant and written through the BIM side table. Every refusal is
//! all-or-nothing, a mixed `(pset, property)` slot is a conflict, and an
//! unchanged value creates no undo entry.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::selection_bim::BimPropertyKey;

use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, BIM_MAX_STRING_BYTES,
};

mod set_bim_key_refuses_a_conflicting_multi_selectio;
mod source;
pub(crate) use set_bim_key_refuses_a_conflicting_multi_selectio::{
    set_bim_key_is_refused_in_viewer_mode,
    set_bim_key_on_a_heuristic_element_is_allowed_and_keeps_the_evidence,
    set_bim_key_refuses_a_block_instance_member_or_sub_element,
    set_bim_key_refuses_a_conflicting_multi_selection, set_bim_key_refuses_a_non_bim_selection,
    set_bim_key_reports_unchanged_without_an_undo_entry, undo_and_redo_restore_the_bim_value,
};
pub(crate) use source::{
    all_variants, bim_app, bim_app_in, one_property, pset, redo,
    set_bim_key_keeps_the_real_unit_and_ifc_type,
    set_bim_key_on_a_multi_selection_writes_every_element_in_its_own_variant,
    set_bim_key_refuses_a_malformed_key, set_bim_key_refuses_a_type_mismatch,
    set_bim_key_refuses_an_out_of_range_index,
    set_bim_key_writes_the_stored_variant_and_advances_the_revision, set_property, source,
    stored_drawing, stored_evidence, stored_value, undo,
};
