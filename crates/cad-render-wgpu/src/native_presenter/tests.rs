#![allow(unused_imports, unused_macros)]
use super::*;

mod binding_cache_requires_key_and_texture_identity;
mod info;
pub(crate) use binding_cache_requires_key_and_texture_identity::{
    a_persistent_size_disagreement_becomes_an_explicit_error,
    a_transient_size_disagreement_waits_instead_of_erroring,
    binding_cache_requires_key_and_texture_identity, sanitize_marker_rejects_non_finite,
    sanitize_marker_wraps_into_unit_range, surface_kind_selects_its_composite_alpha_mode_and_token,
    texture_format_support_is_explicit, texture_key_validation, texture_shader_is_valid_wgsl,
    validate_size_accepts_boundary_and_unit, validate_size_rejects_over_limit,
    validate_size_rejects_zero_dimensions,
};
pub(crate) use info::{
    a_composition_visual_requires_dx12_and_refuses_vulkan_by_name,
    allow_cpu_override_is_presence_based, auto_policy_prefers_vulkan_within_a_tier,
    backend_policy_backends_and_tokens_are_pinned, backend_policy_parsing_is_exact,
    choose_format_falls_back_to_first_supported, choose_format_none_when_empty,
    choose_format_prefers_bgra_srgb_over_non_srgb, choose_format_prefers_srgb_when_available,
    dx12_policy_rejects_vulkan_backend_adapters, dx12_policy_support_is_explicit_per_target, info,
    rank_allow_cpu_accepts_lone_presentable_cpu_adapter,
    rank_allow_cpu_keeps_non_vulkan_and_incompatible_ineligible,
    rank_allow_cpu_ranks_hardware_before_cpu_adapter,
    rank_falls_back_to_integrated_when_only_integrated,
    rank_falls_back_when_no_preferred_name_matches, rank_is_stable_for_equal_keys,
    rank_preferred_match_is_case_insensitive_substring,
    rank_prefers_named_adapter_before_other_discrete, rank_rejects_cpu_non_vulkan_and_incompatible,
    raw_handle_constructor_signature_is_stable, vulkan_policy_rejects_dx12_backend_adapters,
};
