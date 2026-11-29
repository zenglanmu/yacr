//! Curved bodies: the P2.1b part 2 chain — a cylinder, sphere, cone or torus (and
//! a boolean result over one) is lifted back into the pinned kernel with its
//! exact NURBS form and exact pcurves, then measured against its closed form.
//!
//! Every number here is integrated by the real pinned kernel from the body this
//! crate produced (no mock, no golden), so a wrong form or a wrong pcurve shows up
//! as a wrong volume, area or centroid. Evidence boundary: Linux x86-64, this
//! repository's test profile, the real kernel. No GPU, no host, no other platform
//! (ADR-0036).

#![allow(unused_imports, unused_macros)]
mod common;

use cad_domain::BrepSurface;
use cad_kernel_adapter::{BooleanOp, PrimitiveSpec, SolidOperation};
use cad_kernel_solidcore::SolidCoreModeler;

use common::*;

#[path = "curved/curved_a_full_cone_measures_its_apex_band.rs"]
mod curved_a_full_cone_measures_its_apex_band;
#[path = "curved/curved_primitives_map_analytic_surfaces_and_lift.rs"]
mod curved_primitives_map_analytic_surfaces_and_lift;
pub(crate) use curved_a_full_cone_measures_its_apex_band::{
    a_full_cone_measures_its_apex_band, a_trimmed_face_cut_off_the_quarter_grid_is_refused_by_name,
};
pub(crate) use curved_primitives_map_analytic_surfaces_and_lift::{
    a_lifted_curved_body_survives_a_second_generation,
    a_rotated_torus_away_from_the_origin_keeps_one_seam_vertex,
    a_torus_on_a_generic_frame_keeps_one_seam_vertex,
    booleans_on_a_curved_body_match_their_closed_forms,
    curved_mass_properties_are_their_closed_forms,
    curved_primitives_map_analytic_surfaces_and_lift_again,
};
