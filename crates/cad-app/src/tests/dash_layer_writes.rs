//! The typed `-LAYER <option> …` write forms (`CommandId::SetLayerProperty` +
//! `CommandPayload::DashLayer`).
//!
//! Pinned here, against the real command funnel:
//!
//! * every option's write and its stable `layer.*` diagnostic;
//! * one transaction and **one** undo step per real line, with the whole line
//!   undone/redone in one revision;
//! * atomicity: a refusal anywhere in the line (an unknown name, a duplicate
//!   name, a forbidden delete, an invalid colour) leaves the drawing, its
//!   revision, the session and the history untouched — never a partially applied
//!   prefix;
//! * the active-layer rule for `MAKE`/`SET` (locked/frozen/off refused **before**
//!   mutation) and the "never hide the current layer" rule for `OFF`/`FREEZE`;
//! * `layer.unchanged` and no revision bump for a line that changes nothing;
//! * the Viewer refusal: the write carrier is Work-only, while the bare report
//!   (`ExtendedCommandId::DashLayer`) stays Viewer-legal.
//!
//! The parser itself (keywords, aliases, comma lists) is pinned in
//! `cad-ui-core`'s session tests; these tests start from the typed payload.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::DashLayerOps;
use cad_db::{LayerAttributes, LinetypePattern};

mod dash;
mod set_makes_an_existing_layer_current_without_touc;
pub(crate) use dash::{
    a_delete_list_that_hits_a_forbidden_row_deletes_nothing,
    a_duplicate_name_in_the_list_refuses_the_whole_line,
    an_unknown_name_in_a_list_refuses_the_whole_line, app_with_linetype, attributes, codes, dash,
    delete_removes_the_row_and_falls_back_when_the_active_layer_is_deleted, drawing, execute,
    freeze_and_thaw_write_the_flag_and_refuse_the_current_layer, layer_id,
    lock_and_unlock_write_the_flag_even_on_the_current_layer, names,
    new_creates_every_named_layer_in_one_revision_and_one_undo_step,
    on_and_off_write_the_flag_and_the_derived_visibility,
    rename_is_one_step_and_a_same_name_rename_is_a_reported_no_op,
    rename_of_an_unknown_layer_changes_nothing, revision, row, undo_depth,
};
pub(crate) use set_makes_an_existing_layer_current_without_touc::{
    color_accepts_a_bare_aci_and_refuses_bylayer, color_accepts_the_standard_names,
    ltype_requires_an_existing_table_entry, lweight_uses_the_layer_grammar_and_plot_sets_plottable,
    make_creates_a_missing_layer_then_makes_it_current_in_one_step,
    make_on_an_existing_layer_is_session_only,
    set_makes_an_existing_layer_current_without_touching_the_table,
    set_refuses_a_locked_frozen_or_off_layer_before_any_mutation,
    the_typed_writes_are_refused_in_viewer_mode,
};
