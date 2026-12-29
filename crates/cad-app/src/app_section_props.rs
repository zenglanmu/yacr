//! `SECTIONPROPS`: section properties of the selected closed planar profiles.
//!
//! Read-only, like `MASSPROP`, but **profile-only**: a 3D body is refused by name
//! rather than routed to the mass-properties report. The arithmetic reuses the
//! `MASSPROP` region builder ([`crate::app_massprop`]) and `cad_geometry`'s exact
//! planar moments, then reports the section's area, centroid, centroidal second
//! moments, principal axes and radii of gyration in one common selection frame.
//!
//! Section and plastic moduli need the extreme fibre distance along the
//! centroidal and principal axes. A selection made **only of CIRCLE / full
//! ELLIPSE regions** (one or many disjoint/overlapping profiles) uses the exact
//! closed forms: the extreme fibre is the maximum conic support offset from the
//! combined centroid, and the plastic modulus is the exact `∫|q| dA` about the
//! equal-area axis (bisected with the exact conic cap area/moment). Its S/Z are
//! exact and carry no approximation note. The same integrator accepts **HATCH**
//! rows whose boundary loops are lines/circular arcs, **closed polylines with
//! bulge arcs**, and **analytic source edges** (`Line`/`CircularArc`/`EllipticArc`,
//! partial or full, including loops that mix circular and elliptical arcs): the
//! exact area/first/second moments come from the same line/arc boundary integrals,
//! and equal-area S/Z queries split those arcs analytically. Circles/ellipses,
//! closed polylines and arc/ellipse hatch loops can be **mixed** in one selection
//! (`sectionprops.exact`, labels `conic union`, `arc-bounded hatch`,
//! `line/arc boundary regions` or the mixed labels). Hole loops subtract by
//! nesting parity.
//! Every other selection walks the projected outline: straight polygons are
//! exact, while spline/sampled outlines keep the sampling and the summary labels
//! S/Z approximate instead of printing a guessed exact value.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_section_props_arc as seat;
use crate::app_section_props_geom::{
    conic_region, dot3, hatch_frame_point, hatch_frame_vector, plastic_modulus,
    rational_spline_conic, sampled_loop_moments,
};
use crate::app_section_props_spline as spline_seat;
use cad_domain::BoundaryEdge;
use cad_geometry::{arbitrary_axis, reexpress, PlanarInertia, PlanarMoments, PrincipalAxes};

use crate::app_massprop::selection_frame;
include!("invalid_section.rs");
include!("union_plastic.rs");
