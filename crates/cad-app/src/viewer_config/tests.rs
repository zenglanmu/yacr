#![allow(unused_imports, unused_macros)]
use super::*;
use serde_json::json;

mod clear_user_preference_restores_host_values;
mod full_json;
mod ribbon_command_display_round_trips_and_reaches_t;
pub(crate) use clear_user_preference_restores_host_values::{
    clear_user_preference_restores_host_values, component_flags,
    effective_config_json_query_round_trips, minimal_preset_command_set_is_explicit,
    minimal_preset_has_explicit_component_semantics,
    per_command_visibility_combines_features_and_overrides,
    preset_canvas_only_hides_every_command_and_overlay_state_is_reported,
    presets_are_monotonic_canvas_only_le_minimal_le_full, resolve_preset,
    resolve_ribbon_empty_config_and_unknown_visibility_default_to_hidden,
    resolve_ribbon_filters_hidden_commands, resolve_ribbon_preserves_order_and_label_keys,
    revision_and_observer_fire_once_per_real_change, ribbon_config_with_hidden_pan,
    separate_panel_visibility_and_initially_open_are_resolved,
    set_config_reapplies_preference_and_drops_revoked_paths,
};
pub(crate) use full_json::{
    arrays_are_replaced_wholesale_by_merge,
    defaults_roundtrip_and_breakpoints_use_available_surface,
    duplicate_tab_and_group_ids_are_rejected,
    export_plot_format_defaults_to_svg_and_rejects_unknown_values,
    false_survives_merge_and_failure_is_atomic_with_field_path,
    full_protocol_json_roundtrips_and_validates, null_or_non_object_user_preference_is_rejected,
    parse_order_host_then_allowed_user_preference_with_clamping, store_with_user_paths,
    unknown_allowed_path_is_rejected,
    unknown_command_override_key_is_rejected_by_validation_and_merge,
    unknown_fields_are_rejected_with_a_precise_path,
    unknown_ribbon_command_and_navigation_command_are_rejected,
    user_preference_cannot_re_enable_a_disabled_command_override,
    user_preference_outside_allowed_paths_is_rejected_atomically, FULL_JSON,
};
pub(crate) use ribbon_command_display_round_trips_and_reaches_t::{
    allowed_preference_fills_a_nullable_interaction_leaf,
    ribbon_command_display_round_trips_and_reaches_the_resolved_model,
};
