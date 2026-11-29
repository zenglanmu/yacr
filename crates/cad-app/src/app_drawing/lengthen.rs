//! `LENGTHEN`: change the length of one selected curve, measured from the end
//! **nearest the pick point**.
//!
//! The capture is the one-selected-curve shape
//! ([`crate::draw_tool::DrawToolKind::Lengthen`]) plus **one pick** for the
//! static modes: the selected curve is the whole target and the pick chooses
//! which end moves (the static modes travel through [`CommandPayload::Points`]
//! with exactly one point; the legacy `Lengthen { refs }` payload without a pick
//! keeps the historical "move the end" behaviour). The mode + amount are the
//! session typed channel ([`crate::draw_tool::ToolParameter::LengthenMode`] —
//! `0` Delta / `1` Percent / `2` Total — and
//! [`crate::draw_tool::ToolParameter::LengthenValue`], finite and non-zero).
//!
//! ## Modes
//!
//! | mode | LINE / open polyline / open spline | ARC / elliptical arc |
//! | --- | --- | --- |
//! | `0` Delta (`DE`) | `new = old + value` (negative shortens) | new arc length `old + value` |
//! | `1` Percent (`PER`) | `new = old · value / 100` | new arc length `old · value / 100` |
//! | `2` Total (`TOT`) | `new = value` (the absolute length) | `value` is the **included angle in degrees** |
//! | Dynamic (`DY`) | the picked new end point, projected onto the line (spline: onto the end tangent beyond the end, onto the curve in front of it) | the picked new end point, projected radially onto the arc |
//!
//! The dynamic mode is accepted through the existing typed `Points` payload with
//! exactly two points (`pick`, `new_end`) and the selection taken from the
//! session. The first point is the object pick; the second point's projection is
//! the new end, and the end nearest that point is the one that moves. The
//! interactive capture switches to this two-pick shape when the session
//! `lengthenMode` parameter is `3` (Dynamic).
//!
//! ## Endpoint rule
//!
//! `DE`/`PER`/`TOT` move the endpoint **nearest the pick point** (or, without a
//! pick, the historical far end): a LINE's `end` or `start`, an ARC's far or
//! near end, an open polyline's or spline's nearer end. The other endpoint is
//! kept fixed and the new length is measured from it. A negative Delta shortens
//! toward the kept end; it never flips the curve through it (a non-positive new
//! length is a refusal). Dynamic mode may move either end, because the picked
//! new-end point decides which end is nearer.
//!
//! An ARC's new sweep is `sign(old_sweep) · new_length / radius`. A sweep beyond
//! one full turn is `lengthen.sweep_overflow` (never wrapped or clamped), while a
//! sweep of **exactly** one turn is accepted and stays an `Arc` (this build does
//! not silently convert it into a `Circle`).
//!
//! ## Supported objects
//!
//! LINE, ARC, **open** LWPOLYLINE (length along the polyline; extending appends
//! a straight tangent segment at the moving end, trimming splits at the new
//! endpoint and preserves the bulges), elliptical arc (`Ellipse` with
//! `sweep < 1 turn`; length/angle semantics exactly like ARC), and **open**
//! SPLINE. Closed polylines, circles, full ellipses and closed SPLINE frames are
//! refused as `lengthen.closed` / `lengthen.closed_spline`.
//!
//! ### Open SPLINE: exact shrink, stated tangent extension
//!
//! Shortening a SPLINE stays **exact**: the kept piece is the source's own
//! sub-curve (`cad_geometry` knot insertion + truncation, no re-fit). Growing one
//! has no canonical answer (a NURBS curve is defined by its knot vector), so it
//! uses one **declared policy** (`app_drawing/lengthen/spline_extend.rs`): the
//! moving end continues along its own **unit end tangent** for exactly the
//! requested growth `d = new − old`, stored as **one extra clamped knot span**
//! whose control points `E, E + d/p·T, …, E + d·T` are collinear. Consequences,
//! stated rather than hidden:
//!
//! * every stored control point, weight and interior knot is unchanged and the
//!   joint keeps multiplicity `degree + 1`, so the old span is reproduced exactly;
//! * the new end is exactly `E + d·T` and the tail is exactly `d` long;
//! * the tail is **straight**: the joint is C0/G1 but the extension does **not**
//!   continue the spline's curvature (curvature is 0 on the tail) and the curve is
//!   never refitted or re-interpolated;
//! * the "old" length of a SPLINE is a sampled polyline estimate
//!   (chord height `extent × 1e-3`, ≤ 256 segments), so the growth is exact while
//!   the resulting **total** is `old + d` only to that estimate's error.
//!
//! A closed SPLINE frame (first control point == last) has no end to move:
//! `lengthen.closed_spline`. An unclamped moving end (appending a span would
//! change the existing curve), a zero/non-finite end tangent, a non-positive
//! growth and an invalid resulting definition are `lengthen.spline_unclamped`,
//! `lengthen.spline_degenerate_tangent`, `lengthen.non_positive` and
//! `lengthen.spline_extension_failed`.
//!
//! ## Transaction shape
//!
//! Every refusal happens **before** `begin_drawing_transaction`, so a refused
//! LENGTHEN writes nothing: no revision bump, no `ChangeSet`, no undo entry. A
//! result that does not change the curve reports `lengthen.unchanged` and also
//! opens no transaction. On success the **same entity id** is updated with
//! `staged.update_entity` in one transaction / one undo step (layer, space, draw
//! order and `type_key` are preserved); the committed row is read back so the
//! undo patch carries the exact stored value. Work-only through
//! [`crate::CommandId::Lengthen`].

#![allow(unused_imports, unused_macros)]
use super::trim_curves::{cut_tolerance, norm_tau};
use super::*;

mod curves;
mod spline_extend;
use curves::{lengthen_ellipse, lengthen_polyline, lengthen_spline};

mod lengthen_geometry;
mod tau;
pub(crate) use lengthen_geometry::{
    arc_point, dynamic_arc, dynamic_line, lengthen_geometry, new_line_length, signed_sweep,
};
pub(crate) use tau::{
    error_detail, kind_name, lengthen_settings, refusal, LengthenMode, LengthenSettings,
    MODE_DYNAMIC, TAU,
};
