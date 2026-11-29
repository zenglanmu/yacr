//! The per-command equivalence matrix: every wire command, driven through the
//! desktop queue sink and the `dom-canvas` direct sink with the same request and
//! compared.
//!
//! See the parent module (`direct::tests`) for what is compared and why, and for
//! the honest limits of the harness.

#![allow(unused_imports, unused_macros)]
use super::*;

// ---------------------------------------------------------------------------
// The matrix: every wire command, valid / malformed / session-refused
// ---------------------------------------------------------------------------

/// The mutating transport's matrix tests (submit/poll, the commit round trip).
mod api;
mod every_wire_command_answers_identically_on_both_p;
mod live;
mod the_control_reads_answer_the_same_object_on_both;
mod the_current_selection_read_is_the_same_object_on;
pub(crate) use every_wire_command_answers_identically_on_both_p::every_wire_command_answers_identically_on_both_paths;
pub(crate) use live::{LIVE, MODAL, PROBE};
pub(crate) use the_control_reads_answer_the_same_object_on_both::{
    a_session_without_a_document_answers_facts_on_both_paths,
    the_control_reads_answer_the_same_object_on_both_paths,
    the_symbol_tables_projection_is_the_same_object_on_both_paths,
};
pub(crate) use the_current_selection_read_is_the_same_object_on::{
    a_mirror_refusal_is_relayed, both_hosts_advertise_the_same_vocabulary,
    the_current_selection_read_is_the_same_object_on_both_paths,
    the_mirrorless_read_answers_cad_waiting,
};
