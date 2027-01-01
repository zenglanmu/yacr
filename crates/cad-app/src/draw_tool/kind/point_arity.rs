#![allow(unused_imports, unused_macros)]
use super::*;

/// How many points a capture needs: a fixed complement, or an open-ended
/// minimum.
///
/// The interactive tools were historically fixed-arity (`required_points`),
/// which cannot express a polyline: PLINE accepts as many vertices as the user
/// clicks and is finished with Enter. Making the arity explicit lets the state
/// machine keep the two models apart instead of pretending an open-ended tool
/// has a fixed "0 remaining".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointArity {
    /// Exactly this many points; the `(n + 1)`-th is refused.
    Exact(usize),
    /// At least this many points; further points are accepted (up to the hard
    /// cap [`MAX_OPEN_CAPTURE_POINTS`]) and the capture is confirmed with Enter.
    AtLeast(usize),
}
impl PointArity {
    /// The minimum number of points required to define the operation.
    pub fn minimum(self) -> usize {
        match self {
            Self::Exact(n) | Self::AtLeast(n) => n,
        }
    }

    /// Whether the capture accepts points beyond the minimum (open-ended).
    pub fn is_open_ended(self) -> bool {
        matches!(self, Self::AtLeast(_))
    }
}
/// The accepted input of **one** capture step.
///
/// [`PointArity`] plus [`DrawToolKind::picked_step_count`] can only say "the first
/// `n` steps are entity picks, every later step is a free point". AutoCAD's
/// DIMANGULAR first prompt is a genuine mix — "select a line **or** specify a
/// vertex" — so a per-step grammar needs a third state. The transition rules that
/// read it live on [`crate::draw_tool::DrawTool`] (one form is chosen by the first
/// capture, and a capture of the other kind is refused by name rather than
/// silently reinterpreted).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureStep {
    /// A free world point only.
    Point,
    /// An existing-entity pick only: a click that resolves no entity is refused
    /// by name, never reinterpreted as a point.
    Pick,
    /// A line pick **or** a free point (the mixed step). Which one the click was
    /// fixes the rest of that capture's grammar.
    PickOrPoint,
}
impl CaptureStep {
    /// Whether the step accepts a free point.
    pub fn accepts_point(self) -> bool {
        matches!(self, Self::Point | Self::PickOrPoint)
    }

    /// Whether the step accepts an existing-entity pick.
    pub fn accepts_pick(self) -> bool {
        matches!(self, Self::Pick | Self::PickOrPoint)
    }

    /// Whether the step accepts **only** one of the two inputs (`false` for the
    /// mixed step, which accepts both).
    pub fn is_only_pick(self) -> bool {
        self == Self::Pick
    }
}
impl DrawToolKind {
    /// Every kind, in the order the UI selector presents them. This is the one
    /// authoritative ordering; the UI shell mirrors it instead of keeping a
    /// second hand-written list that can drift.
    pub const ALL: [DrawToolKind; 82] = [
        DrawToolKind::Line,
        DrawToolKind::Circle,
        DrawToolKind::Arc,
        DrawToolKind::Polyline,
        DrawToolKind::Rectang,
        DrawToolKind::Ellipse,
        DrawToolKind::Polygon,
        DrawToolKind::Point,
        DrawToolKind::Spline,
        DrawToolKind::Move,
        DrawToolKind::Trim,
        DrawToolKind::Copy,
        DrawToolKind::Extend,
        DrawToolKind::Rotate,
        DrawToolKind::Scale,
        DrawToolKind::Mirror,
        DrawToolKind::Offset,
        DrawToolKind::Chamfer,
        DrawToolKind::Fillet,
        DrawToolKind::ArrayRect,
        DrawToolKind::ArrayPolar,
        DrawToolKind::Align,
        DrawToolKind::Stretch,
        DrawToolKind::DimLinear,
        DrawToolKind::DimAligned,
        DrawToolKind::DimRadius,
        DrawToolKind::DimDiameter,
        DrawToolKind::DimCenter,
        DrawToolKind::DimAngular,
        DrawToolKind::DimOrdinate,
        DrawToolKind::Hatch,
        // Appended last so every pre-existing index stays stable (the UI mirrors
        // this order rather than keeping a second list).
        DrawToolKind::Text,
        DrawToolKind::TextEdit,
        DrawToolKind::MLeader,
        // P5f's pair is appended too, for the same index-stability reason.
        DrawToolKind::DimBaseline,
        DrawToolKind::DimContinue,
        // MTEXT closes the list for the same reason: every pre-existing index
        // (which the UI mirrors) stays stable.
        DrawToolKind::MText,
        // The clipboard tool cluster is appended for the same index-stability
        // reason: COPYBASE/CUTBASE (one base point over the selection) and
        // PASTECLIP (one insertion point over the clipboard). They are started by
        // their command selectors, not from the draw-tool selector list, but they
        // are real kinds (the `index`/`from_index` contract covers every kind).
        DrawToolKind::CopyBase,
        DrawToolKind::CutBase,
        DrawToolKind::PasteClip,
        // HATCHPOINT is appended for the same index-stability reason: it is a
        // real kind started by its command selector (one internal point, no
        // selection), not from the draw-tool selector list.
        DrawToolKind::HatchPoint,
        // BREAK is appended for the same index-stability reason: it is a real
        // kind started by its command selector (one entity pick that is also the
        // first break point, then a second free point).
        DrawToolKind::Break,
        // The zero-point single-curve edit pair is appended for the same
        // index-stability reason: DIVIDE/LENGTHEN are real kinds started by their
        // command selectors and defined entirely by the selection plus the typed
        // parameter channel (no captured point, no entity-pick step).
        DrawToolKind::Divide,
        DrawToolKind::Lengthen,
        // INSERT is appended for the same index-stability reason: one insertion
        // point then the block name through the terminal text channel.
        DrawToolKind::InsertBlock,
        // SCALETEXT is appended for the same index-stability reason: it is the
        // zero-point pre-selection edit that scales the selected text glyphs.
        DrawToolKind::ScaleText,
        // BLOCK is appended for the same index-stability reason: the selection
        // snapshot at start, one base point, then the block name through the
        // terminal text channel.
        DrawToolKind::BlockDefine,
        // PASTEBLOCK is appended for the same index-stability reason: it is a
        // real kind started by its command selector (one insertion point over the
        // clipboard, no selection).
        DrawToolKind::PasteBlock,
        // XLINE/RAY are appended last for the same index-stability reason: two
        // free points (base, through), stored as one finite clipped segment.
        DrawToolKind::XLine,
        DrawToolKind::Ray,
        // The three CIRCLE construction options are appended for the same
        // index-stability reason: two diameter endpoints (2P), three points on the
        // circle (3P), and a centre plus a diameter point (D).
        DrawToolKind::Circle2P,
        DrawToolKind::Circle3P,
        DrawToolKind::CircleDiameter,
        // BREAKATPOINT, WIPEOUT and POLYGON CIRCUMSCRIBED are appended for the
        // same index-stability reason: real captures started by their command
        // selectors, not from the draw-tool selector list.
        DrawToolKind::BreakAtPoint,
        DrawToolKind::Wipeout,
        DrawToolKind::PolygonCircumscribed,
        // DIMROTATED: three free points, angle from the session parameter channel.
        DrawToolKind::DimRotated,
        // BOUNDARY is appended for the same index-stability reason: it is a real
        // one-internal-point capture started by its command selector.
        DrawToolKind::Boundary,
        // CHAMFEREDGE is appended for the same index-stability reason: a real
        // one-pick capture (the pixel pick hit point) over the selected exact
        // solid, started by its command selector.
        DrawToolKind::ChamferEdge,
        // FILLETEDGE is the same one-pick shape over a selected exact solid.
        DrawToolKind::FilletEdge,
        // PRESSPULL is the same one-pick shape over a selected exact solid.
        DrawToolKind::PressPull,
        // EXTRUDE is the zero-point pre-selection shape over a closed profile.
        DrawToolKind::Extrude,
        DrawToolKind::Revolve,
        // FOLLOWME is the same zero-point pre-selection shape over a closed
        // profile **and** an open path; no parameter, no captured point.
        DrawToolKind::FollowMe,
        // RECTANGROTATED and PIE are three-point construction shapes appended for
        // index stability.
        DrawToolKind::RectangRotated,
        DrawToolKind::Pie,
        // FREEHAND is appended for index stability (the shell mirrors `ALL` by
        // index); its capture is the drag stroke committed through `SKETCH`.
        DrawToolKind::Freehand,
        // POSITION CAMERA / WALK / LOOK AROUND are appended for index stability.
        DrawToolKind::PositionCamera,
        DrawToolKind::Walk,
        DrawToolKind::LookAround,
        // WELDSYMBOL and DATUMPLANE are appended for index stability; the shell
        // mirrors `ALL`.
        DrawToolKind::WeldSymbol,
        DrawToolKind::DatumPlane,
        DrawToolKind::DatumAxis,
        DrawToolKind::DraftCheck,
        DrawToolKind::Thicken,
        DrawToolKind::Sweep,
        DrawToolKind::Loft,
        // CIRCLE TTR is appended for index stability.
        DrawToolKind::CircleTtr,
        // ARC2POINT is appended for index stability (the shell mirrors `ALL` by
        // index); it is a real three-point capture started by its selector.
        DrawToolKind::Arc2Point,
        // HATCHPICK is the HATCH command's pick-points capture (at least one
        // internal point, more accepted); appended last so every pre-existing
        // index stays stable.
        DrawToolKind::HatchPick,
        // SLICE's three-point cutting-plane capture is appended last so every
        // pre-existing index stays stable (the shell mirrors `ALL` by index).
        DrawToolKind::Slice,
        // 3DALIGN's six-point (three source/destination pair) 3D alignment
        // capture is appended last for the same index-stability reason.
        DrawToolKind::Align3D,
    ];

    /// Stable, locale-independent machine key (never translated).
    pub fn key(self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Circle => "circle",
            Self::Arc => "arc",
            Self::Arc2Point => "arc2point",
            Self::Polyline => "polyline",
            Self::Freehand => "freehand",
            Self::PositionCamera => "positioncamera",
            Self::Walk => "walk",
            Self::LookAround => "lookaround",
            Self::Rectang => "rectang",
            Self::Ellipse => "ellipse",
            Self::Polygon => "polygon",
            Self::Point => "point",
            Self::Spline => "spline",
            Self::Move => "move",
            Self::Trim => "trim",
            Self::Copy => "copy",
            Self::Extend => "extend",
            Self::Rotate => "rotate",
            Self::Scale => "scale",
            Self::Mirror => "mirror",
            Self::Offset => "offset",
            Self::Chamfer => "chamfer",
            Self::Fillet => "fillet",
            Self::ArrayRect => "arrayrect",
            Self::ArrayPolar => "arraypolar",
            Self::Align => "align",
            Self::Stretch => "stretch",
            Self::DimLinear => "dimlinear",
            Self::DimAligned => "dimaligned",
            Self::DimRotated => "dimrotated",
            Self::DimRadius => "dimradius",
            Self::DimDiameter => "dimdiameter",
            Self::DimCenter => "dimcenter",
            Self::DimAngular => "dimangular",
            Self::DimOrdinate => "dimordinate",
            Self::DimBaseline => "dimbaseline",
            Self::DimContinue => "dimcontinue",
            Self::Hatch => "hatch",
            Self::Text => "text",
            Self::TextEdit => "textedit",
            Self::MLeader => "mleader",
            Self::MText => "mtext",
            Self::CopyBase => "copybase",
            Self::CutBase => "cutbase",
            Self::PasteClip => "pasteclip",
            Self::HatchPoint => "hatchpoint",
            Self::HatchPick => "hatchpick",
            Self::Break => "break",
            Self::BreakAtPoint => "breakatpoint",
            Self::Divide => "divide",
            Self::Lengthen => "lengthen",
            Self::InsertBlock => "insertblock",
            Self::ScaleText => "scaletext",
            Self::BlockDefine => "blockdefine",
            Self::PasteBlock => "pasteblock",
            Self::XLine => "xline",
            Self::Ray => "ray",
            Self::Circle2P => "circle2p",
            Self::Circle3P => "circle3p",
            Self::CircleDiameter => "circlediameter",
            Self::CircleTtr => "circlettr",
            Self::Wipeout => "wipeout",
            Self::PolygonCircumscribed => "polygoncircumscribed",
            Self::Boundary => "boundary",
            Self::ChamferEdge => "chamferedge",
            Self::FilletEdge => "filletedge",
            Self::PressPull => "presspull",
            Self::Extrude => "extrude",
            Self::Revolve => "revolve",
            Self::WeldSymbol => "weldsymbol",
            Self::DatumPlane => "datumplane",
            Self::DatumAxis => "datumaxis",
            Self::DraftCheck => "draftcheck",
            Self::Thicken => "thicken",
            Self::Sweep => "sweep",
            Self::Loft => "loft",
            Self::FollowMe => "followme",
            Self::RectangRotated => "rectangrotated",
            Self::Pie => "pie",
            Self::Slice => "slice",
            Self::Align3D => "align3d",
        }
    }

    /// Parse a machine key back to a kind; unknown keys are rejected instead of
    /// silently falling back to a default operation.
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "line" => Some(Self::Line),
            "circle" => Some(Self::Circle),
            "arc" => Some(Self::Arc),
            "arc2point" => Some(Self::Arc2Point),
            "polyline" => Some(Self::Polyline),
            "freehand" => Some(Self::Freehand),
            "positioncamera" => Some(Self::PositionCamera),
            "walk" => Some(Self::Walk),
            "lookaround" => Some(Self::LookAround),
            "rectang" => Some(Self::Rectang),
            "ellipse" => Some(Self::Ellipse),
            "polygon" => Some(Self::Polygon),
            "point" => Some(Self::Point),
            "spline" => Some(Self::Spline),
            "move" => Some(Self::Move),
            "trim" => Some(Self::Trim),
            "copy" => Some(Self::Copy),
            "extend" => Some(Self::Extend),
            "rotate" => Some(Self::Rotate),
            "scale" => Some(Self::Scale),
            "mirror" => Some(Self::Mirror),
            "offset" => Some(Self::Offset),
            "chamfer" => Some(Self::Chamfer),
            "fillet" => Some(Self::Fillet),
            "arrayrect" => Some(Self::ArrayRect),
            "arraypolar" => Some(Self::ArrayPolar),
            "align" => Some(Self::Align),
            "stretch" => Some(Self::Stretch),
            "dimlinear" => Some(Self::DimLinear),
            "dimaligned" => Some(Self::DimAligned),
            "dimrotated" => Some(Self::DimRotated),
            "dimradius" => Some(Self::DimRadius),
            "dimdiameter" => Some(Self::DimDiameter),
            "dimcenter" => Some(Self::DimCenter),
            "dimangular" => Some(Self::DimAngular),
            "dimordinate" => Some(Self::DimOrdinate),
            "dimbaseline" => Some(Self::DimBaseline),
            "dimcontinue" => Some(Self::DimContinue),
            "hatch" => Some(Self::Hatch),
            "text" => Some(Self::Text),
            "textedit" => Some(Self::TextEdit),
            "mleader" => Some(Self::MLeader),
            "mtext" => Some(Self::MText),
            "copybase" => Some(Self::CopyBase),
            "cutbase" => Some(Self::CutBase),
            "pasteclip" => Some(Self::PasteClip),
            "hatchpoint" => Some(Self::HatchPoint),
            "hatchpick" => Some(Self::HatchPick),
            "break" => Some(Self::Break),
            "breakatpoint" => Some(Self::BreakAtPoint),
            "divide" => Some(Self::Divide),
            "lengthen" => Some(Self::Lengthen),
            "insertblock" => Some(Self::InsertBlock),
            "scaletext" => Some(Self::ScaleText),
            "blockdefine" => Some(Self::BlockDefine),
            "pasteblock" => Some(Self::PasteBlock),
            "xline" => Some(Self::XLine),
            "ray" => Some(Self::Ray),
            "circle2p" => Some(Self::Circle2P),
            "circle3p" => Some(Self::Circle3P),
            "circlediameter" => Some(Self::CircleDiameter),
            "circlettr" => Some(Self::CircleTtr),
            "wipeout" => Some(Self::Wipeout),
            "polygoncircumscribed" => Some(Self::PolygonCircumscribed),
            "boundary" => Some(Self::Boundary),
            "chamferedge" => Some(Self::ChamferEdge),
            "filletedge" => Some(Self::FilletEdge),
            "presspull" => Some(Self::PressPull),
            "extrude" => Some(Self::Extrude),
            "revolve" => Some(Self::Revolve),
            "weldsymbol" => Some(Self::WeldSymbol),
            "datumplane" => Some(Self::DatumPlane),
            "datumaxis" => Some(Self::DatumAxis),
            "draftcheck" => Some(Self::DraftCheck),
            "thicken" => Some(Self::Thicken),
            "sweep" => Some(Self::Sweep),
            "loft" => Some(Self::Loft),
            "followme" => Some(Self::FollowMe),
            "rectangrotated" => Some(Self::RectangRotated),
            "pie" => Some(Self::Pie),
            "slice" => Some(Self::Slice),
            "align3d" => Some(Self::Align3D),
            _ => None,
        }
    }

    /// Resolve a kind from its user-facing label (as displayed by the shell).
    pub fn from_label(label: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.label() == label)
    }

    /// Position in [`Self::ALL`].
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|kind| *kind == self)
            .expect("every kind is listed in ALL")
    }

    /// Kind at a UI index, or `None` for an out-of-range index.
    pub fn from_index(index: i32) -> Option<Self> {
        usize::try_from(index)
            .ok()
            .and_then(|i| Self::ALL.get(i).copied())
    }
}
