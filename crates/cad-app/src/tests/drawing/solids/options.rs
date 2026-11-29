//! ADR-0036 C1 extension: the typed **option constructions** of the seven
//! primitive commands (`Cube`/`Center`/`Length`, `Diameter`, `2P`, `Top radius`)
//! and the `ELEV` base rule for plan inputs.
//!
//! Same **fake** modeler as the parent module: a hand-built planar unit box, so
//! the real `cad-kernel-adapter` tessellator produces a closed facet set and the
//! commit path is the production one. The point of these contracts is the
//! `PrimitiveSpec` the command sends and the state it leaves behind, not the
//! kernel's body (the real kernel is covered by
//! `cad-cli-tools/tests/solid_options.rs`).

#![allow(unused_imports, unused_macros)]
use super::super::*;
use super::{app_with_modeler, entity_count, p, Answer};
use crate::command_payload::{PlanCircle, PlanLength, SolidPrimitiveCommand};
use crate::{CadError, CadResult, CommandOutcome};
use cad_kernel_adapter::PrimitiveSpec;
use std::sync::{Arc, Mutex};

mod run;
mod sphere_takes_a_diameter_and_the_3d_two_point_for;
pub(crate) use run::{
    box_center_cube_and_center_lengths_center_on_all_three_axes,
    box_center_with_a_corner_is_centred_on_the_3d_midpoint,
    box_cube_uses_one_edge_from_a_plan_corner_at_the_session_elevation,
    box_length_takes_a_plan_corner_and_three_extents, cone_takes_diameter_and_two_point_bases,
    cone_top_radius_equal_to_the_base_radius_is_refused_as_a_cylinder,
    cone_top_radius_is_a_frustum_and_may_widen_upwards,
    cylinder_takes_radius_diameter_and_two_point_bases, one_spec, run, set_elev, spec_at_elev,
    spec_of, wedge_takes_the_same_cube_center_and_length_constructions_as_box,
};
pub(crate) use sphere_takes_a_diameter_and_the_3d_two_point_for::{
    a_construction_the_kind_does_not_take_is_refused_before_any_write,
    a_plan_construction_commits_one_body_in_one_undo_step,
    degenerate_or_non_finite_plan_input_is_refused_before_the_modeler,
    elev_lifts_the_plan_forms_and_never_the_explicit_points_form,
    sphere_takes_a_diameter_and_the_3d_two_point_form,
    torus_refuses_a_negative_ring_or_a_degenerate_tube,
    torus_refuses_a_tube_that_does_not_fit_inside_the_ring,
    torus_takes_a_diameter_or_two_point_ring_and_a_radius_or_diameter_tube,
};
