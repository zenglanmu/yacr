//! `MASSPROP` contract tests (AutoCAD 2026 inquiry).
//!
//! Split out of `measure_extra.rs` to keep both files inside the code-size
//! limit. The shared database fixtures, the `app_with_objects` builder and the
//! `execute`/`select`/diagnostic helpers live in the sibling
//! [`super::measure_extra`] module; this module owns the `MASSPROP` contracts
//! only (the `MEASUREGEOM` ones stay there).
//!
//! Pinned here: the exact per-kind area/perimeter/bbox/centroid values, the exact
//! 2D second moments (`Ix`, `Iy`, `Ixy`, `J`, the radii of gyration and the
//! principal axes), the parallel-axis combination of a compound selection, the
//! sampled kinds' explicit approximation labels, every named refusal with zero
//! state change, and the fact that a region-only run still names the un-modelled
//! 3D properties. The exact `Body3d` solid path (ADR-0036 C3a) is the sibling
//! `tests::drawing::massprop_solid` module.

#![allow(unused_imports, unused_macros)]
use super::measure_extra::*;
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer};

mod massprop_refuses_an_open_or_unevaluable_spline_b;
mod massprop_reports_a_circle_exactly_and_viewer_leg;
pub(crate) use massprop_refuses_an_open_or_unevaluable_spline_b::{
    massprop_compound_selection_uses_the_parallel_axis_theorem,
    massprop_hatch_names_a_sampled_import_boundary_as_approximate,
    massprop_hatch_region_is_the_exact_net_loop_area,
    massprop_hatch_subtracts_islands_by_nesting_parity_not_winding,
    massprop_rectangle_second_moments_are_exact, massprop_refuses_a_zero_area_region_by_name,
    massprop_refuses_an_open_or_unevaluable_spline_by_name,
    massprop_rotated_rectangle_reports_the_exact_principal_axes,
};
pub(crate) use massprop_reports_a_circle_exactly_and_viewer_leg::{
    massprop_bulged_polyline_uses_the_exact_arc_area_length_and_centroid,
    massprop_closed_polyline_area_perimeter_and_centroid_are_exact,
    massprop_closed_spline_is_a_labelled_sample_ring,
    massprop_ellipse_perimeter_is_labelled_approximate, massprop_names_every_unsupported_input,
    massprop_reports_a_circle_exactly_and_viewer_legal,
    massprop_summary_combines_coplanar_regions_and_refuses_non_coplanar_ones,
};
