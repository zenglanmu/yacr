//! Layer table command contracts (`CREATELAYER` / `RENAMELAYER` / `DELETELAYER`).
//!
//! These exercise the real command funnel (`Application::execute`) on a document
//! shaped like the shared fixture (layer `0` plus `WALLS`) **with one line on
//! `WALLS`**, so the delete-in-use and rename-reflects-on-the-panel rules are
//! pinned against a real referencing entity.
//!
//! The database's own rules (name grammar, id allocation, case-insensitive
//! uniqueness) are covered by `cad-db`; here the contract is the command layer:
//! explicit refusals with stable reasons, one revision bump, no undo entry, the
//! entity property label following a rename, and the active-layer fallback.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, LayerAttributes};

mod an_unknown_layer_name_is_refused_by_name_and_cha;
mod app_with_walls_attributes;
pub(crate) use an_unknown_layer_name_is_refused_by_name_and_cha::{
    a_layer_can_still_be_locked_or_frozen_while_it_is_not_current,
    a_refused_current_layer_leaves_the_previous_layer_fully_usable,
    an_on_thawed_unlocked_layer_still_becomes_current_with_no_database_write,
    an_unknown_layer_name_is_refused_by_name_and_changes_nothing, assert_not_made_current,
    making_a_frozen_layer_current_is_refused, making_a_locked_layer_current_is_refused,
    making_an_off_layer_current_is_refused,
    the_first_stored_flag_wins_when_a_layer_carries_several,
    the_layer_table_commands_are_work_only,
};
pub(crate) use app_with_walls_attributes::{
    app_with_entity_on_walls, app_with_layers, app_with_walls_and_doors, app_with_walls_attributes,
    create_layer_adds_a_row_in_one_revision_bump_and_one_undo_step,
    create_layer_refuses_a_duplicate_name_and_an_empty_name_without_writing,
    delete_layer_in_use_is_refused_and_the_revision_is_unchanged, deleting_layer_zero_is_refused,
    deleting_the_active_layer_falls_back_to_layer_zero_and_prunes_its_override, drawing, execute,
    layer_id, layer_names,
    rename_layer_makes_the_entity_property_label_follow_and_retires_the_old_name, revision,
    undo_depth,
};
