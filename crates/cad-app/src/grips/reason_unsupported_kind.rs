//! ## Hit-testing rule
//!
//! [`grip_hit`] returns the **closest** handle whose Euclidean world distance to
//! `world` is `<= tolerance`. Candidates are visited in a fixed order — the
//! entities in the order the caller supplied them, and within one entity its
//! grips in list order (see the table: for a `LINE` `start`, `end`, midpoint; for
//! a `CIRCLE` the centre and then quadrants 0..=3; for an `ARC` the centre and
//! then endpoint 0 = start, endpoint 1 = end; for an `ELLIPSE` the centre and then
//! quadrants 0..=3 when it is a full ellipse; for a `POLYLINE` the vertices in
//! stored order; for a `SPLINE` the control points in stored order; for a
//! `TEXT`/`MTEXT` the single insertion point; for a `DIMENSION` its definition
//! points in the per-subtype order above, ending with the text middle point) — and a
//! candidate replaces the current winner only when it is
//! **strictly** closer.
//!
//! [`grip_hit_planar`] is the **plan-view** variant the host uses: the same
//! ordering, tie-break and finiteness refusals, but the distance is measured in
//! x/y only. A pointer resolves through the viewport's `screen_to_world`, which
//! returns a point on the work plane (`z = work_plane.origin.z`); measuring 3D
//! distance against that point would miss every grip whose own `z` differs, so
//! a line at another elevation would be un-grippable in the very view that shows
//! it. Ignoring `z` is the plan-view rule, **not** 3D grip editing: moving a
//! handle in `z` is NOT IMPLEMENTED and the host keeps the dragged handle's own
//! `z` in the target it commits.
//!
//! **Tie-break rule:** on an exact distance tie the winner is the **first**
//! candidate in that iteration order, i.e. the earliest entity of the input and,
//! within one entity, the earlier entry of the list — which is the lower `index`
//! inside one kind, and the earlier kind in the table's order (`Endpoint` before
//! `Midpoint` for a `LINE`, `Center` before every `Quadrant` for a `CIRCLE` or a
//! full `ELLIPSE`, `Center` before `Endpoint` `0` before `Endpoint` `1` for an
//! `ARC`). For a
//! `POLYLINE` the list is the stored vertex order, so the lower vertex index wins
//! a tie; for a `SPLINE` it is the stored control-point order, so the lower
//! control-point index wins a tie and a query exactly at a control point is that
//! control point's hit (it is strictly closer than every other one). This is
//! deterministic and is pinned by contract tests. Note that the
//! midpoint is usually *nearer* than the endpoints, so a query at the midpoint is
//! a midpoint hit, not a tie: a tie between `start` and the midpoint needs a
//! query at a quarter of the line's length.
//!
//! A non-finite `world`, a non-finite or negative `tolerance`, and a stored
//! position at a non-finite coordinate never hit (nothing is fabricated from a
//! `NaN` comparison).
//!
//! ## Command-level reason (the one code this module does not raise itself)
//!
//! [`REASON_TARGET_MISSING`] belongs to the same `grip.*` vocabulary but is
//! raised by the command (`crate::app_drawing::grip`), never by this module: a
//! [`GripId`] names an entity, and this module only ever sees one entity's
//! geometry, so it cannot report that the entity is gone. It is declared here so
//! every `grip.*` code has one authority.

//! ## Explicit refusal list (no marker, no hit)
//!
//! `MULTILEADER` (its annotation text is not addressed through a text
//! insertion-point handle here), `HATCH`, `IMAGE`/`MASK`, and
//! opaque/compound geometry (`Opaque`, `Compound`, `Mesh`, `Shape`). `TEXT`/
//! `MTEXT` is **no longer** on this list: it exposes one [`GripKind::Insertion`]
//! grip at the stored insertion point (see above). **`INSERT` is no longer on this
//! list either**: a block reference exposes one [`GripKind::Insertion`] grip at its
//! insertion point and drags rigidly (see above) — but grips for block **members**
//! (instance paths), for block **attributes** and for points **inside** a block are
//! **NOT IMPLEMENTED**. `ELLIPSE` is **no longer** on
//! this list: a full ellipse exposes centre + quadrant handles (see the drag
//! rules), and a partial (elliptical-arc) ellipse exposes the centre grip only,
//! with quadrant ids refused by [`REASON_PARTIAL_ELLIPSE`]. `SPLINE` is **no
//! longer** on this list either: it exposes one [`GripKind::ControlPoint`] per
//! stored control point (see above). **`DIMENSION` is no longer on this list
//! either**: it exposes one [`GripKind::DefinitionPoint`] grip per stored DXF
//! definition point plus one for the text middle point (see above), and a drag
//! re-synthesizes the display from the mutated definition. The dimension stays
//! **non-associative** by design — moving the geometry it measures does not move
//! it — which is a property of the entity, not of its handle set.
//!
//! A **width**, **rotation**, **height**, **attachment** (alignment) and
//! **tangent** grip are **NOT IMPLEMENTED**.
//! They are not modelled as [`GripKind`] variants either: a variant that always
//! yields an empty vector or an error would be a placeholder pretending to be a
//! capability. A later lane that implements one of them adds its variant **and**
//! its drag rule together (as this lane did for [`GripKind::Vertex`] and, for the
//! stored text insertion point and the block-reference insertion point,
//! [`GripKind::Insertion`]).
//!

#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable reason code: the geometry kind exposes no grip model.
pub const REASON_UNSUPPORTED_KIND: &str = "grip.unsupported_kind";
/// Stable reason code: the [`GripId`] does not name a handle of this geometry.
pub const REASON_STALE_HANDLE: &str = "grip.stale_handle";
/// Stable reason code: the drag would not change the geometry.
pub const REASON_ZERO_DISPLACEMENT: &str = "grip.zero_displacement";
/// Stable reason code: the drag target is not a finite world point.
pub const REASON_NON_FINITE_TARGET: &str = "grip.non_finite_target";
/// Stable reason code: a quadrant drag yields a zero or non-finite radius.
pub const REASON_DEGENERATE_RADIUS: &str = "grip.degenerate_radius";
/// Stable reason code: an arc-endpoint drag would collapse the arc's sweep.
pub const REASON_DEGENERATE_ARC: &str = "grip.degenerate_arc";
/// Stable reason code: a quadrant id on a **partial** ellipse (an elliptical arc).
pub const REASON_PARTIAL_ELLIPSE: &str = "grip.partial_ellipse";
/// Stable reason code: a block reference's stored placement is not finite.
pub const REASON_DEGENERATE_TRANSFORM: &str = "grip.degenerate_transform";
/// Stable reason code: a dimension definition is self-contradictory (its subtype
/// and point slots disagree, or a stored point is non-finite).
///
/// Both public `DimensionGeometry` constructors refuse such a definition, so this
/// is a **bug signal** for a stored entity: it also covers a mutated definition
/// that stopped being consistent, which no single-point replacement can cause.
pub const REASON_DIMENSION_INCONSISTENT: &str = "grip.dimension_inconsistent";
/// Stable reason code: a dimension definition-point drag leaves no synthesizable
/// display (or a non-finite measurement / an empty display).
///
/// The mutated definition is never clamped into something storable: a `NaN`
/// group 42 or an empty display would be silent corruption.
pub const REASON_DIMENSION_DEGENERATE: &str = "grip.dimension_degenerate";
/// Stable reason code: the addressed entity does not exist in the drawing.
///
/// Raised by the `GRIPSTRETCH` command (`crate::app_drawing::grip`), which is the
/// only place that can know an entity id stopped resolving; see the module doc.
pub const REASON_TARGET_MISSING: &str = "grip.target_missing";
/// The angular slack that makes a recomputed arc sweep degenerate.
///
/// `1e-9` rad is the same slack the tessellator (`cad-geometry/src/tessellate.rs`)
/// and the representation provider use to call an existing sweep "full"; it is
/// reused here so "the arc vanished / became the whole circle" has one threshold
/// in the codebase. A sweep inside it is refused, never clamped.
pub const ARC_SWEEP_EPSILON: f64 = 1e-9;
/// A draggable handle of one entity.
///
/// The variants are exactly the handles the drag rules above implement; see the
/// module doc for the deliberate absence of width/rotation/height/attachment/
/// tangent kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GripKind {
    /// An endpoint: a `LINE`'s start/end, or an `ARC`'s start (`index` 0) and end
    /// (`index` 1) point.
    Endpoint,
    /// The midpoint of a straight line (`LINE` only); dragging translates the
    /// whole line by `to - midpoint`.
    Midpoint,
    /// The centre of a circle, an arc or an ellipse; dragging moves the entity
    /// rigidly.
    Center,
    /// A quadrant point of a circle, or an axis point of a **full** ellipse
    /// (`index` `0..=3`); dragging sets the corresponding radius to the in-plane
    /// distance from the centre to the target. A partial ellipse (an elliptical
    /// arc) exposes no quadrant handle.
    Quadrant,
    /// A stored vertex of a polyline (`POLYLINE`/`LWPOLYLINE` only, `index` = the
    /// vertex index in stored order); dragging moves that one vertex in x/y and
    /// keeps its own `z`, leaving the other vertices and every bulge untouched.
    Vertex,
    /// A stored control point of a NURBS spline (`SPLINE` only, `index` = the
    /// control-point index in stored order). A control point belongs to the curve
    /// **definition** and is generally **not on** the drawn curve; dragging it
    /// redefines that one entry and keeps `degree`/`knots`/`weights` bit-identical,
    /// so the drag reshapes the curve as a different NURBS — it never re-fits it,
    /// and the curve stops passing through the points it used to pass through.
    ControlPoint,
    /// The position of a point entity (`POINT` only).
    Point,
    /// The **insertion point** of an entity that is placed by an anchor
    /// (`index` 0): a `TEXT`/`MTEXT`'s stored `position`, or a block reference's
    /// transformed block-space origin. For a text, dragging sets `position` to the
    /// target and leaves `text`, `style`, `height`, `rotation`, `font`, `h_align`,
    /// `v_align` and `wrap_width` bit-identical, so alignment and rotation never
    /// move the handle. For a block reference, dragging moves the instance
    /// **rigidly**: only the placement's translation column changes, so rotation,
    /// scale, mirror and `block` stay bit-identical — a drag never rotates or
    /// scales a block. It is deliberately **not**
    /// [`GripKind::Point`]: that kind is the `POINT` entity's own handle, and
    /// sharing it would leave [`REASON_STALE_HANDLE`] unable to tell a text or a
    /// block reference from a point entity.
    Insertion,
    /// A stored DXF **definition point** of a dimension, or the dimension's stored
    /// text middle point (group 11). `index` is the position in the documented
    /// per-subtype order (see the handle table): for a `Linear`/`Aligned`
    /// dimension `0` = `first`, `1` = `second`, `2` = `dimension_line`, `3` =
    /// `text_middle`; a `Radial` one has `0` = `center`, `1` = `point_on_arc`,
    /// `2` = `text_middle`; and so on for `Angular2Ln`, `Angular3Pt` and
    /// `Ordinate`. Dragging replaces that one stored point and **re-synthesizes**
    /// the display with the entity's own style and text override, so `kind`,
    /// `text_rotation`, `normal`, `style_name` and `style` are preserved and every
    /// other point is bit-identical. `leader_length` and `text_rotation` are
    /// scalars and are **not** handles. It is deliberately **not**
    /// [`GripKind::Endpoint`] or [`GripKind::Insertion`]: sharing another kind
    /// would leave [`REASON_STALE_HANDLE`] unable to tell a dimension's handle from
    /// a line endpoint or a text insertion point.
    DefinitionPoint,
}
/// The four circle/ellipse quadrant handles, in documented `index` order.
///
/// Each entry picks one axis of the entity's own plane frame (`0` = the first
/// axis, `1` = the second axis) and a sign, i.e. `0` = `+axis0`, `1` = `+axis1`,
/// `2` = `-axis0`, `3` = `-axis1`. For a circle the frame is
/// `cad_geometry::arbitrary_axis`, so a `+Z` circle reads `+X`, `+Y`, `-X`, `-Y`;
/// for an ellipse the frame is its stored `(unit major, unit minor)` axes, so the
/// same order reads `+major`, `+minor`, `-major`, `-minor`.
pub(crate) const QUADRANT_DIRECTIONS: [(u8, f64); 4] = [(0, 1.0), (1, 1.0), (0, -1.0), (1, -1.0)];
/// The identity of one handle: which entity, which kind of handle, which one.
///
/// `index` is the handle's ordinal **within its kind**, in a documented order:
/// for a `LINE`, `0` is `start`, `1` is `end` and `2` is the midpoint; for a
/// `CIRCLE`/`ELLIPSE`, `0` is the centre and the quadrants are `0..=3`; for an
/// `ARC`, `0` is the centre, `Endpoint` `0` is the start point and `Endpoint` `1`
/// the end point; for a `POLYLINE`, a `Vertex` `index` is the **stored** vertex
/// index (`u8`, so only vertices `0..=255` can be addressed); for a `SPLINE`, a
/// `ControlPoint` `index` is the **stored** control-point index (`u8`, so only
/// control points `0..=255` can be addressed); for a `TEXT`/`MTEXT`, `0` is the
/// stored insertion point; for a block reference (`INSERT`), `0` is the placement's
/// insertion point (the transformed block-space origin); for a `DIMENSION`, a
/// `DefinitionPoint` `index` is the position in that subtype's documented order
/// (the DXF definition points, then the text middle point); for a `POINT`, `0`
/// is the position. The id is a caller-held reference into geometry that may have
/// changed since it was read, so [`apply_grip`] re-validates it against the
/// geometry it is handed instead of trusting it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GripId {
    pub entity: EntityId,
    pub kind: GripKind,
    pub index: u8,
}
/// A handle plus the world position it names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grip {
    pub id: GripId,
    /// The stored handle position (a line midpoint is the exact f64 midpoint of
    /// the two stored endpoints; a block reference's insertion point is the
    /// translation column of its placement).
    pub position: Point3,
}
/// Hit-test a world position against the handles of `entities`.
///
/// Returns the closest handle within `tolerance` world units, or `None`. A
/// candidate must satisfy `distance <= tolerance` (so a handle exactly at the
/// tolerance is hit, and `tolerance == 0.0` only hits an exactly coincident
/// handle). Entities that expose no grips are skipped. Ties are broken by the
/// documented iteration order: the **earliest entity of the input** wins, and
/// within one entity the **earlier grip of the list** wins (a candidate must be
/// strictly closer to replace the current winner).
///
/// A non-finite `world`, a non-finite or negative `tolerance`, and a stored
/// handle position at a non-finite coordinate are all non-hits.
#[must_use]
pub fn grip_hit<'a>(
    entities: impl IntoIterator<Item = &'a DbEntity>,
    world: Point3,
    tolerance: f64,
) -> Option<Grip> {
    if !is_finite(world) || !tolerance.is_finite() || tolerance < 0.0 {
        return None;
    }
    let mut best: Option<(f64, Grip)> = None;
    for entity in entities {
        for grip in grips_for_entity(entity) {
            let distance = distance(world, grip.position);
            // Written as an explicit NaN guard so a `NaN` distance (a
            // non-finite stored coordinate) cannot pass the filter.
            if distance.is_nan() || distance > tolerance {
                continue;
            }
            match best {
                // Strictly closer only: the earlier candidate keeps an exact
                // tie, which is the documented tie-break.
                Some((best_distance, _)) if distance >= best_distance => {}
                _ => best = Some((distance, grip)),
            }
        }
    }
    best.map(|(_, grip)| grip)
}
/// Hit-test a **plan-view** world position against the handles of `entities`.
///
/// Identical to [`grip_hit`] — same candidate iteration order, same
/// "strictly closer wins" replacement rule (so an exact tie still goes to the
/// earliest entity of the input and, within one entity, to the earlier grip of
/// the list), same `distance <= tolerance` predicate and same finiteness
/// refusals — with **one** difference: the distance is measured in the x/y plane
/// only, so the `z` coordinates of `world` and of the handle are ignored.
///
/// This is the documented **plan-view** hit rule for a pointer: the host
/// resolves a pointer through the viewport's `screen_to_world`, which always
/// returns a point on the work plane (`z = work_plane.origin.z`). A 3D distance
/// against that point would miss every grip at another elevation (a `LINE` drawn
/// at `z = 5` would be un-grippable in the plan view that displays it), so the
/// plan-view rule deliberately measures what the user is aiming at on screen.
///
/// It is **not** 3D grip editing: dragging a handle in `z` is NOT IMPLEMENTED.
/// The host keeps the dragged handle's own `z` in the target it commits, so a
/// plan-view drag never changes an entity's elevation.
///
/// A non-finite `world`, a non-finite or negative `tolerance`, and a stored
/// handle position at a non-finite coordinate (any of `x`, `y`, `z`) are
/// non-hits. The explicit stored-position check is required here because an
/// ignored `NaN` `z` would otherwise not poison the planar distance.
#[must_use]
pub fn grip_hit_planar<'a>(
    entities: impl IntoIterator<Item = &'a DbEntity>,
    world: Point3,
    tolerance: f64,
) -> Option<Grip> {
    if !is_finite(world) || !tolerance.is_finite() || tolerance < 0.0 {
        return None;
    }
    let mut best: Option<(f64, Grip)> = None;
    for entity in entities {
        for grip in grips_for_entity(entity) {
            if !is_finite(grip.position) {
                continue;
            }
            let distance = planar_distance(world, grip.position);
            if distance.is_nan() || distance > tolerance {
                continue;
            }
            match best {
                // Strictly closer only: an exact tie keeps the earlier candidate,
                // exactly like `grip_hit`.
                Some((best_distance, _)) if distance >= best_distance => {}
                _ => best = Some((distance, grip)),
            }
        }
    }
    best.map(|(_, grip)| grip)
}
pub(crate) fn is_finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
/// Whether every coefficient of a stored placement is finite.
///
/// The block-reference drag rule rewrites the translation column only, so a
/// non-finite coefficient of the stored transform would be carried straight into
/// the staged entity; `cad-db`'s validator refuses a non-finite insert transform,
/// so the drag refuses it by name ([`REASON_DEGENERATE_TRANSFORM`]) instead.
pub(crate) fn transform_is_finite(transform: &cad_domain::Transform3) -> bool {
    transform
        .matrix
        .iter()
        .flatten()
        .all(|cell| cell.is_finite())
}
pub(crate) fn distance(a: Point3, b: Point3) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}
/// x/y distance, ignoring `z` (the plan-view rule of [`grip_hit_planar`]).
pub(crate) fn planar_distance(a: Point3, b: Point3) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}
