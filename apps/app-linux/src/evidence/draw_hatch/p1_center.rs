#![allow(unused_imports, unused_macros)]
use super::*;

/// Phase 1 (and phase 3, identical geometry) annulus centre, in logical px.
pub(crate) const P1_CENTER: (f64, f64) = (140.0, 180.0);
/// Phase 1 outer radius in logical px: 80 px = 0.4025 world units at scale 1.
pub(crate) const P1_OUTER_R: f64 = 80.0;
/// Phase 1 inner radius in logical px (the hole): 34 px.
pub(crate) const P1_INNER_R: f64 = 34.0;
/// Phase 2 rectangle, in logical px: (340, 40) .. (600, 250).
pub(crate) const P2_RECT: ((f64, f64), (f64, f64)) = ((340.0, 40.0), (600.0, 250.0));
/// Phase 3 annulus centre in logical px (same radii as phase 1).
pub(crate) const P3_CENTER: (f64, f64) = (790.0, 180.0);
