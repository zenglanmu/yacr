//! `LAYERP` (previous layer state) contract tests.
//!
//! `LAYERP` used to be an alias of `RESTORELAYERS`, i.e. it cleared every override
//! instead of restoring the previous state. It is now a real command
//! ([`CommandId::LayerPrevious`]) backed by a bounded, session-scoped stack of
//! layer-override snapshots ([`cad_app::LayerOverrideHistory`]).
//!
//! Pinned here: the push/pop round trip, the cap and its eviction order, the
//! empty-history diagnostic (a no-op, not an error), that a mutation which changes
//! nothing pushes **no** phantom step, that the formerly-isolated state comes back,
//! and that none of it writes the drawing, bumps the revision or records an undo
//! entry.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::DashLayerOps;
use crate::layers::LayerOverrideSet;
use crate::{LayerOverrideHistory, LayerPreviousState, LAYER_OVERRIDE_HISTORY_CAP};
use cad_db::{DrawingDatabaseBuilder, Layer, LayerAttributes, LineType, LinetypePattern};

mod entity;
mod layerp_takes_no_payload;
pub(crate) use entity::{
    a_mutation_that_changes_nothing_pushes_no_phantom_step,
    a_single_toggle_and_layerp_are_a_round_trip,
    an_empty_history_reports_the_named_diagnostic_and_changes_nothing, app_three_layers,
    attributes, dash, digest_codes, entity, execute, layerp,
    layerp_is_a_session_view_operation_and_is_admitted_in_viewer,
    layerp_restores_the_formerly_isolated_state, redo, ref_of, refusal, revision, select,
    set_property, set_visible, the_batch_path_records_one_step_per_real_change,
    the_history_is_bounded_and_drops_the_oldest_state, undo, undo_depth,
};
pub(crate) use layerp_takes_no_payload::{
    layerp_refuses_a_snapshot_whose_layer_row_is_gone_without_writing,
    layerp_reports_a_consumed_identical_snapshot_as_a_named_noop,
    layerp_restores_a_frozen_layer_in_one_undo_step, layerp_restores_a_locked_layer,
    layerp_restores_the_pre_layerstate_restore_attributes,
    layerp_restores_the_pre_laythw_frozen_rows, layerp_round_trips_every_recorded_layer_property,
    layerp_round_trips_the_typed_dash_layer_attribute_forms, layerp_takes_no_payload,
    the_layer_previous_history_type_is_a_bounded_ring_buffer,
};
