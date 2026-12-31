//! Dynamic-block visibility mapping (spec §3.2).

#![allow(unused_imports, unused_macros)]
use super::*;
// ---- Dynamic-block visibility mapping (spec §3.2) ----

use acadrust::objects::{BlockVisibilityParameter, BlockVisibilityState};
use std::collections::BTreeMap;

mod dynamic_instance_parameters;
mod dynamic_parameters;
mod importer_hides_baked_invisible_members_without_a;
mod insert_visibility_test_entities;
pub(crate) use importer_hides_baked_invisible_members_without_a::{
    importer_hides_baked_invisible_members_without_a_visibility_parameter,
    real_fixture_baked_invisible_members_are_hidden,
};
pub(crate) use insert_visibility_test_entities::{
    ambiguous_visibility_flags_leave_the_active_state_unknown_and_partial,
    dangling_visibility_member_handle_is_partial_with_a_stable_reason,
    importer_records_state_b_when_its_flags_are_baked_in,
    importer_records_visibility_states_and_resolves_the_active_state,
    importer_resolves_visibility_through_an_insert_reference, insert_visibility_test_entities,
    synthetic_baked_invisible_document, synthetic_dynamic_document,
    ungoverned_block_members_do_not_block_active_state_resolution,
};
