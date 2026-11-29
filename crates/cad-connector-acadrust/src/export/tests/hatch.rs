//! Real `HATCH` export (ADR 0018 C/G.2-G.4): byte-level group assertions, the
//! import → export → import round trip and the fixture round trips.
//!
//! Group assertions parse our own writer's output. Writer + our reader agreement
//! is **internal consistency**, not third-party compatibility.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::hatch::GradientStop;
use cad_domain::{
    HatchBoundaryEdge, HatchFill, HatchGeometry, HatchGradient, HatchLoop, HatchLoopFlags,
    HatchPattern, HatchPatternLine, HatchPlane, HatchStyle,
};

// ---------------------------------------------------------------------------
// DXF pair helpers (the writer emits ASCII group-code/value pairs).
// ---------------------------------------------------------------------------

mod a_rotated_pattern_writes_the_raw_rows_and_the_ro;
mod a_stored_pattern_origin_is_written_into_every_de;
mod pairs_of;
pub(crate) use a_rotated_pattern_writes_the_raw_rows_and_the_ro::{
    a_gradient_hatch_round_trips_its_name_reserved_angle_and_stops,
    a_pattern_hatch_round_trips_style_type_seeds_bits_and_rows,
    a_rotated_pattern_writes_the_raw_rows_and_the_rotated_hatch_angle, all_hatches,
    assert_hatch_type_keys, display_area, fixture_bytes,
    flange_hatches_survive_the_export_as_hatches, isometric_grid_solid_hatch_survives_the_export,
    seeds_are_written_after_the_98_count, single_hatch, sorted_loop_counts,
    the_gradient_block_is_written_exactly_for_a_gradient_fill,
    the_multi_style_fixture_imports_fills_and_round_trips,
};
pub(crate) use a_stored_pattern_origin_is_written_into_every_de::{
    a_stored_pattern_origin_is_written_into_every_definition_row,
    the_row_shift_inverts_the_display_composition,
};
pub(crate) use pairs_of::{
    a_loop_with_source_edges_uses_the_edge_form,
    a_loop_without_source_edges_uses_the_polyline_path_form,
    a_pattern_hatch_writes_its_style_type_angle_scale_double_and_definition_rows,
    a_solid_hatch_is_written_as_a_real_hatch_with_71_zero_and_no_47, build, gradient_fill,
    group_47_appears_exactly_when_a_loop_is_derived, hatch_record, hatch_records, integer, number,
    pairs_of, pattern_fill, rect, rect_edges, rotation_z, single, values, with_edges, Spec,
    DERIVED, EXTERNAL, POLYLINE,
};
