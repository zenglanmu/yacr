//! `PEDIT` (AutoCAD 2026): the typed polyline-option surface.
//!
//! AutoCAD's `PEDIT` picks one polyline and then shows an option prompt. This
//! build has **no in-command option prompt**, so the option is typed as part of
//! the command line and carried in [`crate::CommandPayload::PeditEdit`] (or the
//! legacy [`crate::CommandPayload::PeditOption`] for `CLOSE`/`OPEN`/`REVERSE`).
//!
//! ## Implemented options
//!
//! | option | input | write |
//! | --- | --- | --- |
//! | `CLOSE` / `OPEN` | one polyline | `closed` flag |
//! | `REVERSE` | one polyline (or the spline produced by `SPLINE`) | reversed points/bulges or control frame |
//! | `JOIN` | one open base polyline + touching LINE/ARC/open POLYLINE picks | appended segments; the joined entities are deleted |
//! | `FIT` | one open or closed polyline | tangent-continuous arc segments through every vertex |
//! | `SPLINE` | one open or closed polyline | the vertices as a clamped B-spline control frame |
//! | `DECURVE` | one polyline or a PEDIT-generated SPLINE | removes bulges / restores the (open or closed) control frame |
//! | `WIDTH <w>` | one or more polylines | the uniform `width` (centred on the vertices; `0` = hairline) |
//! | `EDIT NEXT <i>` / `EDIT PREVIOUS <i>` | one polyline | read-only vertex report (the marker move is the whole effect) |
//! | `EDIT INSERT <seg> <x> <y> [z]` | one polyline | one vertex inserted on the named segment; the curve's shape is preserved exactly |
//! | `EDIT MOVE <i> <x> <y> [z]` | one polyline | the named vertex moves; segment bulges are kept |
//! | `EDIT STRAIGHTEN <first> <last>` | one polyline | the interior vertices are removed and the merged segment is straight |
//! | `EDIT WIDTH <seg> <start> <end>` | one single-segment polyline | the representable per-vertex pair (`start == end`) as the uniform width |
//! | `UNDO` | no selection needed | applies the document undo step |
//!
//! ## `FIT`
//!
//! One circular arc per original segment, chosen so the end tangent of segment
//! `i` equals the start tangent of segment `i + 1` (the exact `bulge` rule:
//! start tangent `= chord − δ`, end tangent `= chord + δ`, `bulge = tan(δ/2)`).
//!
//! **Open**: the chain has one free end condition; this build declares it as
//! **δ₀ = 0** (the first tangent follows the first chord), so the fit is
//! deterministic and the first segment is straight.
//!
//! **Closed**: the ring has no free end, so the closing segment's turn closes the
//! cyclic tangent system `δᵢ + δᵢ₊₁ = turnᵢ` (indices modulo `n`) and the fit is
//! a tangent-continuous loop back to the start. For an odd vertex count the
//! cyclic system has exactly one solution; for an even count it is solvable only
//! when the alternating turn residual vanishes (a square or any equi-turning
//! ring), and the remaining one-parameter family is fixed by **minimising the
//! largest segment turn** (the most even arc radii); a ring whose turns cannot
//! close is refused by name (`pedit.fit_closure`), never emitted as a broken
//! loop.
//!
//! In both cases a vertex that would need `|δ| ≥ π/2` (a corner at or beyond a
//! half-turn arc) is refused by name (`pedit.fit_tangent`) rather than emitted
//! as a wrapped bulge. No fit vertices are inserted: the original vertices are
//! exactly the arc endpoints, so `DECURVE` restores the frame by clearing the
//! bulges (and keeps a closed ring closed).
//!
//! ## `SPLINE`
//!
//! The vertices become the **control polygon** of a clamped uniform polynomial
//! B-spline of degree `min(3, n − 1)` with unit weights. The curve passes
//! through the first and last vertex and is pulled toward, but not necessarily
//! through, the interior ones (an approximating, not interpolating, spline).
//!
//! **Closed**: the control frame repeats the first vertex at the end
//! (`P₀ … Pₙ₋₁ P₀`, degree `min(3, n − 1)` for `n` ring vertices) so the curve
//! starts and ends at `P₀` with a closed control polygon, and the stored SPLINE
//! also carries `closed: true` (DXF group 70 bit 1). `DECURVE` restores a closed
//! ring from the repeated control point of a unit-weight, clamped-uniform frame —
//! the marker it has always read, so legacy frames written without the flag still
//! restore; an open frame that happens to end where it starts is read as the
//! closed form (a declared ambiguity kept for compatibility).
//!
//! The stored entity is an exact `AcDbSpline` (the LWPOLYLINE model has no
//! spline-fit flag); the id, layer, space and draw order are kept and the type
//! key becomes `AcDbSpline`. `DECURVE` on such a spline restores its control
//! frame as a polyline with no bulges. Original bulges are not recoverable
//! (there is no fit-data storage), which is a declared divergence.
//!
//! `SPLINE <precision>` accepts AutoCAD's 0–99 prompt. The value is validated
//! and echoed in the diagnostic but is geometrically inert: the result is an
//! exact B-spline, not a tessellation.
//!
//! ## `JOIN`
//!
//! The **first** selected entity is the base polyline; the remaining picks are
//! welded at either end. Endpoints must **touch** (within
//! [`super::join::join_tolerance`]); this build has no fuzz-distance prompt, so
//! there is no gap bridging. LINEs and ARCs become polyline segments (an ARC
//! becomes one bulge, so it must lie in the +Z plane), open POLYLINEs are
//! appended/reversed as needed, and a **SPLINE** pick is tessellated with the
//! same declared tolerance as the `PEDITACCEPT` conversion (control extent·1e-4,
//! 8–4096 segments) before it is chained — the only approximating path, reported
//! in the JOIN label. Closed sources, a closed base, another layer or another
//! space are named refusals.
//!
//! ## `Edit vertex`
//!
//! AutoCAD's sub-menu is interactive: a marked vertex moves with Next/Previous
//! and every action applies to the mark. This build has no in-command marker
//! state, so the typed form names the vertex (and point) explicitly
//! ([`crate::command_payload::PeditVertexAction`]): one action per command line.
//!
//! * `NEXT`/`PREVIOUS <i>` report the neighbouring vertex (wrapping on a closed
//!   ring, staying on the end vertex for an open one) as the named no-op
//!   `pedit.vertex_report`: no transaction, no revision bump;
//! * `INSERT <seg> <x> <y> [z]` inserts the projection of the typed point on the
//!   named segment. Only an **on-curve** insert is exact (a bulged segment splits
//!   into two sub-arcs of the same circle); a point that projects onto another
//!   segment is refused (`pedit.vertex_insert_off_segment`), never clamped;
//! * `MOVE <i> <x> <y> [z]` moves one vertex and keeps the adjacent segment
//!   bulges (a bulge is defined by its endpoints); a move onto a neighbour or off
//!   the +Z plane of a bulged polyline is refused;
//! * `STRAIGHTEN <first> <last>` removes the vertices strictly between the two
//!   and makes `first → last` straight;
//! * `TANGENT` reports on data this build does not model (a stored fit
//!   tangent) and is a stable named refusal. `WIDTH <seg> <start> <end>` writes
//!   the per-vertex pair only in its representable case: a `start == end` pair
//!   on a **single-segment** polyline, where the pair is exactly the stored
//!   uniform width. A taper (`start != end`) or a per-segment width that would
//!   differ from the other segments stays a named refusal
//!   (`pedit.vertex_width_unsupported`) because the entity model stores one
//!   width per polyline, never a taper.
//!
//! ## `PEDITACCEPT` conversion
//!
//! `PeditEditCommand::convert` is the typed answer to AutoCAD's
//! "Object selected is not a polyline. Do you want it to turn into one?"
//! prompt. `true` converts a single LINE/ARC/SPLINE to a polyline before the
//! option runs (LINE exact, ARC exact in the +Z plane, SPLINE adaptively
//! tessellated); `false` keeps the `pedit.not_polyline` refusal. There is no
//! dialog and no new UI parameter: the answer is part of the typed payload, so
//! the command line / host adapter still needs wiring to set it.
//!
//! ## Named refusals (nothing is written)
//!
//! `pedit.needs_option`, `pedit.payload`, `pedit.selection`,
//! `pedit.join.selection`, `pedit.not_addressable`, `pedit.not_polyline`,
//! `pedit.too_few_vertices`, `pedit.fit_plane`, `pedit.fit_degenerate`,
//! `pedit.fit_tangent`, `pedit.fit_closure`, `pedit.spline_precision`,
//! `pedit.decurve_spline`,
//! `pedit.width_invalid`, `pedit.ltype_gen_unsupported`,
//! `pedit.edit_vertex_needs_action`,
//! `pedit.vertex_out_of_range`, `pedit.vertex_invalid_point`,
//! `pedit.vertex_projection_failed`, `pedit.vertex_insert_off_segment`,
//! `pedit.vertex_coincident`, `pedit.vertex_range`, `pedit.vertex_plane`,
//! `pedit.vertex_tangent_unsupported`, `pedit.vertex_width_invalid`,
//! `pedit.vertex_width_needs_args`, `pedit.vertex_width_unsupported`,
//! `pedit.undo_empty`, plus the `pedit.join.*` chain refusals. `LTYPE GEN`
//! (`plinegen`) and the vertex `TANGENT` (stored fit tangent) remain capability
//! gaps. Per-vertex start/end width is written only where it collapses to the
//! stored uniform width; a real taper is refused by name, never averaged.
//!
//! Every real change is **one transaction / one undo step**. A named no-op
//! (`pedit.already_closed`, `pedit.already_open`, `pedit.already_decurved`,
//! `pedit.width_unchanged`, `pedit.vertex_width_unchanged`, `pedit.vertex_report`,
//! `pedit.vertex_unchanged`, `pedit.vertex_already_straight`) opens no
//! transaction and bumps no revision.

#![allow(unused_imports, unused_macros)]
use super::join::{join_tolerance, PolylinePiece};
use super::polyline_curve::PolylineCurve;
use super::*;
use crate::command_payload::{
    PeditEditCommand, PeditEditOption, PeditVertexAction, PeditVertexCommand,
};
use crate::PeditOption;
use cad_geometry::clamped_uniform_knots;

// The pure curve planners (conversion, fit, spline-form recognition) live in
// their own file so this one stays inside the code-size limit; they are a
// private helper of THIS module, not a second option surface.
#[path = "pedit_curves.rs"]
mod curves;
// The multi-selection `WIDTH` write lives in its own file so this module stays
// inside the code-size limit; it is a private helper of PEDIT, not an option
// surface.
#[path = "pedit_width.rs"]
mod width;
use curves::{
    convert_to_polyline, fit_bulges, fit_bulges_closed, pedit_spline_restore, reverse_spline,
};

// The `Edit vertex` sub-menu planner lives in its own file (code-size limit); it
// is a private helper module of this option surface.
#[path = "pedit_vertex.rs"]
mod vertex;
use vertex::plan_vertex;
mod pedit_request;
mod plan_join;
mod refusal;
pub(crate) use pedit_request::{plan_close_open, plan_reverse};
pub(crate) use plan_join::{plan_decurve, plan_fit, plan_join, plan_spline};
pub(crate) use refusal::{invalid, join_pieces, refusal, unchanged, unsupported, v1_option, Plan};
