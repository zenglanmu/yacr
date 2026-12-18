//! Long-form contracts for the 2026-11-07 2D draw/modify batch.
//!
//! One struct per command, kept in this doc module so `command_id.rs` stays
//! inside the code-size limit. The implementations live in
//! `app_drawing::draw2_batch` (creation) and `app_drawing::draw2_edit`
//! (selection edits); the shared validation/transaction discipline is the same
//! as every other create/edit command: every refusal happens before a
//! transaction opens, and one successful command is exactly one transaction /
//! one undo step.

/// `DONUT` — one filled disk or annulus.
///
/// # Input
///
/// [`crate::Draw2Payload::Donut`] carries the centre and both radii. The
/// command-line form is `DONUT <cx> <cy> <inner> <outer>`; this build has no
/// centre pick prompt, so the centre is typed rather than clicked. The declared
/// AutoCAD form `DONUT <inner> <outer>` is therefore **not** available on the
/// command line; the payload/API path is the complete one.
///
/// # Write
///
/// The command stores **one filled face** through the same triangle-mesh
/// representation `SOLID` uses (`AcDbSolid`): `inner == 0` is a triangle-fan
/// disk and `inner > 0` is a triangle strip between the outer and inner rings.
/// It lands on the session's active layer in model space, in one transaction /
/// one undo step through the shared create funnel. The face is bounded by the
/// two rings; there is no separate outline entity.
///
/// # Refusals (before any write)
///
/// * `donut.payload` — wrong payload shape;
/// * `donut.invalid_point` — non-finite centre;
/// * `donut.invalid_radius` — non-finite radius, or `inner < 0`;
/// * `donut.radius_order` — `outer <= inner`.
pub struct DonutCommand;

/// `SOLID` — one filled triangle or quadrilateral.
///
/// # Input
///
/// [`crate::Draw2Payload::Solid`] carries 3 or 4 boundary points in ring order.
/// The command-line form is `SOLID <x,y> <x,y> <x,y> [<x,y>]`.
///
/// # Representation
///
/// The existing filled-geometry representation is
/// `SemanticGeometry::Mesh(Mesh)` (the same one the importer's `SOLID`/`TRACE`
/// and `3DFACE` paths use): a triangle is one triangle, a quad is two triangles
/// `[0,1,2]` and `[0,2,3]`, with computed vertex normals and no colours. The
/// stored type key is `AcDbSolid`; the DXF exporter writes a
/// `PolyfaceMesh` for any `Mesh`, so a round-trip is **not** a SOLID record
/// (declared loss, see the batch doc). The outline is never drawn as an
/// unfilled line.
///
/// # Refusals (before any write)
///
/// * `solid.payload` — wrong payload shape;
/// * `solid.point_count` — fewer than 3 or more than 4 points;
/// * `solid.invalid_point` — a non-finite point;
/// * `solid.not_planar` — points off one `+Z` plane;
/// * `solid.duplicate_point` — two consecutive points coincide;
/// * `solid.self_crossing` — the quad's edges cross;
/// * `solid.zero_area` — the face encloses no area.
pub struct SolidCommand;

/// `HELIX` — a flat 2D spiral polyline.
///
/// # Input
///
/// [`crate::Draw2Payload::Helix`] carries the base point, the final radius, the
/// turn count and the height. The command-line form is
/// `HELIX <base x> <base y> <radius> <turns> <height>`.
///
/// # Write
///
/// The command stores one open `SemanticGeometry::Polyline` in the XY plane at
/// the base point's Z: the radius grows linearly from 0 to `radius` over
/// `turns` revolutions, sampled at up to 64 vertices per turn (bounded to 4096
/// vertices). One transaction / one undo step on the active layer.
///
/// # Height
///
/// `height == 0` is the flat spiral this build implements. Any positive height
/// is the **3D spring**, which is NOT IMPLEMENTED and is refused by name
/// (`helix.3d_not_implemented`) rather than silently flattened. A negative or
/// non-finite height is `helix.invalid_height`.
///
/// # Refusals (before any write)
///
/// * `helix.payload` — wrong payload shape;
/// * `helix.invalid_point` — non-finite base;
/// * `helix.invalid_radius` — non-positive/non-finite radius;
/// * `helix.invalid_turns` — non-positive/non-finite turns;
/// * `helix.invalid_height` — negative/non-finite height;
/// * `helix.3d_not_implemented` — `height > 0`.
pub struct HelixCommand;

/// `MLINE` — a partial multiline: the mitered element LINEs around a baseline.
///
/// # Input
///
/// [`crate::Draw2Payload::Mline`] carries the baseline vertices (2..=1024), an
/// optional spacing and a lateral offset. The command-line form is
/// `MLINE <spacing> <offset> <x1,y1> <x2,y2> [<x3,y3> …]`. When `spacing` is
/// `None`, the current `MLSTYLE` style's spacing is used (the style store feeds
/// the command); an explicit spacing overrides it for this invocation only.
///
/// # Write
///
/// **One `SemanticGeometry::Line` per element per segment** — `2·(N-1)` lines
/// for an `N`-point baseline — parallel to each baseline segment at
/// `±spacing/2 + offset` measured along the segment's XY normal. Interior
/// vertices are **mitered** (the offset lines' intersection), which is MLINE's
/// default join, so an element turns a corner without a notch or a doubled
/// segment. One transaction / one undo step on the active layer.
///
/// The two-line count per segment is this build's fixed element count: MLINE
/// styles carry a name and a spacing but no element table.
///
/// # NOT IMPLEMENTED
///
/// The stored `AcDbMline` entity (so joins/caps/fill cannot be *edited* later),
/// caps and fill, style element definitions, and bevel/arc joins (miter only).
/// An `MLSTYLE` element/cap table does not exist, so caps cannot be requested:
/// the written geometry is the default uncapped, mitered multiline. The command
/// is a declared partial MLINE.
///
/// # Refusals (before any write)
///
/// * `mline.payload` — wrong payload shape;
/// * `mline.point_count` — fewer than two or more than 1024 baseline points;
/// * `mline.invalid_point` — a non-finite point;
/// * `mline.degenerate_baseline` — a baseline segment of zero length;
/// * `mline.join_degenerate` — an exact 180° reversal (no finite miter);
/// * `mline.invalid_spacing` — non-positive/non-finite spacing;
/// * `mline.invalid_offset` — non-finite offset.
pub struct MlineCommand;

/// `MLSTYLE` — the bounded multiline style table saved with the drawing.
///
/// # Input
///
/// `MLSTYLE LIST` reports every stored style. `MLSTYLE SET <name> <spacing>`
/// creates or updates one style and makes it current. The name is one token
/// (no spaces), trimmed, non-empty, at most 64 characters and single-line.
///
/// # State
///
/// The store lives on [`crate::SessionState`] (`ml_styles`), is capped at
/// [`crate::MULTILINE_STYLE_CAP`] (16) entries and is persisted **in the
/// drawing** (`.ymodel` `document.json` → `variables.multiline_styles`), so a
/// change marks the document dirty. The default style is `STANDARD` at spacing
/// `1.0`; a table that is only that default writes no header block. The
/// command itself writes no entity or table row, so it is legal in Viewer mode.
///
/// # Refusals (before any state change)
///
/// * `mlstyle.payload` — wrong payload shape;
/// * `mlstyle.invalid_name` — empty/blank/too long/multi-line name;
/// * `mlstyle.invalid_spacing` — non-positive/non-finite spacing;
/// * `mlstyle.capacity` — creating a seventeenth style.
///
/// NOT IMPLEMENTED: DWG `MLSTYLE` records, element tables, caps/joins,
/// linetypes and colours. The `.ymodel` block stores exactly name, spacing and
/// the current style; nothing else is fabricated.
pub struct MlStyleContract;

/// `TREX` — trim or extend the current selection against itself.
///
/// # Input
///
/// `TREX TRIM|EXTEND` over the **current selection**. Every selected,
/// directly addressable model-space object is a target; every *other* selected
/// object is a boundary. There is no boundary prompt and no pick prompt: the
/// kept side of a TRIM target is the piece containing the target's parametric
/// midpoint (`u = 0.5`), and EXTEND grows the target's `u = 1` end. This
/// declared divergence makes the command deterministic without a click.
///
/// # Reuse
///
/// The command reuses the existing `TRIM`/`EXTEND` planner
/// (`plan_trim` / `plan_extend`) and its boundary collector — there is no
/// second trim implementation. A target whose plan refuses (no intersection,
/// degenerate pick, unsupported continuation) is skipped with a
/// `trex.skipped` diagnostic; an unsupported *boundary* geometry refuses the
/// whole command before any write.
///
/// One transaction / one undo step for every changed target.
///
/// # Refusals (before any write)
///
/// * `trex.payload` — wrong payload shape;
/// * `trex.selection` — fewer than two selected objects;
/// * `trex.not_addressable` — a ref from another document, a block-instance
///   member, a sub-element, a missing entity or a non-model-space row;
/// * `trex.unsupported_boundary` — a selected object that cannot bound a cut.
pub struct TrexCommand;

/// `EXTRIM` — trim crossing objects at one boundary.
///
/// # Input
///
/// [`crate::Draw2Payload::Extrim`] carries the boundary ref and the crossing
/// targets. The command-line form with `CommandPayload::None` uses the current
/// selection: the **first** selected object is the boundary and the rest are
/// targets (declared choice; there is no second pick prompt).
///
/// # Reuse and write
///
/// Each target is trimmed with the existing `plan_trim` planner (LINE, ARC,
/// CIRCLE, ELLIPSE/elliptical arc, SPLINE) or, for an `LWPOLYLINE` target, with
/// the shared `plan_trim_polyline` planner — there is no second trim
/// implementation, and the support domain is exactly TRIM's cuttable set. The
/// boundary may be a `Line`, `Circle`, `Arc`, `Ellipse`, `Polyline` (straight or
/// bulged) or `Spline` (the collector's supported set); any boundary outside it
/// is refused by name before anything is planned.
///
/// # The side rule (declared divergence)
///
/// AutoCAD asks for a side point and deletes the crossing portions on that side.
/// This payload has no side channel, so each target keeps the window containing
/// its **own parametric midpoint** (a polyline uses its arc-length midpoint) and
/// discards the rest. That is the project's existing TRIM keep-window rule, it is
/// deterministic, and it trims the outside of a closed boundary when the target's
/// midpoint lies inside it.
///
/// # Per-target skips
///
/// A target kind outside the domain (INSERT, HATCH, MESH, POINT, …) is a **named
/// per-object skip** (`extrim.unsupported_target`, carrying the planner's own
/// reason) and the remaining targets are still cut, so one un-cuttable neighbour
/// cannot silently discard the rest of the trim. A plan-level refusal for a
/// supported kind is `extrim.skipped`; sampled (approximate) cut points from a
/// SPLINE boundary are reported per target as `extrim.approximate_cut`. When no
/// target needed a change the outcome is `extrim.nothing_changed` with no
/// transaction. Every write is one transaction / one undo step.
///
/// # Refusals (before any write)
///
/// * `extrim.payload` — wrong payload shape;
/// * `extrim.selection` — no boundary or no targets;
/// * `extrim.boundary_is_target` — the boundary is also listed as a target;
/// * `extrim.not_addressable` — a foreign ref, block member, sub-element,
///   missing entity or non-model-space row;
/// * `extrim.unsupported_boundary` — the boundary geometry cannot bound a cut.
pub struct ExtrimCommand;

/// `MPEDIT` — apply one `PEDIT` option to every selected polyline.
///
/// # Input
///
/// `MPEDIT <PEDIT option>` over the current selection
/// ([`crate::Draw2Payload::Mpedit`]). The grammar is exactly the full `PEDIT`
/// option line. `CLOSE`/`OPEN`/`REVERSE` run the batch planner; `JOIN`, `FIT`,
/// `SPLINE`, `DECURVE`, `WIDTH <w>`, `LTYPE GEN` and `UNDO` delegate to the
/// shared `PEDIT` executor, so their selection rules and named refusals are
/// PEDIT's (`MPEDIT WIDTH` is the multi-selection uniform-width write;
/// `LTYPE GEN` is the shared `pedit.ltype_gen_unsupported` refusal because the
/// entity model has no `plinegen` flag).
///
/// # Write
///
/// Every selected, directly addressable model-space `LWPOLYLINE` is changed in
/// **one** transaction / one undo step. Non-polyline selected objects are
/// per-entity `mpedit.skipped` diagnostics and do not fail the command; a
/// polyline already in the requested state is reported as
/// `mpedit.unchanged` and not staged. With no eligible polyline the command is
/// an `mpedit.nothing_changed` no-op (no transaction, no undo entry). Delegated
/// options keep PEDIT's whole-batch refusal instead of a partial write (for
/// example a heterogeneous `WIDTH` batch refuses the non-polyline by name).
///
/// All work is done before the transaction opens, so a refusal changes nothing.
///
/// # Refusals (before any write)
///
/// * `mpedit.payload` — wrong payload shape;
/// * `mpedit.selection` — an empty selection.
pub struct MpeditCommand;

/// `DRAWORDER` — rewrite draw order **within each draw-order scope**.
///
/// # Input
///
/// `DRAWORDER FRONT|BACK|ABOVE|BELOW` over the current selection
/// ([`crate::Draw2Payload::DrawOrder`]). Refs must be directly addressable (no
/// block instance, no sub-element) but may live in any scope.
///
/// # Scopes
///
/// A scope is one `SpaceId`: model space, one paper layout, or one block
/// definition — the only sequences every consumer of `DbEntity::draw_order`
/// groups by (the rule `HATCHTOBACK` already follows). Each scope is planned
/// against its **own** non-selected rows, so a layout's order is never compared
/// with model space and a block definition's members only with each other.
///
/// # Semantics
///
/// * `FRONT` moves the selected objects of each scope above that scope's highest
///   non-selected order, preserving the selection's relative order; a scope with
///   no non-selected row is left alone (nothing to be in front of).
/// * `BACK` is the mirrored rule below the scope's lowest non-selected order.
/// * `ABOVE` / `BELOW` use the **first selected** object as the reference and
///   move the rest immediately above/below it **in the reference's scope**,
///   preserving the moving set's relative order; that scope's rows on the same
///   side are shifted by the needed amount. A mover in a different scope from the
///   reference is refused (`draworder.reference_scope`), because "above object X"
///   has no meaning across two independent sequences.
///
/// Every scope is planned before anything is staged, so an `i64` overflow in any
/// scope refuses the whole run. When no row really changes the command is a
/// `draworder.unchanged` no-op; otherwise all changed rows are one transaction /
/// one undo step.
///
/// # Refusals (before any write)
///
/// * `draworder.payload` — wrong payload shape;
/// * `draworder.selection` — an empty selection;
/// * `draworder.reference_required` — `ABOVE`/`BELOW` with fewer than two
///   selected objects (there is no separate reference prompt);
/// * `draworder.reference_scope` — a mover in another scope from the reference;
/// * `draworder.not_addressable` — a foreign ref, block-instance member,
///   sub-element or missing entity;
/// * `draworder.order_exhausted` — a target order would overflow `i64`.
pub struct DrawOrderCommand;

/// `SLOT` — one model-space obround built from four real entities.
///
/// # Input
///
/// [`crate::SlotInput`] carries the two centreline endpoints and the full width.
/// The command-line form is `SLOT <x1> <y1> <x2> <y2> <width>` (all finite,
/// `width > 0`); the endpoints are in the XY plane (`z = 0` from the typed line).
///
/// # Write
///
/// Two parallel `LINE`s at `±width / 2` from the centreline plus one
/// semicircular `ARC` at each endpoint, all on the session's active layer in
/// model space with sequential draw order. One transaction / one undo step
/// covers all four rows.
///
/// # Refusals (before any write)
///
/// * `slot.invalid_point` — a non-finite endpoint;
/// * `slot.invalid_width` — a non-finite or non-positive width;
/// * `slot.degenerate` — the endpoints coincide (no XY centreline direction).
pub struct SlotCommand;
