#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::{Completeness, DocumentId, EntityId, InstancePath, TaskStamp};

mod base_append_admission_requires_the_exact_residen;
mod delta;
pub(crate) use base_append_admission_requires_the_exact_residen::{
    a_forced_restage_plan_is_a_full_replacement_never_an_append,
    base_append_admission_requires_the_exact_resident_predecessor,
    base_append_plan_drives_prefix_and_classification,
    flags_delta_applies_only_over_a_committed_scene,
    overwrite_admission_only_applies_to_a_resident_unchanged_base,
    publication_recomputes_flags_from_the_latest_overlay_inputs,
};
pub(crate) use delta::{
    applied_highlight_strong_count_is_observable_for_the_hardware_test, delta,
    detach_invalidates_an_untaken_render_observation,
    detach_invalidates_an_untaken_upload_timing_observation,
    diagnostics_snapshot_reports_the_default_detached_state_without_side_effects,
    flags_diagnostic_names_unmatched_refs_and_is_none_when_all_resolve,
    gpu_warning_latches_on_a_vram_skip_and_clears_on_recovery,
    gpu_warning_never_overwrites_a_real_render_diagnostic,
    merge_diagnostics_preserves_the_image_part_across_a_flags_update,
    overlay_reuse_is_pointer_identity_on_a_retained_arc, prepared_scene, reference,
    render_observation_is_delivered_once_and_never_replayed, sample_observation,
    upload_decision_distinguishes_clear_start_continue_and_reset, upload_timing,
    upload_timing_observation_is_delivered_once_and_never_replayed,
};
