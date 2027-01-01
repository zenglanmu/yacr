// file-size-exempt: single enum definition cannot be split across files
//! The `CommandId` vocabulary enum, split out of `command_id.rs` (2026-11-12) so
//! both files stay inside the 1000-line code gate; `command_id.rs` re-exports it.
use super::ExtendedCommandId;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandId {
    OpenDrawing,
    /// Host-owned (no document factory): a platform host performs the work.
    NewDrawing,
    /// Host-owned: closes the current drawing. The platform host drops the document and shows its start page once nothing is open.
    CloseDrawing,
    /// Host-owned (no file chooser): a platform host exports SVG/PDF.
    PlotDrawing,
    /// Host-owned (no file chooser): capture the current CAD layer frame as a PNG (the viewport image, not the paper-space vector plot).
    CaptureFrame,
    /// Host-owned (no file chooser): a platform host saves the native `.ymodel` archive (ADR-0041 D1). Never a lossy export.
    SaveDrawingAs,
    /// Host-owned (no file chooser): a platform host exports to another format; the chosen target's extension decides the writer (ADR-0041 D2).
    Export,
    CancelLoading,
    Pan,
    /// Change the viewpoint without moving the model; the payload selects the form. View-only, so Viewer mode allows it. Full contract: [`crate::command_id::zoom`].
    Zoom,
    FitDrawing,
    ResetView,
    /// `SOFTENEDGES [<angle>]`: SketchUp's soften-edges display write.
    SoftenEdges,
    /// `CONSTRUCTION`: toggle sketch construction geometry on the selected 2D curves/points (Work-only display metadata).
    Construction,
    /// `SCENE SAVE|RESTORE|LIST|DELETE`: persisted scenes (`tables/scenes.json`).
    Scene,
    /// `SECTIONPLANE [ON|OFF|TOGGLE|CLEAR|LIST|SET ...]`: the document section plane (`tables/sections.json`), clipped by the model-space scene build.
    SectionPlane,
    /// `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET <crs_name> ...]`: the stored document georeference (`tables/georeference.json`). The bare/REPORT form is read-only and Viewer-legal; SET/RESET are Work-only one-revision, one-undo-step writes of the whole slot (no projection or GIS computation).
    GeographicLocation,
    /// `SHADOWS [ON|OFF|SUN <azimuth> <elevation>]`: the document sun used for shading (`tables/display.json`). Cast shadows are NOT IMPLEMENTED.
    Shadows,
    /// `FOG [ON|OFF|RANGE <start> <end>|COLOR <r> <g> <b>]`: the document's distance fog (`tables/display.json`).
    Fog,
    /// `TEXT3D <x> <y> <z> <height> <extrusion> <text>`: one extruded glyph mesh (`AcDbSubDMesh`).
    Text3d,
    /// `OUTERSHELL`: union the selected closed mesh bodies into one outer surface.
    OuterShell,
    /// `TRIMSOLID`: subtract the selected cutters from the first selected mesh body.
    TrimSolid,
    /// `SPLITSOLID`: split the first selected mesh body by the union of the others.
    SplitSolid,
    /// `CAMERA`: place a perspective viewpoint from a captured eye point and a
    /// target point (SketchUp Position Camera). View-only.
    PositionCamera,
    /// `WALK`: move the perspective eye horizontally (SketchUp Walk). View-only.
    Walk,
    /// `LOOKAROUND`: turn the perspective view about its eye (SketchUp Look Around). View-only.
    LookAround,
    /// `MATCHPHOTO`: the photo-matching panel's action; the model is NOT IMPLEMENTED, so it is a stable named refusal.
    MatchPhoto,
    /// `OVERLAYS`: the overlays panel's management action; there is no
    /// user-managed overlay model, so it is a stable named refusal.
    Overlays,
    ToggleLayer,
    /// Atomically publish a nonempty batch of temporary layer overrides. Allowed in Viewer and Work; no drawing write, reparse or undo entry.
    SetLayerVisibilities,
    RestoreLayers,
    /// `LAYERP`: pop the bounded layer-override snapshot (payload `None`); session state only (Viewer-legal). Contract: [`crate::layer_history`].
    LayerPrevious,
    /// `LAYISO`: hide every layer the selection is not on (plus the current layer) using session visibility overrides only. Full contract:
    /// [`crate::command_id::layers::IsolateLayersCommand`].
    IsolateLayers,
    /// `LAYOFF`: turn off exactly the selection's layers (the current layer excepted) using session visibility overrides only. Full contract:
    /// [`crate::command_id::layers::LayOffCommand`].
    LayOff,
    SwitchSpace,
    /// `MODEL`: payload-free spelling of `SPACE MODEL` (session state only).
    ModelSpace,
    Select,
    /// Select visible model-space pick items without editing the drawing. Requires `CommandPayload::None`; incomplete picking is explicitly refused.
    SelectAll,
    /// `SELECTSIMILAR`: add every visible active-space item matching a selected item to the selection.
    /// Payload is `None` (default type+layer+name) or the typed `SelectSimilarSettings` subset; read-only.
    SelectSimilar,
    /// Select model-space items in a window/crossing rectangle without editing the drawing (ADR 0014 B); requires `CommandPayload::BoxSelect`.
    SelectInBox,
    /// `DIST`: the interactive distance measurement. Contract: [`crate::command_id::measuregeom`].
    Measure,
    /// `MEASURE` (Work-only): a POINT every arc-length interval; sees [`crate::app_drawing::measure_points`].
    MeasurePoints,
    /// Confirm the points captured by the active open-ended measurement tool.
    ConfirmMeasurement,
    /// Cancel the active tool without committing anything.
    CancelMeasurement,
    /// `AREA OBJECT`: exact area of one selected closed entity, computed from its stored geometry.
    /// Full contract: [`crate::command_id::area_object`].
    AreaObject,
    Undo,
    Redo,
    Resources,
    Diagnostics,
    /// `AUDIT` (`Fix any errors detected? [Yes/No]`, default No; `AUDIT YES` repairs only validator-accepted normalizations and is refused in Viewer).
    /// Contract: [`crate::app_audit`].
    AuditDrawing,
    SwitchBackend,
    Switch2d3d,
    StandardView,
    /// `cad_set_view`: one absolute camera pose or a host-fitted preset.
    /// Not a router selector (no `SETVIEW` text command): the typed channel is the only entry; view-only.
    SetView,
    /// `PLAN`: display the top/plan 2D view — the same observation as [`crate::StandardView::Top`], recording one `ZOOM PREVIOUS` step when it leaves a
    /// 3D view and doing nothing while already 2D. AutoCAD's UCS/World/Current choices are **NOT IMPLEMENTED** (no UCS model); any payload is refused. View-only.
    PlanView,
    Orbit,
    SwitchProjection,
    /// Switch the session between Viewer and Work mode (audit U02).
    /// Allowed in both directions and in both modes: the mode change itself is not a Work-only operation, but it cancels any unconfirmed tool. The
    /// command layer still refuses every Work-only command while in Viewer mode.
    SetMode,
    /// Draw a LINE through two payload points into model space. Work-only.
    CreateLine,
    /// Draw a CIRCLE with a centre and an edge point. The radius is the exact centre→edge distance and must be positive. Work-only.
    CreateCircle,
    /// `CIRCLE 2P`: draw a CIRCLE through two diameter endpoints (`Points([first, second])`).
    /// Degenerate input is `circle2p.degenerate`; one entity / one undo step. Work-only.
    CreateCircle2P,
    /// `CIRCLE 3P`: draw a CIRCLE through three points.
    /// Payload is `Points([first, second, third])`. The circumcircle comes from the **one** construction ARC already uses
    /// ([`crate::draw_tool::arc_parameters`]), so a CIRCLE 3P and an ARC through the same three points share a centre and radius (the arc's start/sweep
    /// are simply ignored). A non-finite, coincident or collinear triple is `circle3p.degenerate` and changes nothing. Work-only.
    CreateCircle3P,
    /// `CIRCLE D`: draw a CIRCLE from a centre and a **diameter** point (`Points([center, diameter])`). Unlike [`CommandId::CreateCircle`] the second
    /// pick lies on the far side, so the stored radius is **half** the centre→pick distance (AutoCAD's Diameter option). A non-finite pair or a zero
    /// distance is `circlediameter.degenerate`. Work-only.
    CreateCircleDiameter,
    /// `CIRCLE TTR`: tangent-tangent-radius capture (two entity picks, then a
    /// typed radius). Work-only because the commit writes one circle.
    CreateCircleTtr,
    /// Draw an ARC through three points (start, a point on the arc, end) on the work plane. The three points must be non-collinear and finite; a
    /// degenerate input is an explicit refusal that changes nothing. Work-only.
    CreateArc,
    /// `ARC2POINT`: SketchUp's 2 Point Arc. Payload is `Points([start, end, bulge])`; the third pick's perpendicular distance from the chord is
    /// the sagitta, from which the on-arc midpoint is derived and handed to the same circumcircle construction ARC uses. A non-finite triple, a
    /// zero chord or a zero bulge is `arc2point.degenerate` and changes nothing. Work-only.
    CreateArc2Point,
    /// Draw an open LWPOLYLINE through at least two finite, not-all-identical payload points on the active layer: `Points` authors straight segments
    /// (`closed == false`) with the **uniform width** from the `polylineWidth` tool parameter (default `0`, hairline); `Geometry(Polyline)` preserves
    /// bulges, closed and `width`; per-vertex taper is not modeled. Work-only.
    CreatePolyline,
    /// `WIPEOUT`: closed polygon mask; see [`crate::command_id::draw_variants`].
    Wipeout,
    /// Draw an axis-aligned RECTANG from two opposite corners: a closed four-vertex LWPOLYLINE (one zero bulge per vertex) on the active layer. Payload
    /// is `Points([corner1, corner2])` in click order; the handler canonicalises the winding and refuses a non-finite, degenerate (zero width/height) or
    /// non-coplanar pair. Work-only.
    CreateRectangle,
    /// Draw a full ELLIPSE by AutoCAD's **axis-endpoint method**: the two endpoints of the first axis plus a third point giving the distance to the
    /// other axis. Payload is `Points([p1, p2, p3])` in click order; the handler builds the `SemanticGeometry::Ellipse` (centre, `+Z` normal, longer
    /// axis as `major_axis`, `ratio <= 1`) and refuses a non-finite, degenerate (coincident endpoints / third point on the first axis) or non-coplanar
    /// triple. The centre method is not implemented. Work-only.
    CreateEllipse,
    /// Draw a closed regular POLYGON **inscribed** in the circle through a centre pick and a radius point; the side count is the session sysvar
    /// ([`crate::SessionState::polygon_sides`], 3..=1024), not a payload field. The handler builds the closed `n`-vertex LWPOLYLINE and refuses a
    /// non-finite, zero-radius, non-coplanar or out-of-range input. Work-only.
    CreatePolygon,
    /// `POLYGON CIRCUMSCRIBED`: see [`crate::command_id::draw_variants`].
    CreatePolygonCircumscribed,
    /// Place a single POINT at the payload position. Payload is `Points([position])` in click order; the handler stores `SemanticGeometry::Point` and
    /// refuses a non-finite position, a mismatched payload (a `Geometry` or a non-singleton point list) and a missing active layer. A single point has
    /// no coplanarity constraint (it is trivially coplanar), so the `+Z` refusal is vacuous. AutoCAD documents one `Specify a point`;
    /// **repeat-until-Enter placement is NOT IMPLEMENTED** (unverified). Work-only.
    CreatePoint,
    /// Draw a fit-point SPLINE through the payload fit points (at least four, degree 3, clamped chord knots) as one `SemanticGeometry::Spline`. The
    /// handler delegates the interpolation to `cad_geometry::spline::fit_points_to_cubic_spline` and refuses fewer than four fit points, non-finite or
    /// non-coplanar `+Z` points, a mismatched payload, a missing active layer, and every degenerate-chord / numerically singular input the geometry core
    /// raises. Work-only.
    CreateSpline,
    /// `TEXT`: one point + terminal text; rotation from `textRotation`; single line only. Full contract: `crate::app_drawing::drawing_create`.
    CreateText,
    /// `MTEXT`: two-corner multiline text creation; width `None` = no wrap, `Some(w)` must be finite and `> 0`; one transaction/one undo. Full contract:
    /// `docs/compatibility.md` and `crate::app_drawing::mtext_create`.
    CreateMText,
    /// `SHAPE`: one glyph of a compiled SHX shape font.
    /// Payload is [`crate::CommandPayload::Shape`] `{ name, code, position, size, rotation, font }`. `code` is the font's shape number; `code == 0` is
    /// the name form, which stores the name and leaves the existing honest partial representation (this build's SHX parser keeps codes, not names). The
    /// font is the explicit payload key or the drawing's `Standard` style font, and a shape with neither is `shape.font_missing` — never an invented
    /// typeface. Degenerate size, a non-finite point/rotation, a bad code/name and a missing font are all named refusals. One entity / one transaction /
    /// one undo step on the active layer. Work-only. Contract: `crate::app_drawing::shape`.
    CreateShape,
    /// `MLEADER`: arrow -> landing plus MText / block / tolerance / no content. Full contract: `crate::app_drawing::mleader` and
    /// `docs/compatibility.md`.
    MLeader,
    /// TEXTEDIT: replace the text string of an **existing text-bearing entity** (TEXT / MTEXT / MULTILEADER text; ADR 0020 amendment options A+B,
    /// ADR-0021 D4).
    /// Payload is `TextEdit { target, text }`: the ref resolved at pick time (or the current single selection for the panel path) plus the replacement
    /// string. The handler re-reads the entity at apply time and refuses by name when it is gone or no longer a directly addressable text entity (a
    /// content-less MULTILEADER is `textedit.mleader_content_not_text`), so a stale pick can never be retargeted. Only the string changes — style,
    /// height, rotation, position, alignment and, for a leader, the override mask/style snapshot/width/attachment and a **rebuilt** display — through
    /// `update_entity` in **one** transaction / one undo step. Compound children and block-instance members are **not** addressable: a ref with an
    /// instance path or sub-element is refused instead of being reached into. Text validation matches the `TEXT` channel (empty/whitespace-only and more
    /// than [`crate::draw_tool::MAX_TOOL_TEXT_CHARS`] characters are refusals that write nothing). An `AcDbText` draft containing a newline is refused
    /// with `textedit.newline_text`; `AcDbMText`/MULTILEADER drafts store newlines as `\P`. Work-only.
    TextEdit,
    /// DIMLINEAR: a **horizontal or vertical** linear dimension through two extension-line origins and a dimension-line location (ADR 0017 C, P5c); payload `Points([first, second, location])`, direction from the location, refuses non-plan/coincident/ambiguous/zero; built through the shared synthesis on the active layer in one transaction / one undo step; non-associative, Work-only.
    DimLinear,
    /// DIMALIGNED: draw a dimension whose line is **parallel** to the line joining the two extension-line origins (ADR 0017 decision C, P5c). Payload is
    /// `Points([first, second, location])`; the handler measures the true origin-to-origin distance and refuses a non-plan triple, coincident origins
    /// and a zero measurement. Same single-entity / one-transaction / active-layer funnel as [`CommandId::DimLinear`]. Non-associative. Work-only.
    DimAligned,
    /// DIMRADIUS: draw a **radius** dimension for a picked arc/circle (ADR 0017 decision C, P5d). The **only** entry point is an entity pick of an arc
    /// or circle (a fillet arc counts), followed by the dimension-line location. Payload is `DimRadial { target, location }`. The handler resolves the
    /// entity, places the leader point on the circle along the location pick's direction, stores the centre in the group-10 slot, and refuses a
    /// non-arc/circle pick, an off-plane entity or location, a degenerate radius and a location at the centre. Built through the shared synthesis from
    /// the resolved current style (`Standard`) and inserted on the active layer in one transaction / one undo step. Non-associative. Work-only.
    DimRadius,
    /// DIMDIAMETER: draw a **diameter** dimension for a picked arc/circle (ADR 0017 decision C, P5d). Same two-step capture as [`CommandId::DimRadius`];
    /// the group-10 slot is the **opposite chord point** and the measurement is the diameter. Same single-entity / one-transaction / active-layer
    /// funnel. Non-associative. Work-only.
    DimDiameter,
    /// DIMCENTER: create the **non-associative centre mark or centrelines** of a picked arc/circle as **plain geometry** (ADR 0017 decision C/D.7, P5d)
    /// — ordinary LINE entities, **not** a `DIMENSION`. Payload is `DimCenter(target)`. The resolved `DIMCEN` drives the result: `> 0` a centre mark, `<
    /// 0` centrelines, `0` nothing (an explicit diagnostic with no transaction). One transaction / one undo step on the active layer; refuses a
    /// non-arc/circle pick, an off-plane entity, a degenerate radius and a missing active layer. Work-only.
    DimCenter,
    /// DIMANGULAR: draw an angular dimension (ADR 0017 decision C, P5e). One interactive tool takes **two line picks** (the vertex is their infinite
    /// intersection, U-8, pinned against the committed QCAD fixtures; the location pick selects one of the four angles) **or** the **three-point**
    /// construction (vertex, two side points, arc location): the mixed first step (`CaptureStep::PickOrPoint`) decides the form, and a capture of the
    /// other kind is the named `dimangular.capture.mixed` refusal. Refuses a non-line pick, parallel/collinear lines, coincident points, an off-plane
    /// input, a location at the vertex and a missing active layer. Built through the shared synthesis from the resolved current style (`Standard`) and
    /// inserted as one `AcDbDimension` in one transaction / one undo step. Non-associative. Work-only.
    DimAngular,
    /// DIMORDINATE: draw an ordinate dimension from a feature point and a leader endpoint (ADR 0017 decision C, P5e). The axis follows the documented
    /// auto rule (a greater Y difference measures the X ordinate; the unstated equal case is **our** declared choice of Y) unless
    /// [`crate::OrdinateDimensionCommand::axis`] forces one. The measurement is the feature's datum-relative (world-origin-relative) X or Y coordinate
    /// **magnitude** (P5b: signed ordinates are not modelled). Refuses a zero-length leader, an off-plane input, non-finite points and a missing active
    /// layer. One transaction / one undo step on the active layer. Non-associative. Work-only.
    DimOrdinate,
    /// DIMBASELINE: stack **N** linear dimensions off one picked **linear** base dimension (ADR 0017 decision C, P5f).
    /// Payload is `DimChain { base, points }`: the base dimension ref resolved at pick time plus the N picked points in pick order. Row `i` (`i =
    /// 1..=N`): `first = base.first`, `second = P_i`, `rotation = base.rotation`, `dimension_line = base.location + n̂ · (i · DIMDLI)` where `n̂ =
    /// ±rot90(dir)` is the normal **away from that row's measured geometry** (the sign that makes `dot(base.location − midpoint(first, second), n̂) >
    /// 0`).
    /// Refusals (named, nothing written, no transaction): a base that is missing, from another document, an instance-path/sub-element ref, or not a
    /// `DimensionKind::Linear` dimension (aligned/angular/radial/ordinate are refused by name), zero picked points, a non-finite point, an
    /// off-`+Z`-plane input, a row that measures zero, an undecidable stacking normal (the base dimension line lies on the measured points — the side is
    /// never guessed), a non-positive row spacing, a missing active layer and Viewer mode.
    /// All N dimensions are built through the shared synthesis and inserted in **one transaction / one undo step** on the active layer. Non-associative.
    /// Work-only.
    DimBaseline,
    /// DIMCONTINUE: see [`crate::command_id::dimension_chain`].
    DimContinue,
    /// DIMROTATED (Work-only): a linear dimension whose dimension line is rotated to the session angle; see [`crate::command_id::dimension_extra`].
    DimRotated,
    /// DIMSPACE (Work-only): equal automatic re-spacing of the selected linear dimensions; see [`crate::command_id::dimension_extra`].
    DimSpace,
    /// HATCH (Work-only): fill boundary entities with the session pattern parameters; one `AcDbHatch` entity in one transaction.
    /// `Hatch { refs }` is the **pre-selection** form, `HatchPattern { refs, request }` adds the typed pattern name and
    /// `HatchPoints { seeds, options }` is the command's **Pick points** form (the `HatchPick` capture: internal point(s) resolved by
    /// the HATCHPOINT pipeline). Full contract: [`crate::command_id::hatch`].
    Hatch,
    /// HATCHPOINT: create a HATCH from **one internal point** (project-specific selector, like SELECTINBOX/GRIPSTRETCH). Payload is `HatchPoint { seed
    /// }`.
    /// The command layer discovers the **smallest visible closed boundary** that contains the picked point, includes every nested closed boundary as an
    /// island, and fills with the same session typed channel ([`crate::draw_tool::ToolParameter::HatchPatternType`] … `HatchStyle`) the pre-selection
    /// HATCH reads.
    /// The shared internal-point discovery and every declared v1 limit (whole visible `Circle`/full `Ellipse`/closed `Polyline` only, `+Z` plane only,
    /// on-edge/no-boundary/ambiguous refusals, one transaction, no associativity) are documented once in [`crate::command_id::boundary`]. Work-only
    /// (Viewer mode refuses it at the command layer).
    HatchPoint,
    /// BOUNDARY (Work-only): one closed, non-associative polyline per boundary loop discovered from one internal point, on the active layer, in one
    /// transaction. Source entities are retained; `-BOUNDARY` options are NOT IMPLEMENTED. Full contract: [`crate::command_id::boundary`].
    Boundary,
    /// HATCHGENERATEBOUNDARY: see [`crate::command_id::hatch_generate_boundary`].
    HatchGenerateBoundary,
    /// HATCHTOBACK: see [`crate::command_id::hatch_to_back`].
    HatchToBack,
    /// GRADIENT: see [`crate::command_id::gradient`].
    Gradient,
    /// HATCHEDIT: see [`crate::command_id::hatchedit`].
    HatchEdit,
    /// Translate one or more selected entities by a world delta. Exactly one transaction and one undo step for the whole selection. Work-only.
    MoveEntities,
    /// MOVE array: create `count` copies at the current move delta, leaving the
    /// original (the `3x`/`3*`/`3/` suffix). One transaction and one undo step.
    MoveArray,
    /// Trim one LINE/ARC/CIRCLE/ELLIPSE/SPLINE/LWPOLYLINE against LINE/ARC/CIRCLE/ELLIPSE/LWPOLYLINE/SPLINE boundaries (the honest subset of §3 of
    /// `docs/drawing-edit.md`); sampled SPLINE boundaries are reported as approximate, every other kind is a named refusal. Work-only.
    TrimEntity,
    /// Extend one LINE/ARC/ELLIPSE/open SPLINE to the nearest crossing ahead (same boundary subset as TRIM); a SPLINE grows along its end tangent as a
    /// straight tail (control points/weights/degree kept, C0/G1 joint), and a closed frame, unclamped end or degenerate tangent are named refusals.
    /// Work-only.
    ExtendEntity,
    /// `BREAK` one LINE/ARC/CIRCLE/SPLINE between two picked points and keep the complementary piece(s) (Work-only). Payload is
    /// [`crate::CommandPayload::Break`] `{ target, first, second }`: the first click is both the entity pick and the first break point, the second click
    /// is the second break point (no `F` override, no multiple-break mode). Picks are projected onto the target's parameter space and the span between
    /// them removed; the source is retained as the first piece and one fresh entity (second piece / CIRCLE complement) is inserted when needed.
    /// Refusals (nothing written): `break.invalid_point`, `break.not_addressable`, `break.target_missing`, `break.projection_failed`,
    /// `break.pick_outside_span`, `break.zero_span`, `break.whole_curve`, `break.degenerate_piece`; a LWPOLYLINE (or any other kind) is the shared
    /// `Unsupported`. One transaction / one undo step.
    Break,
    /// CHAMFER two straight lines: trim/extend both to the corner of the two infinite lines (when both distances are 0) or to the offset points, joining
    /// them with one new LINE (ADR 0016 decision C). The two picks are the two picked lines; the distances come from the session typed channel
    /// ([`crate::draw_tool::ToolParameter::ChamferDistanceA`]/`B`). One transaction and one undo step. Work-only.
    ChamferLines,
    /// FILLET two straight lines: trim/extend both to the corner (radius 0) or to the tangent points of a tangent ARC of the session radius, on the pick
    /// side (ADR 0016 decision B). The two picks are the two picked lines; the radius comes from the session typed channel
    /// ([`crate::draw_tool::ToolParameter::FilletRadius`]). One transaction and one undo step. Work-only.
    FilletLines,
    /// `CHAMFER POLYLINE`: the AutoCAD **Polyline mode** of CHAMFER as its own selection-based selector. Payload is [`crate::CommandPayload::None`] —
    /// the one selected entity is the whole input (the fixed-step capture cannot express "pick the first object *or* the Polyline option"). The
    /// chamfered entity must be an **open** LWPOLYLINE with **≥ 3** vertices whose every segment is straight and which is `+Z` planar (v1); every
    /// interior vertex is replaced by its two chamfer split points and the original entity is rewritten **in place** in one transaction / one undo step.
    /// The distances are the session typed channel ([`crate::draw_tool::ToolParameter::ChamferDistanceA`]/`B`); `A` measures along the incoming arm and
    /// `B` along the outgoing arm (our declared rule). A closed ring, an arc segment, a 3D polyline, `A = B = 0`, a distance that does not fit its
    /// segments, a collinear vertex (`CHAMFER POLYLINE` needs a real corner) and a missing source is an explicit, named refusal that writes nothing.
    /// Work-only.
    ChamferPolyline,
    /// `FILLET POLYLINE`: the AutoCAD **Polyline mode** of FILLET as its own selection-based selector (same shape as [`CommandId::ChamferPolyline`]:
    /// `CommandPayload::None`, exactly one selected open straight-segment `+Z` LWPOLYLINE, rewritten in place in one transaction / one undo step). Every
    /// interior vertex becomes two tangent points joined by an **arc** of the session radius ([`crate::draw_tool::ToolParameter::FilletRadius`]); the
    /// sweep is derived from the centre angles in the `+Z` plane and stored as the segment bulge. `R <= 0` is refused **by name**: the two-line `R = 0`
    /// corner move has no polyline equivalent. AutoCAD's radius auto-reduction is **not** reproduced — a radius that does not fit is a refusal.
    /// Work-only.
    FilletPolyline,
    /// `REVCLOUD` (Work-only): Object / Rectangular / Polygonal / Freehand / Style / Modify with a declared constant-chord arc rule
    /// (`app_drawing::revision_cloud`).
    RevisionCloud,
    /// ARRAYRECT: insert **independent** copies of the current selection on a rectangular grid, growing up and to the right (ADR 0016 decision D).
    /// Payload is `ArrayRect { refs }`; the row/column counts and spacings are the session typed channel ([`crate::draw_tool::ToolParameter::ArrayRows`]
    /// … `ArrayColumnSpacing`). The source objects are **retained** and the base point is the selection's bounding-box lower-left. Every copy is
    /// inserted in one transaction and one undo step; a total above the explicit cap ([`crate::app_drawing::MAX_ARRAY_ENTITIES`]) is refused, never
    /// truncated. Associativity is **NOT IMPLEMENTED**. Work-only.
    ArrayRectangular,
    /// ARRAYPOLAR: insert **independent** copies of the current selection around a captured centre point (ADR 0016 decision D). Payload is `ArrayPolar {
    /// refs, center }`; the item count, fill angle and rotate-items flag are the session typed channel ([`crate::draw_tool::ToolParameter::ArrayItems`]
    /// … `ArrayRotateItems`). The base point is the selection's bounding-box lower-left; the placement rule is our declared (unverified) choice. One
    /// transaction and one undo step; the array is not associative. Work-only.
    ArrayPolar,
    /// ARRAYPATH: 2D path array; see `crate::app_drawing::array`. Work-only.
    ArrayPath,
    /// ALIGN the current selection from two point pairs (ADR 0016 decision F). Payload is `Align { refs, source1, dest1, source2, dest2 }`; the
    /// `AlignScale` flag is the session typed channel ([`crate::draw_tool::ToolParameter::AlignScale`]). The transform translates `source1 → dest1`,
    /// rotates by the angle between the two source/destination directions, and (only when the flag is true) applies a uniform scale of `|dest2 − dest1|
    /// / |source2 − source1|` about `source1`; it is applied to the whole selection **in place** in one transaction / one undo step. A non-finite point,
    /// a degenerate source or destination pair, an empty selection or untransformable geometry is an explicit refusal that changes nothing. Work-only.
    AlignEntities,
    /// STRETCH the entities inside a **crossing window** (rectangle, crossing polygon or lasso): fully enclosed moves whole; partially enclosed
    /// LINE/LWPOLYLINE moves only its in-window vertices (bulge preserved, UNVERIFIED). Enclosure is recomputed from the window and geometry, never
    /// stored in the selection. Payloads are `Stretch { rect_logical, base, delta }` and `StretchPolygon { polygon_logical, base, delta }`. One
    /// transaction/undo; an unhandled in-window entity refuses the whole command.
    StretchEntities,
    /// Delete every entity in the current selection in one transaction. An empty selection is an explicit refusal. Work-only.
    EraseEntities,
    /// `JOIN`: weld the current selection into one polyline; full contract: `crate::app_drawing::join`.
    Join,
    /// EXPLODE one level at a time (ADR 0016 G): LWPOLYLINE -> LINE/ARC segments, INSERT -> its direct members (nested refs stay refs), DIMENSION -> its
    /// real display LINE/ARC/TEXT plus arrow MESH on the source layer/space/draw order, MULTILEADER -> leader LINE/SPLINE + arrow MESH + MTEXT, Compound
    /// -> all children. A non-uniform INSERT places every member with an exact affine image (Circle/Arc/Ellipse -> exact Ellipse) and otherwise refuses
    /// by member id/kind. Named refusals: nothing decomposable, TEXT/SPLINE/SHAPE/OPAQUE members, IMAGE/MASK policy, legacy Dimension/MTable/MLeader
    /// compounds, MINSERT, XREF. One transaction / one undo step. Work-only.
    ExplodeEntities,
    /// Clone every entity in the current selection with a fresh id, translating its geometry by a world delta, in one transaction. An empty selection or
    /// a geometry that cannot be transformed is an explicit refusal. Work-only.
    CopyEntities,
    /// Rotate the current selection about a base point in the XY plane by an absolute angle (radians). One transaction and one undo step. Work-only.
    RotateEntities,
    /// Scale the current selection uniformly about a base point by a positive factor. One transaction and one undo step. Work-only.
    ScaleEntities,
    /// Scale the current selection **per axis** about its bounds centre by three
    /// positive factors. One transaction and one undo step. Work-only.
    ScaleAxes,
    /// Mirror the current selection across the line through two points, keeping the originals and adding mirrored copies in one transaction. Work-only.
    MirrorEntities,
    /// `FLIP X|Y|Z`: mirror the selection **in place** about the plane through its bounds centre perpendicular to the chosen axis (SketchUp's Flip Along). One transaction and one undo step. Work-only.
    Flip,
    /// `GUIDE [LIST|CLEAR]`: report or clear persisted construction guides. `LIST` is read-only; `CLEAR` is one table write/undo step and Work-only.
    Guide,
    /// `MATERIAL <name> RENAME|COLOR|TRANSPARENCY|TEXTURE|DELETE|NEW <r> <g> <b> [<transparency>]|COPY <new>`: edit or create one document material row (one table write/undo step). Work-only.
    Material,
    /// Capture the current selection into the in-process clipboard. Read-only (the drawing and history are untouched), so it is allowed in Viewer too.
    CopyToClipboard,
    /// Capture the current selection into the clipboard, then delete it in one transaction and one undo step. Work-only.
    CutToClipboard,
    /// `COPYBASE`: capture the selection into the clipboard **with a base point**.
    /// Payload is [`crate::CommandPayload::CopyBase`] `{ refs, base }`; the interactive form is the one-point
    /// [`crate::draw_tool::DrawToolKind::CopyBase`] capture with a selection (`COPYBASE` → pick a base point), which the host maps by the active command
    /// (see [`crate::host::HostController`]). Read-only: it clones the payload refs and opens **no** transaction, so the drawing revision and undo
    /// history are untouched; it records `clipboard_base = Some(base)` so the insertion-point [`Self::PasteFromClipboard`] can translate by `insertion −
    /// base`. Allowed in Viewer (a read-only capture), like [`Self::CopyToClipboard`]; an empty `refs` list is an explicit refusal.
    /// AutoCAD's `COPYBASE` prompt is "Specify base point" after the object selection, which is exactly this shape. Unlike [`Self::CopyToClipboard`]
    /// this command always records a base — and recording **none** is exactly what [`Self::CopyToClipboard`] keeps doing.
    CopyToClipboardBase,
    /// `CUTBASE`: [`Self::CopyToClipboardBase`] **and** delete the payload refs.
    /// Payload is [`crate::CommandPayload::CutBase`] `{ refs, base }`. The capture is read-only; the delete is one transaction and one undo step through
    /// the same validated delete path ERASE uses (render attributes and dynamic-visibility membership are restored on undo). The clipboard (entries
    /// **and** base) is committed only **after** the delete succeeded, so a failed cut cannot destroy the previous clipboard. Work-only.
    CutToClipboardBase,
    /// `PASTECLIP`: insert fresh-id clones of the clipboard entities translated by `insertion − clipboard base`, in one transaction.
    /// Payload is [`crate::CommandPayload::PasteClip`] `{ insertion }`; the interactive form is the one-point
    /// [`crate::draw_tool::DrawToolKind::PasteClip`] capture. The base is the clipboard's recorded [`crate::SessionState`] base, written by
    /// [`Self::CopyToClipboardBase`] / [`Self::CutToClipboardBase`]; a clipboard captured by [`Self::CopyToClipboard`] / [`Self::CutToClipboard`] has
    /// **none**, so its base is the world origin and the paste translates by the insertion point itself. This is AutoCAD's documented `PASTECLIP`
    /// behaviour and the reason `COPYBASE` exists. An empty clipboard is an explicit refusal. Work-only; attribute/layer/space handling is identical to
    /// [`Self::PasteOriginalCoordinates`].
    PasteFromClipboard,
    /// `PASTEORIG`: insert fresh-id clones of the clipboard entities at their **original** coordinates (the base is ignored).
    /// Payload is [`crate::CommandPayload::None`]. This is the behaviour `PASTECLIP` had before it became insertion-point based, kept reachable under
    /// its own AutoCAD name. Exactly one transaction / one undo step; an empty clipboard is an explicit refusal. Work-only.
    PasteOriginalCoordinates,
    /// `PASTEBLOCK`: turn the in-process clipboard into a **new auto-named block definition** and insert one reference at the picked insertion point.
    /// Payload is [`crate::CommandPayload::PasteBlock`] `{ insertion }`; the interactive form is the one-point
    /// [`crate::draw_tool::DrawToolKind::PasteBlock`] capture (the clipboard is the input, so no selection is required). Every clipboard entry must be a
    /// **model-space** entity (`pasteblock.not_model_space`); a nested `INSERT` entry is allowed when its referenced block still exists
    /// (`pasteblock.missing_block`). Member geometry is copied bit-for-bit into [`cad_domain::SpaceId::Block`]`(new_id)` and the reference carries
    /// `T(insertion) · T(−clipboard base)` (the world origin when the clipboard has none), exactly like [`Self::PasteFromClipboard`]. The block is named
    /// `PasteBlockN` (the first free suffix), the clipboard is **not** cleared, and the definition, its members and the reference commit in one
    /// transaction / one undo step. Work-only.
    PasteBlock,
    /// Create an offset copy of a single LINE/CIRCLE source, at the distance and side given by the picked point. Another geometry kind is an explicit
    /// `Unsupported` refusal. Work-only.
    OffsetEntity,
    /// Set the session's active layer for new drawing entities. Session state only; no database write. Work-only.
    SetActiveLayer,
    /// `CREATELAYER`: create a new layer table entry (a real database write).
    /// Payload is [`crate::CommandPayload::CreateLayer`] (the new name). The name is trimmed and validated by the database: empty/whitespace-only, an
    /// AutoCAD-illegal character and a duplicate (compared **case-insensitively**) are all explicit refusals that change nothing. One revision bump, one
    /// layer row; the new layer is visible. Records exactly one layer-patch undo step (create = `before: None`). Work-only.
    CreateLayer,
    /// `RENAMELAYER`: rename an existing layer table entry.
    /// Payload is [`crate::CommandPayload::RenameLayer`] `{ layer, name }`: the existing layer addressed **by name** (exact match first, then a unique
    /// case-insensitive one; unknown and ambiguous names are distinct refusals) and its new name, validated exactly like [`CommandId::CreateLayer`]'s.
    /// Entity references are by id, so a rename retargets nothing. Records one layer-patch undo step; one revision bump. Work-only.
    RenameLayer,
    /// `DELETELAYER`: delete a layer table entry.
    /// Payload is [`crate::CommandPayload::DeleteLayer`] `{ layer }` (addressed by name like [`CommandId::RenameLayer`]). Refused for the default layer
    /// `0` and for a layer still referenced by any entity (the refusal names the count); an entity's `layer` is never re-pointed behind the user's back.
    /// When the deleted layer is the session's active layer, the session falls back to layer `0` and reports it in the diagnostics (that session choice
    /// is not undone). Records one layer-patch undo step; one revision bump. Work-only.
    DeleteLayer,
    /// `SETLAYERPROPERTY`: write one validated layer-table property; a real change records one layer-patch undo step. Contract: `command_id::layers`.
    SetLayerProperty,
    /// The layer-selection run (`LAYCUR`…`SETBYLAYER`); see [`crate::app_drawing::layer_commands`].
    LayCur,
    LayMCur,
    LayFrz,
    LayThw,
    LayLck,
    LayUlk,
    SetByLayer,
    /// `LAYMCH` / `-LAYMCH`: move the selection to the first pick's layer.
    LayMCh,
    /// `LAYMRG` / `-LAYMRG`: merge the selection's layers into the active layer.
    LayMrg,
    /// `LAYDEL` / `-LAYDEL`: delete the selection's layers and every entity referencing them.
    LayDel,
    /// `LAYERSTATE <option>`: bounded named layer states (`SAVE`/`RESTORE`/`LIST`/`DELETE`).
    LayerState,
    /// `LAYERPMODE [ON|OFF]`: document-header gate for `LAYERP` snapshot recording.
    LayerPmode,
    /// `LTSCALE <value>`: write the drawing-global linetype scale (`$LTSCALE`).
    SetLinetypeScale,
    /// `CANNOSCALE <name>`: set the active annotation scale (`$CANNOSCALE`) to a stored scale; bare reports.
    SetAnnotationScale,
    /// `LAYWALK <name>[,<name>...]`: keep only the named layers plus the active layer visible.
    LayWalk,
    /// `PDMODE <n>`: write the drawing-global POINT display mode `$PDMODE`; full contract in [`crate::command_id::point_style`].
    SetPointDisplayMode,
    /// `PDSIZE <n>`: write the drawing-global POINT display size `$PDSIZE`; full contract in [`crate::command_id::point_style`].
    SetPointDisplaySize,
    /// Flip the idle hover entity preview for this session. Session / display state only (no database write/history/`ChangeSet`), allowed in Viewer and
    /// Work; defaults on (`SELECTIONPREVIEW` 3). See [`crate::SessionState::hover_preview`].
    ToggleHoverPreview,
    /// Flip object snapping for this session (ADR 0014 A.4). Session / display state only (no database write, no history, no `ChangeSet`), so Viewer and
    /// Work both allow it. Defaults on; independent of the persisted `view.overlays.snapHints` preference, which only gates the hint overlay. See
    /// [`crate::SessionState::snap_enabled`].
    ToggleSnap,
    /// Flip the display grid overlay for this session (`GRID`, F7). Session / display state only (no database write, no history, no `ChangeSet`), so
    /// Viewer and Work both allow it. Defaults **off** (opt-in). The host draws it only when this switch **and** the persisted `view.overlays.grid`
    /// preference are both on. Display grid only — grid snap is [`CommandId::ToggleSnapGrid`]; see [`crate::SessionState::grid_enabled`].
    ToggleGrid,
    /// Flip the **grid snap** switch for this session (`SNAP`, F9). Session / display state only (no database write, no history, no `ChangeSet`), so
    /// Viewer and Work both allow it. Defaults **off** (AutoCAD's initial state). While on, a captured point is quantised to the nearest multiple of the
    /// session snap spacing in X and Y ([`crate::snap`]); the spacing is the `SNAPUNIT <value>` sysvar ([`CommandId::SetSnapSpacing`]). Neither object
    /// snap ([`CommandId::ToggleSnap`]) nor the display grid ([`CommandId::ToggleGrid`]), and never another selector's alias. See
    /// [`crate::SessionState::snap_grid_enabled`].
    ToggleSnapGrid,
    /// Set the session grid-snap spacing (`SNAPUNIT <value>`).
    /// Session/display state only: no database write, no history entry, no ChangeSet and no persisted preference, allowed in Viewer and Work. The value
    /// travels as [`crate::CommandPayload::SnapSpacing`] and must be finite and strictly positive; anything else is an explicit refusal, never a silent
    /// clamp. A bare `SNAPUNIT` (no argument) is refused by name because the payload is missing. See [`crate::SessionState::set_snap_spacing`].
    SetSnapSpacing,
    /// Flip the `ORTHO` drafting constraint for this session (`ORTHO`, F8).
    /// Session/display state only (no database write, no history, no ChangeSet), so it is allowed in Viewer and Work. It defaults to **off**, matching
    /// AutoCAD's initial `ORTHO` state. While on, the next point entry of a drawing or measurement capture is constrained to a horizontal or vertical
    /// direction from the tool's previous captured point (see [`crate::ortho`]). It is applied **after** grid snap and object snap, so it still decides
    /// the final axis; it is **not** grid snap ([`CommandId::ToggleSnapGrid`]). See [`crate::SessionState::ortho_enabled`].
    ToggleOrtho,
    /// `SETENTITYPROPERTY`: change one named property on **every** currently selected entity, as one transaction / one undo step.
    /// Payload is [`crate::CommandPayload::EntityProperty`] `{ key, value }`: `key` is one of [`crate::property_value::SUPPORTED_KEYS`] and `value`
    /// follows that key's grammar (an existing layer/linetype name, `ByLayer` / `ByBlock`, `aci:0..=256` / `#RRGGBB`, a canonical millimetre lineweight,
    /// or a transparency percentage `0..=90`). The selection is read from the session at apply time; a ref with an instance path or sub-element is
    /// refused (`property.not_addressable`) instead of being reached into, and a value that is not in the grammar is refused, never clamped.
    /// The one other accepted key shape is a **dynamic BIM PSet slot**, `bim.pset.{set}.{property}` (the row key emitted by
    /// [`crate::selection_bim`]). Those keys are dispatched by `cad-app` to the BIM write path and are deliberately **not** in
    /// [`crate::property_value::SUPPORTED_KEYS`]; the command, payload, transaction and undo granularity are the same. The value is resolved
    /// against each element's own stored variant and the multi-selection refuses a slot whose `(pset, property)` names differ
    /// (`property.bim_conflict`).
    /// Entities that already hold the value are not staged; if nothing changes overall the command creates **no** undo entry (`property.unchanged`).
    /// `text` is not a writable property here (it has its own `TEXTEDIT` path). Work-only.
    SetEntityProperty,
    /// `PARAM {op: create|set|delete|rename|bind|unbind}` (Work-only): one
    /// structural edit of the document's parameter table or the selected
    /// elements' slot bindings (ADR-0043 D8/D9).
    /// Payload is [`crate::CommandPayload::Param`]. One command performs one op
    /// in **one transaction / one undo step**; `Bind`/`Unbind` read the session
    /// selection at apply time. `Set` replaces one row's expression (the
    /// table-level value/expression write); `Delete` refuses a parameter a
    /// binding or another expression still references (`param.referenced`);
    /// nothing cascades. An op that changes nothing reports `param.unchanged`
    /// and records no history. Contract: [`crate::app_drawing::param_command`].
    Param,
    /// `-PARAMETERS` (read-only, Viewer-legal): the command-line Parameter
    /// Manager list.
    /// Reports one line per stored user parameter (sequence, name, kind, unit,
    /// effective value, configuration status), one summary line and the explicit
    /// "solver-driven constraint parameters are not modeled" boundary (this build
    /// implements no constraint solver). It opens no transaction, bumps no
    /// revision and records no undo
    /// entry; the panel is the interactive surface (`PARAMETERS`, chrome-local)
    /// and this command is its command-line list form. Contract:
    /// [`crate::app_drawing::param_command`].
    ParamList,
    /// `MATCHPROP` (Work-only): paint the first selection's properties onto the rest; see [`crate::command_id::match_prop`].
    MatchProp,
    /// `GRIPSTRETCH` (Work-only): apply one grip drag as one entity update; see [`crate::command_id::grip_stretch`].
    GripStretch,
    /// `DIVIDE` (Work-only): arc-length POINT marks on the selected curve; see `crate::app_drawing::divide`.
    Divide,
    /// `LENGTHEN` (Work-only): end-anchored change; see `crate::app_drawing::lengthen`.
    Lengthen,
    /// `INSERT` (Work-only): place an existing named block at one picked point; no block-table write. See `crate::app_drawing::insert_block`.
    InsertBlock,
    /// `MAKEUNIQUE` (Work-only): clone the selected reference's block definition
    /// so that one instance diverges (SketchUp's component "Make Unique"). The
    /// current selection is the whole input: exactly one directly addressable
    /// model-space `INSERT`. The definition, its fresh-id members and the
    /// retargeted reference commit in one transaction / one undo step; every
    /// other reference stays on the original definition. See
    /// `crate::app_drawing::make_unique`.
    MakeUnique,
    /// `INSERTCOMPONENT` (Work-only): assembly component insert through the block path.
    InsertComponent,
    /// `REPLACECOMPONENT <name>` (Work-only): retarget every selected component
    /// `INSERT` to the named block, preserving each transform and attribute set.
    /// One transaction / one undo step; see `crate::app_assembly::replace_component`.
    ReplaceComponent,
    /// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` or `CIRCULAR <count> <angle_deg> <cx> <cy> <cz>` (Work-only): linear or circular copies of the selected model-space INSERT components.
    ComponentPattern,
    /// `MIRRORCOMPONENT <X|Y|Z> [<offset>]` (Work-only): mirrored copies of the selected model-space INSERT components across a world plane.
    MirrorComponent,
    /// `MATE` (Work-only): one assembly mate between two component INSERTs or two body sub-elements; `CONCENTRIC` takes two cylindrical B-rep faces, `TANGENT` takes one cylindrical B-rep face plus one planar B-rep face in either order, and `SYMMETRIC` takes three planar B-rep faces (two faces plus one symmetry plane).
    Mate,
    /// `DELMATE` (Work-only): delete mates touching the selected components.
    DelMate,
    /// `MATEFLIP [<index>]` (Work-only): flip the alignment of the last flippable mate, or 1-based mate `<index>`
    /// (`PARALLEL` origin or face/edge, face/edge `COINCIDENT`, cylindrical-face `CONCENTRIC`; `TANGENT` and `SYMMETRIC` are refused), persist `flipped` and re-solve every mate in one transaction / undo step; optional `CommandPayload::MateFlip(n)` (bad payload `mateflip.invalid_payload`, out of range `mateflip.unknown_mate`), no mate `mateflip.no_mate`, unsupported kind `mateflip.unsupported_kind: <token>`; see `crate::app_assembly::flip_last_mate`.
    MateFlip,
    /// `DATUMPLANE` (Work-only): a named reference plane parallel to a world
    /// plane, drawn as a persisted rectangular outline.
    DatumPlane,
    /// `WALL` (Work-only): an exact wall body from one baseline, thickness and height, tagged with its BIM identity (category `wall`).
    Wall,
    /// `LEVEL` (Work-only): one named horizontal datum at a given elevation.
    Level,
    /// `LEVELEDIT <name> ELEVATION <value>|NAME <new>|DELETE` (Work-only): move,
    /// rename or delete one native level datum. The datum LINE, label TEXT and
    /// BIM `Level Data` psets change in one revision/undo step.
    LevelEdit,
    /// `GRIDLINE` (Work-only): one named vertical grid line with a bubble label (`GRID` itself is the display-grid toggle).
    GridLine,
    /// `ROOM` (Work-only): bind the selected closed boundary as a named room and
    /// write its area label.
    Room,
    /// `ELEVATION` (Work-only): define one named elevation view (`tables/views.json`).
    Elevation,
    /// `DOOR` (Work-only): one hosted opening cut into the selected wall body.
    Door,
    /// `WINDOW` (Work-only): one hosted opening with a sill cut into the selected wall body.
    Window,
    /// `OPENING` (Work-only): leaf-less rectangular hosted opening in a wall/floor/roof + boundary marker.
    Opening,
    /// `FLOOR` (Work-only): the selected closed profile extruded down into a slab.
    Floor,
    /// `ROOF` (Work-only): the selected closed profile extruded up into a slab.
    Roof,
    /// `CEILING` (Work-only): the selected closed profile extruded down into a ceiling slab.
    Ceiling,
    /// `BEAM`/`BRACE` (Work-only): a straight rectangular member between two points or a selected LINE.
    Beam,
    Brace,
    /// `COLUMN` (Work-only): the selected closed profile extruded up, category `column`.
    Column,
    /// `STAIR`/`RAMP`/`FOOTING`/`DUCT`/`CABLETRAY`/`PIPE`/`CONDUIT`/`BIMAREA`/`BIMSPACE`:
    /// exact-solid/BIM elements sharing the architecture validation and undo path.
    Stair,
    Ramp,
    Footing,
    Duct,
    CableTray,
    Pipe,
    Conduit,
    BimArea,
    BimSpace,
    /// `RAILING <x1> <y1> <x2> <y2> <height> <spacing> [name]` (Work-only):
    /// one straight railing with a declared BIM identity.
    Railing,
    /// `TRUSS <x1> <y1> <x2> <y2> <height> <panels> [name]` (Work-only): one
    /// straight truss with `panels` panels.
    Truss,
    /// `WALLFOUNDATION <x1> <y1> <x2> <y2> <width> <height> [name]` (Work-only).
    WallFoundation,
    /// `PILEFOUNDATION <x> <y> <diameter> <depth> [name]` (Work-only).
    PileFoundation,
    /// `REBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]` (Work-only).
    Rebar,
    /// `REBARSET <x1> <y1> <x2> <y2> <bar_length> <diameter> <spacing> [name]`
    /// (Work-only).
    RebarSet,
    /// `MECHANICALEQUIPMENT <x> <y> <width> <depth> <height> [name]` (Work-only).
    MechanicalEquipment,
    /// `PLUMBINGFIXTURE <x> <y> <width> <depth> <height> [name]` (Work-only).
    PlumbingFixture,
    /// `ELECTRICALEQUIPMENT <x> <y> <width> <depth> <height> [name]` (Work-only).
    ElectricalEquipment,
    /// `LIGHTINGFIXTURE <x> <y> <width> <depth> <height> [name]` (Work-only).
    LightingFixture,
    /// `DUCTFITTING <x> <y> <z> <width> <arm> <height> [name]` (Work-only).
    DuctFitting,
    /// `PIPEFITTING <x> <y> <z> <diameter> <arm> [name]` (Work-only).
    PipeFitting,
    /// `TAG [<x> <y>]` (Work-only): tag the current selection; a bare `TAG`
    /// places the label from the selection's own position.
    Tag,
    /// `SYMBOL <x> <y> [label]` (Work-only): one annotation symbol placement.
    Symbol,
    /// `CALLOUT <x1> <y1> <x2> <y2> [name]` (Work-only): one rectangular
    /// callout boundary and its annotation view.
    Callout,
    /// `DUPLICATEVIEW <source> <new>` (Work-only): duplicate one named view.
    DuplicateView,
    /// `TOPOSURFACE [name]` (Work-only): one topographical surface.
    Toposurface,
    /// `BUILDINGPAD <x1> <y1> <x2> <y2> <thickness> [name]` (Work-only): one
    /// rectangular building pad.
    BuildingPad,
    /// `BIMZONE <name>` (Work-only): bind the selected closed boundary as one
    /// zone region.
    BimZone,
    /// `HVACZONE <name>` (Work-only): bind the selected closed boundary as one
    /// HVAC zone region.
    HvacZone,
    /// `MASSINSITU <height> [name]` (Work-only): one in-place mass.
    Mass,
    /// `MATERIALTAG [<x> <y>]` (Work-only): tag the current selection, or
    /// place the material tag at the given position.
    MaterialTag,
    /// `COLORFILLLEGEND <x> <y> [title]` (Work-only): one color-fill legend.
    ColorFillLegend,
    /// `PLATE <x1> <y1> <x2> <y2> <thickness> [name]` (Work-only): one
    /// rectangular steel plate.
    Plate,
    /// `BOLTS <x1> <y1> <x2> <y2> <z> <diameter> <length> <count> [name]`
    /// (Work-only): a row of vertical steel bolts.
    Bolts,
    /// `WELDS <x1> <y1> <z1> <x2> <y2> <z2> <leg> [name]` (Work-only): one
    /// straight fillet-weld bead.
    Welds,
    /// `PRECASTELEMENT <x1> <y1> <x2> <y2> <thickness> <height> [name]`
    /// (Work-only): one rectangular precast concrete element centred on its
    /// horizontal baseline.
    PrecastElement,
    /// `PRECASTREBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`
    /// (Work-only): one straight precast reinforcing bar.
    PrecastRebar,
    /// `PRECASTCONNECTION <x> <y> <z> <size> [name]` (Work-only): one cube
    /// precast connection centred on the point.
    PrecastConnection,
    /// `PRECASTSEGMENT <x1> <y1> <x2> <y2> <count> <thickness> <height>
    /// [name]` (Work-only): a segmented row of precast panels.
    PrecastSegment,
    /// `SITESPLIT <x1> <y1> <x2> <y2> [name]` (Work-only): split the selected
    /// topographical surface mesh along a vertical cutting plane.
    SiteSplit,
    /// `COVER <distance> [name]` (Work-only): the document's default concrete
    /// cover thickness and name, stored in `tables/rebar-cover.json`.
    RebarCover,
    /// `WALLBYFACE <thickness> [name]` (Work-only): extrude the selected planar
    /// B-rep face into a wall-tagged exact solid.
    WallByFace,
    /// `ROOFBYFACE <thickness> [name]` (Work-only): extrude the selected planar
    /// B-rep face into a roof-tagged exact solid.
    RoofByFace,
    /// `WORKPLANESET <X|Y|Z> <offset>` (Viewer-legal): set the active viewport's
    /// world-axis-aligned work plane. Session/view state only.
    WorkPlaneSet,
    /// `WORKPLANESHOW [ON|OFF|TOGGLE]` (Viewer-legal): show/hide/toggle the
    /// projected work-plane grid. Session/view state only.
    WorkPlaneShow,
    /// `CHECKSYSTEMS` (read-only): connectivity report over the straight MEP
    /// runs.
    CheckSystems,
    /// `SYSTEMBROWSER` (read-only): discipline/category report of the MEP
    /// elements.
    SystemBrowser,
    /// `MATERIALTAKEOFF` (read-only): material quantity report over the BIM
    /// elements.
    MaterialTakeoff,
    /// `DATUMAXIS` (Work-only): a named reference axis parallel to a world axis,
    /// drawn as a persisted line.
    DatumAxis,
    /// `MAKEDRAWING` (Work-only): create one drawing sheet with a title block
    /// and one projected model view.
    MakeDrawing,
    /// `MAKE2D` (Work-only): project the 3D model onto a 2D view with
    /// tessellation-based hidden-line removal and an optional section cut.
    /// Shared by every application domain; see `crate::app_make2d`.
    Make2D,
    /// `DRAWTITLE` (Work-only): rewrite one title-block text field.
    DrawTitle,
    /// `DRAWDIM` (Work-only): one linear dimension annotation on the active view.
    DrawDim,
    /// `DRAWMODELITEMS` (Work-only): one derived dimension per visible model
    /// LINE (linear), CIRCLE (diameter), ARC (radius) or ELLIPSE (major
    /// diameter) on the active sheet's first supported viewport.
    DrawModelItems,
    /// `DRAWSMARTDIM` (Work-only): one auto-typed linear, diameter or radius dimension on the selected model LINE, CIRCLE or ARC in the active sheet's view.
    DrawSmartDim,
    /// `DRAWBOM` (Work-only): derived bill-of-materials table on the active sheet.
    DrawBom,
    /// `WELDCUTLIST <x> <y>` (Work-only): static paper weldment cut-list table from the derived member rows.
    WeldCutList,
    /// `SHEETLIST <x> <y>` (Work-only): static paper sheet index from the document layouts.
    SheetList,
    /// `MATLIST <x> <y>` (Work-only): static paper material list from the document material rows.
    MatList,
    /// `BIMTABLE <x> <y>` (Work-only): static paper BIM component schedule from the document's BIM rows.
    BimTable,
    /// `REVISION ADD|DELETE|CLEAR` (Work-only): document-level revision rows.
    Revision,
    /// `REVISIONTABLE <x> <y>` (Work-only): one static paper revision table.
    RevisionTable,
    /// `FEATUREEDIT` (Work-only): rebuild one applied EXTRUDE at a new distance.
    FeatureEdit,
    /// `FEATURESUPPRESS` (Work-only): suppress one applied feature, rebuild and hide its target.
    FeatureSuppress,
    /// `FEATUREUNSUPPRESS` (Work-only): release one suppressed feature and rebuild its target.
    FeatureUnsuppress,
    /// `FEATUREDELETE <order>` (Work-only): delete one applied row; the base extrude removes its body, any other row rebuilds the remaining chain.
    FeatureDelete,
    /// `FEATUREREORDER <order> <new_order>` (Work-only): swap two same-target non-base rows and rebuild the chain.
    FeatureReorder,
    /// `DRAWVIEW` (Work-only): add a projected view (exact body B-rep edges included).
    DrawView,
    /// `SECTIONVIEW` (Work-only): add one planar section view from a cut line.
    SectionView,
    /// `DETAILVIEW` (Work-only): add one circular detail view.
    DetailView,
    /// `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]` (Work-only):
    /// record one detail view of a circular region of a recorded base/projected
    /// view (`VIEW_DETAIL_<n>` copy rows + viewport + `DETAIL <letter>` label).
    ViewDetail,
    /// `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`
    /// (Work-only): record one section view of a recorded base/projected view
    /// (`SECTION_<id>` copy rows + viewport + `SECTION <L>-<L>` label).
    ViewSection,
    /// `VIEWBASE <DIRECTION> [SCALE <factor>] [HIDDEN]` (Work-only): add one
    /// recorded base view of the selected exact model sources on the active
    /// paper sheet (derived `VIEW_BASE_<n>` copy rows + viewport + label).
    ViewBase,
    /// `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]` (Work-only): add one
    /// recorded projected view re-derived from the selected base view's source
    /// entities (`VIEW_PROJ_<n>` copy rows + viewport + label).
    ViewProjection,
    /// `VIEWUPDATE` (Work-only): rebuild every recorded source view of the
    /// current document from its recorded sources' current exact geometry.
    ViewUpdate,
    /// `DRAWNOTE` (Work-only): write one free-text paper annotation.
    DrawNote,
    /// `BALLOON <item> <x> <y> [LEADER <tx> <ty>]` (Work-only): one paper item-number circle, its decimal text and optional leader on layer 0. No associative BOM link.
    Balloon,
    /// `BALLOONSTACK <x> <y> <item>...` (Work-only): stacked paper item-number balloons with optional per-item leaders.
    BalloonStack,
    /// `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]` (Work-only): one paper square
    /// datum-feature frame and its 1..=2 character designation on layer 0.
    DatumFeature,
    /// `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>` (Work-only): one paper feature-control frame + optional leader on layer 0.
    GeomTol,
    /// `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>` (Work-only): one paper text + optional leader on layer 0.
    /// No symbol library, compound frame or surface-texture association.
    SurfaceFinish,
    /// `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>` (Work-only): one paper
    /// hole-callout text plus a fixed short leader, or an explicit leader with
    /// V arrowhead, on layer 0. No associative link to a modelled hole.
    HoleCallout,
    /// `NEWSHEET` (Work-only): append another paper sheet and switch to it.
    NewSheet,
    /// `SHEETFORMAT <A4..A0|ANSI_A..ANSI_E> [ALL]` (Work-only): active sheet format, or all layouts with `ALL`.
    SheetFormat,
    /// `BOMCOLUMN` (Work-only): define/delete an extra BOM column.
    BomColumn,
    /// `ROLLBACK` (Work-only): cap the applied feature history at an order.
    Rollback,
    /// `ROLLFORWARD` (Work-only): clear the rollback marker and rebuild all.
    RollForward,
    /// `BOMROLLUP` (Work-only): aggregate every sheet's BOM onto this sheet.
    BomRollup,
    /// `STRUCTURALMEMBER` (Work-only): weld selected vertical lines into members.
    StructuralMember,
    /// `ENDCAP` (Work-only): close the top of selected welded members.
    EndCap,
    /// `GUSSET` (Work-only): plate between two welded members.
    Gusset,
    /// `WELDBEAD` (Work-only): fillet bead between two welded members.
    WeldBead,
    /// `WELDPROFILE` (Work-only): edit the weldment section catalog.
    WeldProfile,
    /// `BOMDERIVED` (Work-only): define/delete a derived BOM column.
    BomDerived,
    /// `ENDTRIM` (Work-only): fixed-angle end cut on welded members.
    EndTrim,
    /// `WELDSYMBOL` (Work-only): typed weld symbol + drawing annotation.
    WeldSymbol,
    /// `BOMTEMPLATESAVE` (Work-only): capture the active sheet's BOM template.
    BomTemplateSave,
    /// `BOMTEMPLATEAPPLY` (Work-only): apply a named BOM template.
    BomTemplateApply,
    /// `BOMTEMPLATEDELETE` (Work-only): delete a named BOM template.
    BomTemplateDelete,
    /// `BOMSET` (Work-only): edit one inserted BOM row.
    BomSet,
    /// `BOMDELETE` (Work-only): delete one inserted BOM row.
    BomDelete,
    /// `BOMCLEAR` (Work-only): remove the active sheet's whole bill-of-materials
    /// table and its paper rows in one transaction. The session row is dropped,
    /// so the sheet is left with no BOM (a real clear, not a no-op). A cross-sheet
    /// roll-up created by `BOMROLLUP` is read-only and refused with
    /// `drawing.bom_rollup`.
    BomClear,
    /// `BOMRENUMBER` (Work-only): renumber the active sheet's BOM items
    /// sequentially in row order and rebuild the paper table. An already
    /// sequential table is a named `unchanged` no-op. A cross-sheet roll-up is
    /// read-only and refused with `drawing.bom_rollup`.
    BomRenumber,
    /// `BOMINSERT <part> [<qty>]` (Work-only): append one row with the next
    /// free item number (`max + 1`) and rebuild the paper table in one
    /// transaction. The part is one token (quoted when it contains spaces),
    /// non-empty, at most 128 bytes and printable; the optional quantity is an
    /// unsigned integer defaulting to 1. The existing `DrawingBomTable::validate`
    /// still enforces the row cap, part/quantity budgets and unique items. A
    /// cross-sheet roll-up is read-only (`drawing.bom_rollup`); a sheet with no
    /// editable table is `drawing.bom_missing` (a cleared table included).
    BomInsert,
    /// `BOMCOPY <item> [<qty>]` (Work-only): duplicate one existing row (part,
    /// quantity and extra-column values) as a new `max + 1` item. The optional
    /// quantity overrides the copy; an unknown item is `drawing.bom_item`. The
    /// paper table is rebuilt in one transaction; a cross-sheet roll-up is
    /// read-only (`drawing.bom_rollup`).
    BomCopy,
    /// `BOMMOVEUP <item>` (Work-only): swap one row with its predecessor and
    /// renumber the items in row order. The first row is an `unchanged` no-op.
    /// The paper table is rebuilt in one transaction; a cross-sheet roll-up is
    /// read-only (`drawing.bom_rollup`).
    BomMoveUp,
    /// `BOMMOVEDOWN <item>` (Work-only): swap one row with its successor and
    /// renumber the items in row order. The last row is an `unchanged` no-op.
    /// The paper table is rebuilt in one transaction; a cross-sheet roll-up is
    /// read-only (`drawing.bom_rollup`).
    BomMoveDown,
    /// `BOMSORT PART|QTY` (Work-only): stable sort of the active sheet's rows
    /// (part name case-insensitively ascending, quantity descending) with the
    /// original row order as the tiebreak, then renumber. An already ordered
    /// table is an `unchanged` no-op. The paper table is rebuilt in one
    /// transaction; a cross-sheet roll-up is read-only (`drawing.bom_rollup`).
    BomSort,
    /// `BOMTEMPLATE` (Work-only): reformat the BOM columns (headers/widths/height).
    BomTemplate,
    /// `SCALETEXT` (Work-only): scale the glyph height of the selected Text/MText; see `crate::app_drawing::scale_text`.
    ScaleText,
    /// `BLOCK` (Work-only): define a named block from the selection at a picked base point. Full contract: [`crate::command_id::block_define`].
    DefineBlock,
    /// `XLINE` (Work-only): an infinite construction line reduced to the finite segment the database can store; see
    /// [`crate::command_id::construction_line`].
    CreateXLine,
    /// `RAY` (Work-only): the positive half of an infinite construction line, stored as a finite clipped segment; see
    /// [`crate::command_id::construction_line`].
    CreateRay,
    /// `LIST` / `STATUS` / `FS`: read-only inquiry; see `crate::app_drawing::inquiry`.
    List,
    Status,
    Fs,
    /// `MASSPROP`: read-only mass properties; full contract in [`crate::command_id::massprop`].
    MassProp,
    /// `SECTIONPROPS`: read-only section properties of closed planar profiles.
    SectionProps,
    /// `INTERFERENCECHECK`: read-only check (AABB proof; exact B-Rep volume when possible).
    InterferenceCheck,
    /// `DRAFTCHECK`: read-only draft analysis of one exact body's planar faces.
    DraftCheck,
    /// `FLATSHOT` (Work-only): flatten the selected 3D bodies/meshes into a static 2D
    /// block (visible + `DASHED` hidden `LINE`s) in model space using the live view
    /// direction; see `crate::app_flatshot`.
    FlatShot,
    /// `MEASUREGEOM`: the inquiry router; full contract in [`crate::command_id::measuregeom`].
    MeasureGeom,
    /// `REVERSE`: see [`crate::command_id::reverse`].
    Reverse,
    /// `PEDIT` (Work-only): the typed polyline options, including the uniform `WIDTH` write and the fit/spline/join/vertex subset; see
    /// [`crate::command_id::pedit`].
    Pedit,
    /// `OOPS`: see [`crate::command_id::oops`].
    Oops,
    /// `OVERKILL`: see [`crate::command_id::overkill`].
    Overkill,
    /// `BREAKATPOINT`: see [`crate::command_id::break_at_point`].
    BreakAtPoint,
    /// `TORIENT` / `TCASE` / `TXT2MTXT`: see [`crate::command_id::text_commands`].
    Torient,
    TCase,
    Txt2MText,
    /// `TEXTTOFRONT` (Work-only): rewrite the selected text/leader/dimension draw order above every non-eligible model-space object. Payload `None`; the
    /// current selection is the input. Full contract: [`crate::command_id::texttofront`].
    TextToFront,
    /// `JUSTIFYTEXT` / `TJUST` (Work-only): set only `h_align`/`v_align` of the selected Text/MText. Full contract:
    /// [`crate::command_id::text_batch::JustifyTextCommand`].
    JustifyText,
    /// `TSCALE` (Work-only): scale the selected Text/MText glyph height and wrap width. Full contract:
    /// [`crate::command_id::text_batch::TextScaleCommand`].
    TextScale,
    /// `TEXTALIGN` (Work-only): move the selected Text/MText to one common alignment edge/centre (15 modes) or distribute them with equal gaps. Full
    /// contract: [`crate::command_id::text_batch::TextAlignCommand`] / [`crate::command_id::text_batch::TextAlignSpacingCommand`].
    TextAlignEdges,
    /// `TCOUNT` (Work-only): replace the selected text with a numbered run. Full contract: [`crate::command_id::text_batch::TCountCommand`].
    TextCount,
    /// `TCIRCLE` (Work-only): draw an estimated-bounds boundary around the selected text. Full contract:
    /// [`crate::command_id::text_batch::TCircleCommand`].
    TextCircle,
    /// `TEXTMASK` (Work-only): insert an offset `AcDbWipeout` mask behind each selected text and group the pair. Full contract:
    /// [`crate::command_id::text_batch::TextMaskCommand`].
    TextMask,
    /// `TEXTUNMASK` (Work-only): delete the masks belonging to the selected text (TEXTMASK groups first). Full contract:
    /// [`crate::command_id::text_batch::TextUnmaskCommand`].
    TextUnmask,
    /// The 2026-11-07 selection/filter batch (`QSELECT`, `FILTER`, `GETSEL`, `SSX`, `SELECTCOUNT`, `-FIND`, `FIND`, `HIDEOBJECTS`, `ISOLATEOBJECTS`,
    /// `UNISOLATEOBJECTS`). Full contracts: [`crate::command_id::select_filter`].
    QSelect,
    FilterSelect,
    GetSelection,
    SelectMatchingProperties,
    SelectCount,
    FindReport,
    FindReplace,
    HideObjects,
    IsolateObjects,
    UnisolateObjects,
    /// `SHOWOBJECTS`: remove the current selection from the session's hidden set. Session-only (no document write/undo), so Viewer-legal.
    ShowObjects,
    /// `PURGE` / `-PURGE`: remove unused named objects through the database's sanctioned delete APIs — layers (`DELETELAYER`, not undoable by design),
    /// block definitions (with their members), text/dimension/multileader styles and linetypes (one batch / one undo step), document materials (their own
    /// material-document step), and empty groups (their own group-table step). Each in-use, default or current row is a named per-object refusal that
    /// removes nothing. Work-only.
    Purge,
    /// `RENAME` / `-RENAME`: rename one named object. Only layers have a rename API (reusing `RENAMELAYER`, one layer-patch undo step); the other kinds
    /// are explicit named refusals. Work-only.
    Rename,
    /// `SETVAR <name>`: read-only report of one modelled variable. The typed write form routes to the existing `PDMODE`/`PDSIZE`/`LTSCALE`/`SNAPUNIT`/
    /// `GRID`/`SNAP`/`ORTHO` handlers rather than a second write path.
    SetVar,
    /// `TIME`: read-only document/revision/entity and clock report. Drawing creation/edit timestamps and session uptime are NOT TRACKED.
    Time,
    /// `DBLIST`: read-only listing of every top-level entity in the open document (id/type/layer/space/draw order). Viewer-legal.
    DbList,
    /// `TREESTAT`: read-only spatial-index report. This build retains no persistent application spatial index, so the state is explicitly NOT TRACKED
    /// rather than a fabricated count.
    TreeStat,
    /// `MREDO [n]`: apply up to `n` existing redo records (default 1). One history move per step; refuses an empty redo stack. Work-only.
    MRedo,
    /// `MULTIPLE [command]`: arm the bounded capture repeat loop. The armed interactive draw/edit command repeats
    /// through the one confirm funnel until `Esc`/`CANCEL`, a failed re-start or the `MULTIPLE_MAX_REPEATS` guard; a
    /// one-shot command is refused by name without arming.
    Multiple,
    /// `DONUT` (Work-only): one filled disk/annulus mesh. Contract: [`crate::command_id::draw2::DonutCommand`].
    Donut,
    /// `SLOT <x1> <y1> <x2> <y2> <width>` (Work-only): one model-space obround. Contract: [`crate::command_id::draw2::SlotCommand`].
    Slot,
    /// `SKETCHFILLET <radius>` (Work-only): round one corner of two connected model-space LINEs.
    SketchFillet,
    /// `SKETCHCHAMFER <distance> [<distance2>]` (Work-only): cut one corner of two connected model-space LINEs.
    SketchChamfer,
    /// `SOLID` (Work-only): one filled triangle/quad face as a two-triangle `Mesh`. Contract: [`crate::command_id::draw2::SolidCommand`].
    Solid,
    /// `HELIX` (Work-only): a flat 2D spiral polyline. Contract: [`crate::command_id::draw2::HelixCommand`].
    Helix,
    /// `MLINE` (Work-only): the two-line partial multiline. Contract: [`crate::command_id::draw2::MlineCommand`].
    Mline,
    /// `MLSTYLE`: the bounded multiline style table saved with the drawing. Contract: [`crate::command_id::draw2::MlStyleContract`].
    MlStyle,
    /// `TREX` (Work-only): TRIM/EXTEND the selection against itself. Contract: [`crate::command_id::draw2::TrexCommand`].
    Trex,
    /// `EXTRIM` (Work-only): trim crossing objects at one boundary. Contract: [`crate::command_id::draw2::ExtrimCommand`].
    Extrim,
    /// `MPEDIT` (Work-only): apply one PEDIT option to every selected polyline. Contract: [`crate::command_id::draw2::MpeditCommand`].
    Mpedit,
    /// `DRAWORDER` (Work-only): rewrite model-space draw order. Contract: [`crate::command_id::draw2::DrawOrderCommand`].
    DrawOrder,
    /// `REDRAW`: refresh the current viewport's display without moving the camera. View-only: no database write, revision bump, undo entry or `ZOOM
    /// PREVIOUS` step. Payload-free; a caller payload is refused.
    Redraw,
    /// `REDRAWALL`: the same refresh for every viewport of the open document.
    RedrawAll,
    /// `REGEN`: regenerate the current viewport's derived representation by advancing its regeneration stamp. View-only (no database write).
    Regen,
    /// `REGENALL`: the same regeneration for every viewport of the document.
    RegenAll,
    /// `VIEW`: the session-only named-view store. Typed `SAVE <name>` / `RESTORE <name>` / `LIST` / `DELETE <name>`, bounded to 32 case-insensitively
    /// unique names. `-VIEW` is an alias of the same path.
    View,
    /// `VIEWGO <name>`: restore a named view (the same restore path as `VIEW RESTORE`, never a second view authority).
    ViewGo,
    /// `VIEWSOURCE <id>`: open an imported source view (RVT plan/section/drafting) through its derived 2D camera and work plane. Not a named view; writes nothing.
    ViewSource,
    /// `VIEWRANGE CUT <height>` / `VIEWRANGE OFF`: the active 2D viewport's plan cut plane. View-only session state; no document write, revision or undo.
    ViewRange,
    /// `VIEWBACK`: restore the previous discrete view from the per-viewport `ZOOM PREVIOUS` history; an empty history is a named no-op diagnostic.
    ViewBack,
    /// `VIEWFORWARD`: move forward through the bounded forward stack recorded when a back step pops; an empty forward stack is a named no-op.
    ViewForward,
    /// `VPOINT <x> <y> <z>` or `TOP|BOTTOM|FRONT|BACK|LEFT|RIGHT`: set the camera viewing direction; a zero or non-finite vector is refused and the model never changes.
    VPoint,
    /// `LAYOUT LIST|NEW|RENAME|DELETE|SET`: read/list the layout table and switch the active space. Creation/rename/delete are named refusals because
    /// `cad-db` has no post-import layout write API. Contract: [`crate::command_id::layout`].
    Layout,
    /// `LAYOUTMERGE <source> <target>`: named refusal (no layout/entity move API). Contract: [`crate::command_id::layout`].
    LayoutMerge,
    /// `LAYOUTWIZARD <name> [<paper> <width> <height>]`: named refusal (no page setup/layout creation API). Contract: [`crate::command_id::layout`].
    LayoutWizard,
    /// `VPORTS <rows> <cols>` or a symmetric standard configuration (`SINGLE`, `2 VERTICAL|HORIZONTAL`, `3
    /// VERTICAL|HORIZONTAL`, `4 [EQUAL]`): write one equal-cell viewport grid in the active paper layout.
    /// Named configurations and asymmetric Standard arrangements are named refusals. Contract:
    /// [`crate::command_id::layout`].
    Vports,
    /// `VPMAX`: maximize the active paper layout's first viewport in session state only. Contract: [`crate::command_id::layout`].
    VpMax,
    /// `VPMIN`: restore the maximized viewport; empty state is a named no-op. Contract: [`crate::command_id::layout`].
    VpMin,
    /// `VPCLIP RECT|POLY <points>`: write the viewport clip. Rectangles keep the half-plane clippers; an N-point simple polygon is clipped
    /// crossing-by-crossing and renders. A translation-free 3-point boundary is the named `vpclip.ambiguous_triangle` refusal (it would be stored as the
    /// legacy 3-point record). Contract: [`crate::command_id::layout`].
    VpClip,
    /// `VPSCALE <scale>`: named refusal for the viewport scale write; the drawing's scale table is the authority. Contract:
    /// [`crate::command_id::layout`].
    VpScale,
    /// `LAYVPI <layer>[,<layer>...]`: per-viewport layer freeze in every viewport except the session `CVPORT` one. Contract:
    /// [`crate::command_id::layout`].
    LayVpi,
    /// `CVPORT [<n>]` (Viewer-legal): session current-viewport marker of the active paper layout. Contract: [`crate::command_id::extras`].
    Cvport,
    /// `DIMSTYLE` / `-DIMSTYLE`: list/query the stored DIMSTYLE table; the creation style is fixed to `Standard`. `SET` is a named refusal (no
    /// post-import style-table write API). Full contract: [`crate::command_id::dimension_edit`].
    DimStyle,
    /// `DIMTEDIT` (Work-only): move/rotate/reset the text of one selected dimension. Contract: [`crate::command_id::dimension_edit`].
    DimTextEdit,
    /// `DIMEDIT` (Work-only): set/reset the selected dimensions' text override. Contract: [`crate::command_id::dimension_edit`].
    DimEdit,
    /// `DIMOVERRIDE` (Work-only): apply a closed variable set to the selected dimensions' style snapshots. Contract:
    /// [`crate::command_id::dimension_edit`].
    DimOverride,
    /// `DIMREGEN` (Work-only, R59): rebuild every associated dimension in the current document from its current source CIRCLE/ARC; missing sources lose only the record. One transaction / one undo step. Contract: [`crate::command_id::dimension_edit`].
    DimRegen,
    /// `DIMDISASSOCIATE` (Work-only, R59): clear the association record of every selected associated dimension (geometry/text/style/layer kept); non-associative dimensions are skipped by name. One transaction / one undo step. Contract: [`crate::command_id::dimension_edit`].
    DimDisassociate,
    /// `QDIM` (Work-only): aligned dimensions from the selected LINEs. Contract: [`crate::command_id::dimension_edit`].
    QDim,
    /// `DIMJOGLINE`: named capability refusal (no jog field in the domain).
    DimJogLine,
    /// `DIMBREAK`: named capability refusal (no dimension-line break field).
    DimBreak,
    /// The 2026-11-07 annotation/group batch. Contracts: [`crate::command_id::annot_batch`].
    Group,
    Ungroup,
    GroupEdit,
    QLeader,
    Leader,
    TextFit,
    HatchSetBoundary,
    HatchSetOrigin,
    XdList,
    /// `SKETCH` (Work-only): one open polyline from a `Points` sequence. The interactive sampler is the host's job; no timer sampling exists here.
    Sketch,
    /// `TRACE` (Work-only): a closed 4-vertex wide-band polyline; no TRACE type.
    Trace,
    /// `MOCORO` (Work-only): one typed transform over the current selection.
    Mocoro,
    /// `MSTRETCH` (Work-only): the STRETCH planner over several crossing windows.
    MStretch,
    /// `VIEWRES` (Viewer-legal): store the session circle-tessellation percentage.
    ViewRes,
    /// `DETAIL <COARSE|MEDIUM|FINE>` (Viewer-legal): store the session view detail level
    /// (session-only; this build approximates it by curve chord-segment density). Contract:
    /// [`crate::command_id::extras`].
    DetailLevel,
    /// `WIPEOUTFRAME [0|1|2]` (Viewer-legal): the session frame state every wipeout uses; contract: [`crate::command_id::extras`].
    WipeoutFrame,
    /// `VSCURRENT` (Viewer-legal): store the session 3D-body visual-style token.
    VisualStyle,
    /// `IBL [ON|OFF]` (Viewer-legal): toggle/store the session PBR
    /// image-based-lighting switch. Contract: [`crate::command_id::extras`].
    Ibl,
    /// `LINETYPE` (Viewer-legal for `LIST`; `SET`/`CREATE`/`DELETE` are work-only): list the drawing's linetypes, set one on the selection, or
    /// create/delete a table row. Contract: [`crate::command_id::extras`].
    Linetype,
    /// `RECOVER`: read-only entity scan of the open document; repairs nothing. Contract: [`crate::app_recovery`].
    RecoverDrawing,
    /// `RECOVERALL`: the same single-document scan; no multi-document/xref batch. Contract: [`crate::app_recovery`].
    RecoverAllDrawings,
    /// `PURGEAECDATA`: reports that no AEC objects are modelled, so nothing is purged. Contract: [`crate::app_recovery`].
    PurgeAecData,
    /// `SHOWURLS`: reports that hyperlink/URL data is not retained; invents no rows. Contract: [`crate::app_recovery`].
    ShowUrls,
    /// `REFEDIT` (Work-only): begin the bounded in-place block-reference edit session. Contract: [`crate::app_refedit`].
    RefEdit,
    /// `-REFEDIT`: the command-line spelling of the same begin.
    DashRefEdit,
    /// `REFSET ADD|REMOVE` (Work-only): edit the in-place working set. Contract: [`crate::app_refedit`].
    RefSet,
    /// `REFCLOSE SAVE|DISCARD` (Work-only): save or discard the in-place edit. Contract: [`crate::app_refedit`].
    RefClose,
    /// `BEDIT <block-name>` (Work-only): begin the bounded block-definition edit session (bare refused `bedit.needs_block`). Contract: [`crate::app_block_edit`].
    BlockEdit,
    /// `-BEDIT <block-name>`: the command-line spelling of the same block-definition begin.
    DashBlockEdit,
    /// `BCLOSE SAVE|DISCARD` (Work-only): save or discard the block-definition edit. Contract: [`crate::app_block_edit`].
    BlockEditorClose,
    /// `PHASING <name>` (Work-only): set or add the document's active project
    /// phase, stored in `tables/phases.json`.
    Phasing,
    /// `CURTAINBYFACE <spacing> <mullion> <depth> [name]` (Work-only): build a
    /// mullion grid of exact solids on one selected planar face.
    CurtainByFace,
    /// `SHORTEN <START|END> <distance>` (Work-only): trim one end of a selected
    /// steel member.
    Shorten,
    /// `MITER <START|END> <angle_deg>` (Work-only): bevel one end of a selected
    /// steel member.
    Miter,
    /// `CORNERCUT <START|END> <leg>` (Work-only): cut one vertical corner off
    /// one end of a selected steel member.
    CornerCut,
    /// `COPE <START|END> <depth> <length>` (Work-only): cope one end of a
    /// selected steel member for a crossing member.
    Cope,
    /// `CONNECTION <type> <width> <height> <thickness> [name]` (Work-only):
    /// build a connection plate between two selected members.
    Connection,
    /// `MODIFYCONNECTION <width> <height> <thickness>` (Work-only): resize one
    /// selected structural connection in place.
    ModifyConnection,
    /// `STRUCTURALCONNECTION <type> [name]` (Work-only): build a structural
    /// connection plate with member-derived default dimensions.
    StructuralConnection,
    /// `STEELAUTOMATION <width> <height> <thickness> <tolerance>` (Work-only):
    /// add steel connection plates to the selected members.
    SteelAutomation,
    /// `COPYMONITOR <dx> <dy> <dz>` (Work-only): copy selected BIM elements
    /// and record a change-monitor marker on each copy.
    CopyMonitor,
    /// `COORDINATIONREVIEW` (Viewer-legal, read-only): report copied elements
    /// whose source is missing or whose source changed.
    CoordinationReview,
    /// `COLORSCHEME <label> <min> <max> <color>` (Work-only): upsert one rule
    /// in the document's `"Area"` color scheme.
    ColorScheme,
    /// `WORKSETS <name> [ASSIGN]` (Work-only): set or add the document's active
    /// workset in `tables/worksets.json` and optionally assign the selection.
    Worksets,
    /// `SYNC` (Work-only): store the current drawing revision as the worksets
    /// record's `synced_revision`.
    Sync,
    /// `RELOADLATEST` (Work-only): undo recorded drawing steps back to the
    /// revision produced by the last `SYNC`.
    ReloadLatest,
    /// `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>`
    /// (Work-only): cut one non-rectangular opening into the selected wall.
    OpeningProfile,
    /// `OPENINGFREE <x> <y> <z> <width> <depth> <height>` (Work-only): cut a
    /// freestanding opening box out of 1..=8 selected exact bodies.
    OpeningFree,
    /// `FAMILYTYPEEDIT <family> <type> <parameter> <value>` (Work-only): edit
    /// one parameter of a loaded BIM family type.
    FamilyTypeEdit,
    /// `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth>
    /// <CIRCLE|ELLIPSE>` (Work-only): cut one non-rectangular opening into the
    /// selected floor/roof slab.
    OpeningProfileSlab,
    /// `SCHEDULE <x> <y> [title]` (Work-only): build one static model-space
    /// category/count schedule.
    Schedule,
    /// `SCHEDULEREFRESH <name...>` (Work-only): rebuild one static model-space
    /// category/count schedule in place.
    ScheduleRefresh,
    /// `LEGENDREFRESH <name...>` (Work-only): rebuild one static model-space
    /// family/type legend in place.
    LegendRefresh,
    /// `FAMILYTYPE DELETE <family> <type>` / `FAMILYTYPE RENAME <family>
    /// <type> <new-type>` (Work-only): rename or delete one loaded BIM family
    /// type row.
    FamilyType,
    /// `PROJECTINFO LIST|SET <field> <value...>|CLEAR <field>` (Work-only):
    /// read or edit the document-level project information in
    /// `tables/project-info.json`.
    ProjectInfo,
    /// `ASSEMBLY <name...>` (Work-only): create one static model-space
    /// assembly grouping marker for the selected BIM elements.
    Assembly,
    /// `ASSEMBLYDELETE <name...>` (Work-only): delete one static model-space
    /// assembly grouping marker and its BIM block.
    AssemblyDelete,
    /// `ASSEMBLYLIST` (read-only): list the stored assembly markers.
    AssemblyList,
    /// `ASSEMBLYRENAME <old> <new>` (Work-only): rename one static model-space
    /// assembly grouping marker in place.
    AssemblyRename,
    /// `MULLION <x> <y> <z> <height> <width> <depth> [name...]` (Work-only):
    /// create one exact vertical mullion solid with its BIM identity.
    Mullion,
    /// `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]` (Work-only):
    /// create one exact horizontal mullion solid with its BIM identity.
    MullionH,
    /// `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>` (Work-only):
    /// create one exact curtain-wall grid of mullion solids with their BIM identities.
    CurtainGrid,
    /// `ASSEMBLYVIEW <name...>` (Work-only): create one named view from a
    /// stored assembly marker and hide the non-member model-space entities.
    AssemblyView,
    /// `LEGEND <x> <y> [title]` (Work-only): build one static model-space
    /// family/type legend from the loaded type definitions.
    Legend,
    /// `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` / `VIEWTEMPLATE [LIST]`
    /// (Work-only): persist, apply, delete or list named view templates in
    /// `tables/view-templates.json`.
    ViewTemplate,
    /// `DESIGNOPTIONS <name> [ASSIGN]` (Work-only): set the active design
    /// option, add a new option and optionally assign the current selection
    /// to it (`tables/design-options.json`).
    DesignOptions,
    /// `PROJECTBASEPOINT <x> <y> <z>` (Work-only): create or move the project
    /// base point marker.
    ProjectBasePoint,
    /// `SURVEYPOINT <x> <y> <z>` (Work-only): create or move the survey point
    /// marker.
    SurveyPoint,
    /// `SCOPEBOX <x1> <y1> <x2> <y2> [name]` (Work-only): create one static
    /// named scope-box reference entity.
    ScopeBox,
    /// `VIEWFILTER ADD|DELETE|APPLY|CLEAR|LIST` (Work-only): manage the
    /// document's named BIM view filters (`tables/view-filters.json`) and
    /// apply/clear them as a session-only hidden-set change.
    ViewFilter,
    /// `ROOMSEPARATOR <x1> <y1> <x2> <y2>` (Work-only): create one static
    /// room-separator reference line.
    RoomSeparator,
    /// `AREABOUNDARY <x1> <y1> <x2> <y2>` (Work-only): create one static
    /// area-boundary reference line.
    AreaBoundary,
    /// `PROPERTYLINE <x> <y> <width> <height>` (Work-only): create one static
    /// closed rectangular property-line boundary.
    PropertyLine,
    /// `KEYNOTE <x> <y> <key>` (Work-only): create one static model-space
    /// keynote annotation.
    Keynote,
    /// `GLOBALPARAM ADD|SET <name> <formula...>` / `DELETE <name>` / `LIST`
    /// (Work-only): manage the document's global-parameter formulas
    /// (`tables/global-parameters.json`).
    GlobalParam,
    /// `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>` (Work-only): create one
    /// static 3D section-box wireframe reference frame.
    SectionBox,
    /// `SCOPECROP <name...>` (view state only): crop the active 2D plan
    /// viewport to a named scope box's XY rectangle.
    ScopeCrop,
    /// `ROOMTAG <x> <y> <name...>` (Work-only): create one static model-space
    /// room-tag annotation.
    RoomTag,
    /// `AREATAG <x> <y> <name...>` (Work-only): create one static model-space
    /// area-tag annotation.
    AreaTag,
    /// `SPACETAG <x> <y> <name...>` (Work-only): create one static model-space
    /// space-tag annotation.
    SpaceTag,
    /// `KEYNOTELEADER <x> <y> <dx> <dy> <key>` (Work-only): create one static
    /// model-space keynote text plus its leader line.
    KeynoteLeader,
    /// `SPOTELEVATION <x> <y>` (Work-only): create one static model-space spot
    /// elevation text from the active viewport work-plane elevation.
    SpotElevation,
    /// `KEYNOTEKEY ADD <key> <text...>|DELETE <key>|LIST` (Work-only): manage
    /// the document's keynote library (`tables/keynote-library.json`).
    KeynoteKey,
    /// `SETTYPE <family> <type>` (Work-only): switch the selected BIM elements
    /// to a loaded family type definition.
    SetType,
    /// `SPOTCOORDINATE <x> <y>` (Work-only): create one static model-space
    /// spot-coordinate text annotation.
    SpotCoordinate,
    /// The sustained extended-command wrapper batch (payload-free 2D/session/ report commands). Contract: [`crate::command_id::extended`].
    Extended(ExtendedCommandId),
}
