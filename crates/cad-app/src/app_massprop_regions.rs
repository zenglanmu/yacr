//! `MASSPROP`'s two non-curve exact-analytic regions: a **closed** SPLINE
//! (sampled, explicitly labelled) and a **HATCH** boundary loop set (net area).
//!
//! Split out of `app_massprop.rs` to keep both modules inside the code-size
//! limit; every item here is used by `Application::mass_region` only.
//!
//! ## Closed SPLINE: sampled, and it says so
//!
//! A B-spline region has no closed-form area in this build (a rational integral
//! of the NURBS basis would be a new numeric subsystem), so the spline is
//! sampled with the **existing** adaptive NURBS discretiser
//! ([`cad_geometry::NurbsCurve::discretize`], the same routine the display and
//! the tessellator use) and the sample ring is measured with the exact
//! bulge-aware ring area (zero bulges). The result is therefore the **sampled
//! polygon's** area/perimeter/bbox/centroid, not the curve's; every run says so
//! with `massprop.approx_spline_region` and marks the perimeter `~`.
//!
//! * closed ⇒ the evaluated start and end points coincide within the session
//!   computation tolerance; an open spline is `massprop.open_spline`. A spline
//!   whose control net/knot vector cannot be evaluated is
//!   `massprop.spline_invalid` — never a silently defaulted curve (the display
//!   tessellator's clamped-uniform *fallback* is deliberately not reused here).
//! * the chord tolerance handed to the discretiser is
//!   `max(computation tolerance, control-net span · 1e-4)` and the sample count
//!   is capped, so a pathological spline cannot produce an unbounded ring. Both
//!   numbers are printed in the note.
//!
//! ## HATCH: net loop area, exact where the loops are exact
//!
//! The hatch's stored loops are the authority (the display fill is derived and
//! never measured):
//!
//! * every loop's **signed** area is its exact bulge-aware ring area
//!   ([`cad_geometry::measure_bulged_ring_area`]) signed by **nesting parity** —
//!   a loop inside an odd number of other loops is a hole — so islands subtract
//!   even when the source wrote them with the outer loop's own winding;
//! * the reported area is `|Σ signed loop area|`, the perimeter is the sum of
//!   the loops carrying the DXF `external` flag bit (`92 & 1`), the bounding box
//!   is the union of the exact bulged loop boxes and the centroid is the signed
//!   area-weighted loop centroid (the same analytic straight-edge +
//!   circular-segment moments the closed polyline uses);
//! * the import path samples every boundary edge into the loop's points and
//!   stores zero bulges (see `cad-connector-acadrust`'s `hatch_geometry`), so a loop
//!   whose `source_edges` carries anything other than `Line` is a **sampled**
//!   boundary: that hatch is reported as approximate
//!   (`massprop.approx_hatch_boundary`). A loop with no source edges is a
//!   polyline path, and its points/bulges are exact.
//!
//! Nothing here writes: both functions only return a [`super::MassRegion`].

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_geometry::{
    arbitrary_axis, measure_bulged_ring_area, polyline_length, AreaError, NurbsCurve,
    TessellationParams,
};

mod app_massprop_regions_ring_contains_point;
mod app_massprop_regions_spline_sample_cap;
pub(crate) use app_massprop_regions_ring_contains_point::{
    control_net_span, flatten_to_plane, hatch_refusal, ring_contains_point, spline_refusal,
};
pub(crate) use app_massprop_regions_spline_sample_cap::{
    mass_hatch_region, mass_spline_region, HatchLoopMetrics, SPLINE_MIN_SAMPLES, SPLINE_SAMPLE_CAP,
    SPLINE_SAMPLE_EXTENT_FRACTION,
};
