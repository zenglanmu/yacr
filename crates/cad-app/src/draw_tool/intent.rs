// file-size-exempt: single enum definition cannot be split across files
//! The commit contract a confirmed capture produces (ADR 0015 decisions A/B).
//!
//! Split out of [`super`] to keep the state-machine module inside the code-size
//! limit. [`DrawIntent`] is re-exported by [`super`], so `cad_app::DrawIntent`,
//! `crate::draw_tool::DrawIntent` and the crate-internal paths are unchanged.
//!
//! The intent is a pure description: it never holds a database handle and never
//! commits. The command layer turns exactly one intent into exactly one
//! transaction, and the session owns any value that is not part of what the user
//! clicked (for example POLYGON's side count, ALIGN's scale flag and TEXT's
//! height), which is why those never appear as fields here.

use cad_domain::{Point3, SelectionRef};

use super::SlicePlane;
use crate::command_id::hatch::HatchPickOptions;

// The catalog constants named by the doc links below are not used at runtime; the
// links are kept fully qualified so this module needs no import for them.

/// The one/two/three point pairs a confirmed ALIGN capture carries.
///
/// The capture order is source then destination per pair, matching AutoCAD's
/// prompts:
///
/// * one pair — `source` → `dest` (a pure move by `dest − source`);
/// * two pairs — `source1` → `dest1` → `source2` → `dest2` (translate + rotate,
///   plus the uniform `AlignScale` when the flag is set);
/// * three pairs — the same interleaving through `source3` → `dest3` (the planar
///   similarity).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlignPairSet {
    /// A single pair: move the selection by `dest − source`.
    One { source: Point3, dest: Point3 },
    /// The original two-pair translate + rotate shape.
    Two {
        source1: Point3,
        dest1: Point3,
        source2: Point3,
        dest2: Point3,
    },
    /// Three pairs: the rigid planar transform (rotation + translation) solved from
    /// the two triangles; no scaling and no reflection.
    Three {
        sources: [Point3; 3],
        dests: [Point3; 3],
    },
}

/// The two DIMANGULAR capture forms (ADR 0017 decision C, P5e).
///
/// The capture state machine selects one of them from its **first** capture
/// (a line pick or a free vertex point) and refuses a mixed sequence by name, so
/// exactly one of these is ever produced. Both end in one `DIMENSION` entity
/// through the same command.
#[derive(Debug, Clone, PartialEq)]
pub enum AngularPicks {
    /// The two-line form: the two straight-line refs resolved at capture time
    /// plus the dimension-arc location. The vertex is the intersection of the two
    /// infinite lines, and `location` selects which of the four sectors is
    /// measured (the command layer's declared rule).
    TwoLine {
        first: SelectionRef,
        second: SelectionRef,
        location: Point3,
    },
    /// The three-point form: the vertex, the two side points and the
    /// dimension-arc location, exactly as clicked. `location` selects the sector,
    /// including the reflex one.
    ThreePoint {
        vertex: Point3,
        first: Point3,
        second: Point3,
        location: Point3,
    },
}

/// The pure description of a commit the command layer turns into exactly one
/// drawing transaction.
///
/// It carries the geometry captured from the user. `Move` carries the delta
/// (the command layer supplies the refs from the session selection); `Trim` and
/// `Extend` carry the `SelectionRef`s resolved **at capture time** alongside the
/// raw `pick_point` the command needs (which side to trim, which end to extend).
/// The command layer must not re-pick at confirm: the refs here are the single
/// truth for what the user saw under the cursor.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawIntent {
    /// Insert a LINE from `start` to `end` on the active layer.
    ///
    /// Used for a two-point capture (the minimum LINE). A longer capture, or one
    /// closed with `C`, uses [`DrawIntent::LineChain`] so every segment is one
    /// entity and one transaction.
    Line { start: Point3, end: Point3 },
    /// Insert a continuous series of LINE segments through `points`.
    ///
    /// Consecutive points become one `SemanticGeometry::Line` each. A closed
    /// capture carries the repeated first point as its last entry, so the ring
    /// needs no separate flag. The command layer refuses a chain with fewer than
    /// two points or a non-finite point and commits the whole batch atomically.
    LineChain { points: Vec<Point3> },
    /// Place one exact wall body along the captured baseline (`WALL`).
    ///
    /// The interactive bare `WALL` reuses the two-point LINE capture (the wall
    /// baseline is a LINE) and records `CommandId::Wall` on that capture. The
    /// capture therefore hands back a [`DrawIntent::Line`]; the session projects
    /// it to this variant by that command, and the host maps it to the ordinary
    /// `WALL` command with the default thickness/height. A selected baseline LINE
    /// and the typed `WALL <x1> <y1> <x2> <y2> ...` form never go through this
    /// intent.
    Wall { start: Point3, end: Point3 },
    /// Insert a CIRCLE centred at `center` through `edge` (radius = |edge−center|).
    Circle { center: Point3, edge: Point3 },
    /// `CIRCLE 2P`: insert a CIRCLE whose **diameter endpoints** are `first` and
    /// `second` (centre = midpoint, radius = |second−first| / 2).
    ///
    /// The two points are exactly the two clicks, in order; the construction is
    /// the command layer's (`create_circle_2p`), so the capture never invents a
    /// centre or a radius.
    Circle2P { first: Point3, second: Point3 },
    /// `CIRCLE 3P`: insert the circumcircle through `first`, `second` and `third`.
    ///
    /// The circumcentre/radius come from the **same** pure helper ARC uses
    /// ([`crate::draw_tool::arc_parameters`]), so a CIRCLE 3P and an ARC through
    /// the same triple cannot disagree; the start/sweep are ignored. Degenerate
    /// triples are refused by the command layer.
    Circle3P {
        first: Point3,
        second: Point3,
        third: Point3,
    },
    /// `CIRCLE D`: insert a CIRCLE with `center` and radius = |diameter−center| / 2.
    ///
    /// `diameter` is the second click, a point on the **far side** of the circle
    /// (AutoCAD's Diameter option); the construction is the command layer's
    /// (`create_circle_diameter`).
    CircleDiameter { center: Point3, diameter: Point3 },
    /// `CIRCLE TTR`: a circle tangent to the two picked objects at the typed
    /// radius. `first_pick`/`second_pick` are the raw clicks used only to choose
    /// among the up-to-four tangent solutions; the commit reads the two objects
    /// from the document and never re-picks.
    CircleTtr {
        first: SelectionRef,
        second: SelectionRef,
        first_pick: Point3,
        second_pick: Point3,
    },
    /// Insert an ARC through three points (start, on-arc, end).
    Arc { points: [Point3; 3] },
    /// `ARC2POINT`: SketchUp's 2 Point Arc. `start`/`end` are the chord and
    /// `bulge` is the third pick whose perpendicular distance from the chord is
    /// the sagitta. The command derives the on-arc midpoint and reuses the same
    /// circumcircle construction as [`DrawIntent::Arc`].
    Arc2Point {
        start: Point3,
        end: Point3,
        bulge: Point3,
    },
    /// Insert an open polyline through `points` (at least two), on the active
    /// layer. Always `closed == false`, one zero bulge per vertex (straight
    /// segments only); the uniform width comes from the `polylineWidth` tool
    /// parameter at creation. See [`DrawToolKind::Polyline`] for the honest
    /// subset.
    Polyline { points: Vec<Point3> },
    /// FREEHAND: the sampled hand path (at least two points), committed as one
    /// open polyline through the `SKETCH` command. No smoothing/fitting: the
    /// polyline is exactly the samples the host gesture kept.
    Freehand { points: Vec<Point3> },
    /// `CAMERA`: the captured eye position and the point it looks at. The
    /// handler builds a perspective camera; the capture never invents an up
    /// vector or a field of view.
    PositionCamera { eye: Point3, target: Point3 },
    /// `WALK`: walk horizontally to this world point (the eye keeps its z).
    Walk { destination: Point3 },
    /// `LOOKAROUND`: turn the fixed eye to look at this world point.
    LookAround { target: Point3 },
    /// `WIPEOUT`: insert a closed polygon mask whose **implicit ring** is
    /// `points` (at least three, in capture order).
    ///
    /// The first point is stored once (never repeated), and the mask is always
    /// `inverted: false`. The geometry construction, the plane/duplicate/area
    /// refusals and the stored `AcDbWipeout` type key live in the command layer,
    /// so the capture never invents or deduplicates a vertex. See
    /// [`crate::command_id::draw_variants::WipeoutCommand`] for the full contract
    /// and the named NOT-IMPLEMENTED surface (frames, `Polyline`/`Erase Polyline`,
    /// self-intersection rejection, picking).
    Wipeout { points: Vec<Point3> },
    /// Insert a closed four-vertex rectangle whose opposite corners are
    /// `corner1` and `corner2`, on the active layer.
    ///
    /// The two points are the two opposite corners the user clicked, in click
    /// order; they do **not** define a winding, so the command layer canonicalises
    /// them (see `rectangle_geometry`). Always `closed == true` with one zero bulge
    /// per vertex; see [`DrawToolKind::Rectang`] for the honest subset.
    Rect { corner1: Point3, corner2: Point3 },
    /// Insert a full ELLIPSE from the three axis-endpoint picks: the two endpoints
    /// `p1`/`p2` of the first axis and the third pick `p3` giving the other
    /// half-axis distance, on the active layer.
    ///
    /// The three points are exactly the three clicks, in order; the geometry-side
    /// construction (`ellipse_parameters`), the axis swap and every degeneracy
    /// refusal live in the command layer.
    Ellipse { p1: Point3, p2: Point3, p3: Point3 },
    /// Insert a closed regular polygon **inscribed** in the circle through
    /// `center` (pick 1) and `radius_point` (pick 2), on the active layer.
    ///
    /// The side count is the session sysvar (ADR 0015 decision C), not a field
    /// of this intent: the command layer reads it from the session so the intent
    /// stays the pure description of what the user clicked. The two points are
    /// exactly the two clicks, in order; the geometry-side construction
    /// ([`polygon_vertices`]) and every degeneracy refusal live in the command
    /// layer. Always `closed == true` with one zero bulge per vertex.
    Polygon {
        center: Point3,
        radius_point: Point3,
    },
    /// `POLYGON CIRCUMSCRIBED`: insert the closed regular polygon whose edges are
    /// **tangent** to the circle through `center` (pick 1) and `radius_point`
    /// (pick 2, a point on the inscribed/tangent circle).
    ///
    /// The side count is the session sysvar, not a field of this intent. The
    /// picked direction is the midpoint of the first edge; the command layer
    /// derives the vertex radius `R = r / cos(π/n)` and every refusal
    /// (`crate::draw_tool::circumscribed_polygon_vertices`), so the capture never
    /// invents a vertex, a radius or a rotation. Always `closed == true` with one
    /// zero bulge per vertex.
    PolygonCircumscribed {
        center: Point3,
        radius_point: Point3,
    },
    /// Place a single POINT at `position` on the active layer.
    ///
    /// `position` is the one click, exactly as captured; the command layer stores
    /// `SemanticGeometry::Point(position)` and refuses a non-finite position. A
    /// single point has no coplanarity constraint, so there is no `+Z` refusal
    /// here. AutoCAD's repeat-until-Enter placement is NOT IMPLEMENTED.
    Point { position: Point3 },
    /// Insert a fit-point SPLINE through `fit_points` (at least four), on the
    /// active layer.
    ///
    /// `fit_points` are the captured fit points in click order; the interpolation
    /// (degree 3, clamped chord knots, one control point per fit point) and every
    /// degeneracy refusal live in the command layer
    /// ([`crate::draw_tool::spline_control_points`]), so the tool never invents a
    /// control point or a knot.
    Spline { fit_points: Vec<Point3> },
    /// Translate the current selection by `delta`.
    Move { delta: Point3 },
    /// MOVE array (`3x`/`3*`/`3/`): leave the original and create `count` copies
    /// spaced by `delta`. `mode` 0 is external (`x`/`*`), 1 internal (`/`).
    MoveArray { delta: Point3, count: u32, mode: u8 },
    /// Duplicate the current selection translated by `delta`.
    Copy { delta: Point3 },
    /// Trim `target` against `boundary`; `pick_point` selects the kept side.
    Trim {
        target: SelectionRef,
        boundary: SelectionRef,
        pick_point: Point3,
    },
    /// Extend `target` to `boundary`; `pick_point` selects the extended end.
    Extend {
        target: SelectionRef,
        boundary: SelectionRef,
        pick_point: Point3,
    },
    /// `BREAK` `target` between `first` and `second`, keeping the complementary
    /// piece(s).
    ///
    /// `target` is the ref resolved at capture time and `first` is the raw click
    /// that resolved it (the first click is both the entity pick and the first
    /// break point); `second` is the second click. The command layer projects both
    /// onto the target's own parameter space, removes the span between them and
    /// keeps the complementary piece(s) — the capture never invents a parameter or
    /// a piece.
    Break {
        target: SelectionRef,
        first: Point3,
        second: Point3,
    },
    /// `BREAKATPOINT` `target` at `point`.
    ///
    /// `target` is the ref resolved at the first click (the entity pick); `point`
    /// is the second click and may lie off the object. The command layer projects
    /// it, refuses closed objects/SPLINEs by name and keeps the source as the
    /// first piece.
    BreakAtPoint { target: SelectionRef, point: Point3 },
    /// Rotate the current selection about `base` by `angle` radians (about +Z).
    Rotate { base: Point3, angle: f64 },
    /// Scale the current selection about `base` by the positive `factor`.
    Scale { base: Point3, factor: f64 },
    /// Reflect the current selection across the line through `p1` and `p2`,
    /// keeping the originals and adding mirrored copies.
    ///
    /// The axis is the line in the XY plane; only `p1.x/p1.y` and `p2.x/p2.y`
    /// define it, so a vertical-looking axis that differs only in Z is refused
    /// (see `mirror_transform`). Z is carried through unchanged.
    Mirror { p1: Point3, p2: Point3 },
    /// Offset the single selected LINE/CIRCLE; `side_point` gives both the side
    /// and the distance.
    Offset { side_point: Point3 },
    /// `COPYBASE`/`CUTBASE`: the captured base point of a selection capture.
    ///
    /// One intent covers both commands: the capture (selection at start, then one
    /// free point) is identical, and only the command decides whether the captured
    /// refs are also deleted. The host therefore maps this intent to
    /// [`crate::CommandPayload::CopyBase`] or [`crate::CommandPayload::CutBase`]
    /// **by the active [`crate::CommandId`]**, which the session records when the
    /// tool starts. Nothing is invented here: the intent carries exactly the point
    /// the user clicked.
    CopyBase { base: Point3 },
    /// `PASTECLIP`: the captured insertion point of an insertion-point paste.
    ///
    /// The translation (`insertion − clipboard base`) and the fresh ids are the
    /// command layer's; the intent is only the point the user clicked.
    PasteClip { insertion: Point3 },
    /// `PASTEBLOCK`: the captured insertion point of a paste-as-block.
    ///
    /// The clipboard, the auto-generated block name, the fresh ids and the
    /// `T(insertion) · T(−clipboard base)` reference transform are the command
    /// layer's; the intent is only the point the user clicked.
    PasteBlock { insertion: Point3 },
    /// CHAMFER the two picked straight lines (ADR 0016 decision C).
    ///
    /// `first`/`second` are the refs resolved at capture time, in pick order;
    /// `pick_first`/`pick_second` are the raw click points that select each pick
    /// side. The two distances are the session typed channel, read by the command
    /// layer — never carried here.
    Chamfer {
        first: SelectionRef,
        second: SelectionRef,
        pick_first: Point3,
        pick_second: Point3,
    },
    /// FILLET the two picked straight lines (ADR 0016 decision B); same shape as
    /// [`DrawIntent::Chamfer`], with the radius from the session typed channel.
    Fillet {
        first: SelectionRef,
        second: SelectionRef,
        pick_first: Point3,
        pick_second: Point3,
    },
    /// ARRAYRECT the current selection on a rectangular grid (ADR 0016 decision D).
    ///
    /// Carries no field: the grid is defined entirely by the session typed
    /// parameters ([`super::ToolParameter::ArrayRows`] … `ArrayColumnSpacing`) and the
    /// selection snapshot the caller supplies, so the intent stays the pure
    /// description of what the user asked for (the source's bounding-box
    /// lower-left base point is derived in the command layer).
    ArrayRect,
    /// ARRAYPOLAR the current selection around `center` (ADR 0016 decision D).
    ///
    /// `center` is the one captured point; the item count, fill angle and
    /// rotate-items flag are the session typed channel, read by the command layer.
    ArrayPolar { center: Point3 },
    /// ALIGN the current selection from one, two or three point pairs
    /// (ADR 0016 decision F, extended 2026-11-09).
    ///
    /// The pairs are exactly the captured clicks, in AutoCAD's order (source
    /// then destination per pair). The `AlignScale` flag is the session typed
    /// channel ([`super::ToolParameter::AlignScale`]) read by the command layer,
    /// so it never rides the intent. The selection refs travel separately (the
    /// caller supplies the snapshot). One pair is a pure move by the pair delta;
    /// two pairs are translate + rotate (+ optional uniform scale); three pairs
    /// are the rigid planar transform. The composed transform is applied **in place**
    /// — no copies.
    Align(AlignPairSet),
    /// 3DALIGN the current selection between three **3D** source points and
    /// three corresponding destination points.
    ///
    /// The interactive capture interleaves source/destination per pair
    /// (source1, dest1, source2, dest2, source3, dest3) like ALIGN; the host
    /// regroups them into the grouped `Points` payload (sources then
    /// destinations). The command builds a right-handed frame for each triple
    /// and applies the rigid proper transform (rotation + translation, no
    /// scaling, no reflection) **in place**; every degeneracy/congruence
    /// refusal lives in the command layer.
    Align3D {
        sources: [Point3; 3],
        dests: [Point3; 3],
    },
    /// STRETCH the entities inside a crossing window (ADR 0016 decision E).
    ///
    /// The four points are the four clicks in AutoCAD's order: the two opposite
    /// corners of the crossing window (`rect`), the base point, then the
    /// displacement point. All four are **world** points exactly as captured;
    /// the effective translation is `delta − base`. The window is always
    /// CROSSING and the enclosure classification is recomputed by the command
    /// layer from the rectangle and the geometry (never carried here).
    Stretch {
        rect: [Point3; 2],
        base: Point3,
        delta: Point3,
    },
    /// STRETCH inside a **crossing polygon or lasso** (ADR 0016 decision E).
    ///
    /// `ring` is the closed free-form boundary in **capture order**, as world
    /// points: the polygon's clicked vertices or the lasso's sampled path (the
    /// capture closes a repeated first vertex, so the ring is never stored twice).
    /// `base`/`delta` are the two displacement picks, exactly as captured. The
    /// containment rule is the same even-odd predicate the rectangle path shares —
    /// a lasso is the same polygon — and the enclosure classification is
    /// recomputed by the command layer, never carried here.
    StretchPolygon {
        ring: Vec<Point3>,
        base: Point3,
        delta: Point3,
    },
    /// DIMLINEAR: insert a horizontal or vertical linear dimension through the
    /// two extension-line origins `first`/`second` and the dimension-line
    /// location `location`, on the active layer (ADR 0017 decision C, P5c).
    ///
    /// The three points are exactly the three clicks, in order. The command layer
    /// decides horizontal vs vertical from `location` (AutoCAD's rule), builds
    /// the definition and every refusal lives there, so the tool never invents a
    /// direction or a measurement.
    DimLinear {
        first: Point3,
        second: Point3,
        location: Point3,
    },
    /// DIMALIGNED: insert a dimension whose line is parallel to the line joining
    /// the two origins, through `first`/`second`/`location` on the active layer
    /// (ADR 0017 decision C, P5c).
    ///
    /// The three points are exactly the three clicks, in order; the command layer
    /// measures the true origin-to-origin distance and owns every refusal.
    DimAligned {
        first: Point3,
        second: Point3,
        location: Point3,
    },
    /// DIMROTATED: insert a **rotated** linear dimension through the two
    /// extension-line origins `first`/`second` and the dimension-line location
    /// `location`, with the dimension line at the session parameter
    /// [`super::ToolParameter::DimRotation`] angle (AutoCAD 2026).
    ///
    /// The three points are exactly the three clicks, in order; like
    /// [`DrawIntent::DimLinear`] the intent carries no derived value. The angle is
    /// the session typed channel (degrees), read and converted to radians once by
    /// the caller when it builds the payload, so the capture never invents an
    /// angle.
    DimRotated {
        first: Point3,
        second: Point3,
        location: Point3,
    },
    /// DIMRADIUS: insert a radius dimension for the picked arc/circle `target`,
    /// with the leader/dimension-line direction set by the `location` pick, on the
    /// active layer (ADR 0017 decision C, P5d).
    ///
    /// `target` is the ref resolved at capture time (the **only** entry point);
    /// `location` is the second pick, a free point whose direction from the circle
    /// centre sets where the leader meets the circle. The command layer resolves
    /// the entity, builds the definition and owns every refusal (a non-arc/circle
    /// pick, an off-plane entity/location, a degenerate radius, a location at the
    /// centre), so the tool never invents a radius or a direction.
    DimRadius {
        target: SelectionRef,
        location: Point3,
    },
    /// DIMDIAMETER: insert a diameter dimension for the picked arc/circle
    /// `target`, same two-step capture as [`DrawIntent::DimRadius`] (ADR 0017
    /// decision C, P5d).
    ///
    /// The command layer stores the **opposite chord point** in the group-10 slot
    /// and measures the diameter; every refusal matches DIMRADIUS.
    DimDiameter {
        target: SelectionRef,
        location: Point3,
    },
    /// DIMCENTER: create the non-associative centre mark/centrelines of the picked
    /// arc/circle `target` as **plain geometry** (ADR 0017 decision C/D.7, P5d).
    ///
    /// `target` is the ref resolved at capture time; the command layer resolves the
    /// entity, reads the resolved `DIMCEN`, produces ordinary LINE geometry (or,
    /// with `DIMCEN = 0`, nothing plus a diagnostic and no transaction) and owns
    /// every refusal. This is **not** a `DIMENSION` entity.
    DimCenter { target: SelectionRef },
    /// DIMANGULAR: insert an angular dimension from either capture form, with
    /// `location` selecting the angle that is measured (ADR 0017 decision C, P5e).
    ///
    /// The two constructions are both reachable interactively
    /// ([`AngularPicks`]): two line picks (the vertex is their intersection) or
    /// three points (vertex, two side points). The command layer resolves the
    /// lines/points, builds the definition and owns every refusal, so the capture
    /// never invents an intersection or an angle.
    DimAngular(AngularPicks),
    /// DIMORDINATE: insert an ordinate dimension for `feature` with the leader
    /// ending at `leader` (ADR 0017 decision C, P5e).
    ///
    /// The axis follows the command layer's auto rule (the interactive form never
    /// forces one); every refusal lives there.
    DimOrdinate { feature: Point3, leader: Point3 },
    /// DIMBASELINE: stack one linear dimension per picked point off the base
    /// dimension `base` (ADR 0017 decision C, P5f).
    ///
    /// `base` is the ref resolved at pick time (never a remembered "last
    /// dimension"); `points` are the captured points in pick order, i.e. every
    /// capture point **after** the base pick. The row construction (rotation,
    /// stacking normal, `i · DIMDLI` offsets) and every refusal live in the
    /// command layer, so the capture never invents a stacking direction. All N
    /// created dimensions commit in one transaction / one undo step.
    DimBaseline {
        base: SelectionRef,
        points: Vec<Point3>,
    },
    /// DIMCONTINUE: chain one linear dimension per picked point from the base
    /// dimension `base` (ADR 0017 decision C, P5f).
    ///
    /// Same shape as [`DrawIntent::DimBaseline`]; the chain construction (segment
    /// 1 starts at the base's second origin, every segment stays on the base's
    /// dimension line, a non-advancing segment is refused) lives in the command
    /// layer.
    DimContinue {
        base: SelectionRef,
        points: Vec<Point3>,
    },
    /// HATCH the current selection (ADR 0018 decision D, P6b).
    ///
    /// Carries no field: the boundary is the selection snapshot the caller
    /// supplies, and the pattern type/spacing/angle/double/style are the session
    /// typed channel ([`super::ToolParameter::HatchPatternType`] … `HatchStyle`,
    /// including the predefined pattern index `HatchPattern`), so the
    /// intent stays the pure description of what the user asked for. This kind
    /// captures **no points** (the zero-point exact complement) and takes no
    /// in-command picks.
    Hatch,
    /// HATCHPOINT: fill the smallest visible closed boundary containing `seed`.
    ///
    /// `seed` is the one captured internal point, exactly as clicked. The
    /// boundary discovery (whole visible circle/full ellipse/closed polyline,
    /// `+Z` same-elevation only), the island set and every refusal live in the
    /// command layer; the fill parameters are the same session typed channel
    /// [`DrawIntent::Hatch`] reads. The current selection is **not** part of this
    /// intent (HATCHPOINT does not use it), and the boundary entities are
    /// retained (no associativity).
    HatchPoint { seed: Point3 },
    /// HATCH **Pick points**: fill the boundaries discovered from the captured
    /// internal points (`seeds`, in pick order) with the capture's
    /// creation-time boundary `options`.
    ///
    /// The capture is open-ended with a one-point minimum; the command layer
    /// accepts N seeds and merges their loop sets into one hatch. The discovery,
    /// the island set, the
    /// single `+Z` plane rule and every refusal live in the command layer
    /// (`create_hatch_from_points`), and the fill parameters are the same session
    /// typed channel [`DrawIntent::Hatch`] reads. This is the **same**
    /// `CommandId::Hatch` the selection form commits, with a different payload.
    HatchPoints {
        seeds: Vec<Point3>,
        /// The boundary-set/Remove/Add options accumulated during the capture
        /// (default = whole-drawing discovery, nothing removed or added).
        options: HatchPickOptions,
    },
    /// BOUNDARY: create one closed polyline per boundary loop discovered from the
    /// internal point `seed`.
    ///
    /// `seed` is the one captured point, exactly as clicked. The boundary
    /// discovery (the shared HATCHPOINT pipeline: whole visible circle/full
    /// ellipse/closed polyline in the seed's `+Z` plane), the island set, the
    /// loop-to-world conversion and every refusal live in the command layer; the
    /// current selection is **not** part of this intent. The created polylines are
    /// non-associative and the source entities are retained.
    Boundary { seed: Point3 },
    /// INSERT: place a reference to the existing named block `name` so its stored
    /// base point lands on `insertion` (point-then-name capture).
    ///
    /// The block table is **not** written; the command resolves the name against
    /// the drawing's block metadata and composes
    /// `T(insertion) · T(−base_point)` (the importer's own reference convention).
    /// The name was submitted through the terminal text channel and is
    /// re-validated by the command.
    InsertBlock { insertion: Point3, name: String },
    /// TEXT: place `text` at the captured insertion point (ADR 0019 F.1).
    ///
    /// The height and the rotation are the session typed channel
    /// ([`super::ToolParameter::TextHeight`], default `2.5`, and
    /// [`super::ToolParameter::TextRotation`], degrees, default `0`), read by the
    /// command layer, so the intent stays the pure description of what the user
    /// supplied. The text is always a non-empty, at most
    /// [`super::MAX_TOOL_TEXT_CHARS`]-character string validated at capture time.
    Text { position: Point3, text: String },
    /// MTEXT: place `text` inside the wrap rectangle whose opposite corners are
    /// `first` and `opposite` (the minimal interactive subset, 2026-10-26).
    ///
    /// `first` is the insertion point (`position`). `opposite` only defines the
    /// automatic wrap boundary the caller derives as `|opposite.x − first.x|`
    /// (finite, `> 0`; a degenerate rectangle is an explicit
    /// `tool.mtext_zero_rect` refusal, never a fabricated width). The glyph
    /// height, the rotation and the attachment are the session typed channel
    /// ([`super::ToolParameter::TextHeight`],
    /// [`super::ToolParameter::TextRotation`] in degrees — converted once to the
    /// stored radians — and [`super::ToolParameter::MTextAttachment`], AutoCAD's
    /// `1..=9` codes mapped onto the domain alignment pair); all three are
    /// resolved by the caller, so they never ride this intent. Their defaults
    /// reproduce the previously fixed values: `0` rad and top-left. The text is
    /// validated at capture time (non-empty, at most
    /// [`super::MAX_TOOL_TEXT_CHARS`] characters, and newlines are accepted
    /// because the target is an `AcDbMText`).
    MText {
        first: Point3,
        opposite: Point3,
        text: String,
    },
    /// MLEADER: place `text` on a leader from `arrow` through the optional
    /// `bends` to the `landing` content-connection point (ADR 0019 decision F.2,
    /// P7c; multi-vertex capture R61).
    ///
    /// The captured points arrive exactly as clicked, in order: first point
    /// `arrow`, last point `landing`, the points between them `bends`. An empty
    /// `bends` list is the legacy two-click arrow→landing leader (the intent the
    /// old `Exact(2)` capture produced) and maps to a `bends: None` payload, so
    /// its geometry and diagnostics stay byte-for-byte the old rule. No style
    /// value rides the intent: the dogleg start, the dogleg/arrow/text sizes and
    /// the attachments are the command layer's derivation from the resolved
    /// `MLeaderStyle` table (`MultiLeaderGeometry::created_with_vertices`), and
    /// the path type follows the resolved style (the interactive tool has no
    /// `PATHTYPE` option). The text is validated at capture time (non-empty, at
    /// most [`super::MAX_TOOL_TEXT_CHARS`] characters) and re-validated by the
    /// command.
    MLeader {
        arrow: Point3,
        bends: Vec<Point3>,
        landing: Point3,
        text: String,
    },
    /// TEXTEDIT: replace the stored string of `target` with `text` (ADR 0020
    /// amendment A).
    ///
    /// `target` is the ref resolved **at capture time** (never re-picked at
    /// confirm). The command re-reads that entity and refuses by name when it is
    /// gone or no longer a single, directly addressable `Text`; it replaces only
    /// the string, leaving style/height/rotation/position/alignment untouched.
    /// The text is validated at capture time (non-empty, at most
    /// [`super::MAX_TOOL_TEXT_CHARS`] characters) and re-validated by the
    /// command.
    TextEdit { target: SelectionRef, text: String },
    /// `CHAMFEREDGE`: cut one or more edges of the selected exact solid body,
    /// in `seeds` order.
    ///
    /// `body` is the **collapsed** body ref (a face sub-element of the selected
    /// body resolves to the body; an instance path is already refused by the
    /// host). `seeds` are the pixel pick hit points, **in pick order** — the
    /// model-space seeds the kernel resolves each nearest edge from, one per
    /// click, never a work-plane projection. A single-click capture is the
    /// one-element list (the old one-edge run). The two set-back distances are
    /// the session typed channel ([`super::ToolParameter::ChamferDistanceA`] /
    /// `B`), read at execute time, so the intent carries no distance.
    ChamferEdge {
        body: SelectionRef,
        seeds: Vec<Point3>,
    },
    /// `FILLETEDGE`: round one or more edges of the selected exact solid body by
    /// the session typed radius.
    ///
    /// Same shape as [`DrawIntent::ChamferEdge`]: `body` is the collapsed body
    /// ref, `seeds` are the pixel pick hit points in pick order (the kernel's
    /// nearest-edge seeds, never a work-plane projection), and the radius is
    /// [`super::ToolParameter::FilletRadius`], read at execute time, so the intent
    /// carries no radius.
    FilletEdge {
        body: SelectionRef,
        seeds: Vec<Point3>,
    },
    /// `PRESSPULL`: move one face of the selected exact solid body by the signed
    /// session distance.
    ///
    /// `body` is the **collapsed** body ref (a face sub-element resolves to its
    /// body; an instance path is already refused by the host). `seed` is the
    /// pixel pick's hit point, never a work-plane projection. The distance is the
    /// session typed channel ([`super::ToolParameter::PressPullDistance`]), read
    /// at execute time, so the intent carries no distance.
    PressPull { body: SelectionRef, seed: Point3 },
    /// `EXTRUDE`: extrude the selected closed planar profile into a new solid.
    ///
    /// Carries no field: the selection snapshot the caller supplies is the whole
    /// input and the signed distance is the session typed channel
    /// ([`super::ToolParameter::ExtrudeDistance`]), read by the command layer.
    Extrude,
    /// `REVOLVE`: the selection is the closed profile; axis/angle are the typed channel.
    Revolve,
    /// `WELDSYMBOL`: the selection is the one weld bead; kind/length/angle are the
    /// typed channel read by the command layer.
    WeldSymbol,
    /// `DATUMPLANE`: no selection; axis/offset are the typed channel read by the
    /// command layer, and the name is auto-generated.
    DatumPlane,
    /// `DATUMAXIS`: the same zero-point shape as DATUMPLANE.
    DatumAxis,
    /// `DRAFTCHECK`: one selected exact body; pull/min-angle are the typed channel.
    DraftCheck,
    /// `THICKEN`: one selected planar sheet body; the distance is the typed channel.
    Thicken,
    /// `SWEEP`: one closed profile plus one open straight path in the selection.
    Sweep,
    /// `LOFT`: two closed planar profiles on parallel planes in the selection.
    Loft,
    /// `RECTANGROTATED`: the corner, the far end of the first edge, and a point
    /// that sets the plane and the width.
    RectangRotated {
        corner: Point3,
        edge_end: Point3,
        width_point: Point3,
    },
    /// `PIE`: the centre, a point on the circle, and a point that sets the end
    /// angle.
    Pie {
        center: Point3,
        start: Point3,
        end: Point3,
    },
    /// `SLICE`: the three free points that define the cutting plane of the one
    /// selected exact closed solid. The plane normal, the split and every
    /// degeneracy/intersection refusal are the command layer's.
    Slice {
        first: Point3,
        second: Point3,
        third: Point3,
    },
    /// `SLICE` with a non-default cutting-plane option (`XY`/`YZ`/`ZX`/
    /// `Zaxis`/`View`): the option and the captured plane/axis points exactly as
    /// clicked. The host canonicalises the option into the same three plane
    /// points the default intent travels as, so the command layer never sees a
    /// second split path. The plane normal and every degeneracy refusal are
    /// derived at that canonicalisation / in the command.
    SlicePlane {
        plane: SlicePlane,
        points: Vec<Point3>,
    },
    /// `SLICE` with a picked cutting plane (`Object` or `Surface`): the option
    /// and the one resolved entity/face reference, exactly as picked. The host
    /// re-resolves the picked geometry against the current document into
    /// `(origin, normal)` and canonicalises it into the same three plane points
    /// the other options travel as, so the command layer never sees a second
    /// split path. `Object` refuses a non-planar/collinear/unsupported object
    /// and `Surface` a non-planar/unisolated face (`slice.object_*` /
    /// `slice.surface_*`).
    SlicePick {
        plane: SlicePlane,
        pick: SelectionRef,
    },
    /// `FOLLOWME`: sweep the selected closed profile along the selected open
    /// path into a new mesh body.
    ///
    /// Carries no field: the selection snapshot the caller supplies is the whole
    /// input (one profile loop plus one open path), and the command partitions
    /// and validates it. There is no parameter, so this kind captures no points.
    FollowMe,
    /// DIVIDE the one pre-selected curve into equal arc-length parts, placing
    /// POINT marks at the division parameters (2026-11-01).
    ///
    /// Carries no field: the selection snapshot the caller supplies is the whole
    /// input and the segment count is the session typed channel
    /// ([`super::ToolParameter::DivideSegments`]), read by the command layer, so
    /// the intent stays the pure description of what the user asked for. This
    /// kind captures **no points** (the zero-point exact complement).
    Divide,
    /// `DIVIDE … B`: divide the one pre-selected curve and place an INSERT of
    /// the existing block `name` at each division point.
    ///
    /// `name` is the terminal typed string (the same text channel INSERT uses),
    /// re-validated by the command. The division points and the segment count are
    /// the command layer's; the selection snapshot travels separately.
    DivideBlock { name: String },
    /// LENGTHEN the one pre-selected curve (2026-11-01; nearest-endpoint pick
    /// 2026-11-09).
    ///
    /// The selection snapshot is the input and the mode/amount are the session
    /// typed channel ([`super::ToolParameter::LengthenMode`] /
    /// [`super::ToolParameter::LengthenValue`]) read by the command layer. `pick`
    /// is the one captured point that chooses the end which moves for the static
    /// DE/PER/TOT modes; `None` keeps the legacy "move the far end" behaviour.
    Lengthen { pick: Option<Point3> },
    /// `LENGTHEN DY`: the `pick` is the object pick and `new_end` is the point
    /// projected onto the selected curve. The command moves the end nearest
    /// `new_end` (a LINE endpoint or an ARC end) and owns every projection and
    /// degeneracy refusal.
    LengthenDynamic { pick: Point3, new_end: Point3 },
    /// SCALETEXT the pre-selected Text/MText entities' glyph height.
    ///
    /// Carries no field for the same reason as [`DrawIntent::Divide`]: the
    /// selection snapshot is the input and the factor is the session typed channel
    /// ([`super::ToolParameter::ScaleTextFactor`]) read by the command layer. This
    /// kind captures **no points** (the zero-point exact complement).
    ScaleText,
    /// BLOCK: define a named block from the selection snapshot at `base`, with
    /// the name submitted through the terminal text channel.
    ///
    /// `base` is the one captured base point, exactly as clicked; members keep
    /// their geometry bit-for-bit and only change `space`, and the reference's
    /// `T(base) · T(−base)` composition (identity) is the command layer's. The
    /// selection refs travel separately (the caller supplies the snapshot), so
    /// they never ride this intent.
    BlockDefine { base: Point3, name: String },
    /// XLINE: an infinite construction line through `base` and `through`,
    /// committed as one **finite clipped segment** on the active layer.
    ///
    /// The two points are exactly the two clicks, in order; the clip box, the
    /// span, the reduction to `SemanticGeometry::Line` and every refusal live in
    /// the command layer (`app_drawing::construction_line`), so the capture never
    /// invents a length. The stored entity keeps `type_key = "AcDbXline"`.
    XLine { base: Point3, through: Point3 },
    /// RAY: the positive half of the construction line from `base` through
    /// `through`, committed as one finite clipped segment on the active layer.
    ///
    /// Same shape and same loss as [`DrawIntent::XLine`]; the command layer stores
    /// `type_key = "AcDbRay"` and only extends along `+direction`.
    Ray { base: Point3, through: Point3 },
}
