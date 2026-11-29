//! `MATCHPROP` contracts: the selection-based property painter
//! (`CommandId::MatchProp`, `CommandPayload::None`).
//!
//! These pin the documented selection semantics (the current selection's
//! **first** entity is the source, every other selected entity is a
//! destination; the order is the pick order, never sorted by id), the exact
//! transferred-property set (`layer`, `color`, `linetype`, `lineweight`,
//! `transparency` — the `SETENTITYPROPERTY` values), the all-or-nothing refusals
//! (zero database change, zero undo entry), the per-destination no-op rule and
//! the one-transaction / one-undo-step granularity. No GPU is involved: the
//! propagation mask is the published `ChangeSet` mask, the same one every other
//! style edit uses.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::property_value;

use cad_db::{
    BlockDefinition, ChangeMask, EntityColor, EntityLineType, EntityLineWeight,
    EntityRenderAttributes, EntityTransparency, Layer, LineType, LinetypePattern, ObjectChange,
    Style,
};

mod match_app;
mod non_addressable_source_or_destination_refuses_th;
mod special_app;
pub(crate) use match_app::{
    all_destinations_matching_is_a_no_op_without_an_undo_entry, approx,
    destination_already_matching_contributes_no_change, destination_attributes,
    different_kinds_copy_when_every_value_is_valid, fewer_than_two_entities_is_refused_by_name,
    match_app, match_app_with_source, match_app_with_source_and_locked, painted_attributes,
    run_match, same_kind_copies_all_five_properties_in_one_undo_step, source_attributes,
    stored_attributes, stored_drawing, stored_layer, undo,
};
pub(crate) use non_addressable_source_or_destination_refuses_th::{
    a_locked_destination_or_locked_target_layer_is_refused_by_name,
    a_payload_is_refused_explicitly, a_source_value_no_destination_can_accept_is_refused_by_name,
    an_unwritable_untoggled_source_value_does_not_refuse, dimension_geometry, hatch_geometry,
    linetype_scale_is_a_separate_toggle,
    non_addressable_source_or_destination_refuses_the_whole_command, pattern_fill, run_match_with,
    settings_subset_writes_only_the_toggled_properties, text_geometry,
    the_first_selected_entity_is_the_source_regardless_of_id_order,
    viewer_mode_is_refused_before_any_write,
};
pub(crate) use special_app::{
    a_wrong_class_destination_skips_the_special_group_and_reports_it,
    dimension_special_group_copies_style_but_not_overrides,
    hatch_special_group_copies_pattern_but_not_origin, special_app, stored_geometry,
    text_special_group_copies_style_but_not_height,
};
