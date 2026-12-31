#![allow(unused_imports, unused_macros)]
use super::*;

/// DXF group `170`/line `170`: the leader path style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MLeaderPathType {
    /// `0`: no leader line is drawn.
    Invisible,
    /// `1`: straight line segments (a polyline through the vertices).
    #[default]
    StraightLineSegments,
    /// `2`: a smooth spline through the vertices.
    Spline,
}
impl MLeaderPathType {
    /// The DXF group `170`/line `170` code (`0` invisible, `1` straight
    /// segments, `2` spline).
    pub fn dxf(self) -> i16 {
        match self {
            Self::Invisible => 0,
            Self::StraightLineSegments => 1,
            Self::Spline => 2,
        }
    }

    /// The canonical typed token (`INVISIBLE`, `LINE`, `SPLINE`).
    pub fn token(self) -> &'static str {
        match self {
            Self::Invisible => "INVISIBLE",
            Self::StraightLineSegments => "LINE",
            Self::Spline => "SPLINE",
        }
    }

    /// The path type a typed token names, case-insensitively.
    pub fn from_token(token: &str) -> Option<Self> {
        if token.eq_ignore_ascii_case("INVISIBLE") {
            Some(Self::Invisible)
        } else if token.eq_ignore_ascii_case("LINE") {
            Some(Self::StraightLineSegments)
        } else if token.eq_ignore_ascii_case("SPLINE") {
            Some(Self::Spline)
        } else {
            None
        }
    }
}
/// The largest vertex count a leader line may carry when it is switched to a
/// spline path by the command layer.
///
/// Spline paths are stored as a NURBS whose control points are the leader
/// vertices (clamped-uniform knots, degree `min(3, n - 1)`); a very long vertex
/// list would make the display extraction unbounded, so `MLEADEREDIT PATHTYPE
/// SPLINE` refuses by name beyond this bound instead of truncating or
/// silently sampling. Imported leaders are still displayed: the bound is a
/// command-input limit, not a model limit.
pub const MAX_SPLINE_LEADER_POINTS: usize = 1024;
/// A plane frame: the DXF `110`/`111`/`112` base point, direction and vertical,
/// plus group `297` (normal reversed).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneFrame {
    pub origin: Point3,
    pub u: Point3,
    pub v: Point3,
    pub normal_reversed: bool,
}
impl Default for PlaneFrame {
    fn default() -> Self {
        PlaneFrame {
            origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            u: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            v: Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            normal_reversed: false,
        }
    }
}
/// The resolved MLEADERSTYLE/entity values the display consumes (ADR 0019 C/D).
///
/// This is a snapshot: editing the style object later does not retroactively
/// change an existing multileader. Every field drives the display or the text
/// style, so storing one without honouring it is not possible by construction.
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderStyleValues {
    /// Effective path type (`170`/style `173`, override mask applied).
    pub path_type: MLeaderPathType,
    /// Effective "enable landing" (kept for round-trip; the display has no
    /// separate landing primitive).
    pub enable_landing: bool,
    /// Effective "enable dogleg" (the dogleg is the landing/dogleg segment).
    pub enable_dogleg: bool,
    /// Effective default dogleg length when a root carries no usable landing
    /// distance (style `43` / entity `41`).
    pub landing_distance: f64,
    /// Effective landing gap (style `42` / context `145`).
    pub landing_gap: f64,
    /// Effective arrowhead size (style `44` / entity `42`).
    pub arrowhead_size: f64,
    /// Effective text height (context `41` / entity `45`, scaled).
    pub text_height: f64,
    /// The text style identity the content `Text` carries.
    pub text_style: StyleId,
    /// Resolved text style name (DXF group `343` reference target).
    pub text_style_name: String,
    /// Font resource key of the text style, when known.
    pub text_font: Option<String>,
    /// Entity scale factor (DXF tail `45`).
    pub scale_factor: f64,
    /// Effective annotation text angle type (entity `174`, style `175`; the
    /// `0x2000` override bit decides which one applied).
    ///
    /// The default is [`MLeaderTextAngle::Horizontal`] — the value every leader
    /// this build wrote before the field existed carries, i.e. the one the
    /// created leader's own geometry (text rotation `0`) already produced, so
    /// existing files stay byte-identical.
    pub text_angle_type: MLeaderTextAngle,
}
/// The annotation text of a migrated multileader.
///
/// The raw attachment codes are preserved verbatim; [`Self::h_align`] and
/// [`Self::v_align`] are the 3x3 alignment mapping the display uses (ADR 0019
/// U-3: the mapping is unverified against AutoCAD).
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderText {
    pub string: String,
    pub location: Point3,
    pub rotation: f64,
    pub height: f64,
    /// DXF text width boundary (`43`).
    pub width: f64,
    /// DXF attachment point (`1` left, `2` center, `3` right).
    pub attachment_point: i16,
    /// DXF left attachment (`0`..`10`; the top/bottom position of the text).
    pub left_attachment: i16,
}
impl MLeaderText {
    /// The horizontal text alignment (1/2/3 -> left/center/right).
    pub fn h_align(&self) -> TextAlignH {
        match self.attachment_point {
            1 => TextAlignH::Left,
            3 => TextAlignH::Right,
            _ => TextAlignH::Center,
        }
    }

    /// The vertical text alignment (top/middle/bottom line positions).
    pub fn v_align(&self) -> TextAlignV {
        match self.left_attachment {
            0 | 1 => TextAlignV::Top,
            4..=8 => TextAlignV::Bottom,
            _ => TextAlignV::Middle,
        }
    }
}
/// One leader root (DXF `LEADER{}`).
///
/// `dogleg_vector` is the source direction from the connection point; it is the
/// fallback direction of the dogleg when the last vertex coincides with the
/// landing point. `dogleg_length` is the root's own landing distance.
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderRoot {
    /// DXF group `90` inside `LEADER{}`.
    pub leader_index: i32,
    /// The content connection point (landing point), DXF group `10`.
    pub landing_point: Point3,
    /// The direction from the connection point, DXF group `11`.
    pub dogleg_vector: Point3,
    /// The root's landing/dogleg distance, DXF group `40`.
    pub dogleg_length: f64,
}
/// One leader line (DXF `LEADER_LINE{}`).
///
/// `root_index` is structural (the source nests lines inside a root); it is not
/// a DXF group. The per-line override flags and arrowhead fields are preserved
/// verbatim.
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderLine {
    /// Index into [`MultiLeaderGeometry::roots`].
    pub root_index: usize,
    /// DXF group `91`: the line index inside its root.
    pub index: i32,
    /// Leader vertices, in source order (arrowhead end first).
    pub points: Vec<Point3>,
    /// DXF line `170`: the line's own path type (effective only when
    /// [`Self::PATH_TYPE`] is set in `override_flags`).
    pub path_type: MLeaderPathType,
    /// DXF group `93`: the per-line override bit word, verbatim.
    pub override_flags: u32,
    /// DXF line `40`: the line's arrowhead size.
    pub arrowhead_size: f64,
    /// DXF line `341`: a custom arrowhead block handle, when non-null.
    pub arrowhead_handle: Option<u64>,
}
impl MLeaderLine {
    /// The per-line override bit for the path type.
    pub const PATH_TYPE: u32 = 1;
    /// The per-line override bit for the arrowhead size.
    pub const ARROWHEAD_SIZE: u32 = 16;
}
/// A start/end pair cut out of a leader segment (DXF `12`/`13`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MLeaderBreak {
    pub start: Point3,
    pub end: Point3,
}
/// One record of complete per-segment break data (DXF `LEADER_LINE` breaks).
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderLineBreak {
    pub segment_index: i32,
    pub points: Vec<MLeaderBreak>,
}
/// Source data of one root that this build does not model (`reserved`).
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderRootExtras {
    pub root_index: usize,
    /// DXF `290` inside `LEADER{}`.
    pub content_valid: bool,
    /// DXF `291` inside `LEADER{}`.
    pub unknown: bool,
    /// DXF `271` inside `LEADER{}`.
    pub text_attachment_direction: i16,
    /// Root break-point pairs (`12`/`13`).
    pub breaks: Vec<MLeaderBreak>,
}
/// Source data of one leader line that this build does not model (`reserved`).
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderLineExtras {
    pub root_index: usize,
    pub line_index: usize,
    /// DXF line `91`-adjacent segment index.
    pub segment_index: i32,
    /// Complete per-segment break data; the legacy mirrors are derived from it
    /// and are not stored twice.
    pub breaks: Vec<MLeaderLineBreak>,
    /// The legacy break count (DXF `break_info_count`).
    pub break_info_count: i32,
    /// The legacy first-segment break pairs, stored only when `breaks` is empty
    /// so the same source pair is never written twice.
    pub legacy_breaks: Vec<MLeaderBreak>,
    /// Line colour (DXF `92`), preserved as a raw CCR/CMC pair.
    pub line_color: MLeaderColor,
    /// Line type handle (DXF `340`), when non-null.
    pub line_type_handle: Option<u64>,
    /// Line weight (DXF `171`).
    pub line_weight: i16,
}
/// A raw DXF colour: an ACI/CCR index and/or a true-colour value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MLeaderColor {
    /// The ACI index (0 by block, 256 by layer, 257 none, 1..=255 index).
    pub index: Option<u16>,
    /// The packed 24-bit true colour (`(r << 16) | (g << 8) | b`).
    pub true_color: Option<i32>,
}
/// Background-fill parameters (context groups `90`/`91`/`141`/`92`/`291`/`292`).
///
/// Preserved but **not rendered**: the display uses one colour per entity and
/// this build does not draw a background mask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MLeaderBackground {
    pub fill_enabled: bool,
    pub mask_fill_on: bool,
    pub fill_color: MLeaderColor,
    pub scale_factor: f64,
    pub transparency: i32,
}
/// Text-column parameters (context groups `173`/`142`/`143`/`144`/`294`).
///
/// Preserved but **not rendered**: this build has no column layout.
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderColumns {
    pub column_type: i16,
    pub width: f64,
    pub gutter: f64,
    pub flow_reversed: bool,
    pub sizes: Vec<f64>,
}
/// The opaque verbatim source bag (ADR 0019 C.2).
///
/// Partition rule: only source data this build does not model is stored here,
/// always verbatim (never synthesised), never a field that already has a
/// modelled home, and each source group appears exactly once. The importer adds
/// an entry only when the source carried it, so an empty bag means "the file had
/// none of these".
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MLeaderReserved {
    /// Unmodelled root data, one entry per source root.
    pub roots: Vec<MLeaderRootExtras>,
    /// Unmodelled per-line data, one entry per source line.
    pub lines: Vec<MLeaderLineExtras>,
    /// Background fill, when the source enabled or set any of it.
    pub background: Option<MLeaderBackground>,
    /// Column layout, when the source set any of it.
    pub columns: Option<MLeaderColumns>,
}

// ---------------------------------------------------------------------------
// The entity.
// ---------------------------------------------------------------------------
/// A first-class MULTILEADER entity (ADR 0019 decision C).
///
/// All fields are private; the only writers are [`Self::new`],
/// [`Self::from_import`] and [`Self::transformed`]. `display` is derived from
/// the other fields, exactly like `HatchGeometry`'s invariant.
#[derive(Debug, Clone, PartialEq)]
pub struct MultiLeaderGeometry {
    pub(crate) style: MLeaderStyleValues,
    pub(crate) style_name: String,
    pub(crate) override_mask: u32,
    pub(crate) content: MLeaderContent,
    pub(crate) text: MLeaderText,
    pub(crate) roots: Vec<MLeaderRoot>,
    pub(crate) lines: Vec<MLeaderLine>,
    pub(crate) reserved: MLeaderReserved,
    pub(crate) plane: PlaneFrame,
    pub(crate) display: Vec<SemanticGeometry>,
}
/// The text attachment point a **created** multileader stores when the caller
/// gives no explicit one (DXF entity `179` / `CONTEXT_DATA 171`: centre).
///
/// A `MLEADERSTYLE` record has no horizontal attachment *side* — it carries the
/// left/right vertical attachments (`173`/`95`) only — so creation centres the
/// text on the landing point by default, which needs no side decision and
/// therefore no second, side-dependent style field. The crash bar is declared: a
/// created leader has **one** attachment pair (this horizontal side / the style's
/// left attachment), never a per-side pair, and this constant is the default for
/// the horizontal one. [`MLeaderCreateOptions::attachment_point`] is the one
/// explicit override; both are stored per entity (`179`/`173`) and written by the
/// exporter, so an override round-trips.
pub const CREATED_TEXT_ATTACHMENT_POINT: i16 = 2;
/// The creation options a caller may set **on top of** the resolved
/// `MLEADERSTYLE` snapshot (ADR 0019 decision F.2).
///
/// Every field is `None` by default, which means "use the resolved style value";
/// the seven fields are exactly the creation inputs that have a stored home and
/// a DXF group the existing exporter already writes verbatim, so setting one is
/// never silently dropped:
///
/// | option | stored field | DXF group |
/// |---|---|---|
/// | dogleg length | [`MLeaderRoot::dogleg_length`] | `LEADER 40` |
/// | dogleg direction | [`MLeaderRoot::dogleg_vector`] | `LEADER 11` |
/// | vertical attachment | [`MLeaderText::left_attachment`] | entity `173` / `CONTEXT_DATA 174` |
/// | horizontal attachment | [`MLeaderText::attachment_point`] | entity `179` / `CONTEXT_DATA 171` |
/// | text angle type | [`MLeaderStyleValues::text_angle_type`] | entity `174` (mask `0x2000`) |
/// | arrowhead on/off | [`MLeaderLine::arrowhead_size`] | `LEADER_LINE 40` (line override bit `16`) |
/// | leader path type | [`MLeaderLine::path_type`] | `LEADER_LINE 170` (line override bit `1`) |
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MLeaderCreateOptions {
    /// The root's own dogleg/landing length (`LEADER 40`); `None` uses the
    /// resolved style's `landing_distance` (style `43` / entity `41`).
    pub dogleg_length: Option<f64>,
    /// The dogleg direction in radians about `+Z`, measured as the direction the
    /// dogleg travels **toward the annotation** (root `LEADER 11`); `None`
    /// derives it from the arrow/text side (`0` when the text is to the right,
    /// `π` when it is to the left).
    pub dogleg_angle: Option<f64>,
    /// The horizontal text attachment (`1` left, `2` centre, `3` right; entity
    /// `179` / `CONTEXT_DATA 171`); `None` uses
    /// [`CREATED_TEXT_ATTACHMENT_POINT`].
    pub attachment_point: Option<i16>,
    /// The vertical text attachment (`0`..`10`; entity `173` /
    /// `CONTEXT_DATA 174`); `None` uses the style's resolved left attachment.
    pub left_attachment: Option<i16>,
    /// The annotation text angle type (entity `174`, style `175`); `None` uses
    /// the resolved style's value. A mode that differs from the style sets the
    /// `0x2000` override bit, so the entity value is the one a reload resolves.
    pub text_angle: Option<MLeaderTextAngle>,
    /// The created **leader line's** arrowhead (`LEADER_LINE 40` + override
    /// [`MLeaderLine::ARROWHEAD_SIZE`]); `None` inherits the style's size,
    /// `Some(false)` is `QLEADER`'s `ARROW OFF` (size `0` + the override bit).
    pub arrowhead: Option<bool>,
    /// The created **leader line's** path type (`LEADER_LINE 170` + override
    /// [`MLeaderLine::PATH_TYPE`]); `None` inherits the resolved style path
    /// (`StraightLineSegments` for the standard style), and `Some(Line|Spline)`
    /// stamps the per-line override with the requested path. `Some(Invisible)`
    /// is refused by name (`mleader.path_type`) because creation always derives
    /// a displayable leader path.
    pub path_type: Option<MLeaderPathType>,
}
/// The parts accepted by [`MultiLeaderGeometry::from_import`].
///
/// A named struct keeps the import call readable without a twelve-argument
/// constructor (the clippy `too_many_arguments` limit).
#[derive(Debug, Clone, PartialEq)]
pub struct MultiLeaderParts {
    pub style: MLeaderStyleValues,
    pub style_name: String,
    pub override_mask: u32,
    pub content: MLeaderContent,
    pub text: MLeaderText,
    pub roots: Vec<MLeaderRoot>,
    pub lines: Vec<MLeaderLine>,
    pub reserved: MLeaderReserved,
    pub plane: PlaneFrame,
}
