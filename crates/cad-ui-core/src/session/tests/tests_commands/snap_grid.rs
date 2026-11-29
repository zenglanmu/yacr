//! `SNAP` (grid snap, F9) and the typed `SNAPUNIT <value>` spacing sysvar.
//!
//! The quantiser and its session wiring are `cad-app`'s authority
//! (`crates/cad-app/src/snap.rs`, `SessionState::capture_point`); these tests pin
//! the **router** side: the two selectors, the shared typed-argument machinery and
//! the status projection. A refused value must change nothing, and a successful
//! one must stay session state (no revision, no history, no preference write).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;

mod fresh_session;
mod the_snapunit_grammar_is_the_documented_one_and_r;
pub(crate) use fresh_session::{
    a_snapunit_value_outside_the_grammar_is_refused_and_changes_nothing,
    bare_snapunit_keeps_the_name_only_payload_refusal, fresh_session,
    snap_selector_toggles_the_projected_grid_snap_flag_only,
    snapunit_sets_the_projected_spacing_and_stays_session_state,
};
pub(crate) use the_snapunit_grammar_is_the_documented_one_and_r::{
    alias_rows_for, the_snapunit_grammar_is_the_documented_one_and_reuses_the_argument_machinery,
};
