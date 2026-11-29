#![allow(unused_imports, unused_macros)]
use super::*;

mod rotate_about_a_base_rotates_in_place_and_undoes;
mod rotate_about_a_non_origin_base_conjugates;
pub(crate) use rotate_about_a_base_rotates_in_place_and_undoes::{
    mirror_across_a_diagonal_axis_keeps_the_original_and_adds_a_copy,
    mirror_of_multiple_refs_is_one_undo_step, mirror_refuses_a_mixed_selection_without_change,
    rotate_about_a_base_rotates_in_place_and_undoes, rotate_and_scale_refuse_an_unsupported_kind,
    rotate_refuses_a_mixed_selection_without_change,
    rotate_with_an_empty_selection_is_refused_without_change,
    scale_about_a_base_doubles_distances_and_undoes,
    scale_with_a_non_positive_factor_is_refused_without_change,
    transform_refs_report_sub_element_and_instance_diagnostics,
};
pub(crate) use rotate_about_a_non_origin_base_conjugates::{
    mirror_across_a_non_origin_axis, mirror_reports_the_uncarried_style_override,
    mirror_with_an_empty_selection_is_refused_without_change,
    rotate_about_a_non_origin_base_conjugates,
    scale_with_an_empty_selection_is_refused_without_change,
};
