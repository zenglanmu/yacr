#![allow(unused_imports, unused_macros)]
use super::*;

/// The kind of [`ToolValue`] a [`ToolParameter`] accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolValueKind {
    Number,
    Flag,
}
impl ToolValueKind {
    /// Stable machine key (`"number"` / `"flag"`), used in refusal messages.
    pub fn key(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::Flag => "flag",
        }
    }
}
/// A typed value carried to a [`ToolParameter`] (ADR 0016 decision A).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ToolValue {
    Number(f64),
    Flag(bool),
}
impl ToolValue {
    /// The variant kind of this value.
    pub fn kind(self) -> ToolValueKind {
        match self {
            Self::Number(_) => ToolValueKind::Number,
            Self::Flag(_) => ToolValueKind::Flag,
        }
    }

    /// The number, or `None` for a flag (the caller has already checked the kind).
    pub fn number(self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(value),
            Self::Flag(_) => None,
        }
    }

    /// The flag, or `None` for a number.
    pub fn flag(self) -> Option<bool> {
        match self {
            Self::Flag(value) => Some(value),
            Self::Number(_) => None,
        }
    }
}
/// HATCH pattern-type closed set (ADR 0018 decision D, P6b): the fill kind the
/// command synthesizes. `0` is a solid fill; `1` is a user-defined pattern
/// (angle/spacing/double); `2` is a **predefined** pattern from the small
/// hand-transcribed table in `cad_domain::hatch::patterns` (`ANSI31`, `ANSI32`,
/// `ANSI37`), selected by [`ToolParameter::HatchPattern`]; `3` is a two-colour
/// **gradient** ([`ToolParameter::HatchGradientKind`] / `HatchGradientAngle` /
/// `HatchGradientColorA` / `HatchGradientColorB`). A custom (`76=2`) pattern
/// name / `.pat` file is NOT IMPLEMENTED.
pub const HATCH_PATTERN_TYPE_SOLID: f64 = 0.0;
/// The user-defined pattern type code (see [`HATCH_PATTERN_TYPE_SOLID`]).
pub const HATCH_PATTERN_TYPE_USER_DEFINED: f64 = 1.0;
/// The predefined pattern type code (see [`HATCH_PATTERN_TYPE_SOLID`]).
pub const HATCH_PATTERN_TYPE_PREDEFINED: f64 = 2.0;
/// The gradient fill type code (see [`HATCH_PATTERN_TYPE_SOLID`]).
///
/// The created entity still records `HatchPatternType::Predefined` (`76=1`):
/// a gradient HATCH is written as a solid fill plus the 450-470 gradient block,
/// so no definition rows exist. That mapping is an **unverified vendor
/// convention** (declared), not a round-tripped file claim.
pub const HATCH_PATTERN_TYPE_GRADIENT: f64 = 3.0;
/// HATCH gradient-kind closed set (`LINEAR`): a 1D ramp along the gradient
/// angle.
pub const HATCH_GRADIENT_LINEAR: f64 = 0.0;
/// The radial gradient kind code (`SPHERICAL`): the value is the normalised
/// distance from the centre of the boundary extent.
///
/// Never emit the DXF spelling `CYLINDER`: the domain silently bakes it as
/// spherical, so offering it would be a second name for one behaviour.
pub const HATCH_GRADIENT_SPHERICAL: f64 = 1.0;
/// The default ACI index of the gradient's start stop: **1 (red)**.
///
/// ACI `0` is the ByBlock placeholder (it has no sRGB triple, so it cannot be a
/// gradient stop) and ACI `7` is white, which merges with a light background;
/// `1..=9` are the standard saturated colours, so `1` (red) is a real colour and
/// the canonical first stop.
pub const HATCH_GRADIENT_DEFAULT_ACI_A: f64 = 1.0;
/// The default ACI index of the gradient's end stop: **5 (blue)**, the red/blue
/// pair being visually distinct on any background.
pub const HATCH_GRADIENT_DEFAULT_ACI_B: f64 = 5.0;
/// HATCH style closed set (DXF group 75, ADR 0018 A.3): `0` Normal (odd-parity
/// area), `1` Outer (outermost area only), `2` Ignore (through the entire area).
pub const HATCH_STYLE_NORMAL: f64 = 0.0;
/// The `Outer` style code (see [`HATCH_STYLE_NORMAL`]).
pub const HATCH_STYLE_OUTER: f64 = 1.0;
/// The `Ignore` style code (see [`HATCH_STYLE_NORMAL`]).
pub const HATCH_STYLE_IGNORE: f64 = 2.0;
/// The documented default TEXT height, in world units (ADR 0019 decision F.1).
///
/// The drawing's `Style` table carries no height, so there is no style value to
/// defer to; `2.5` is stated as our default (it also matches the DIMSTYLE text
/// height default) instead of inventing one per invocation. It is a **valid**
/// value for [`ToolParameter::TextHeight`], so the default can never limp into a
/// forced refusal at commit.
pub const TEXT_DEFAULT_HEIGHT: f64 = 2.5;
/// The documented default TEXT/MTEXT rotation, in **degrees**: `0` (unrotated).
///
/// The channel carries degrees — the unit AutoCAD prompts with, like
/// [`ToolParameter::HatchAngle`] and [`ToolParameter::HatchGradientAngle`] — and
/// the creation site converts exactly once with `.to_radians()`, because the
/// domain stores the rotation **in radians**. `0` is a valid value for
/// [`ToolParameter::TextRotation`], so the default can never limp into a forced
/// refusal at commit.
pub const TEXT_DEFAULT_ROTATION_DEGREES: f64 = 0.0;
/// The default MTEXT attachment code: **`1`, top-left**.
///
/// AutoCAD addresses an MTEXT's attachment with DXF group `71`, a 3×3 grid:
/// `1..=3` are the top row (Left/Center/Right), `4..=6` the middle row and
/// `7..=9` the bottom row. `1` is AutoCAD's `MTEXT` default and exactly what
/// MTEXT creation stored before the parameter existed, so the default keeps
/// today's output. It is a valid code, so the default can never limp into a
/// forced refusal at commit.
pub const MTEXT_ATTACHMENT_TOP_LEFT: f64 = 1.0;
/// The lowest MTEXT attachment code (see [`MTEXT_ATTACHMENT_TOP_LEFT`]).
pub const MTEXT_ATTACHMENT_MIN: f64 = 1.0;
/// The highest MTEXT attachment code: `9`, bottom-right.
pub const MTEXT_ATTACHMENT_MAX: f64 = 9.0;
/// LENGTHEN mode `Delta` (AutoCAD's `DE` option): the amount is a signed
/// length added to the current length (`new = old + value`); a negative amount
/// shortens.
pub const LENGTHEN_MODE_DELTA: f64 = 0.0;
/// LENGTHEN mode `Percent` (`P`): the amount is a percentage of the current
/// length (`new = old * value / 100`), so `150` means "one and a half times".
pub const LENGTHEN_MODE_PERCENT: f64 = 1.0;
/// LENGTHEN mode `Total` (`T`): the amount is the absolute new length
/// (`new = value`).
pub const LENGTHEN_MODE_TOTAL: f64 = 2.0;
/// LENGTHEN mode `Dynamic` (`DY`): the new end is the **second** captured point,
/// projected onto the curve. The end that moves is the one nearest that point.
///
/// The mode has no scalar amount, so [`ToolParameter::LengthenValue`] is not read
/// while it is selected. The interactive capture therefore changes shape from
/// the zero-point pre-selection form to two picks (the object pick and the new
/// end) when this mode is set at tool start.
pub const LENGTHEN_MODE_DYNAMIC: f64 = 3.0;
/// STRETCH crossing-window mode closed set (`stretchWindow`): the classic
/// two-corner rectangle (AutoCAD's default, and the shape this build had before
/// the polygon/lasso wiring).
pub const STRETCH_WINDOW_RECT: f64 = 0.0;
/// The **crossing polygon** mode: every click adds a boundary vertex, and the ring
/// closes on a click on its first vertex or with `CONFIRM`.
pub const STRETCH_WINDOW_POLYGON: f64 = 1.0;
/// The **freehand lasso** mode: one drag traces the boundary ring (the host
/// samples the pointer path) and its release closes it.
pub const STRETCH_WINDOW_LASSO: f64 = 2.0;
/// The largest total SWEEP twist the channel accepts, in **degrees** (ten full
/// turns). A twist distributed over enough path length is still refused later by
/// `sweep.twist_fold` when one segment would carry more than the band budget, so
/// this is only the channel's outer bound, never a silent clamp.
pub const SWEEP_TWIST_MAX_DEGREES: f64 = 3600.0;
/// SWEEP twist law `0`: the cumulative angle is proportional to arc length, i.e.
/// a constant twist per unit length (the historical default).
pub const SWEEP_TWIST_LAW_LINEAR: f64 = 0.0;
/// SWEEP twist law `1`: every path segment receives the same share of the total
/// twist, regardless of its length.
pub const SWEEP_TWIST_LAW_PER_SEGMENT: f64 = 1.0;
/// SWEEP twist law `2`: the cumulative angle follows a smoothstep of the arc
/// length, so the twist eases in and out and is fastest at mid-path.
pub const SWEEP_TWIST_LAW_EASED: f64 = 2.0;
/// A session-scoped tool parameter with a stable machine key (ADR 0016 decision A).
///
/// The member set and the machine keys are the frozen channel vocabulary: the
/// array parameters **must** land here (P4a) so P4c does not invent a second
/// channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolParameter {
    PolygonSides,
    FilletRadius,
    ChamferDistanceA,
    ChamferDistanceB,
    AlignScale,
    ArrayRows,
    ArrayColumns,
    ArrayRowSpacing,
    ArrayColumnSpacing,
    ArrayItems,
    ArrayFillAngle,
    ArrayRotateItems,
    /// HATCH pattern type: a **closed set** — `0` solid, `1` user-defined,
    /// `2` predefined (ADR 0018 decision D, P6b). A predefined pattern is
    /// chosen by [`Self::HatchPattern`]; a custom (`76=2`) pattern name or a
    /// `.pat` file is NOT IMPLEMENTED.
    HatchPatternType,
    /// HATCH predefined pattern index: a **closed set** of the **1-based**
    /// indices into `cad_domain::hatch::predefined_patterns()` (`1` ANSI31,
    /// `2` ANSI32, `3` ANSI37). The set is the table length, so a validated
    /// index can never name a pattern this build does not implement.
    HatchPattern,
    /// HATCH pattern spacing: for a user-defined pattern the perpendicular
    /// distance between the synthesized pattern lines, and for a predefined
    /// pattern the pattern scale (`HPSCALE`). Finite and **strictly positive** (a
    /// non-positive spacing has no line family; it is refused, not clamped).
    HatchSpacing,
    /// HATCH pattern angle in **degrees** (AutoCAD's prompt unit); the command
    /// converts it to the radians the domain stores. Any finite value is
    /// accepted — no implicit wrap (declared).
    HatchAngle,
    /// HATCH `HPDOUBLE` flag: draw the perpendicular second line family.
    HatchDouble,
    /// HATCH style: a **closed set** — `0` Normal, `1` Outer, `2` Ignore
    /// (ADR 0018 A.3).
    HatchStyle,
    /// TEXT glyph height in world units (ADR 0019 decision F.1): finite and
    /// **strictly positive**. There is no style-table height, so the session
    /// parameter is the single source and its default is the documented
    /// [`TEXT_DEFAULT_HEIGHT`] constant.
    TextHeight,
    /// HATCH gradient kind for a [`HATCH_PATTERN_TYPE_GRADIENT`] fill: a
    /// **closed set** — `0` Linear (`"LINEAR"`), `1` Spherical
    /// (`"SPHERICAL"`). The domain's `"CYLINDER"` spelling is deliberately not
    /// offered: it bakes as spherical.
    HatchGradientKind,
    /// HATCH gradient angle in **degrees** (the prompt unit, like
    /// [`Self::HatchAngle`]): any finite value, no implicit wrap. The command
    /// converts it exactly once with `.to_radians()` when it builds the entity,
    /// because the domain stores the gradient angle **in radians** verbatim (the
    /// import path never converts either — pinned by a round-trip test).
    HatchGradientAngle,
    /// HATCH gradient start-stop colour as an **integer ACI index** in
    /// `0..=255` (the `ToolValue` channel carries no colour type), resolved
    /// through the ACI palette into the stop's sRGB triple. ACI `0` is accepted
    /// by the channel but refused by the command: it is the ByBlock
    /// placeholder, not a colour.
    HatchGradientColorA,
    /// HATCH gradient end-stop colour (see [`Self::HatchGradientColorA`]).
    HatchGradientColorB,
    /// TEXT/MTEXT rotation in **degrees** (the unit AutoCAD prompts with, exactly
    /// like [`Self::HatchAngle`]): any **finite** value, with **no implicit
    /// wrap**, so `-30` stays `-30` and a full turn is not silently folded into
    /// `0`. The creation sites convert it exactly once with `.to_radians()`,
    /// because the domain stores the rotation in radians. TEXT and MTEXT are the
    /// only consumers — `TEXTEDIT` never re-rotates and MLEADER keeps its own
    /// orientation rule.
    TextRotation,
    /// MTEXT attachment: a **closed set** of AutoCAD's nine attachment codes
    /// (`1..=9`, DXF group `71`). `1..=3` are the top row (Left/Center/Right),
    /// `4..=6` the middle row (Left/Center/Right) and `7..=9` the bottom row
    /// (Left/Center/Right): the creation site maps `h = (code - 1) % 3` and
    /// `row = (code - 1) / 3` onto the domain's `TextAlignH`/`TextAlignV` pair,
    /// so `TextAlignV::Baseline` is never produced. MTEXT is the only consumer.
    MTextAttachment,
    /// DIVIDE segment count: an **integer in `2..=1024`** (the same bounded range
    /// POLYGON's side count uses). The curve is split into this many equal
    /// arc-length parts, so a count of `1` would place no mark and `1025` is a
    /// runaway count; both are refused by name, never clamped.
    DivideSegments,
    /// LENGTHEN mode: a **closed set** — `0` Delta, `1` Percent, `2` Total,
    /// `3` Dynamic (AutoCAD's four `LENGTHEN` modes). The amount's meaning
    /// depends on the mode, so the codes are read **by name** rather than as a
    /// raw number. `Dynamic` (`DY`) reads no amount: it captures the new end as
    /// a point instead.
    LengthenMode,
    /// LENGTHEN amount: **finite and non-zero** (a zero change is refused, never
    /// clamped to a no-op). Delta may be negative (shorten); Percent and Total
    /// additionally require a positive value, which the command refuses by name.
    LengthenValue,
    /// SCALETEXT factor: a **finite, strictly positive** multiplier (`> 0`) for
    /// the selected text glyph height (and an MTEXT wrap width, when set). `1.0`
    /// and every factor that would leave all targets unchanged are refused by the
    /// command as `scaletext.unchanged` (no transaction), never clamped.
    ScaleTextFactor,
    /// DIMROTATED dimension-line angle in **degrees** (AutoCAD's prompt unit):
    /// any **finite** value, with **no implicit wrap** and **no normalisation**,
    /// so `-30` stays `-30` and `390` is accepted as written. The host converts it
    /// exactly once with `.to_radians()` when it builds
    /// [`crate::CommandPayload::RotatedLinearDimension`], because the domain stores
    /// the rotation in radians. DIMROTATED is the only consumer.
    DimRotation,
    /// ALIGN pair count: a **closed set** of `1`, `2` (the default, AutoCAD's
    /// two-pair form) or `3` point pairs. The count fixes the interactive step
    /// sequence at tool start: `2 × count` picks, interleaved source then
    /// destination per pair. One pair is a pure move about the pair delta; two
    /// pairs are translate + rotate (+ the `AlignScale` flag); three pairs are
    /// the **rigid** planar transform (rotation + translation, no scaling and no
    /// reflection). Changing the value while a capture is active re-plans it only
    /// while the captured points still fit the new count.
    AlignPairs,
    /// BREAK `F` first-point override: when `true`, the first click is **only**
    /// the entity pick and two further picks supply the break span
    /// (`F` → first break point → second break point). When `false` (the
    /// default), the plain two-click form applies and the entity pick is also
    /// the first break point.
    BreakFirstPoint,
    /// DIVIDE block option: when `true`, the terminal text step supplies an
    /// **existing block name** and the division marks are independent INSERTs
    /// instead of POINTs. When `false` (the default), DIVIDE places POINTs and
    /// captures no text at all.
    DivideUseBlock,
    /// DIVIDE block align option (AutoCAD 2026's "Align block with object?
    /// [Yes/No]"): when `true`, each inserted block is rotated to the object's
    /// local tangent direction at its division point; when `false` (the default)
    /// every block keeps rotation 0. Uniform scale stays 1.
    DivideAlignBlock,
    /// PLINE uniform width in world units, centred on the vertices (AutoCAD's
    /// constant LWPOLYLINE width, DXF group 43). `0` (the default) is the
    /// hairline draw; a finite value `> 0` makes the created polyline a wide
    /// stroke. The value is read by `CreatePolyline`'s `Points` (capture) path;
    /// a programmatic `Geometry(Polyline)` payload carries its own `width`
    /// field instead. Per-vertex start/end taper is not modeled, so this one
    /// number always means a single uniform width.
    PolylineWidth,
    /// STRETCH crossing-window mode: a **closed set** — `0` rectangle (two
    /// opposite corners, AutoCAD's default), `1` polygon (successive boundary
    /// clicks, closed by a click on the first vertex or `CONFIRM`), `2` lasso (one
    /// freehand drag whose sampled path is the ring). The mode fixes the capture's
    /// first phase when the tool starts; all three hand the same crossing window to
    /// the same planner, so this never selects a second containment rule.
    StretchWindow,
    /// LINE's typed length in world units. `0` means "no typed length" (the
    /// capture keeps the cursor-defined endpoint); any positive finite value
    /// replaces the second point's distance from the start.
    LineLength,
    /// LINE's typed direction in **degrees**. Consulted only while
    /// [`Self::LineLength`] is positive; `0` means "keep the cursor direction"
    /// (so a 0° direction cannot be forced through this channel yet).
    LineAngle,
    /// RECTANG's typed width in world units. `0` keeps the cursor's x extent;
    /// a positive value fixes the width and keeps the cursor's sign.
    RectWidth,
    /// RECTANG's typed height in world units. `0` keeps the cursor's y extent;
    /// a positive value fixes the height and keeps the cursor's sign.
    RectHeight,
    /// CIRCLE's typed radius in world units. `0` keeps the cursor-defined
    /// radius; a positive value places the edge at that distance from the centre.
    CircleRadius,
    /// ROTATE's typed absolute angle in **degrees**. `0` keeps the angle the
    /// cursor defines (so a 0° rotation cannot be forced through this channel yet).
    RotateAngle,
    /// MOVE's typed distance in world units. `0` keeps the cursor-defined
    /// displacement; a positive value keeps the cursor direction and replaces the
    /// magnitude.
    MoveDistance,
    /// SCALE's typed factor. `0` keeps the cursor-defined factor; a positive
    /// value replaces it (the reference direction is the capture's second point).
    ScaleFactor,
    /// OFFSET's typed distance in world units. `0` keeps the session's stored
    /// `OFFSET <distance>`/`Through` mode; a positive value makes the side point
    /// a **side selector only** (the atomic `OffsetMode::Distance` payload).
    OffsetDistance,
    /// PRESSPULL's signed distance in world units: positive moves the picked face
    /// outward, negative inward. `0` is the unset sentinel; the command refuses it
    /// by name. Bounded by the seam's own face-move limit.
    PressPullDistance,
    /// EXTRUDE's signed distance in world units: positive extrudes along `+Z`,
    /// negative along `-Z`. `0` is the unset sentinel; the command refuses it by
    /// name. Bounded by the seam's own extrusion limit.
    ExtrudeDistance,
    /// REVOLVE angle in **degrees**: finite, `> 0` and at most `360`.
    RevolveAngle,
    /// REVOLVE axis: `0` X, `1` Y, `2` Z (world axes through the origin).
    RevolveAxis,
    /// EXPLODEASSEMBLY radial distance in world units; the command refuses `0`.
    ExplodeDistance,
    /// WELDSYMBOL kind: index into `WeldSymbol::KINDS`
    /// (`0` FILLET, `1` SQUARE, `2` V, `3` BEVEL, `4` U, `5` J).
    WeldSymbolKind,
    /// WELDSYMBOL length in world units: finite and in `(0, 1000]`.
    WeldSymbolLength,
    /// WELDSYMBOL angle in degrees: finite and in `[0, 90]`.
    WeldSymbolAngle,
    /// DATUMPLANE axis: `0` X, `1` Y, `2` Z (world planes).
    DatumPlaneAxis,
    /// DATUMPLANE offset along the axis normal, in world units.
    DatumPlaneOffset,
    /// DATUMAXIS direction: `0` X, `1` Y, `2` Z.
    DatumAxisAxis,
    /// DATUMAXIS offset along the next canonical axis, in world units.
    DatumAxisOffset,
    /// DRAFTCHECK pull direction: `0` X, `1` Y, `2` Z.
    DraftCheckAxis,
    /// DRAFTCHECK minimum draft angle in degrees: finite and in `[0, 90]`.
    DraftCheckMinAngle,
    /// THICKEN wall thickness in world units: finite and in `(0, 1e6]`.
    ThickenDistance,
    /// SWEEP total twist along the path in **degrees**: finite and at most 3600
    /// in magnitude. Positive rotates the section right-handed about the local
    /// path direction; `0` keeps the translated-section behaviour.
    SweepTwist,
    /// SWEEP twist distribution: a closed set — `0` linear (constant per unit
    /// length), `1` equal twist per path segment, `2` eased smoothstep.
    SweepTwistLaw,
    /// CIRCLE's side count. `0` keeps the analytic circle (the renderer's own
    /// tessellation); `3..=1024` stores a **segmented** closed polyline instead,
    /// matching SketchUp's segmented circle. `1`/`2` are refused (a side count
    /// below three is not a closed ring).
    CircleSides,
    /// MOVE array copy count (`3x`/`3*`/`3/`). `0` keeps the ordinary in-place
    /// move; `1..=1024` creates that many copies and leaves the original.
    MoveArrayCount,
    /// MOVE array spacing: `0` external (`x`/`*`, spacing = the move delta) or
    /// `1` internal (`/`, copies evenly between the original and the first copy).
    MoveArrayMode,
    /// Dynamic-input lock on the pointer X field. Transient: the session routes
    /// this key to the live step's [`crate::dyn_input::DynLock`] instead of the
    /// retained parameter store; never persisted and never shown in
    /// `CadToolParams`.
    DynLockX,
    /// Dynamic-input lock on the pointer Y field (see [`Self::DynLockX`]).
    DynLockY,
    /// Dynamic-input lock on the dimensional `distance` field (see
    /// [`Self::DynLockX`]).
    DynLockDistance,
    /// Dynamic-input lock on the dimensional `angle` field (see
    /// [`Self::DynLockX`]).
    DynLockAngle,
    /// Drop every dynamic-input lock (`flag: true`). See [`Self::DynLockX`].
    DynLockClear,
    /// EXTRUDE/EXTRUDECUT's mid-plane flag: `0` one side (default), `1` both
    /// sides about the profile plane. Symmetric ignores the distance sign: the
    /// total length is the distance magnitude and each side gets half.
    ExtrudeSymmetric,
    /// INTERFERE's "Create interference solids? [Yes/No]" answer: `false`
    /// (default) reports only; `true` creates one exact intersection solid per
    /// overlapping pair of the current selection. Appended last for index
    /// stability; it is the `interfereCreate` flag the `cad_set_tool_parameter`
    /// wire channel carries.
    InterfereCreate,
}
