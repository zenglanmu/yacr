//! Contract tests for the snap engine (moved verbatim from `snap.rs`).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::{MeasurementEngine, MeasurementPoint, MeasurementRequest, MeasurementSpace};
use cad_db::MeasurementAlgorithm;

mod body_edge_snaps_offer_only_endpoints_and_midpoin;
mod mesh_snaps;
mod p;
pub(crate) use body_edge_snaps_offer_only_endpoints_and_midpoin::{
    body_edge_snaps_dedup_shared_interior_vertices_and_key_midpoints,
    body_edge_snaps_offer_only_endpoints_and_midpoints,
    body_edge_vertex_keys_normalise_negative_zero,
};
pub(crate) use p::{
    body_without_edge_snaps_still_yields_no_candidates,
    candidate_behind_the_pick_ray_origin_is_not_returned, center_snap_lands_on_the_circle_center,
    circle, cursor_ray, display_body, endpoint_snap_lands_on_the_line_end, flat,
    image_and_mask_yield_no_snap_candidates, line, local_intersection_snap_finds_the_crossing,
    measurement_is_independent_of_the_display_pixel_budget,
    midpoint_snap_lands_on_the_segment_middle, non_finite_or_degenerate_queries_are_rejected, p,
    perpendicular_is_not_offered_past_a_segment_end, perpendicular_snap_drops_onto_the_segment,
    pixel_tolerance_scales_with_world_per_px, quadrant_snap_lands_on_the_circle_quadrant,
    snap_is_independent_of_the_display_pixel_budget, snapped_measurement_records_provenance, snaps,
    source, target, z_plane,
};
