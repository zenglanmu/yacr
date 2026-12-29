//! `MASSPROP` and `MEASUREGEOM RADIUS`: the two AutoCAD 2026 inquiry reports.
//!
//! Split out of `app_measure_object.rs` to keep both modules inside the
//! code-size limit. The long-form contracts live in
//! [`crate::command_id::massprop`] and [`crate::command_id::measuregeom`]; this
//! module owns only the arithmetic and the diagnostic formatting. Neither path
//! writes the database, opens a transaction, records history or bumps a
//! revision.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_geometry::{
    arbitrary_axis, measure_bulged_ring_area, polyline_length, AreaError, PlanarMoments,
};

use crate::app_measure_object::geometry_kind;

// The sampled closed-SPLINE and HATCH-loop region arithmetic lives in a sibling
// module (this file is at the code-size ceiling). `#[path]` keeps it a sibling
// file rather than a directory.
#[path = "app_massprop_regions.rs"]
mod regions;

// The `MEASUREGEOM` half (option routing plus the `RADIUS` report) is the other
// sibling: same reason, and the same `impl Application` funnel.
#[path = "app_massprop_measuregeom.rs"]
mod measuregeom;

// The 3D-body half (ADR-0036 phase C3a): the exact-B-rep path through the
// injected `SolidModeler`. Also a sibling, for the same code-size reason.
#[path = "app_massprop_body.rs"]
mod body;

// --- MASSPROP (2026-11-07) ------------------------------------------------
//
// The contract (input, supported kinds, every refusal, the report shape and
// every un-modelled AutoCAD property) is documented in
// [`crate::command_id::massprop`]; this module owns the arithmetic.

mod bulged_ring_perimeter;
mod mass_region;
mod mass_region_normal;
pub(crate) use bulged_ring_perimeter::{
    angle_in_sweep, bulged_ring_bounds, bulged_ring_centroid, bulged_ring_perimeter, format_point,
    mass_degenerate, mass_inertia_degenerate, mass_polyline_refusal, max_point, min_point,
};
pub(crate) use mass_region::MassRegion;
pub(crate) use mass_region_normal::{axis_extents, plane_basis, selection_frame};
