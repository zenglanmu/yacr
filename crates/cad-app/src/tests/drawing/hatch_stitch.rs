//! HATCH `LINE`/`ARC` boundary stitching contract tests.
//!
//! Pins the stitching algorithm end to end: nodes cluster at the **absolute**
//! `1e-6` world-unit tolerance, `ARC` edges become exact bulge segments
//! (`bulge = tan(sweep / 4)`, never sampled), one selection may yield several
//! loops, mixed edge orientations stitch, and the named refusals
//! (`hatch.boundary_open`, `hatch.boundary_branch`, `hatch.boundary_degenerate`)
//! change nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch::{
    entity_count, filled_area, hatch_app, pattern_lines, run, square, the_hatch, undo_depth,
    user_defined,
};

mod an_open_chain_is_refused_by_name_without_writing;
mod four_lines;
pub(crate) use an_open_chain_is_refused_by_name_without_writing::{
    a_branch_node_is_refused_by_name_and_never_paired,
    a_degenerate_line_or_arc_is_refused_before_stitching,
    a_mixed_direction_line_rectangle_walks_into_one_face,
    an_arc_only_face_is_exact_even_when_it_must_be_split,
    an_open_chain_is_refused_by_name_without_writing,
    an_outward_spur_at_a_boundary_corner_is_pruned, run_point,
};
pub(crate) use four_lines::{
    a_full_turn_arc_is_split_into_four_exact_quarter_edges,
    a_gap_below_the_tolerance_closes_and_a_larger_gap_is_refused,
    a_line_and_arc_capsule_stitches_with_exact_bulges_and_area,
    a_quarter_arc_corner_carries_exactly_tan_pi_over_eight, arc, assert_point, exact_area,
    four_lines_close_into_one_loop_and_match_the_polyline_hatch, line, refuses,
    reversed_edge_directions_still_stitch, two_disjoint_squares_stitch_into_two_loops_of_one_hatch,
    FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI, TAU,
};
