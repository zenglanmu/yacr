//! `SETENTITYPROPERTY` contracts: the typed property write path behind the
//! properties panel (`CommandId::SetEntityProperty` +
//! `CommandPayload::EntityProperty`).
//!
//! These pin the accepted value grammar, the all-or-nothing behaviour, the
//! one-transaction / one-undo-step granularity, undo/redo over **both** state
//! layers (entity row + display attributes) and the propagation mask. No GPU is
//! involved: the invalidation mechanism is the published `ChangeSet` mask, the
//! same one every other style edit uses.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::property_value;

use cad_db::{
    BlockDefinition, EntityColor, EntityLineType, EntityLineWeight, EntityRenderAttributes,
    EntityTransparency, Layer, LineType, LinetypePattern,
};
use cad_dependencies::DependencyIndex;

mod color_linetype_lineweight_round_trip_through_db;
mod property_app;
pub(crate) use color_linetype_lineweight_round_trip_through_db::{
    change_propagation_marks_the_entity_for_a_representation_rebuild,
    color_linetype_lineweight_round_trip_through_db_and_projection,
    empty_selection_is_refused_explicitly, linetype_edit_preserves_an_existing_scale,
    property_grammar_accepts_and_refuses_exactly, text_has_its_own_path_and_is_refused_here,
};
pub(crate) use property_app::{
    invalid_layer_name_is_refused_without_writing_or_history,
    layer_applies_to_the_whole_selection_as_one_undo_step,
    non_addressable_ref_refuses_the_whole_selection, only_the_entities_that_change_are_patched,
    property_app, property_app_with, rewriting_the_displayed_percentage_is_a_no_op, set_property,
    setting_the_current_value_creates_no_undo_entry, stored_attributes, stored_drawing,
    stored_layer, transparency_grammar_is_exact_and_never_clamps, transparency_percent,
};
