//! Contract test for a **kernel-produced round fillet** in this crate's neutral
//! B-rep (ADR-0036 P2.1c-2, first slice).
//!
//! The pinned kernel records a round as `Surface::Cylinder` (a previous pin wrote
//! the same face as a zero-slope `Surface::Cone`, which `record::surface` still
//! reclassifies) plus a rational NURBS net. That label maps to
//! [`BrepSurface::Cylinder`], so a round the kernel produced lifts, measures and
//! booleans through the existing trimmed-side path. This file pins, against the
//! real kernel:
//!
//! 1. the blend's own record: face count, **label census** (`cylinder` for a round,
//!    `blend` for a G² round at this pin), the presence and shape of `Face.nurbs`
//!    (3×2, knots, degrees, weights `[1, 1, √2⁄2, √2⁄2, 1, 1]`) and the loop
//!    families;
//! 2. `Body::mass_properties(1e-6)` against the closed form
//!    `V = 1 − (1 − π/4)·r²` for one full-length edge of a unit cube, at
//!    r = 0.1 / 0.25 / 0.49;
//! 3. the neutral model's behaviour on that body: mass properties and a boolean
//!    through [`SolidModeler`], including the cylinder face the four faces of the
//!    round become, and the volume of the result;
//! 4. the two mappings that stay refused — the round's **net** as
//!    [`BrepSurface::Nurbs`] (no exact pcurve of a circle on a spline surface) and
//!    a neutral **cone with no slope** written back out (the record writer still
//!    needs a slope); the second documents why the reader keeps its zero-slope
//!    cone compatibility mapping for records written by older pins.
//!
//! # What this file cannot do
//!
//! `record::from_record` is crate-private, so the reader is reached the only way a
//! caller reaches it: through an operation that returns a body. The walk below
//! (`record` → neutral body) therefore restates the reader — bounded region, face
//! shells, oriented faces, literal loops — with the surface mapping the reader
//! performs, and the boolean at the end is the **real** reader's output, asserted
//! face-for-face. The mapping itself (`Cone { half_angle: 0.0 }` → `Cylinder`) is
//! pinned by unit tests next to it in `src/record/surface.rs`.
//!
//! # Evidence boundary
//!
//! Linux x86-64, the pinned kernel (`solidcore` `55ae49e`), no mock. No GPU, no
//! pixels, no platform other than Linux (ADR-0036). The volume tolerances are the
//! relative accuracy the mass-properties operation is *asked* for (`1e-6`), which
//! the kernel estimates rather than bounds; the pinned absolute values below are
//! measurements of this pin.

#![allow(unused_imports, unused_macros)]
use cad_domain::{
    BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell, BrepSurface, DocumentId, Point3, TaskStamp,
};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidEdgeSelector, SolidOperation, SolidOutcome, SolidRequest,
};
use cad_kernel_solidcore::{
    box_brep, SolidCoreModeler, EDGE_NOT_FOUND, LIFT_UNSUPPORTED, PCURVE_NOT_EXACT,
};
use solidcore_ops::{blend_ordered, make_box, Blend, BlendOptions, Body, Corners};
use solidcore_record::brep::{Brep as Record, Curve, Loop, OrientedEdge, Shell, Surface};

#[path = "fillet/fillet_a_kernel_round_lifts_measures_and_booleans_throu.rs"]
mod fillet_a_kernel_round_lifts_measures_and_booleans_throu;
#[path = "fillet/fillet_a_round_on_one_unit_cube_edge_is_a_cylinder_with.rs"]
mod fillet_a_round_on_one_unit_cube_edge_is_a_cylinder_with;
#[path = "fillet/fillet_r.rs"]
mod fillet_r;
pub(crate) use fillet_a_kernel_round_lifts_measures_and_booleans_throu::{
    a_kernel_round_lifts_measures_and_booleans_through_the_neutral_model,
    a_neutral_cone_with_no_slope_cannot_be_written_back,
    carrying_the_round_as_its_net_is_still_refused,
};
pub(crate) use fillet_a_round_on_one_unit_cube_edge_is_a_cylinder_with::{
    a_blend_label_appears_only_for_the_curvature_round_at_this_pin,
    a_curvature_round_is_a_blend_label_with_its_net_in_face_nurbs,
    a_round_on_one_unit_cube_edge_is_a_cylinder_with_a_rational_net,
    other_round_sizes_build_and_match_the_same_closed_form,
};
pub(crate) use fillet_r::{
    assert_closed_form, assert_pinned, canonical_cycle, census, closed_form, cross, curve_label,
    label, loop_families, net, neutral, neutral_curve, p, point_of, reader_surface, refusal,
    rounded_cube, run, unit, volume, with_round_as_net, Blended, ACCURACY, R, SIDE,
};
