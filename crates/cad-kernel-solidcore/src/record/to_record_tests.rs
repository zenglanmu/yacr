//! Unit tests for `BrepData → record` (the writer).
//!
//! Split out of `to_record.rs` because the writer plus its tests crossed the
//! workspace's per-file line ceiling; the writer reads as production code and the
//! tests live here as a sibling.

#![cfg(test)]
#![allow(unused_imports, unused_macros)]
use cad_domain::{BrepData, BrepSurface, Point3};
use solidcore_record::brep::{Brep as Record, Curve, Curve2, Loop, Surface, VERSION};

use crate::error::{LIFT_REQUIRES_PLANAR, LIFT_UNSUPPORTED, PLACEMENT_NOT_SUPPORTED};
use crate::polyhedra;
use crate::record::{dot, from_record, point, sub, to_record, DEFAULT_TOLERANCE};

mod a_placed_body_is_baked_into_the_record;
mod p;
pub(crate) use a_placed_body_is_baked_into_the_record::{
    a_negative_tolerance_is_refused, a_placed_body_is_baked_into_the_record,
    a_stated_face_tolerance_becomes_the_record_tolerance_or_is_refused_by_name,
    lift_takes_the_body_tolerance_and_none_uses_the_default, refusal_codes_are_not_conflated,
};
pub(crate) use p::{
    a_circle_boundary_that_does_not_chain_is_structurally_refused,
    a_curved_face_is_written_with_its_exact_form_and_box,
    a_planar_box_record_is_canonical_and_ordered,
    a_rim_circle_labelled_on_another_frame_is_relabelled_onto_the_face,
    a_round_trip_keeps_the_body, a_second_shell_is_refused,
    an_arc_off_the_quarter_grid_still_lifts_a_plane_body, assert_pcurves_are_exact, p,
    pcurves_are_exact_at_sixteen_interior_samples, pcurves_are_the_exact_uv_image_of_each_edge,
    relift, unit_box,
};
