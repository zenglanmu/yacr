//! Exact planar second moments and the centroidal inertia tensor they define.
//!
//! A closed planar region has area moments `∫x² dA`, `∫y² dA` and `∫xy dA`
//! about any axis in its plane. They are the 2D analogue of a body's moments of
//! inertia, and `MASSPROP` reports them alongside the area and centroid. Every
//! value here is **closed form**:
//!
//! * straight edges use Green's theorem on the polygon (the same closed ring
//!   [`crate::measure_bulged_ring_area`] measures), so the accumulation is exact
//!   to floating point and involves **no sampling or quadrature**;
//! * every nonzero bulge adds one circular segment (`sector − isosceles
//!   triangle`, [`bulged_ring_moments`]), whose area, first moment and second
//!   moments are exact as well.
//!
//! A caller that samples a curve before calling this module (a closed B-spline,
//! an imported hatch boundary the importer flattened) is integrating the **sample
//! polygon**; such a result must be labelled approximate by that caller. Nothing
//! in this module samples anything.
//!
//! ## Frame and sign conventions
//!
//! A region is integrated in a 2D frame `(x, y)` with `x` along the frame's `u`
//! axis and `y` along its `v` axis. [`PlanarMoments`] is **signed**: a clockwise
//! ring yields a negative [`PlanarMoments::area`] and negative moments (that is
//! what makes a hatch's hole subtract instead of add). Call
//! [`PlanarMoments::with_positive_area`] to get the geometric convention, then
//! [`PlanarMoments::centroidal`] applies the parallel-axis theorem to move the
//! moments from the frame origin to the region's own centroid.
//!
//! [`crate::PlanarInertia::principal`] diagonalises the centroidal tensor with
//! the crate's single 2×2 symmetric eigen-solver
//! ([`crate::vector::symmetric_eigen_2x2`], the one the affine ellipse
//! decomposition uses), so no second eigen implementation exists.

#![allow(unused_imports, unused_macros)]
use super::*;

mod bulged_ring_moments;
mod planar_moments;
#[cfg(test)]
mod tests;
pub use bulged_ring_moments::{bulged_ring_moments, reexpress};
pub use planar_moments::{polygon_moments, PlanarInertia, PlanarMoments, PrincipalAxes};
pub(crate) use planar_moments::{BULGE_SEGMENT_SERIES_RADIANS, CAP_SECOND_MOMENT_SERIES_RADIANS};
