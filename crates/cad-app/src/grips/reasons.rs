//! The `grip.*` refusal constructors — one place per stable reason code.
//!
//! Split out of `grips/drag.rs` so that file stays well under the 1000-line cap
//! now that every handle family (LINE, CIRCLE, ARC, ELLIPSE, POLYLINE, SPLINE,
//! TEXT, INSERT, DIMENSION) has a drag rule. Nothing here decides anything: each
//! helper only formats one stable code with the detail the rule passes in, and the
//! reason codes themselves (and their documented meanings) live in the parent
//! module.
//!
//! [`super::REASON_DIMENSION_INCONSISTENT`] and
//! [`super::REASON_DIMENSION_DEGENERATE`] are raised by `grips/dimension.rs`,
//! which owns that family's wording; everything else is here.

//! ## Refusal reasons (English, stable, machine-matched)
//!
//! [`apply_grip`] refuses with an existing `CadError` variant whose message
//! **starts with** one of these codes:
//!
//! * [`REASON_UNSUPPORTED_KIND`] (`CadError::Unsupported`) — the geometry kind
//!   is on the refusal list above and exposes no grip model at all. The message
//!   names the DXF class.
//! * [`REASON_STALE_HANDLE`] (`CadError::InvalidInput`) — the [`GripId`] does
//!   not name a handle of **this** geometry: a `LINE` with a
//!   [`GripKind::Center`]/[`GripKind::Quadrant`]/[`GripKind::Point`]/[`GripKind::Vertex`]/[`GripKind::ControlPoint`]/[`GripKind::Insertion`]/[`GripKind::DefinitionPoint`]
//!   grip, an `AcDbCircle`/`AcDbArc` with a [`GripKind::Vertex`] grip, a
//!   `POLYLINE` with a non-vertex grip, a `SPLINE` with a non-control-point grip,
//!   a `TEXT`/`MTEXT` with a non-[`GripKind::Insertion`] grip, a block reference
//!   with a non-[`GripKind::Insertion`] grip, a `DIMENSION` with a
//!   non-[`GripKind::DefinitionPoint`] grip,
//!   or an `index` outside the handle range
//!   (`LINE` endpoint > 1, `LINE` midpoint ≠ 2, `CIRCLE`/`ELLIPSE` centre > 0,
//!   `CIRCLE`/`ELLIPSE` quadrant > 3, `ARC` centre > 0, `ARC` endpoint > 1,
//!   `POLYLINE` vertex ≥ the stored vertex count,
//!   `SPLINE` control point ≥ the stored control-point count, `POINT` > 0,
//!   `TEXT`/`MTEXT` insertion point > 0, block-reference insertion point > 0,
//!   `DIMENSION` definition point ≥ this subtype's handle count). It is
//!   also the refusal for **every** control-point id on an internally
//!   inconsistent spline definition, because such a spline exposes no handle at
//!   all. The caller is
//!   never trusted to have kept its id in sync with the geometry.
//! * [`REASON_ZERO_DISPLACEMENT`] (`CadError::InvalidInput`) — the drag would not
//!   change the geometry, so there is nothing to write. That is the target
//!   equalling the dragged handle's current position (endpoint, arc endpoint,
//!   point, midpoint, centre, quadrant, polyline vertex, spline control point,
//!   text insertion point, block-reference insertion point),
//!   and additionally:
//!   a quadrant target that already sits at the **stored** radius (its
//!   out-of-plane offset is ignored by the radius rule), an arc endpoint drag
//!   whose recomputed start/sweep are identical to the stored ones (an
//!   off-plane target along the same ray, which the angle rule ignores), an
//!   ellipse-quadrant drag whose measured distance equals the stored radius of
//!   that handle (the axis direction is fixed, so such a target changes nothing),
//!   and a
//!   vertex target whose x/y equal the stored vertex (the drag keeps the stored
//!   `z`, so a z-only difference changes nothing). It is an error, not a silent
//!   `Ok`: the command must skip the transaction (and therefore the undo entry).
//!   Equality is IEEE `==` (so `-0.0` equals `0.0`, and no tolerance is applied —
//!   a sub-tolerance drag is a real, tiny edit).
//! * [`REASON_DEGENERATE_RADIUS`] (`CadError::InvalidInput`) — a circle- or
//!   ellipse-quadrant drag whose in-plane distance from the centre is zero or
//!   non-finite (the target is the centre, or the target lies on the plane normal
//!   through it), or an ellipse-quadrant drag on a stored frame no in-plane radius
//!   can be derived from (non-finite/zero major axis, or a normal parallel to it).
//!   A radius cannot be `0` or `NaN`, and this model never clamps: it refuses by
//!   name.
//! * [`REASON_DEGENERATE_ARC`] (`CadError::InvalidInput`) — an arc-endpoint drag
//!   that has no in-plane direction (target at the centre or on the normal
//!   through it), that produces a non-finite sweep, or whose sweep lands within
//!   [`ARC_SWEEP_EPSILON`] of `0` or `2π`. The arc must keep an extent strictly
//!   inside `(0, 2π)`; the sweep is **refused by name, never clamped**.
//! * [`REASON_PARTIAL_ELLIPSE`] (`CadError::InvalidInput`) — an ellipse-quadrant
//!   id on a **partial** ellipse (one whose stored `|sweep|` is not a full turn).
//!   Such an entity exposes the centre grip only; the refusal names the reason
//!   instead of pretending the handle is stale, and it is checked in the handle
//!   identity position (before the target's finiteness), because no quadrant
//!   handle of that geometry exists to be validated.
//! * [`REASON_DEGENERATE_TRANSFORM`] (`CadError::InvalidInput`) — a block-reference
//!   insertion-point drag on a stored `Transform3` that carries a **non-finite**
//!   coefficient. The rigid rule keeps that coefficient (it only rewrites the
//!   translation column), and `cad-db` refuses a non-finite insert transform at
//!   commit, so writing it back would move the failure later and hide the cause. A
//!   **singular** (but finite) linear part is deliberately **not** refused: the
//!   rule needs no matrix inverse or decomposition, so a flattened instance still
//!   translates exactly and its linear part stays bit-identical.
//! * [`REASON_DIMENSION_INCONSISTENT`] (`CadError::InvalidInput`) — a
//!   `DIMENSION` whose [`DimensionDefinition::is_consistent`] fails: its subtype
//!   and point slots disagree, or a stored point is non-finite. Such a dimension
//!   exposes no handle at all (see `grips/dimension.rs`); both public constructors
//!   refuse such a definition, so reaching this refusal through a stored entity is
//!   a **bug signal**, and it is also what a mutated definition that stopped being
//!   consistent would report (replacing one point in place cannot do that).
//! * [`REASON_DIMENSION_DEGENERATE`] (`CadError::InvalidInput`) — a `DIMENSION`
//!   definition-point drag whose mutated definition no longer has a synthesizable
//!   display (a `Radial` `point_on_arc` moved onto the centre, an `Angular3Pt`
//!   `arc_point` moved onto the vertex, two angular lines driven parallel, an
//!   angular sector collapsed to `0` or `2π`, …), or whose synthesis would produce
//!   a non-finite measurement or an empty display. Refused by name, **never
//!   clamped**: no `NaN` group 42 and no empty display is ever stored.
//! * [`REASON_NON_FINITE_TARGET`] (`CadError::InvalidInput`) — the target has a
//!   `NaN` or infinite coordinate. Storing it would corrupt the entity, and the
//!   database refuses it at commit anyway; refusing here names the cause. The
//!   same code covers a midpoint translation that overflows `f64` (the inputs are
//!   finite but the translated endpoints are not), because the *result* would be
//!   an unstorable coordinate.
//!
//! The checks run in a fixed order: geometry kind, then handle identity (which
//! includes "this kind has no handle on this geometry at all", such as a
//! quadrant id on a partial ellipse), then the stored-geometry sanity the drag
//! rule needs (an internally inconsistent spline definition, a block reference's
//! non-finite placement), then target finiteness, then the drag's own
//! geometric refusals. "Already at the
//! handle" is checked before a drag's geometric rule, so a drag onto the handle
//! itself reports [`REASON_ZERO_DISPLACEMENT`] rather than a degenerate radius or
//! arc. An unsupported kind is therefore reported as
//! [`REASON_UNSUPPORTED_KIND`] even when the id would also be stale (there is no
//! handle of that kind to be stale *against*), while a supported kind with a
//! mismatched id is always [`REASON_STALE_HANDLE`].
//!

use super::{
    is_finite, REASON_DEGENERATE_ARC, REASON_DEGENERATE_RADIUS, REASON_DEGENERATE_TRANSFORM,
    REASON_NON_FINITE_TARGET, REASON_PARTIAL_ELLIPSE, REASON_STALE_HANDLE, REASON_UNSUPPORTED_KIND,
    REASON_ZERO_DISPLACEMENT,
};
use cad_domain::{CadError, CadResult, Point3};

/// A `grip.unsupported_kind` refusal naming the DXF class.
pub(super) fn unsupported_kind(class: &str) -> CadError {
    CadError::Unsupported(format!(
        "{REASON_UNSUPPORTED_KIND}: {class} exposes no grippable handle"
    ))
}

/// A `grip.stale_handle` refusal with the specific mismatch.
pub(super) fn stale_handle(detail: String) -> CadError {
    CadError::InvalidInput(format!("{REASON_STALE_HANDLE}: {detail}"))
}

/// A `grip.zero_displacement` refusal naming the handle that did not move.
pub(super) fn zero_displacement(handle: &str) -> CadError {
    CadError::InvalidInput(format!(
        "{REASON_ZERO_DISPLACEMENT}: the {handle} is already at the drag target"
    ))
}

/// A `grip.zero_displacement` refusal for a quadrant drag whose radius is
/// already stored (an off-plane target at the current radius).
pub(super) fn unchanged_radius(radius: f64) -> CadError {
    CadError::InvalidInput(format!(
        "{REASON_ZERO_DISPLACEMENT}: the AcDbCircle quadrant drag leaves the radius at {radius}"
    ))
}

/// A `grip.degenerate_radius` refusal naming the rejected radius.
pub(super) fn degenerate_radius(radius: f64) -> CadError {
    CadError::InvalidInput(format!(
        "{REASON_DEGENERATE_RADIUS}: the AcDbCircle quadrant drag yields radius {radius}; \
         a circle radius must be positive and finite (the centre is not moved by this handle)"
    ))
}

/// A `grip.degenerate_radius` refusal for an ellipse quadrant drag, naming the
/// cause (a measured radius or a stored frame that cannot yield one).
pub(super) fn degenerate_ellipse_radius(cause: &str) -> CadError {
    CadError::InvalidInput(format!(
        "{REASON_DEGENERATE_RADIUS}: the AcDbEllipse quadrant drag yields no usable in-plane \
         radius: {cause}; an ellipse semi-axis must be positive and finite (the centre and the \
         normal are not moved by this handle)"
    ))
}

/// A `grip.zero_displacement` refusal for an ellipse quadrant drag whose measured
/// radius is already stored (the axis direction never rotates).
pub(super) fn unchanged_ellipse_radius(radius: f64) -> CadError {
    CadError::InvalidInput(format!(
        "{REASON_ZERO_DISPLACEMENT}: the AcDbEllipse quadrant drag leaves the axis radius at \
         {radius}"
    ))
}

/// A `grip.partial_ellipse` refusal naming the quadrant handle that a partial
/// ellipse (elliptical arc) does not expose.
pub(super) fn partial_ellipse(index: u8) -> CadError {
    CadError::InvalidInput(format!(
        "{REASON_PARTIAL_ELLIPSE}: AcDbEllipse quadrant {index} is not a handle of a partial \
         ellipse; a stored parameter range that is not a full turn exposes the Center grip only"
    ))
}

/// A `grip.degenerate_arc` refusal naming the rejected sweep.
pub(super) fn degenerate_arc(handle: &str, sweep: f64) -> CadError {
    CadError::InvalidInput(format!(
        "{REASON_DEGENERATE_ARC}: the {handle} drag yields sweep {sweep}; an arc sweep must \
         stay finite and strictly inside (0, 2*pi) in its stored direction \
         (the centre, radius and normal are not moved by this handle)"
    ))
}

/// A `grip.degenerate_transform` refusal for a block reference whose stored
/// placement cannot be written back (a non-finite coefficient).
pub(super) fn degenerate_transform(cause: &str) -> CadError {
    CadError::InvalidInput(format!(
        "{REASON_DEGENERATE_TRANSFORM}: the AcDbBlockReference insert transform cannot be moved \
         rigidly: {cause}; a translation column rewrite keeps every other coefficient verbatim, \
         so the result would be an unstorable transform"
    ))
}

/// A `grip.non_finite_target` refusal for a finite input whose result overflows.
pub(super) fn overflowed(handle: &str) -> CadError {
    CadError::InvalidInput(format!(
        "{REASON_NON_FINITE_TARGET}: translating the {handle} produces a non-finite coordinate"
    ))
}

/// Refuse a target that could not be stored as a world point.
///
/// Exposed to the `GRIPSTRETCH` command so it can refuse a non-finite target
/// **before** it even reads the drawing, with the same code and message the drag
/// rule would produce.
pub(crate) fn finite_target(to: Point3) -> CadResult<()> {
    if is_finite(to) {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "{REASON_NON_FINITE_TARGET}: ({}, {}, {})",
            to.x, to.y, to.z
        )))
    }
}
