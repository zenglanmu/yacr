#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::{CadError, Point3, TextAlignH, TextAlignV};
use std::sync::Arc;

use super::finalize::{finalize_lines, finalize_text, validate_nonzero_fill_equivalence};
use super::layout::{layout_parsed, ShapedLine};
use super::mtext::TAB_STEP;

mod outlines_a_real_shx_when_provided;
mod shapes_mtext_runs_and_reports_approximations_whe;
mod synthetic_shapes_font;
pub(crate) use outlines_a_real_shx_when_provided::{
    alignment_shifts_the_run_relative_to_its_anchor, layout_applies_per_run_height_to_line_spacing,
    layout_applies_width_factor_and_oblique_to_advances_and_glyphs,
    layout_counts_lines_and_advances_them_by_line_spacing, line_text, max_x,
    missing_primary_uses_registered_fallback_when_provided, mock_measure, outline_run,
    outlines_a_real_shx_when_provided, parse_mtext_combines_absolute_and_relative_height,
    parse_mtext_handles_escapes_specials_and_cjk, parse_mtext_keeps_grouping_height_and_color,
    parse_mtext_keeps_stacked_fractions_structured_but_flat,
    parse_mtext_keeps_true_color_and_aci_range, parse_mtext_reports_malformed_and_unknown_codes,
    per_glyph_fallback_uses_first_face_with_the_glyph,
};
pub(crate) use shapes_mtext_runs_and_reports_approximations_whe::{
    committed_noto_cjk_cff_face_outlines_chinese_glyphs,
    shapes_mtext_runs_and_reports_approximations_when_font_provided,
};
pub(crate) use synthetic_shapes_font::{
    bundled_osifont_sfnt_glyphs_fill_faces_and_preserve_even_odd_holes,
    even_odd_fill_is_refused_for_same_winding_nested_sfnt_contours,
    garbage_font_bytes_are_rejected, missing_font_uses_the_fallback_chain,
    opposite_winding_nested_sfnt_contours_are_fill_equivalent, outlines_a_real_font_when_provided,
    sanitize_consumes_parameter_codes, sanitize_consumes_style_toggles_without_swallowing_text,
    sanitize_expands_tabs, sanitize_handles_mtext_and_text_codes,
    sanitize_stacks_fractions_on_two_lines, sfnt_contour_components_with_intersections_are_refused,
    sfnt_fill_failure_is_retained_as_partial_diagnostic,
    shape_glyph_outlines_an_shx_shape_at_its_code, synthetic_shapes_font,
    unregistered_font_is_reported_not_faked, unsupported_primary_falls_through_to_fallback,
    woff2_is_explicitly_unsupported,
};
