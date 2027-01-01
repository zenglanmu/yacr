// file-size-exempt: single enum definition cannot be split across files
//! The [`CommandPayload`] enum: one typed payload variant per [`crate::CommandId`].
//!
//! Split out of `command_payload.rs` so the module entry point stays small;
//! `command_payload.rs` re-exports [`CommandPayload`], so every public path is
//! unchanged. The variant documentation is kept verbatim, only re-wrapped.

use super::attribute::*;
use super::basic::*;
use super::block_edit_options::BCloseOption;
use super::clip::ClipCommand;
use super::document_admin::*;
use super::layer_settings_write::*;
use super::payload_extra::*;
use super::refedit_options::{RefCloseOption, RefSetOption};
use super::style_tables::*;
use super::symbols::{
    BalloonInput, BalloonShape, BalloonStackInput, DatumFeatureInput, GeomTolInput,
    HoleCalloutInput, SurfaceFinishInput,
};
use super::text_batch::*;
use super::xplode::XPlodeSettings;
use crate::{
    AppMode, BackendChoice, MeasurementToolKind, SelectionMode, StandardView, ViewPlacement,
    WipeoutFrames,
};
use cad_domain::{
    LayerId, MLeaderPathType, MLeaderTextAngle, Point3, SelectionRef, SemanticGeometry, SpaceId,
    TextAlignH, TextAlignV,
};

#[rustfmt::skip]
pub enum CommandPayload {
    None,
    Points(Vec<Point3>),
    Layer(LayerId, bool),
    /// Distinct layer ids + temporary visibility (empty/duplicate ids invalid).
    LayerVisibilities(Vec<(LayerId, bool)>),
    Space(SpaceId),
    StandardView(StandardView),
    /// Absolute or host-fitted camera placement (`cad_set_view`; view state).
    SetView(ViewPlacement),
    /// One `VIEWRANGE` field edit (`TOP`/`CUT`/`BOTTOM`/`DEPTH`/`CROP`/`OFF`) on the active 2D viewport's plan range. View state only, never a document write.
    ViewRange(ViewRangeCommand),
    Backend(BackendChoice),
    /// Start (or restart) a measurement tool with an explicit algorithm.
    MeasureTool(MeasurementToolKind),
    /// Orbit: yaw/pitch radians, distance preserved, plus the pole policy.
    Orbit {
        yaw: f64,
        pitch: f64,
        pole: crate::OrbitPoleMode,
    },
    /// Structured zoom: a positive factor plus the anchored logical-pixel cursor.
    ZoomAt {
        factor: f64,
        cursor: [f64; 2],
    },
    /// `ZOOM WINDOW`: frame the picked two-corner rectangle exactly (margin 1.0). `rect_logical` is the two opposite corners in **canvas logical pixels**, the same convention as [`CommandPayload::ZoomAt`] and [`CommandPayload::BoxSelect`]; the corners may arrive in any order and are canonicalised to `[min, max]` by the command (one rule, every producer). A non-finite corner is `zoom.window.invalid_rect` and a rectangle with no extent on either axis is `zoom.window.degenerate_rect` — both are `InvalidInput` before any camera change, never a clamped fit. **2D orthographic only**: a 3D observation refuses by name (`zoom.window.requires_2d`); view-only, no write/revision/history/generation.
    ZoomWindow {
        rect_logical: [[f64; 2]; 2],
    },
    /// `ZOOM PREVIOUS`: restore this viewport's last **discrete** view (bounded history; pans/zooms/orbits never record a step). An empty history reports `zoom.previous.empty`; view-only, no write.
    ZoomPrevious,
    ZoomObject,
    /// Target mode for [`CommandId::SetMode`] (audit U02).
    Mode(AppMode),
    /// Session grid-snap spacing (`SNAPUNIT <value>`); finite and positive.
    SnapSpacing(f64),
    /// Raw `$PDMODE` for [`CommandId::SetPointDisplayMode`] (typed `PDMODE <n>`); the display layer maps the glyph/shape bits.
    PointDisplayMode(i16),
    /// Raw `$PDSIZE`.
    PointDisplaySize(f64),
    /// Replace the current selection with these refs (read-only; never writes the DWG). An empty list clears the selection.
    Selection(Vec<SelectionRef>),
    /// Select visible model-space items in a window/crossing rectangle (ADR 0014 B); `rect_logical` is two opposite corners in canvas logical pixels, the selection (fully inside only); `crossing == true` is a CROSSING selection (intersect or contain), i.e. the right-to-left drag semantic. `mode` is the merge mode applied to the current selection. Read-only: no ChangeSet, no revision change, no history entry.
    BoxSelect {
        rect_logical: [[f64; 2]; 2],
        crossing: bool,
        mode: SelectionMode,
    },
    /// Translate a set of selected refs by a world delta (MOVE, spec F-EDIT).
    Move {
        refs: Vec<SelectionRef>,
        delta: Point3,
    },
    /// MOVE array (`3x`/`3*`/`3/`): leave the original and add `count` copies.
    MoveArray { refs: Vec<SelectionRef>, delta: Point3, count: u32, mode: u8 },
    /// Clone a set of selected refs with fresh ids, translating each copy by a world delta (COPY, spec F-EDIT). Same interaction shape as `Move`.
    Copy {
        refs: Vec<SelectionRef>,
        delta: Point3,
    },
    /// Rotate a set of selected refs about `base` by `angle` radians in the XY plane (ROTATE, spec F-EDIT).
    Rotate {
        refs: Vec<SelectionRef>,
        base: Point3,
        angle: f64,
    },
    /// Scale a set of selected refs uniformly about `base` by `factor` (SCALE, spec F-EDIT). `factor` must be positive and finite.
    Scale {
        refs: Vec<SelectionRef>,
        base: Point3,
        factor: f64,
    },
    ScaleAxes { refs: Vec<SelectionRef>, factors: [f64; 3] },
    /// Mirror a set of selected refs across the line through `axis_start` and `axis_end`, keeping the originals and adding mirrored copies (MIRROR, spec F-EDIT). Same interaction shape as `Copy`. `Arc`/`Ellipse` (including elliptical arcs) are reflected explicitly — the plane normal is negated and the arc's start angle is re-derived from its mirrored start point (`app_drawing::mirror_curves`); kinds with no honest reflection (`Text`, `Shape`, `Opaque`, `MultiLeader`) still refuse the whole command.
    Mirror {
        refs: Vec<SelectionRef>,
        axis_start: Point3,
        axis_end: Point3,
    },
    /// The full MIRROR option set (`MIRRTEXT` + erase source); the typed `MIRROR TEXT`/`ERASE` lines store these session defaults.
    MirrorOptions(Box<MirrorOptions>),
    /// Offset a single selected LINE/CIRCLE/ARC/LWPOLYLINE (straight or bulged) by the distance and side defined by `side_point` (OFFSET, spec F-EDIT). A polyline is offset with miter joins and its vertex count/order preserved (`app_drawing::offset_polyline`); an arc segment offsets concentrically (`app_drawing::offset_polyline_bulge`). Exactly one source entity is required; any other geometry kind is an explicit refusal.
    Offset {
        refs: Vec<SelectionRef>,
        side_point: Point3,
    },
    /// The full OFFSET option set (distance / `Through`, `Erase`, `Layer`, `Multiple`, `OFFSETGAPTYPE`); the typed OFFSET lines store these session defaults (see [`crate::app_drawing::drawing_edit::offset_entities_with_options`]).
    OffsetOptions(Box<OffsetOptions>),
    /// Trim one target against a list of boundary refs, keeping the side that contains `pick_point` (TRIM, spec F-EDIT). See `docs/drawing-edit.md` §3 for the supported subset.
    Trim {
        target: SelectionRef,
        boundary: Vec<SelectionRef>,
        pick_point: Point3,
    },
    /// Extend one target LINE to the nearest boundary segment beyond the picked end (EXTEND, spec F-EDIT). Same interaction shape and supported subset as [`CommandPayload::Trim`], but the target grows instead of shrinking.
    Extend {
        target: SelectionRef,
        boundary: Vec<SelectionRef>,
        pick_point: Point3,
    },
    /// `BREAK` one LINE, ARC, CIRCLE or SPLINE between two picked points, keeping the complementary piece(s) (Work-only). `target` is the entity pick resolved at capture time, and also the raw click that is the **first** break point (`first`); `second` is the second break point. Both picks are projected onto the target's own parameter space by the handler; there is no `F` first-point override and no multiple-break mode. The source is retained as the first piece and at most one new entity (the second piece, or a CIRCLE's single ARC complement) is inserted.
    Break {
        target: SelectionRef,
        first: Point3,
        second: Point3,
    },
    /// `BREAKATPOINT`: split the picked object at one point. `target` is the ref resolved at pick time and `point` is the second click. The point is **projected** onto the target (AutoCAD's own behaviour for a click that is not exactly on the curve). Supported: LINE, ARC, CIRCLE, ELLIPSE (full or arc), open SPLINE and LWPOLYLINE (open = two pieces, closed = one opened loop); every other kind is a named refusal. The source stays the first piece and a second piece is a fresh id — one transaction / one undo step. Full contract: [`crate::command_id::break_at_point`].
    BreakAtPoint {
        target: SelectionRef,
        point: Point3,
    },
    /// `DIVIDE` the one selected curve into equal arc-length parts, placing POINT marks at the division parameters (Work-only). The selection snapshot is the whole input (the capture is zero-point), and the segment count is the session typed channel ([`crate::draw_tool::ToolParameter::DivideSegments`]), read by the handler. The source curve is retained; the marks are new entities on the active layer in one transaction / one undo step.
    Divide {
        refs: Vec<SelectionRef>,
    },
    /// `MEASURE` the selected curve every `interval` units (Work-only); sees [`crate::app_drawing::measure_points`].
    MeasurePoints { refs: Vec<SelectionRef>, interval: f64 },
    /// `LENGTHEN` the one selected curve (Work-only). The selection snapshot names the target; the static DE/PER/TOT modes also accept a one-point `Points([pick])` whose pick chooses the end that moves (the legacy no-pick payload moves the far end). The mode and amount are the session typed channel ([`crate::draw_tool::ToolParameter::LengthenMode`] / [`crate::draw_tool::ToolParameter::LengthenValue`]), read by the handler. The same entity id is updated in one transaction / one undo step.
    Lengthen {
        refs: Vec<SelectionRef>,
    },
    /// `SCALETEXT` the selected Text/MText entities' glyph height (Work-only). The selection snapshot is the whole input (the capture is zero-point); the factor is the session typed channel ([`crate::draw_tool::ToolParameter::ScaleTextFactor`]), read by the handler. Every ref must resolve to a directly addressable model-space `Text`/`MText`; a mixed or unsupported selection refuses the whole command before any write, and every changed entity is staged in one transaction / one undo step.
    ScaleText {
        refs: Vec<SelectionRef>,
    },
    /// `TORIENT` (Work-only): reset the rotation of the selected `Text`/`MText` entities (the **selection** is the whole input, `CommandPayload::None` for the bare most-readable form). `angle_degrees` is the typed `TORIENT <angle-degrees>` form: the absolute rotation in degrees (finite), stored in radians. `None` means AutoCAD's bare command: normalise each rotation into `(-π/2, π/2]` by 180° steps. Only `rotation` changes; position, height, alignment, style, font, layer, space and draw order are preserved. Non-text selected entities are reported as `torient.not_reset` diagnostics and never fail the command.
    Torient {
        angle_degrees: Option<f64>,
    },
    TorientReverse, // TORIENT Reverse: add 180°; typed as TORIENT REVERSE|R.
    /// `TCASE` (Work-only): change the case of the selected text. The selection is read from the session at apply time (bare `TCASE` uses `CommandPayload::None` and applies [`TextCaseMode::Title`]); the typed argument form carries its mode here. Only visible characters change — MTEXT formatting escapes (`\P`, `\f…;`, `\H…;`, `\C…;`, `{}`, `\~`, `\\`) are copied verbatim. Non-text selected entities are reported as `tcase.not_reset` diagnostics; a MULTILEADER's text is rewritten through [`cad_domain::MultiLeaderGeometry::with_text`].
    TCase {
        mode: TextCaseMode,
    },
    /// `PEDIT` (Work-only): one declared v1 polyline option. The current selection is the input: exactly one directly addressable model-space LWPOLYLINE. A bare `PEDIT` (`CommandPayload::None`) is refused with `pedit.needs_option`, because this build has no in-command option prompt. Full contract: [`crate::command_id::pedit`].
    PeditOption(PeditOption),
    /// `PEDIT` (Work-only): the full typed option line (`JOIN`, `WIDTH`, `FIT`, `SPLINE <0-99>`, `DECURVE`, `LTYPE GEN`, `UNDO`, …) plus the `PEDITACCEPT` conversion answer. Full contract: [`crate::command_id::pedit`].
    PeditEdit(PeditEditCommand),
    /// `JOIN` (Work-only): the typed `Close`/`MULTIPLE` sub-options. A bare `JOIN` keeps `CommandPayload::None` and means the source-object mode with no close. Full contract: [`crate::CommandId::Join`].
    Join(JoinOptions),
    /// `HATCHEDIT` (Work-only): one typed option applied to the one selected model-space hatch. The current selection is the input (exactly one directly addressable model-space `AcDbHatch`). A bare `HATCHEDIT` (`CommandPayload::None`) is refused with `hatchedit.needs_option`, because this build has no in-command Hatch Edit dialog. Full contract: [`crate::command_id::hatchedit`].
    HatchEdit(HatchEditOption),
    /// `BLOCK` (Work-only): define a named block from `refs` at the picked `base`. `refs` is the selection snapshot taken when [`crate::draw_tool::DrawToolKind::BlockDefine`] started. Every ref must be a directly addressable model-space entity in this document; a member keeps its geometry **bit-for-bit** and only moves into [`cad_domain::SpaceId::Block`]`(new_id)` — the command never translates member geometry. The stored metadata is `BlockMetadata { name, base_point: base }`, and the new reference uses the same `T(base) · T(−base)` composition as `INSERT`, i.e. the identity. `name` is trimmed and validated by the command (non-empty, single line, at most [`crate::draw_tool::MAX_TOOL_TEXT_CHARS`] characters, no AutoCAD-illegal character, no exact/case-insensitive duplicate). The definition row, member space changes and reference insert commit in one transaction / one undo step. See [`crate::app_drawing::block_define`].
    DefineBlock {
        refs: Vec<SelectionRef>,
        base: Point3,
        name: String,
    },
    /// CHAMFER two straight lines (ADR 0016 decision C). The two picks and their raw click points travel in one boxed [`TwoLineCommand`] (boxed like [`CommandPayload::Geometry`] so the command enum stays small); the two distances are the session typed channel ([`crate::draw_tool::ToolParameter::ChamferDistanceA`]/`B`), read by the handler so the session is the single authority for them.
    Chamfer(Box<TwoLineCommand>),
    /// FILLET two straight lines (ADR 0016 decision B). Same shape as [`CommandPayload::Chamfer`]; the radius is the session typed channel ([`crate::draw_tool::ToolParameter::FilletRadius`]).
    Fillet(Box<TwoLineCommand>),
    /// ARRAYRECT the selected refs on a rectangular grid (ADR 0016 decision D). The row/column counts and spacings are the session typed channel ([`crate::draw_tool::ToolParameter::ArrayRows`] … `ArrayColumnSpacing`), read by the handler so the session stays the single authority for them. The source refs are retained; every copy is a fresh entity in one transaction. Associativity is NOT IMPLEMENTED.
    ArrayRect {
        refs: Vec<SelectionRef>,
    },
    /// ARRAYPOLAR the selected refs around `center` (ADR 0016 decision D). `center` is the captured array centre; the item count, fill angle and rotate-items flag are the session typed channel (`ArrayItems` … `ArrayRotateItems`). The source refs are retained in one transaction; associativity is NOT IMPLEMENTED.
    ArrayPolar {
        refs: Vec<SelectionRef>,
        center: Point3,
    },
    /// ARRAYPATH: 2D path array v1 (first `refs` entry = path, rest = items; `count` **copies**, optional `align`). `refs` is the selection snapshot (the typed path fills it at argument-dispatch time, exactly like [`Self::ArrayRect`]). `count` is the copies inserted per item; the N source objects stay, so the array adds `count × items` fresh entities. Position 0 can coincide with a retained source whose anchor equals the path start.
    ArrayPath {
        refs: Vec<SelectionRef>,
        count: usize,
        align: bool,
    },
    /// ALIGN the selected refs from two point pairs (ADR 0016 decision F). `refs` is the selection snapshot; the four points are the captured `source1`/`dest1`/`source2`/`dest2` (AutoCAD's capture order). The `AlignScale` flag is the session typed channel ([`crate::draw_tool::ToolParameter::AlignScale`]), read by the handler so the session stays the single authority for it. The composed transform is applied **in place** (no copies) in one transaction / one undo step.
    Align {
        refs: Vec<SelectionRef>,
        source1: Point3,
        dest1: Point3,
        source2: Point3,
        dest2: Point3,
    },
    /// STRETCH the entities inside a crossing window (ADR 0016 decision E). `rect_logical` is the two opposite corners of the **crossing window** in **canvas logical pixels** — the same convention as [`CommandPayload::BoxSelect`] and [`CommandPayload::ZoomAt`]; the command maps them through the active viewport's orthographic work plane and recomputes the enclosure classification from the rectangle and the geometry (it is **never** stored in the selection: single source of truth). The window is **always treated as CROSSING** (AutoCAD requires a crossing window; cpolygon/lasso are NOT IMPLEMENTED). `base` is the captured base point and `delta` the captured displacement point, both world coordinates; the effective translation is `delta − base`. A zero displacement (`delta == base`) is refused rather than a silent no-op.
    Stretch {
        rect_logical: [[f64; 2]; 2],
        base: Point3,
        delta: Point3,
    },
    /// STRETCH inside a **crossing polygon** (or a free-form lasso, which is the same containment rule over the same vertex list); see [`StretchPolygonCommand`].
    StretchPolygon(Box<StretchPolygonCommand>),
    /// Set the session's active layer for new entities. Session state only.
    ActiveLayer(LayerId),
    /// `CREATELAYER`: the new layer's name. The name is **not** normalized here: the database trims it and then refuses an empty/whitespace-only name, an AutoCAD-illegal character and a case-insensitive duplicate. A blank line therefore fails explicitly instead of creating a nameless layer.
    CreateLayer(String),
    /// `RENAMELAYER`: the existing layer (addressed by name, exactly like the layer panel: exact match wins, then a **unique** case-insensitive one) and its new name.
    RenameLayer {
        layer: String,
        name: String,
    },
    /// `DELETELAYER`: the layer to remove, addressed by name like [`CommandPayload::RenameLayer`].
    DeleteLayer {
        layer: String,
    },
    /// `SETLAYERPROPERTY`: write **one** attribute of **one** layer table row (`off`, `frozen`, `locked`, `plottable`, `color`, `linetype`, `lineweight`, `transparency`). `layer` addresses the row by **name** (exact match first, then a unique case-insensitive one; unknown and ambiguous names are distinct refusals). `key` is one of [`crate::layer_property::SUPPORTED_KEYS`] and `value` follows that key's grammar (units fixed there: `lineweight` is **1/100 mm**, `transparency` is **percent transparent**). `plotstyle` is a known key that is **refused as not implemented**; `name` / `visible` are refused because they belong to `RENAMELAYER` and to the derived `visible == !(off || frozen)` rule. The value is parsed and applied to a **candidate** attribute set before anything is published, so a refusal changes nothing and a real write records exactly one layer-table undo step. `off` / `frozen` additionally recompute `Layer::visible` in the same mutation; every other key is stored.
    SetLayerProperty {
        layer: String,
        key: String,
        value: String,
    },
    /// The typed `-LAYER <option> …` write line (AutoCAD's command-line layer editor). See [`DashLayerOps`]; it rides this Work-only carrier because `ExtendedCommandId::DashLayer` is the read-only report.
    DashLayer(DashLayerOps),
    /// DIMRADIUS/DIMDIAMETER: the picked arc/circle (`target`) plus the dimension-line location (`location`, ADR 0017 decision C, P5d). The kind (radius vs diameter) comes from the [`CommandId`]; the handler resolves the entity, builds the definition through the shared synthesis and inserts one `AcDbDimension`.
    DimRadial(Box<RadialDimensionCommand>),
    /// DIMCENTER: the picked arc/circle (`target`) for the non-associative centre mark/centrelines (ADR 0017 decision C/D.7, P5d). The handler resolves the entity, reads the resolved `DIMCEN` and inserts ordinary LINE geometry (never a `DIMENSION`); `DIMCEN = 0` inserts nothing and reports it.
    DimCenter(SelectionRef),
    /// DIMARC: the typed circular-arc construction (`DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>`). A payload-free DIMARC instead reads the one selected ARC entity. The handler synthesizes one arc-length `Dimension` and inserts it in one transaction / one undo step.
    DimArc(Box<DimArcCommand>),
    /// DIMJOGGED: the typed jog parameters (and, for the explicit form, the definition/chord points). A selection-based payload measures the one selected CIRCLE or ARC; the explicit form consumes no selection. The handler synthesizes one large-radial `Dimension` and inserts it in one transaction / one undo step.
    DimJogged(Box<DimJoggedCommand>),
    /// DIMANGULAR: the two-line construction (interactive) or the three-point construction (command-level), ADR 0017 decision C, P5e. The handler builds an `AcDbDimension` through the shared synthesis and inserts it on the active layer in one transaction / one undo step.
    DimAngular(Box<AngularDimensionInput>),
    /// DIMORDINATE: the feature point, leader endpoint and optional axis override (ADR 0017 decision C, P5e). The measurement is the feature's datum-relative (world-origin-relative) X or Y coordinate magnitude, matching P5b's ordinate semantics and the acadrust writer's group 42.
    DimOrdinate(Box<OrdinateDimensionCommand>),
    /// DIMBASELINE/DIMCONTINUE: the picked linear base dimension plus the N picked points, in pick order (ADR 0017 decision C, P5f). The handler resolves the base, builds one `AcDbDimension` per point through the shared synthesis and inserts them all in one transaction / one undo step on the active layer. The kind (baseline stacking vs continuous chain) comes from the [`CommandId`].
    DimChain(Box<DimensionChainCommand>),
    /// DIMROTATED: the three points or the selected object that supplies both origins, plus the rotation in **radians** and an optional text override. One `DimensionKind::Linear { rotation }` is built via the shared synthesis in one transaction / one undo step; any finite angle is legal.
    RotatedLinearDimension(Box<RotatedLinearDimensionCommand>),
    DimSpace(Option<f64>), // None = Auto (2 x style height); Some(0) = align; Some(d>0) = spacing.
    /// HATCH the pre-selected boundary entities (ADR 0018 decision D, P6b). `refs` is the selection snapshot the tool started with (the tool captures no points; each selected entity becomes one boundary loop). The pattern type (solid / user-defined / predefined), the predefined pattern index, spacing, angle, double flag and style are the session typed channel ([`crate::draw_tool::ToolParameter::HatchPatternType`] … `HatchStyle`), read by the handler so the session stays the single authority for them.
    Hatch {
        refs: Vec<SelectionRef>,
    },
    /// HATCH with an explicit **pattern name selected on the command line** (`HATCH PATTERN <name>` / `HATCH PATTERNFILE <path.pat> [<name>]`, and the `-HATCH` spelling). `refs` is the current selection — the same pre-selected boundary the [`Self::Hatch`] payload carries. `request` is the `.pat` selection the typed line made; the session already read any user file through the host, so `request` always carries its text. Everything else still comes from the session typed channel: the pattern **scale** (`hatchSpacing`), the hatch-level **angle** (`hatchAngle`, degrees) and the `HPDOUBLE` flag (`hatchDouble`), plus the island style (`hatchStyle`). This payload exists because `hatchPattern` is a closed **numeric** index set and therefore cannot carry a name; the typed line is the one-shot pattern channel. A built-in name records DXF group 76 as `Predefined` (`1`) and a definition parsed from the user's file as `Custom` (`2`). Full contract: [`crate::command_id::hatch`].
    HatchPattern {
        refs: Vec<SelectionRef>,
        request: crate::command_id::hatch::HatchPatternRequest,
    },
    /// HATCHPOINT: create a hatch from **one internal point** (project-specific selector). `seed` is the picked point (finite; model space only in v1). The command discovers the smallest **whole visible** closed boundary containing it, includes every nested closed boundary as an island, and fills with the same session typed parameters HATCH reads ([`crate::draw_tool::ToolParameter::HatchPatternType`] … `HatchStyle`). Declared v1 limits: `LINE`/`ARC` edge chains are **not** auto-discovered and the current selection is **not** used — only whole visible `Circle`, full `Ellipse` and closed `Polyline` entities are candidates. Only boundaries in the seed's `+Z` plane (same elevation) are considered.
    HatchPoint {
        seed: Point3,
    },
    /// HATCH *Pick points*: captured internal points (layer accepts N) + creation-time [`crate::command_id::hatch::HatchPickOptions`] filled by the capture's option selectors from the real current selection (default when unused); the Select Objects payloads never read them.
    HatchPoints { seeds: Vec<Point3>, options: crate::command_id::hatch::HatchPickOptions },
    /// BOUNDARY from one internal point plus the `-BOUNDARY` options; see [`crate::command_id::boundary`].
    BoundaryPoint(crate::command_id::boundary::BoundaryInput),
    /// `COPYBASE`: capture the refs plus the picked base into the in-process clipboard (read-only: no transaction, no history). `refs` is the selection snapshot taken when the tool started (the [`crate::draw_tool::DrawToolKind::CopyBase`] capture is the one-point sibling of OFFSET: selection at start, then one free point). `base` is that captured point, stored as the clipboard's base so [`CommandPayload::PasteClip`] can translate by `insertion − base`. Duplicate refs are collapsed; an empty list is an explicit refusal. The capture is read-only, so the same payload is legal in Viewer mode.
    CopyBase {
        refs: Vec<SelectionRef>,
        base: Point3,
    },
    /// `CUTBASE`: the [`CommandPayload::CopyBase`] capture **plus** the delete of exactly these refs (never the session selection) in one transaction and one undo step. The clipboard (entries and base) is committed only after the delete succeeded, so a refused cut leaves the previous clipboard intact. A ref that does not resolve refuses the whole command **before** anything is written.
    CutBase {
        refs: Vec<SelectionRef>,
        base: Point3,
    },
    /// `PASTECLIP`: insert fresh-id clones of the clipboard entities translated by `insertion − base`, where `base` is [`crate::SessionState`]'s recorded clipboard base and the world origin when the clipboard has none (`COPYCLIP`/`CUTCLIP`). `insertion` is the captured insertion point (finite; one transaction / one undo step). A non-finite point, an empty clipboard, or a clipboard entry whose geometry cannot be translated refuses the whole paste before a write — never a partial insert.
    PasteClip {
        insertion: Point3,
    },
    /// `PASTEBLOCK`: turn the in-process clipboard into a new **auto-named block definition** and insert one reference at `insertion` (one transaction / one undo step). `insertion` is the captured insertion point (finite). Every clipboard entry must be a model-space entity; a nested `INSERT` entry is allowed when its referenced block still exists in the drawing. The new block is named `PasteBlockN` (first free suffix), member geometry is copied bit-for-bit into [`SpaceId::Block`]`(new_id)`, and the reference transform is `T(insertion) · T(−clipboard base)` — the world origin when the clipboard has no base, exactly like [`CommandPayload::PasteClip`]. The clipboard is not cleared. Work-only.
    PasteBlock {
        insertion: Point3,
    },
    /// A fully formed semantic geometry, used by `CreateLine` as the programmatic alternative to a point list.
    Geometry(Box<SemanticGeometry>),
    /// `XLINE`: an infinite construction line whose display geometry is the finite segment clipped to the drawing's XY bounds; `type_key` stays `AcDbXline`, the base point/unit direction/ray flag are stored as a retained construct record (`.ymodel` minor 132), and export writes a real `XLINE`. Full contract: [`crate::command_id::construction_line`].
    XLine {
        base: Point3,
        through: Point3,
    },
    /// `RAY`: the **positive half** of an infinite construction line from `base` through `through`, stored as the finite segment clipped to the drawing's XY bounds (or the default 1000-unit box when the drawing is empty). Same loss and same refusals as [`CommandPayload::XLine`], with the RAY names (`ray.invalid_point`, `ray.degenerate_direction`, `ray.outside_bounds`); the entity's `type_key` stays `AcDbRay`, the base point/unit direction/ray flag are stored as a retained construct record (`.ymodel` minor 132), and export writes a real `RAY`. A RAY whose `+direction` never enters the clip box is refused rather than drawn as an empty or negative-half line. Work-only.
    Ray {
        base: Point3,
        through: Point3,
    },
    /// INSERT: place a reference to an existing **named block** at one picked insertion point. The block table is never written; stored name/base-point metadata gives `T(insertion) · Rz(rotation_deg) · S(scale) · T(−base_point)`. `insertion` finite; `name` trimmed, non-empty, single line and at most [`crate::draw_tool::MAX_TOOL_TEXT_CHARS`] chars, resolved exact-first then ASCII case-insensitively. `scale` (per-axis, default `[1; 3]`) must be finite and positive; `rotation_deg` (default `0`) must be finite. Non-default values only change this reference transform. Work-only.
    InsertBlock {
        insertion: Point3, name: String, scale: [f64; 3], rotation_deg: f64,
    },
    /// TEXT: one single-line text entity (ADR 0019 F.1, P7a). Full contract: `command_payload::text_payloads` (the `Text` section) — the field rules, the session rotation channel and the single-line newline refusal.
    Text {
        position: Point3,
        text: String,
        height: f64,
    },
    /// MTEXT: one multiline text entity stored as **`AcDbMText`**. Full contract: `command_payload::text_payloads` (the `MText` section) — the newline policy, the wrap/height/rotation fields, the attachment codes and the facets this build does not model.
    MText {
        position: Point3,
        width: Option<f64>,
        text: String,
        height: f64,
        rotation: f64,
        h_align: TextAlignH,
        v_align: TextAlignV,
    },
    /// MLEADER: one straight-line multileader with text or no content (ADR 0019 decision F.2, P7c). `arrow` is the captured arrow position (the first leader vertex `10`), `landing` the captured landing/content-connection point (the root's `LEADER{}` group `10`), and `text` the terminal typed string (at most [`crate::draw_tool::MAX_TOOL_TEXT_CHARS`] characters — re-validated here so a programmatic caller cannot bypass the capture). An empty (or whitespace-only) `text` creates a **content-less** leader: the arrow, leader line and dogleg without annotation, stored as `MLeaderContent::None` with an empty string. The `Option` fields are the **creation options** the domain can carry; `None` means "use the resolved `MLeaderStyle` row", and a set value is stored on the created entity in a group the exporter already writes verbatim, so it round-trips:
    /// * `style_name` → the `MLEADERSTYLE` table row to resolve (matched exactly then case-insensitively; `None` uses the session's current style);
    /// * `dogleg_length` → the root's dogleg length (`LEADER 40`; the style's `MLEADERSTYLE 43` / entity `41` value when `None`);
    /// * `dogleg_angle` → the dogleg direction in radians about `+Z`, the direction the dogleg travels **toward the annotation** (`LEADER 11`; derived from the arrow/text side when `None`);
    /// * `attachment` → the annotation text attachment pair (horizontal entity `179` / `CONTEXT_DATA 171`, vertical entity `173` / `CONTEXT_DATA 174`; centred / the style's left attachment when `None`);
    /// * `text_angle` → the annotation text angle **type** (entity `174` / style `175`; the three DXF modes, not a rotation in degrees), with the `0x2000` override bit when it differs from the style's.
    /// * `path_type` → the created leader line's own path type (`LEADER_LINE 170` + override bit `1`): `LINE` or `SPLINE`; `None` follows the resolved style path, and `INVISIBLE` is refused by name because creation derives a visible path.
    /// * `bends` → extra leader vertices strictly between `arrow` and the derived dogleg start, in leader order. `None` (or an empty list) is the legacy two-vertex creation; each extra vertex lands verbatim in the line's DXF vertex list, so it round-trips. The created line has `bends.len() + 2` vertices: `LINE` draws a polyline through them and `SPLINE` a real B-spline with degree `min(3, n - 1)` (four vertices = cubic). A list that would exceed the creation budget is the named `mleader.point_budget` refusal.
    ///
    /// Every other style value (landing gap, arrowhead size, text height, text style, content kind) is read from the drawing's `MLeaderStyle` table, so none of them is a payload field: a caller cannot smuggle a second, contradictory style source in.
    MLeader {
        arrow: Point3,
        landing: Point3,
        bends: Option<Vec<Point3>>,
        text: String,
        style_name: Option<String>,
        dogleg_length: Option<f64>,
        dogleg_angle: Option<f64>,
        attachment: Option<MLeaderAttachment>,
        text_angle: Option<MLeaderTextAngle>,
        path_type: Option<MLeaderPathType>,
        content: Option<MLeaderContentSpec>,
    },
    /// TEXTEDIT: replace the string of an existing text-bearing entity (ADR 0020 amendment A/B; ADR-0021 D4 generalises it to MTEXT and MULTILEADER text). `target` is the ref resolved at pick time (interactive path) or the current single selection (panel path). The handler re-reads it and refuses by name when it is gone or not a directly addressable text entity; only the `text` field changes, through `update_entity` in one transaction / one undo step. A MULTILEADER is replaced through `MultiLeaderGeometry::with_text`, which also rebuilds its derived display. Compound children and block-instance members are not editable (a ref with an instance path or sub-element is refused). Newline policy (ADR-0021 D4): `AcDbMText` / MULTILEADER drafts store `\r\n`, `\r`, `\n` as `\P`; an `AcDbText` draft containing them is refused (`textedit.newline_text`). Every other code passes through verbatim.
    TextEdit {
        target: SelectionRef,
        text: String,
    },
    /// `SETENTITYPROPERTY`: write one property value to **every** currently selected entity (the properties panel's typed edit surface).
    ///
    /// `key` is one of [`crate::property_value::SUPPORTED_KEYS`] (`layer`, `color`, `linetype`, `lineweight`, `transparency`) or a canonical dynamic BIM slot (`bim.pset.{set}.{property}`, dispatched by `cad-app` to the stored PSet value and deliberately **not** in `SUPPORTED_KEYS`); `value` follows that key's grammar. `text` is deliberately **not** accepted here — it has its own `TEXTEDIT` path with its own newline policy.
    ///
    /// The selection itself travels in neither payload field: the command reads the session's current selection at apply time, so a stale UI cannot retarget another object. Every selected ref must be directly addressable (no instance path, no sub-element); one that is not refuses the whole command with `property.not_addressable`. The whole selection is written in **one transaction / one undo step**; an entity that already holds the value is not staged; a no-op records no undo entry and a bad value refuses.
    EntityProperty {
        key: String,
        value: String,
    },
    /// `PARAM {op: ...}`: structural parameter edit (ADR-0043 D9); see [`ParamOp`].
    Param(ParamOp),
    /// `DESIGNTABLEIMPORT <path.csv>`: the parsed design-table CSV import.
    DesignTableImport(crate::DesignTableImportCommand),
    /// `LOADFAMILY <path.rfa>` / `LOADFAMILYTYPE <path.rfa> <type-name>`: the
    /// host-read family bytes and the optional single type selector.
    LoadFamily(crate::LoadFamilyCommand),
    /// `LOADFAMILYGEOM <path.rfa|rvt>`: the host-read family/model bytes and
    /// the typed source path for the real-geometry family load.
    LoadFamilyGeom(crate::LoadFamilyGeomCommand),
    /// `LINKIFC <path.ifc>` / `LINKIFCMODEL <path.ifc>`: the host-read IFC
    /// model bytes and the typed source path.
    LinkIfc(crate::LinkIfcCommand),
    /// `LINKREVIT <path.rvt|rte>` / `LINKREVITMODEL <path.rvt|rte>`: the
    /// host-read Revit model bytes and the typed source path.
    LinkRevit(crate::LinkRevitCommand),
    Attribute(AttributeCommand),
    /// `GRIPSTRETCH`: move one handle of one entity to a world point (the payload of a pointer gesture; the gesture lives in `cad-host`). The host resolves `to` in the plan view and runs it through the same drafting constraint the capture path uses, so the previewed marker and the committed point are one coordinate. The handler re-reads `id.entity`, refuses a missing entity (`grip.target_missing`) and a non-model-space one (`property.not_addressable`), then re-validates the handle against the current geometry. One `update_entity` in one transaction / one undo step; any refusal opens no transaction and no revision bump. A non-finite `to` is refused (`grip.non_finite_target`) before the drawing is read. Work-only. Supported handles: a `LINE` endpoint and a `POINT` position; every other kind refuses with `grip.unsupported_kind`.
    GripStretch(Box<GripStretchCommand>),
    /// The option of a `MEASUREGEOM <option>` line (only `Radius`/`Volume`; the four tool options route to their existing `BeginMeasurement` requests).
    MeasureGeom(MeasureGeomOption),
    /// `JUSTIFYTEXT <H> <V>` / `TJUST <H> <V>` (Work-only): set only the alignment pair of the selected Text/MText. Full contract: [`crate::command_id::text_batch::JustifyTextCommand`].
    JustifyText(JustifyTextCommand),
    /// `TSCALE <factor>` (Work-only): scale the selected text glyph height / wrap width with the shared `SCALETEXT` rule. Full contract: [`crate::command_id::text_batch::TextScaleCommand`].
    TextScale(TextScaleCommand),
    /// `TEXTALIGN <mode>` (Work-only): the 15 edge/centre words from estimated extents. Contract: [`crate::command_id::text_batch::TextAlignCommand`].
    TextAlignEdges(TextAlignCommand),
    /// `TEXTALIGN DISTRIBUTE|SETSPACING|CURRENT…` (Work-only): the spacing forms. Contract: [`crate::command_id::text_batch::TextAlignSpacingCommand`].
    TextAlignSpacing(TextAlignSpacingCommand),
    /// `TCOUNT <start> <step> [prefix] [suffix]` (Work-only): number the selected text in reading order. Full contract: [`crate::command_id::text_batch::TCountCommand`].
    TextCount(TCountCommand),
    /// `TCIRCLE CIRCLE|RECTANGLE` (Work-only): draw an estimated-bounds boundary around each selected text. Full contract: [`crate::command_id::text_batch::TCircleCommand`].
    TextCircle(TCircleCommand),
    /// The option of a typed `LAYERSTATE <option>` line.
    LayerState(LayerStateCommand),
    /// The target state of `LAYERPMODE ON|OFF` (document header; gates `LAYERP` snapshots). Bare `LAYERPMODE` carries `None` and reports.
    LayerPmode(bool),
    /// The value of a typed `LTSCALE <value>` line: finite, positive, one header revision.
    LinetypeScale(f64),
    /// The scale name of `CANNOSCALE <name>` / `SETVAR CANNOSCALE <name>`: validated against `ACAD_SCALELIST`; one header revision.
    AnnotationScale(String),
    /// The layer names of a typed `LAYWALK <name>[,<name>...]` line: session overrides only (plus the active layer), same atomic path as `LAYISO`.
    LayerWalk(Vec<String>),
    /// `QSELECT`/`FILTER`/`GETSEL`; full contract in [`crate::command_id::select_filter`]. Read-only: only the selection moves.
    SelectFilter {
        property: String,
        value: String,
        mode: SelectionMode,
    },
    /// Typed settings for `SELECTSIMILAR` / `MATCHPROP` / `SETBYLAYER`.
    SelectionTool(Box<SelectionToolPayload>),
    /// `-FIND`/`FIND`; full contract in [`crate::command_id::select_filter`]. `replacement = None` is the report-only form; `-FIND` refuses `Some`.
    TextFind {
        needle: String,
        replacement: Option<String>,
    },
    Purge(PurgeTarget),
    PurgeNamed(PurgeTarget, Vec<String>), // `PURGE <KIND> <name>...`: named-object purge
    Rename(RenameCommand),
    /// One post-import write on a named style table (`STYLE`, `-STYLE`, `MLEADERSTYLE`).
    StyleTable(StyleTableCommand),
    SetVar(String),
    /// `SETVAR MAXACTVP <n>`: one validated `$MAXACTVP` drawing-header write (`1..=256`).
    MaxActiveViewports(u16),
    /// `JULIAN <date>`: one calendar date; `cad-app` validates it and refuses impossible dates.
    JulianDate(String),
    DwgProps(DwgPropsCommand), Field(crate::FieldCreate), // FIELD: typed creation payload
    Units(UnitsCommand),
    SysVarDialog(SysVarDialogCommand),
    /// `SYSVARMONITOR ADD|REMOVE|LIST <name>`: one session-only monitor action over the modelled `SETVAR` names; no background notification.
    SysVarMonitor(SysVarMonitorAction),
    /// `SPACETRANS <distance>`: one model/paper distance conversion; an inexact one is refused, never guessed.
    SpaceTrans(f64),
    MRedo(u32),
    /// `MULTIPLE [command]`: the session repeat arm; `None` is bare `MULTIPLE`.
    Multiple(Option<crate::MultipleTarget>),
    /// The 2026-11-07 draw/modify batch; contracts in `command_id::draw2`.
    Draw2(Box<crate::Draw2Payload>),
    View(ViewCommand),
    /// The typed `SCENE <option>` line.
    Scene(SceneCommand),
    Section(SectionCommand),
    SketchConstraint(crate::SketchConstraint),
    /// The requested driving dimension of `DIMCONSTRAINT`.
    SketchDimension(crate::SketchDimensionKind, f64),
    InsertComponent(crate::AssemblyInsertComponent),
    ReplaceComponent(crate::ReplaceComponentInput),
    /// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` or `CIRCULAR <count> <angle_deg> <cx> <cy> <cz>`: linear or circular copies of the selected model-space INSERT components (Work-only).
    ComponentPattern(ComponentPatternInput),
    /// `MIRRORCOMPONENT <X|Y|Z> [<offset>]`: mirrored copies of the selected model-space INSERT components across a world plane (Work-only).
    MirrorComponent(MirrorComponentInput),
    /// `EXPLODEASSEMBLY <dx> <dy> <dz>`: translate every selected INSERT component by a world direction (Work-only).
    Explode(ExplodeInput),
    Mate(crate::AssemblyMateSpec),
    /// `MATEFLIP [<index>]`: flip the 1-based session mate (bare `None` flips the last).
    MateFlip(u32),
    DrawingTitle(crate::DrawingTitleInput),
    FeatureEdit(crate::FeatureEditInput),
    FeatureToggle {
        order: u32,
        suppressed: bool,
    },
    FeatureDelete(crate::FeatureOrderInput),
    FeatureReorder(crate::FeatureReorderInput),
    /// `DRAWVIEW <direction> [SCALE <factor>] [ROTATE <deg>] [HIDDEN]`: one
    /// projected drawing view with its optional paper scale (`1.0` = the
    /// untransformed fit); `HIDDEN` adds visible + hidden-line layers for the
    /// five orthographic directions only.
    DrawingView(crate::DrawingViewInput),
    /// `VIEWBASE <direction> [SCALE <factor>] [HIDDEN]`: one recorded base view
    /// of the selected exact model sources (`VIEW_BASE_<n>` copy layer + paper
    /// viewport + label; `.ymodel` `tables/drawing-view-records.json`).
    ViewBase(crate::ViewBaseInput),
    /// `VIEWPROJ <direction> [SCALE <factor>] [HIDDEN]`: one recorded projected
    /// view re-derived from the parent view's recorded source entities.
    ViewProjection(crate::ViewProjInput),
    /// `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]`: one recorded
    /// detail view of a circular region of a recorded base/projected view.
    ViewDetail(crate::ViewDetailInput),
    /// `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`:
    /// one recorded section view of a recorded base/projected view.
    ViewSection(crate::ViewSectionInput),
    /// `FLATSHOT` typed options (Round 63): `FlatShotInput { mode }` carries
    /// `REPLACE` (delete the selected sources and insert the reference in one
    /// transaction) or `EXPORT { path }` (write the flattened result as a
    /// bounded ASCII DXF; read-only). The bare `FLATSHOT` keeps payload `None`,
    /// so the Round 62 contract is unchanged.
    FlatShot(crate::FlatShotInput),
    Make2D(crate::Make2DInput),
    /// `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>]`
    /// `[PATTERN ANSI31|ANSI32|ANSI37]`: one flat section view with an optional
    /// hatch angle, hatch spacing scale, view scale and hatch pattern.
    SectionView(crate::SectionViewInput),
    DetailView(crate::DetailViewInput),
    DrawNote(crate::DrawNoteInput),
    /// `BALLOON <item> <x> <y> [LEADER <tx> <ty>]`: one paper circle + item-number text and optional leader.
    Balloon(BalloonInput),
    /// `BALLOONSTACK <x> <y> <item> ...`: stacked paper item-number balloons and optional per-item leaders.
    BalloonStack(BalloonStackInput),
    /// `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`: one paper square datum frame + letter and optional leader.
    DatumFeature(DatumFeatureInput),
    /// `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`: one paper feature-control frame + text and optional leader.
    GeomTol(GeomTolInput),
    /// `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`: one paper surface-finish text + underline and optional leader.
    SurfaceFinish(SurfaceFinishInput),
    /// `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`: one paper hole-callout text + leader line.
    HoleCallout(HoleCalloutInput),
    BomColumn(crate::BomColumnInput),
    Rollback(u32),
    StructuralMember(f64),
    StructuralMemberProfile(String),
    WeldProfile(crate::WeldProfileInput),
    EndTrim(f64),
    WeldSymbol(crate::WeldSymbolInput),
    DatumPlane(crate::DatumPlaneInput),
    DatumAxis(crate::DatumAxisInput),
    Architecture(crate::ArchCommand),
    DraftCheck(crate::DraftCheckInput),
    /// `INTERFERENCECHECK [IGNOREHIDDEN]`: the optional hidden body/mesh filter; bare keeps `ignore_hidden: false` (or the legacy `None` payload).
    InterferenceCheck { ignore_hidden: bool },
    Thicken(f64),
    Hole(HoleInput),
    BomDerived(crate::BomDerivedInput),
    BomTemplatePreset(crate::BomTemplatePresetInput),
    EndCap(f64),
    Gusset {
        height: f64,
        thickness: f64,
    },
    WeldBead {
        leg: f64,
        length: f64,
    },
    BomSet(crate::BomSetInput),
    BomTemplate(crate::BomTemplateInput),
    BomDelete(u32),
    BomInsert(crate::BomInsertInput),
    BomCopy(crate::BomCopyInput),
    /// `BOMMOVEUP` / `BOMMOVEDOWN`: the same one-item payload, disambiguated by the command id.
    BomMove(crate::BomMoveInput),
    BomSort(crate::BomSortInput),
    EdgeColor(EdgeColorCommand),
    /// The typed `SHADOWS`/`FOG` line.
    Display(DisplayCommand),
    Text3d(Text3dInput),
    PositionCamera {
        eye: Point3,
        target: Point3,
    },
    /// `CAMERA TWO-POINT`: level the current perspective camera (view-only).
    PositionCameraTwoPoint,
    /// `FLIP <axis>`: mirror the selection **in place** about the plane through its bounds centre perpendicular to the chosen axis.
    Flip(FlipAxis),
    /// `GUIDE [LIST|CLEAR]`: construction-guide management.
    Guide(GuideCommand),
    Material(MaterialCommand),
    Walk(WalkCommand),
    LookAround(LookAroundCommand),
    SoftenEdges(f64),
    ViewGo(String),
    /// The imported source view's own element id (`VIEWSOURCE <id>`).
    ViewSource(u64),
    VPoint(VPointInput),
    /// The 2026-11-07 layout/viewport batch; contract: [`crate::command_id::layout`].
    Layout(Box<crate::LayoutPayload>),
    /// The 2026-11-07 dimension-editing batch (`DIMSTYLE`/`DIMTEDIT`/`DIMEDIT`/ `DIMOVERRIDE`/`DIMJOGLINE`). Grouped in [`crate::DimensionBatchPayload`]; contract in `command_id::dimension_edit`.
    Dimension(Box<crate::DimensionBatchPayload>),
    /// The 2026-11-07 annotation/group batch, grouped in [`crate::AnnotationBatchPayload`] (`command_id::annot_batch`).
    Annotation(Box<crate::AnnotationBatchPayload>),
    /// `TRACE`: a closed 4-vertex band from `start` to `end` with `width`. Stored as one closed `Polyline`; no TRACE entity type exists.
    Trace {
        start: Point3,
        end: Point3,
        width: f64,
    },
    /// `MOCORO`: one complete typed transform of the current selection.
    Mocoro(crate::MocoroCommand),
    /// `MSTRETCH`: the STRETCH planner over several logical crossing windows.
    MStretch {
        rects_logical: Vec<[[f64; 2]; 2]>,
        base: Point3,
        delta: Point3,
    },
    /// `VIEWRES`: the session circle-tessellation percentage (`1..=1000`).
    ViewRes(u32),
    /// `DETAIL`: the session view detail level (`COARSE`/`MEDIUM`/`FINE`). Session-only;
    /// the display build approximates it as a curve chord-segment-density multiplier.
    DetailLevel(crate::DetailLevel),
    /// `VSCURRENT`: the session 3D-body visual-style token (session-only).
    VisualStyle(String),
    /// `IBL`: session PBR image-based-lighting switch (`true` = IBL, `false` = LEGACY).
    Ibl(bool),
    /// `WIPEOUTFRAME <0|1|2>`: the session frame state for every wipeout. The bare selector carries [`CommandPayload::None`] and is the read-only report (the same value `SETVAR WIPEOUTFRAME` prints); a number outside `0..=2` is refused by the typed parser (`wipeoutframe.out_of_range`) before dispatch.
    WipeoutFrame(WipeoutFrames),
    /// `CVPORT <n>`: one-based current-viewport marker of the active paper layout. A bare `CVPORT` reports it; `n` is validated by the handler (`cvport.out_of_range`, never clamped) — session state only, no write.
    Cvport(u32),
    /// `VPSYNC [<master>]`: zero-based master viewport index (default `0`); the handler validates it (`vpsync.master_out_of_range`, no clamp).
    VpSyncMaster(u32),
    /// `UCS` typed options (world/origin/rotate/3point/save/restore/delete/list/previous).
    Ucs(UcsCommand),
    /// `PLAN` target: current UCS or world XY.
    Plan(PlanCommand),
    /// `UCSICON ON|OFF|TOGGLE`.
    UcsIcon(UcsIconCommand),
    /// `ELEV <height>`: the session elevation new objects are created at (bare form reports it; session state only, finite values only — refused with `elev.invalid_value`, never clamped).
    Elevation(f64),
    /// `FSMODE ON|OFF`: the session `FS` chain mode (bare form reports it; session state only).
    FsMode(bool),
    /// `COLOR <aci>`: the session current-colour ACI the create funnel stamps (`0` = ByBlock, `1..=255` = ACI, `256` = ByLayer); the bare selector keeps its report. Out of domain and Viewer are refused by the handler.
    CurrentColor(i16),
    /// `LINETYPE`: `LIST` or `SET <name>`.
    Linetype(crate::LinetypeCommand),
    /// `IMAGEATTACH <file> <x> <y> <w> <h> <scale>`: one real `Image` row (Work-only).
    ImageAttach(Box<ImageAttachCommand>),
    /// `IMAGECLIP <minx> <miny> <maxx> <maxy>` / `OFF`: the selected image's clip (Work-only).
    ImageClip(Box<ImageClipCommand>),
    /// `IMAGEADJUST <b> <c> <f> [MONO|COLOR]` / `RESET`: the display transfer of the one selected image (Work-only); see [`crate::app_drawing::image_edit`].
    ImageAdjust(Box<ImageAdjustCommand>),
    /// `POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`: one real `AcDbPointCloud` row + resource (Work-only).
    PointCloudAttach(Box<PointCloudAttachCommand>),
    /// `TABLE <rows> <cols> <col_width> <row_height> <x> <y>`: one real `SemanticGeometry::Table` grid (Work-only); contract in `app_drawing::table_edit`.
    TableCreate(Box<TableCreateCommand>),
    /// `TABLEDIT <row> <col> [text...]`: replace one 1-based cell's text on the single selected table (Work-only). Contract: [`crate::app_drawing::table_edit`].
    TableEdit(Box<TableEditCommand>),
    /// `TABLEDIT MERGE|UNMERGE`, `MATCHCELL` and `TABLESTYLE`: the post-creation table edits (Work-only). Contract: [`crate::app_drawing::table_ops`].
    Table(Box<crate::app_drawing::table_payload::TablePayload>),
    /// `SHAPE <name-or-code> <x> <y> [size] [rotation_deg]`: one real `SemanticGeometry::Shape` glyph (Work-only). Contract: [`crate::app_drawing::shape`].
    Shape(Box<ShapeCommand>),
    /// `MINSERT <block> <rows> <columns> <row_spacing> <column_spacing> <x> <y>`: a rectangular array of INSERT references in one transaction (Work-only).
    MInsert(Box<MInsertCommand>),
    /// `ADDSELECTED <x> <y>`: a new entity of the single selected entity's type and general properties at the typed point (Work-only).
    AddSelected(Box<AddSelectedCommand>),
    /// `CENTERMARK [ARM …]` / `CENTERLINE [EXTENSION …] [GAP …]`: the typed centre-mark arm / centreline extension+gap options. Contract: [`crate::app_extended_edit4`].
    Center(CenterEditPayload),
    /// `XCLIP RECT|POLY|ON|OFF|DELETE|INVERT|?`: the selected INSERT's display-only block clip boundary in block-local space (Work-only).
    XClip(Box<XClipCommand>),
    /// `CLIP RECT|POLY|ON|OFF|DELETE`: the same clip models `IMAGECLIP` and `XCLIP` write (Work-only). Contract: [`crate::app_drawing::clip_edit`].
    Clip(Box<ClipCommand>),
    /// `MLEDIT` / `-MLEDIT <option> …`: the two-LINE subset of multiline editing (Work-only; the selection is the input). Contract: [`crate::app_drawing::mledit`].
    MlEdit(Box<MlEditCommand>),
    /// `MLEADERALIGN <LEFT|RIGHT|CENTER> [spacing]` / `DISTRIBUTE [spacing]` / `COLUMN <count> <spacing>`: align, distribute or column-arrange the selected MULTILEADERs' annotation texts (Work-only). The current selection is the object input. Contract: [`crate::app_drawing::mleader_edit`].
    MLeaderAlign(Box<MLeaderAlignCommand>),
    /// `MLEADEREDIT ADD <x> <y>` / `MLEADEREDIT REMOVE <index>`: add or remove a leader line on every selected MULTILEADER (Work-only). Contract: [`crate::app_drawing::mleader_edit`].
    MLeaderEdit(Box<MLeaderEditCommand>),
    /// `TOLERANCE <x> <y> <text>`: one feature-control frame (Work-only); no `AcDbFcf`.
    Tolerance(Box<ToleranceCommand>),
    /// `REFSET ADD|REMOVE`: session-only working-set edit (`None` = bare `Add`).
    RefSet(RefSetOption),
    /// `SCALELISTEDIT` / `-SCALELISTEDIT ADD|RENAME|DELETE`: one annotation-scale table write (Work-only).
    ScaleList(crate::app_extended_scale_list::ScaleListCommand),
    /// `REFCLOSE SAVE|DISCARD` (Work-only; bare refused). See `app_refedit`.
    RefClose(RefCloseOption),
    /// `BEDIT <block-name>` / `-BEDIT <block-name>`: begin the bounded block-definition edit session (Work-only; bare refused by name). Contract: [`crate::app_block_edit`].
    BEdit(String),
    /// `BCLOSE SAVE|DISCARD` (Work-only; bare refused). See `app_block_edit`.
    BClose(BCloseOption),
    /// `BSAVEAS <new-name>`: save the current block-edit working set as a new named block definition and switch the session (Work-only; bare refused by name). Contract: [`crate::app_block_edit`].
    BSaveAs(String),
    XrefDetach(Vec<String>),
    XrefUnload(Vec<String>),
    XrefBind(Vec<String>),
    XrefInsert(Vec<String>),
    /// `-XREF RELOAD <name...>` / `-XREF PATH <name> <newpath>`: runtime re-read + re-splice (one transaction / undo).
    XrefRuntime(XrefRuntimeCommand),
    /// Solid-edit payloads (exact body + pick seed; edge for `CHAMFEREDGE`/`FILLETEDGE`, face for `PRESSPULL`).
    SolidEdgeSeed {
        body: SelectionRef,
        seed: Point3,
    },
    /// Multi-edge `CHAMFEREDGE`/`FILLETEDGE`: the selected exact body and **one
    /// or more** edge seeds in pick order. The command applies the seeds one at
    /// a time to the evolving body and commits the final body as one
    /// transaction; two or more seeds after the first use this shape, while a
    /// one-click capture keeps [`CommandPayload::SolidEdgeSeed`] verbatim.
    SolidEdgeSeeds {
        body: SelectionRef,
        seeds: Vec<Point3>,
    },
    /// `PRESSPULL`: selected exact body + the pixel pick's face hit point; press/pull one face (`copy` is Ctrl face-copy, exact planar faces only).
    PressPullFace { body: SelectionRef, seed: Point3, copy: bool },
    /// `EXTRUDE`: the selected closed profile rows (the distance is the channel).
    ProfileRefs(Vec<SelectionRef>),
    #[doc = "`EXTRUDECUT <depth>`: finite positive blind depth from the profile plane; bare `EXTRUDECUT` keeps `None` (through-all)."] ExtrudeCutDepth(f64),
    #[doc = "`EXTRUDECUT SYMMETRIC <total>`: finite positive total width of a blind cut centred about the profile plane."] ExtrudeCutSymmetric(f64),
    /// `LOFT CLOSED`: closed loft from the current selection (no end caps); bare LOFT keeps `ProfileRefs`.
    Loft(bool),
    /// `FOLLOWME`: profile and path rows.
    FollowMeProfile(Vec<SelectionRef>),
    SweepProfile(Vec<SelectionRef>),
    /// `PAINT`: the material name to apply to the current selection.
    PaintMaterial(String),
    /// `SLOT <x1> <y1> <x2> <y2> <width>`: one model-space obround (Work-only).
    Slot(SlotInput),
    /// `SKETCHFILLET <radius>`: round one corner of two connected model-space LINEs (Work-only).
    SketchFillet(f64),
    /// `SKETCHCHAMFER <distance> [<distance2>]`: cut one corner of two connected model-space LINEs (Work-only).
    SketchChamfer(SketchChamferInput),
    /// `MIRROR3D X|Y|Z` reflects across a world plane; `ROTATE3D X|Y|Z <deg>` rotates about a world axis (Work-only).
    Mirror3D(Mirror3DInput),
    Rotate3D(Rotate3DInput),
    /// One static paper table placement (`WELDCUTLIST`/`SHEETLIST`/`MATLIST`/`BIMTABLE`/`REVISIONTABLE`, Work-only).
    PaperTable(PaperTablePayload),
    /// `REVISION ADD|DELETE|CLEAR` edits one document-level revision row; `ADCINSERT <path> <kind> <name> [REDEFINE]` copies or redefines one source block and its dependencies (Work-only).
    Revision(RevisionInput),
    DesignCenterInsert(DesignCenterInsertCommand),
    /// 3D primitive construction; see [`SolidPrimitiveCommand`].
    Solid(SolidPrimitiveCommand),
    LayerSettings(LayerSettingsWrite), // one stored-only Layer Settings drawing value write
    /// `MAKEDRAWING`/`NEWSHEET` optional and `SHEETFORMAT` required paper format; `SHEETFORMAT <fmt> ALL` migrates every layout.
    SheetFormat(crate::SheetFormat), SheetFormatAll(crate::SheetFormat),
    /// `WBLOCK` / `-WBLOCK <block-name> <path.dxf|path.dwg>` (block
    /// definition), `WBLOCK * <path>` (whole drawing) or `WBLOCK SELECT
    /// <path>` (current selection): write a standalone file. Read-only on the
    /// drawing; the command computes the export bytes and the session writes
    /// them through the host named-file channel. The payload-free (bare) form
    /// keeps the stable `wblock.unsupported` refusal.
    WBlock(Box<WBlockCommand>),
    /// `SPLINEDIT <option>`: one typed NURBS edit of the single selected
    /// model-space SPLINE (Work-only). The bare selector keeps the
    /// `splinedit.argument` refusal; `ELEVATE [<new_degree>]` elevates the
    /// degree exactly and `FIT` keeps `splinedit.unsupported`.
    SplineEdit(SplineEditCommand),
    /// `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET <crs_name> ...]`: the stored
    /// document georeference (`tables/georeference.json`, minor 117). REPORT is
    /// read-only and Viewer-legal; SET/RESET replace/clear the whole slot as one
    /// revision and one undo step and are Work-only. The payload-free (bare)
    /// form arrives as `CommandPayload::None` and is the report.
    GeographicLocation(GeographicLocationCommand),
}
