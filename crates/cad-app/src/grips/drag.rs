//! The per-kind drag rules behind [`apply_grip`] — the write half of the grip
//! model.
//!
//! Everything here is pure: the rules take one entity's **current** geometry
//! plus a [`GripId`] and the drag target, and return the geometry the entity must
//! be updated to (or one of the stable `grip.*` refusals). No transaction, no
//! history and no marker is involved; the `GRIPSTRETCH` command
//! (`crate::app_drawing::grip`) is what stages the result, exactly once.
//!
//! Split out of `grips/mod.rs` so both files stay well under the 1000-line cap.
//! The handle lists live in `grips/handles.rs`; the hit-testing rules and the
//! module-level documentation (including every refusal code) live in the parent
//! module.

//! ### Drag rules
//!
//! * **`LINE` endpoint** (`index` 0/1): the dragged endpoint takes the target and
//!   the other endpoint is returned **bit-identically**.
//! * **`LINE` midpoint** (`index` 2): the whole line **translates**. With
//!   `delta = to - midpoint(start, end)` both endpoints move by that same vector,
//!   so the line stays parallel to itself and its length is unchanged; nothing
//!   is rotated, scaled or snapped. The *reported* handle position is the exact
//!   f64 midpoint `(start + end) * 0.5` of the two stored endpoints (no rounding
//!   to a grid).
//! * **`CIRCLE` centre** (`index` 0): the centre becomes the target; `radius` and
//!   `normal` are returned bit-identically.
//! * **`CIRCLE` quadrant** (`index` `0..=3`, documented order: `0` = `+ax`,
//!   `1` = `+ay`, `2` = `-ax`, `3` = `-ay` of the circle's **own** plane frame):
//!   the **radius** becomes the distance from the centre to the target
//!   **projected into the circle's plane**, while the centre and the normal stay
//!   put (both bit-identically). It is therefore never a 3D distance: a target
//!   `h` off the plane gives the in-plane distance, not `sqrt(in_plane^2 + h^2)`,
//!   so a drag can never tilt a circle into an ellipse. A drag that would give a
//!   zero or non-finite radius is refused by name
//!   ([`REASON_DEGENERATE_RADIUS`]); it is **never clamped** to a minimum.
//! * **`ARC` centre** (`index` 0): the arc moves **rigidly** — `center` takes the
//!   target and `radius` / `normal` / `start` / `sweep` are bit-identical, so the
//!   radius and the angular extent are untouched.
//! * **`ARC` endpoint** (`index` 0 = start point, `1` = end point): the arc stays
//!   on the **same circle** — `center`, `radius` and `normal` are bit-identical —
//!   and only the dragged endpoint's angle changes. That angle becomes the
//!   in-plane direction of the target from the centre (the out-of-plane offset,
//!   including the target's `z`, is ignored: the arc's plane is fixed by its own
//!   normal). The **opposite endpoint keeps its angle**, so the end angle is the
//!   stored `start + sweep` when the start is dragged, and the stored `start`
//!   when the end is dragged. The sweep is then **recomputed in the stored
//!   direction** (positive for a counter-clockwise arc, negative for a
//!   clockwise/reflected one) as the in-plane extent between the two angles, and
//!   must stay in the **open** interval `(0, 2π)` in that direction.
//!
//!   A target that collapses the arc — a recomputed sweep within
//!   [`ARC_SWEEP_EPSILON`] (`1e-9` rad, the same slack the tessellator and the
//!   representation provider use to call a sweep "full") of `0` or `2π` — is
//!   refused by name ([`REASON_DEGENERATE_ARC`]) and **never clamped** into the
//!   open interval. So is a target with no in-plane direction at all (the centre
//!   itself, or a point on the normal through it). **This endpoint rule is our
//!   choice, not an AutoCAD claim**: it is what keeps a single-handle drag from
//!   tilting the arc, and no vendor behaviour is asserted by it.
//! * **`ELLIPSE` centre** (`index` 0): the ellipse moves **rigidly** — `center`
//!   takes the target and `normal` / `major_axis` / `ratio` / `start` / `sweep`
//!   are returned bit-identically.
//! * **`ELLIPSE` quadrant** (`index` `0..=3`, documented order in the ellipse's
//!   own stored frame: `0` = `+major`, `1` = `+minor`, `2` = `-major`,
//!   `3` = `-minor`, i.e. the same `+, +, -, -` ordering as the circle
//!   quadrants): the drag sets the **corresponding radius** to the distance from
//!   the centre to the target measured **in the ellipse's own plane** (never a
//!   3D distance and never an x/y distance). `center` and `normal` are
//!   bit-identical. Which stored field carries that radius depends on the
//!   handle: the ellipse stores its major semi-axis **as the `major_axis`
//!   vector** (`|major_axis|` is the major radius) and its minor radius as
//!   `|major_axis| * ratio`, so
//!   * a **major** quadrant (`0`/`2`) sets `|major_axis|` to the measured
//!     distance and keeps the stored **minor radius** (`major_len * |ratio|`)
//!     unchanged, which recomputes `ratio = minor_len / new_major_len`;
//!   * a **minor** quadrant (`1`/`3`) sets the minor radius to the measured
//!     distance, i.e. `ratio = distance / |major_axis|`, and leaves
//!     `major_axis` bit-identical.
//!
//!   **Axis direction never rotates** (our choice, **not an AutoCAD claim**): a
//!   major drag keeps the stored major direction and only changes its length,
//!   so `major_axis` is the stored vector scaled by
//!   `distance / |major_axis|`. This is the rule that cannot produce a
//!   degenerate ellipse (the direction is never re-derived from a target that
//!   might sit on the centre, and the two axes stay orthogonal by construction),
//!   and it is the same "one handle, one radius" shape as the circle quadrant
//!   rule. A target off the major axis therefore still sets the major **radius**
//!   from its full in-plane distance; it does not turn the ellipse.
//!
//!   The domain model has **no** `minor <= major` ordering: `cad-db` validation
//!   only requires a positive finite `ratio`, and the tessellator and
//!   representation provider draw `|major_axis| * |ratio|` as the minor
//!   semi-axis, so `ratio > 1` is a representable, correctly drawn ellipse whose
//!   stored axis roles are simply swapped. A drag that pushes one radius past
//!   the other is therefore **not** refused (there is no invariant to break) and
//!   is **not** silently re-normalized (swapping the axes would rotate the
//!   stored frame and change the parameterisation behind the user's back). Only
//!   the create path (`draw_tool::ellipse_parameters`) happens to keep
//!   `ratio <= 1`; that is a storage assumption of the axis-endpoint method, not
//!   a grip invariant.
//!
//!   A zero or non-finite in-plane distance is refused by name
//!   ([`REASON_DEGENERATE_RADIUS`]) and **never clamped**; so is a stored frame
//!   from which no in-plane radius can be derived (non-finite/zero major axis or
//!   a normal parallel to it). A drag that leaves the dragged radius at its
//!   stored length is [`REASON_ZERO_DISPLACEMENT`], exactly like the circle rule
//!   (a target off the plane at the same in-plane distance has no geometric
//!   effect).
//! * **`ELLIPSE` partial (elliptical arc)**: `SemanticGeometry::Ellipse` carries
//!   a `start`/`sweep` parameter range, and a range that is **not** a full turn
//!   is an elliptical arc. Such an entity exposes the **centre grip only**;
//!   quadrant drags are refused by name ([`REASON_PARTIAL_ELLIPSE`], **our
//!   choice, not an AutoCAD claim**). The four axis points are stored-parameter
//!   quadrant points, and on a partial ellipse some of them lie outside the
//!   drawn range — reshaping the arc from a handle that is not on the drawn curve
//!   would be a silent reinterpretation of the stored parameter range, so we do
//!   not offer it. The **centre** drag stays available because it changes no
//!   radius and no parameter, so the arc's `start`/`sweep` remain meaningful
//!   bit-for-bit. "Full turn" uses the same slack as the tessellator and the
//!   representation provider (`|sweep| >= 2π - 1e-9`), so the handle set and the
//!   drawn curve always agree about which ellipses are complete.
//! * **`POLYLINE` vertex** (`index` = stored vertex index): the dragged vertex
//!   takes `x`/`y` from the target and keeps its own stored `z`, so the drag
//!   never changes an elevation (3D vertex editing is NOT IMPLEMENTED). Every
//!   other vertex is returned **bit-identically**, and `closed` plus the whole
//!   `bulges` vector are copied verbatim. A bulge is therefore **never
//!   recomputed** for the moved vertex: the segment entering and the segment
//!   leaving it keep the bulge they were stored with (our reading of how the
//!   handle behaves — **not vendor-verified**). An `index` outside the stored
//!   vertices is [`REASON_STALE_HANDLE`].
//! * **`SPLINE` control point** (`index` = stored control-point index): the
//!   dragged entry of `control_points` takes the target **verbatim** (all three
//!   coordinates, no projection: a control point is a free 3D definition point,
//!   not a point on a plane) and `degree`, `knots` and `weights` are returned
//!   **bit-identically**. No knot and no weight is recomputed, renormalised or
//!   re-fitted: the result is a **different NURBS** that happens to share the
//!   parameterisation — that is our choice (AutoCAD also drags control points
//!   without re-fitting, but no vendor equivalence is claimed), and it is the
//!   reason a control-point drag changes the shape of the whole curve rather than
//!   moving a point along it. Every other control point is bit-identical. An
//!   `index` outside the stored control points — and any id against an
//!   internally inconsistent definition — is [`REASON_STALE_HANDLE`].
//! * **`POINT`**: the position becomes the target.
//! * **`TEXT`/`MTEXT` insertion point** (`index` 0): the stored `position`
//!   becomes the target **verbatim** — all three coordinates, no projection and
//!   no alignment/rotation offset — and `text`, `style`, `height`, `rotation`,
//!   `font`, `h_align`, `v_align` and `wrap_width` are returned
//!   **bit-identically**, including `wrap_width: Some(w)` (a plain `f64` that is
//!   copied, never recomputed). Because the handle is the **stored** insertion
//!   point, a `Center`/`Right` or `Middle`/`Top` attachment and a non-zero
//!   `rotation` do not move it, and a drag does not change them. A rotation,
//!   height, wrap-width or attachment (alignment) grip is **NOT IMPLEMENTED**:
//!   the insertion point is the only text handle in this build.
//! * **`INSERT` insertion point** (`index` 0): the block reference moves
//!   **rigidly** — the drag keeps the whole 3x3 linear part of the transform
//!   (rotation, non-uniform scale, mirror, shear: all nine coefficients) and the
//!   `block` reference **bit-identically**, and changes only the translation
//!   column so that the insertion point becomes the target. Concretely the new
//!   matrix is the stored one with `m[0][3] = to.x`, `m[1][3] = to.y`,
//!   `m[2][3] = to.z`; rows 0..2 keep every other coefficient and row 3 is
//!   untouched. That is the *origin's image* rule: a placement maps the
//!   block-space origin to its translation column, so assigning the target there
//!   makes the handle land on the target **exactly** (no solve, no inverse, no
//!   residual error). A drag therefore never rotates, scales, mirrors or shears a
//!   block reference — it only moves it — and every block-space point keeps its
//!   offset from the insertion point. Nothing is snapped and nothing is
//!   projected: the target is stored in all three coordinates.
//!
//!   Because no matrix is inverted, a **singular** (but finite) linear part is
//!   not refused: translating a flattened instance is still exact. A stored
//!   transform with a **non-finite** coefficient is refused by name
//!   ([`REASON_DEGENERATE_TRANSFORM`]) instead of being written back — `cad-db`
//!   refuses such an insert transform at commit, so staging it would only move the
//!   failure later.
//! * **`DIMENSION` definition point / text middle point**
//!   ([`GripKind::DefinitionPoint`], `index` = the position in the per-subtype
//!   order above): the rule clones the stored [`DimensionDefinition`], replaces
//!   **exactly that one point** and **re-synthesizes** the entity with
//!   [`DimensionGeometry::synthesized`], passing the entity's own `style_name`,
//!   `style` and `text_override` — so `kind`, `text_rotation`, `normal`,
//!   `style_name`, `style` and the override string are preserved, and every point
//!   the drag did not address (plus `leader_length`) is bit-identical. The
//!   measurement and the whole display are **recomputed** from the mutated
//!   definition by `cad-domain`'s single builder; `cad-app` never patches a
//!   dimension child by hand, which is what keeps group 42 and the drawn number in
//!   step. Dragging the text middle point therefore moves the stored group-11
//!   anchor, recomputes the display around it and leaves the measurement alone.
//!
//!   Refusals, all before anything is written: a subtype/point-set mismatch is
//!   [`REASON_DIMENSION_INCONSISTENT`] (a bug signal — the public constructors
//!   cannot produce one), and a mutation the synthesis cannot express is
//!   [`REASON_DIMENSION_DEGENERATE`] (a `Radial` `point_on_arc` dragged onto its
//!   centre, two angular lines driven parallel, an `Angular3Pt` `arc_point` on the
//!   vertex, …). A non-finite measurement or an empty display is refused with the
//!   same code: a `NaN` group 42 is never stored and an empty display is never
//!   emitted. Nothing is clamped. Declared limitation: `cad-domain` keeps
//!   `DisplaySource` private, so a drag cannot distinguish the synthesized branch
//!   from the imported-picture branch and always re-synthesizes — a picture-branch
//!   dimension becomes a synthesized one whose measurement matches its mutated
//!   definition (see `grips/dimension.rs`).
//!
//! ## Coordinates: 3D-exact, never projected (except the three in-plane rules)
//!
//! A handle's [`Grip::position`] is a stored or stored-derived point — the same
//! `f64` bits as the geometry (an endpoint, a point position, a circle/arc/ellipse
//! centre, a polyline vertex, a spline control point, a text insertion point, a
//! block reference's insertion point, i.e. the transformed origin — the
//! translation column of its placement — a dimension's DXF definition point or its
//! text middle point) or
//! the documented exact derivation of it (a line midpoint; an arc endpoint, i.e.
//! the stored
//! `center + radius * (cos angle * ax + sin angle * ay)` in the arc's own plane
//! frame, the same expression the tessellator uses; an ellipse quadrant, i.e.
//! `center ± major_axis` and `center ± ` the stored minor semi-axis vector in the
//! ellipse's own frame, again the tessellator's own expression). Nothing is
//! rounded and nothing is snapped.
//!
//! A drag assigns the target point to the dragged handle in **all three**
//! coordinates; nothing is projected onto a work plane or onto Z = 0. The caller
//! resolves the pointer into the world point it means — the host (`cad-host`'s
//! `input/grip_drag.rs`) resolves it in the plan view (x/y from
//! `screen_to_world`, plus the dragged handle's own `z`, so a plan-view drag
//! never changes an elevation) — and this module stores whatever finite target it
//! is given. A non-finite target is refused (see below) instead of stored.
//!
//! The **three** projections this module performs are the circle-quadrant radius,
//! the arc-endpoint angle and the ellipse-quadrant radius: all are measured in
//! the entity's **own** plane, precisely so that a non-planar drag cannot deform a
//! circle, tilt an arc out of its plane, or turn an ellipse. Those projections
//! apply to the *drag target of a quadrant or an arc-endpoint handle* only; a
//! centre drag, an arc-rigid drag, a line drag, a polyline vertex drag, a spline
//! control-point drag, a point drag and a text insertion-point drag are stored
//! 3D-exact (a polyline vertex keeps its own `z`), and no handle position is ever
//! projected back onto a plane.
//!

//! ## The plane frame is shared, not invented
//!
//! Quadrant handle positions of a **circle**, the circle in-plane radius, and the
//! arc endpoint positions and angles use `cad_geometry::arbitrary_axis` — the
//! AutoCAD arbitrary-axis-algorithm frame the tessellator, representation
//! provider, intersect/transform code and the importer already measure circle/arc
//! angles in. It returns `(ax, ay, unit normal)`, with `ax`/`ay` orthonormal and
//! inside the circle plane, so `dot(to - center, ax)` and `dot(to - center, ay)`
//! are the exact in-plane coordinates of a displacement, and
//! `atan2(dot(…, ay), dot(…, ax))` is the exact in-plane angle of a direction.
//!
//! An **ellipse** has no free choice of frame: its quadrant handles are its own
//! stored axes, so they use the ellipse frame the tessellator and the
//! representation provider draw with — `(unit(major_axis),
//! normalize(cross(unit(normal), unit(major_axis))))` — which is the expression
//! `cad_geometry`'s (crate-private) `ellipse_minor_dir` evaluates. Feeding
//! `arbitrary_axis` here would put the "quadrant" handles off the drawn curve
//! whenever the stored major axis is not aligned with the arbitrary frame, so the
//! ellipse reuses the stored-axis convention instead, and it does **not** invent a
//! second one: there is no new angle convention, no re-normalised axis and no
//! rotated frame in this module.
//!

#![allow(unused_imports, unused_macros)]
use super::handles::{
    arc_point, ellipse_axes, ellipse_quadrant_point, in_plane_distance, insert_origin,
    is_full_ellipse, midpoint, plane_axes, quadrant_point, spline_is_consistent,
};
use super::reasons::{
    degenerate_arc, degenerate_ellipse_radius, degenerate_radius, degenerate_transform,
    finite_target, overflowed, partial_ellipse, stale_handle, unchanged_ellipse_radius,
    unchanged_radius, unsupported_kind, zero_displacement,
};
use super::{
    is_finite, transform_is_finite, GripId, GripKind, ARC_SWEEP_EPSILON, QUADRANT_DIRECTIONS,
};
use cad_domain::{
    BlockId, CadError, CadResult, Point3, SemanticGeometry, StyleId, TextAlignH, TextAlignV,
    TextLineSpacing, Transform3,
};
use cad_geometry::{add, dot, length, scale, sub};

mod apply_ellipse;
mod apply_insert;
mod in_plane_angle;
pub(crate) use apply_ellipse::{
    apply_ellipse, apply_polyline, apply_spline, apply_text, TextParts,
};
pub use apply_insert::apply_grip;
pub(crate) use apply_insert::apply_insert;
pub(crate) use in_plane_angle::{
    apply_arc, apply_circle, apply_line, in_plane_angle, sweep_in_direction, wrap_positive,
    EllipseParts,
};
