#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision(pub u64);
/// Content identity of a drawing database for cache/scene staleness checks.
///
/// Two opens with the same `DatabaseId` but different content produce different
/// identities, so derived render state is rebuilt instead of showing stale
/// geometry (audit B04).
///
/// The "different drawing" signal is [`Self::construction_nonce`], assigned once
/// when the database is constructed and preserved by `Clone`. It is deliberately
/// **not** model-space bounds: bounds change on every geometry edit, so using
/// them here turned every edit into an O(scene) bounds recompute (measured at
/// 143.6 ms on a 725k-entity drawing) just to compare identities. A nonce only
/// has to distinguish drawings — callers that need the extent still get it,
/// exactly and lazily, from `DrawingDatabase::bounds()`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneIdentity {
    pub database: DatabaseId,
    pub revision: Revision,
    pub entities: u64,
    pub layers: u64,
    /// Process-unique construction identity of the database instance. A clone
    /// keeps it (a clone is the same drawing); a fresh build of the same content
    /// gets a new one.
    pub construction_nonce: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CadError {
    NotImplemented(&'static str),
    InvalidInput(String),
    Unsupported(String),
    ResourceMissing(String),
    CorruptData(String),
    GpuFailure(String),
    Invariant(String),
    PermissionDenied,
    Cancelled,
    StaleResult,
}
impl fmt::Display for CadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for CadError {}
pub type CadResult<T> = Result<T, CadError>;
pub fn pending<T>(feature: &'static str) -> CadResult<T> {
    Err(CadError::NotImplemented(feature))
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform3 {
    pub matrix: [[f64; 4]; 4],
}
/// One of the three world coordinate axes.
///
/// Used by the world-plane reflection and world-axis rotation constructors
/// ([`Transform3::reflection_axis`], [`Transform3::rotation_axis`]) and by the
/// typed `MIRROR3D`/`ROTATE3D` payloads that select one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldAxis {
    X,
    Y,
    Z,
}
impl WorldAxis {
    /// The matrix row/column component this axis selects (`0` = X, `1` = Y,
    /// `2` = Z).
    pub fn component(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }
    /// The stable upper-case token (`X`/`Y`/`Z`).
    pub fn token(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds3 {
    pub min: Point3,
    pub max: Point3,
}
/// Clip boundary of a raster `IMAGE`, in the image's own pixel coordinate space.
///
/// `vertices` is a polygon and may be open or closed (a repeated final vertex is
/// dropped). **Exactly two vertices** are read as opposite corners of a
/// rectangle; `inside` defaults to `true` for that form. Three or more vertices
/// are taken as the polygon directly. `inside` mirrors DXF clip_mode: `true`
/// keeps the region inside the boundary, `false` keeps the region outside it
/// (which is what a WIPEOUT-style inverted mask expresses).
///
/// Coordinates are pixel-space: X runs along the image's `u` edge and Y along
/// `v`, with `y = 0` at the **bottom** image edge (bottom-up, matching the
/// texture's `v = 0`).
#[derive(Debug, Clone, PartialEq)]
pub struct ImageClip {
    pub vertices: Vec<[f64; 2]>,
    pub inside: bool,
}
/// Per-image display adjustment: DXF `IMAGE` brightness, contrast and fade plus
/// the separate MONOCHROME display flag.
///
/// All three percentages use AutoCAD's 0..=100 integer scale and the
/// **neutral** value is `brightness = 50`, `contrast = 50`, `fade = 0`,
/// `monochrome = false`. That is what an imported `RasterImage` with default
/// fields carries and what `IMAGEADJUST RESET` restores, so an untouched image
/// renders exactly like a plain sample of its texture.
///
/// These are *display* parameters, not geometry: they change how the sampled
/// texel is transferred to the fragment colour, never the placement. The
/// renderer applies a **declared approximation** of AutoCAD's transfer curve
/// (monochrome luma → contrast → brightness → fade toward the background); it
/// is not claimed to be pixel-identical to AutoCAD.
///
/// `fade` blends toward the viewport background, so `fade = 100` makes the
/// image visually disappear into the background while keeping the entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageAdjust {
    /// `0..=100`; `50` is neutral.
    pub brightness: u8,
    /// `0..=100`; `50` is neutral.
    pub contrast: u8,
    /// `0..=100`; `0` is opaque (neutral), `100` fully fades into the background.
    pub fade: u8,
    /// MONOCHROME display: convert the sampled colour to luma first.
    pub monochrome: bool,
}
impl Default for ImageAdjust {
    fn default() -> Self {
        ImageAdjust {
            brightness: 50,
            contrast: 50,
            fade: 0,
            monochrome: false,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkPlane {
    pub origin: Point3,
    pub u: Point3,
    pub v: Point3,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray3 {
    pub origin: Point3,
    pub direction: Point3,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpaceId {
    Model,
    Paper(LayoutId),
    /// Geometry owned by a block definition. Not drawn directly; it is only
    /// reached through an `INSERT` (see audit B15).
    Block(BlockId),
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstancePath(pub Vec<EntityId>);
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubElementId {
    pub source_key: String,
    pub topology_revision: Revision,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionRef {
    pub document: DocumentId,
    pub entity: EntityId,
    pub instance: InstancePath,
    pub sub_element: Option<SubElementId>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeometrySource {
    Analytic,
    DirectMesh,
    ProxyCache,
    KernelMesh,
    UserPoints,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Precision {
    Analytic,
    Approximate { error_bound: Option<f64> },
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportStatus {
    NotImplemented,
    Unsupported,
    Unverified,
    Partial,
    Verified,
}
#[derive(Debug, Clone)]
pub struct EntityCapability {
    pub type_key: String,
    pub read: SupportStatus,
    pub semantic: SupportStatus,
    pub render: SupportStatus,
    pub pick: SupportStatus,
    pub measure: SupportStatus,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Completeness {
    Complete,
    Partial(Vec<String>),
    Missing(Vec<String>),
    Unverified,
}
impl Completeness {
    fn severity(&self) -> u8 {
        match self {
            Completeness::Complete => 0,
            Completeness::Partial(_) => 1,
            Completeness::Unverified => 2,
            Completeness::Missing(_) => 3,
        }
    }

    fn reasons(&self) -> &[String] {
        match self {
            Completeness::Partial(v) | Completeness::Missing(v) => v,
            _ => &[],
        }
    }

    /// Combine two completeness verdicts, keeping the more severe and merging
    /// any reasons. Used when one source entity yields several primitives.
    pub fn combine(self, other: Completeness) -> Completeness {
        if self.severity() < other.severity() {
            return other.combine(self);
        }
        match self {
            Completeness::Partial(mut v) => {
                v.extend_from_slice(other.reasons());
                Completeness::Partial(v)
            }
            Completeness::Missing(mut v) => {
                v.extend_from_slice(other.reasons());
                Completeness::Missing(v)
            }
            keep => keep,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub object: Option<ObjectId>,
    pub code: String,
    pub message: String,
}
#[derive(Debug, Clone)]
pub struct Registration {
    pub type_key: String,
    pub version: u32,
    pub priority: i32,
    pub entity_types: Vec<String>,
    pub capabilities: Vec<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Unit {
    DrawingUnits,
    Millimeter,
    Centimeter,
    Meter,
    Inch,
    Foot,
}
#[derive(Debug, Clone, PartialEq)]
pub struct UnitContext {
    pub source: Unit,
    pub display: Unit,
    pub display_per_source: Option<f64>,
    pub decimal_places: u8,
}
#[derive(Debug, Clone, Copy)]
pub struct TolerancePolicy {
    pub computation_world: f64,
    pub topology_world: f64,
    pub display_pixels: f64,
    /// Snap/candidate aperture in logical pixels — the analogue of AutoCAD's
    /// `APERTURE` system variable, which governs object-snap detection only.
    /// AutoCAD's initial `APERTURE` is **10**; this project uses **12** (an
    /// existing, deliberate choice, not a claim of parity). Pick and hover
    /// preview must **not** read this field; they use
    /// [`TolerancePolicy::pickbox_logical_pixels`].
    pub interaction_logical_pixels: f64,
    /// Pick + selection-preview (hover) aperture in logical pixels — the
    /// **single** tunable for what a click or a hover highlight can hit. Models
    /// AutoCAD's `PICKBOX` system variable, whose initial value is **3**
    /// device-independent pixels and which governs both selection and selection
    /// preview (hover inherits the pickbox so "hover shows what a click would
    /// select"). `PICKBOX = 0` in AutoCAD disables preview; this project keeps
    /// the value positive.
    ///
    /// User-visible consequence: with the AutoCAD-faithful default of 3 the pick
    /// radius is tighter than the project's former 12, so clicking thin geometry
    /// is harder than before. That is intentional and is now one number to tune.
    pub pickbox_logical_pixels: f64,
    pub formatting_decimals: u8,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentIdentity {
    Temporary(u128),
    Sha256([u8; 32]),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskStamp {
    pub document: DocumentId,
    pub generation: u64,
    pub object_revision: Revision,
    pub dependency_version: u64,
    pub configuration_version: u64,
}
impl TaskStamp {
    pub fn validate(&self, current: &Self) -> CadResult<()> {
        if self == current {
            Ok(())
        } else {
            Err(CadError::StaleResult)
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TextAlignH {
    #[default]
    Left,
    Center,
    Right,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TextAlignV {
    #[default]
    Baseline,
    Bottom,
    Middle,
    Top,
}
/// Sanitize a DXF width boundary (MLEADER group 43 equivalent) into the
/// [`SemanticGeometry::Text::wrap_width`] representation.
///
/// Zero, negative and non-finite values carry no usable boundary and become
/// `None` ("no wrap"); a positive finite value is kept as the boundary in world
/// units. AutoCAD treats `0` as "no width boundary"; the exact behaviour of
/// other values (and of negative or non-finite input) is unverified here, so
/// this rule is a declared approximation. It lives in one place so import and
/// layout cannot disagree.
pub fn wrap_width_from_dxf(width: f64) -> Option<f64> {
    if width.is_finite() && width > 0.0 {
        Some(width)
    } else {
        None
    }
}
/// The neutral horizontal width factor: glyph advances are not stretched.
pub const DEFAULT_TEXT_WIDTH_FACTOR: f64 = 1.0;
/// Sanitize a DXF TEXT width scale (group 41) into the
/// [`SemanticGeometry::Text::width_factor`] representation.
///
/// A usable factor is finite and strictly positive; every other value carries
/// no stretch and yields `None` so the caller can report the degenerate input
/// instead of silently storing it (the storage invariant is enforced by
/// `cad-db`'s geometry validation). The CAD-neutral default is
/// [`DEFAULT_TEXT_WIDTH_FACTOR`].
pub fn text_width_factor_from_dxf(factor: f64) -> Option<f64> {
    if factor.is_finite() && factor > 0.0 {
        Some(factor)
    } else {
        None
    }
}
/// The neutral MTEXT line-spacing factor (DXF group 44): baselines advance by
/// one single-line height, i.e. exactly the layout that existed before line
/// spacing was modelled.
pub const DEFAULT_TEXT_LINE_SPACING_FACTOR: f64 = 1.0;
/// The lowest MTEXT line-spacing factor AutoCAD's edit box accepts.
pub const MIN_TEXT_LINE_SPACING_FACTOR: f64 = 0.25;
/// The highest MTEXT line-spacing factor AutoCAD's edit box accepts.
pub const MAX_TEXT_LINE_SPACING_FACTOR: f64 = 4.0;
/// Sanitize a DXF MTEXT line-spacing factor (group 44) into
/// [`TextLineSpacing::factor`].
///
/// A usable factor is finite and strictly positive; every other value cannot be
/// rendered (a zero or negative advance would overlap or invert the lines) and
/// yields `None`, so the caller reports the degenerate input instead of silently
/// storing it. The storage invariant is enforced by `cad-db`'s geometry
/// validation. The CAD-neutral default is [`DEFAULT_TEXT_LINE_SPACING_FACTOR`].
pub fn text_line_spacing_factor_from_dxf(factor: f64) -> Option<f64> {
    if factor.is_finite() && factor > 0.0 {
        Some(factor)
    } else {
        None
    }
}
