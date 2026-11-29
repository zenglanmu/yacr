//! Platform-independent identities and semantic contracts.
use std::fmt;

pub mod appearance;
pub mod application;
pub mod assembly;
pub mod attribute;
mod block_clip;
pub mod body;
pub mod brep;
mod dimension;
mod dimension_synthesis;
pub mod display;
pub mod hatch;
pub mod hatch_entity;
pub mod material;
mod multileader;
// The MULTILEADER text angle type (`174`/`175`) and the creation override bits,
// split out for the code-size gate.
mod multileader_angle;
// The MULTILEADER creation path (ADR 0019 F.2), split out for the code-size gate.
mod multileader_create;
// The MULTILEADER annotation content kinds and their payloads (block / MText /
// tolerance), split out for the code-size gate; `multileader` re-exports them.
mod multileader_content;
pub mod param;
mod pbr;
pub mod relation;
pub mod resource;
pub mod scene;
pub mod section;
pub mod table_entity;
mod texture;
pub mod view;
pub use appearance::{
    sanitize_linetype_scale, EntityColor, EntityLineType, EntityLineWeight, EntityTransparency,
    LinetypePattern,
};
pub use application::ApplicationDomain;
pub use assembly::{MateKind, MateRow, MateTable, MATE_CAP};
pub use attribute::{
    AttributeAppearance, AttributeDefinition, AttributeFlags, AttributeText, AttributeValue,
};
pub use block_clip::{validate_clip_depth, BlockClip, ClipDepthError};
pub use body::{Body3d, BodyDisplay, BodyExact, BodyKind};
pub use brep::{BrepCurve, BrepData, BrepFace, BrepLoop, BrepPlacement, BrepShell, BrepSurface};
pub use hatch_entity::*;
pub use multileader::*;
pub use multileader_angle::*;
pub use pbr::MeshPbr;
pub use resource::{
    bundled_kind_of_extension, is_valid_bundled_key, BundledKind, UnknownBundledKind,
    RESOURCE_KEY_HEX_LEN, RESOURCE_KEY_MAX_LEN,
};
pub use table_entity::*;
pub use texture::{is_valid_texture_key, TEXTURE_KEY_HEX_LEN, TEXTURE_KEY_MAX_LEN};
pub use view::{
    NamedView, NamedViewError, NamedViewTable, ViewCamera, ViewProjection,
    MAX_NAMED_VIEW_NAME_CHARS, NAMED_VIEW_CAP,
};

#[cfg(test)]
mod dimension_tests;
pub use dimension::{
    DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints, DimensionStyleValues,
};
pub use dimension_synthesis::{
    angular_lines_synthesis, angular_synthesis, arrowhead, format_measurement, line_between,
    linear_synthesis, ordinate_synthesis, perpendicular, project_onto_line, radial_synthesis,
    readable_angle, resolve_measurement_text, SynthesizedDimension,
};
/// The ADR's `BoundaryEdge`, re-exported under a qualifying name so the
/// importer's acadrust `BoundaryEdge` stays unambiguous; the unaliased type is
/// [`hatch_entity::BoundaryEdge`].
pub use hatch_entity::BoundaryEdge as HatchBoundaryEdge;
pub use hatch_entity::{
    HatchFill, HatchGeometry, HatchGradient, HatchLoop, HatchLoopFlags, HatchPattern,
    HatchPatternLine, HatchPatternType, HatchPlane, HatchStyle,
};
macro_rules! ids {
    ($($name:ident),*) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u128);
    )*};
}
ids!(
    DocumentId,
    DatabaseId,
    ObjectId,
    EntityId,
    LayerId,
    BlockId,
    LayoutId,
    StyleId,
    LinetypeId,
    ScaleId,
    DimStyleId,
    MLeaderStyleId,
    ViewportId,
    TransactionId,
    RequestId,
    ResourceId
);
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

mod semantic;
pub use semantic::*;
pub mod constraint;
pub mod guide;
pub mod ymodel;
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Point3>,
    pub triangles: Vec<[u32; 3]>,
    pub normals: Vec<Point3>,
    pub face_sources: Vec<Option<SubElementId>>,
    /// Optional per-vertex sRGB colours, one byte per channel.
    ///
    /// Empty (the default) means "no vertex colour": the renderer falls back to
    /// the batch's uniform colour. When non-empty it must be exactly
    /// `vertices.len()` long; this is the channel a gradient HATCH uses to bake
    /// its per-stop colours into geometry so no texture path is needed. Bytes
    /// are used rather than floats so the domain stays independent of the
    /// renderer's colour conventions.
    pub colors: Vec<[u8; 3]>,
    /// Per-vertex UV0, one pair per entry of [`Self::vertices`]; empty = no UV.
    ///
    /// The uniform invariant is `uvs.is_empty() || uvs.len() == vertices.len()`
    /// (enforced by `cad-db`'s geometry validation). `f64` only to match
    /// [`Point3`] and the ymodel `VecF64x2` field kind; the GPU side converts to
    /// `f32`. Only UV0 exists: no per-corner UV, no second set, no UV transform
    /// (ADR-0038 D1).
    pub uvs: Vec<[f64; 2]>,
    /// The document-owned base-colour texture key, or `None` for an untextured
    /// mesh (ADR-0038 D2).
    ///
    /// The string is a **logical key**, never a platform path: the bytes live in
    /// `cad-db` and in a `.ymodel` `textures/<key>` entry, so saving/reopening
    /// or switching carriers does not depend on the source file still existing.
    /// The only accepted form is `<32 lowercase hex>.png|.jpg`, see
    /// [`is_valid_texture_key`]. A texture is meaningless without UVs, so
    /// `texture.is_some()` requires a non-empty [`Self::uvs`]; validation refuses
    /// the combination instead of ignoring the texture.
    pub texture: Option<String>,
    /// The PBR channels the source declared, or `None` for "the source declared
    /// no PBR" (ADR-0039 D1).
    ///
    /// `None` is **not** "the default material": a glTF material that only has a
    /// base colour stays `None` and keeps the existing shading path, because
    /// applying glTF's spec defaults would fabricate a look the source never
    /// asked for. All PBR texture slots are document texture keys sampled through
    /// UV0, so `pbr` with any texture requires a non-empty [`Self::uvs`].
    pub pbr: Option<MeshPbr>,
}

/// A stable, geometry-derived identity for one mesh edge (P-MESH-2).
///
/// The key is the two endpoint positions, canonicalised (`-0.0` == `0.0`) and
/// sorted, written as exact IEEE-754 bits. It is persistent for as long as the
/// edge's endpoints do not move: a picked edge can be stored in a
/// `SelectionRef.sub_element` and resolved again by recomputing the keys of the
/// mesh's welded edges. It is deliberately derivable without a schema field, so
/// `.ymodel` does not change; a moved endpoint produces a new key.
pub fn mesh_edge_key(a: Point3, b: Point3) -> String {
    let key = |point: Point3| {
        (
            canonical_edge_bits(point.x),
            canonical_edge_bits(point.y),
            canonical_edge_bits(point.z),
        )
    };
    let (ka, kb) = (key(a), key(b));
    let (lo, hi) = if ka <= kb { (ka, kb) } else { (kb, ka) };
    format!(
        "mesh:edge:{:016x}{:016x}{:016x}:{:016x}{:016x}{:016x}",
        lo.0, lo.1, lo.2, hi.0, hi.1, hi.2
    )
}

fn canonical_edge_bits(value: f64) -> u64 {
    if value == 0.0 {
        0.0f64.to_bits()
    } else {
        value.to_bits()
    }
}

// ---------------------------------------------------------------------------
// Defaults and helpers.
//
// The contract types above are intentionally plain data; these impls provide
// the neutral defaults the rest of the system builds on. They deliberately do
// not encode policy (e.g. no unit is assumed to be millimetres).
// ---------------------------------------------------------------------------

impl Default for TolerancePolicy {
    fn default() -> Self {
        TolerancePolicy {
            // world-space predicate tolerance; scales with coordinate magnitude
            computation_world: 1e-9,
            // topology join tolerance (larger than the predicate tolerance)
            topology_world: 1e-6,
            // display discretisation budget in logical pixels
            display_pixels: 0.6,
            // object-snap/candidate radius in logical pixels (APERTURE analogue;
            // AutoCAD's initial APERTURE is 10, ours is 12)
            interaction_logical_pixels: 12.0,
            // pick + selection-preview (hover) radius in logical pixels (the
            // AutoCAD PICKBOX default of 3)
            pickbox_logical_pixels: 3.0,
            // decimal places for user-facing numbers
            formatting_decimals: 3,
        }
    }
}

impl Default for UnitContext {
    fn default() -> Self {
        UnitContext {
            source: Unit::DrawingUnits,
            display: Unit::DrawingUnits,
            display_per_source: None,
            decimal_places: 3,
        }
    }
}

impl UnitContext {
    /// Unknown units: values are drawing units, never assumed millimetres.
    pub fn drawing_units() -> Self {
        Self::default()
    }

    /// A known unit context where one source unit equals one metre.
    pub fn from_meter() -> Self {
        UnitContext {
            source: Unit::Meter,
            display: Unit::Meter,
            display_per_source: Some(1.0),
            decimal_places: 3,
        }
    }

    /// Human-facing unit label.
    pub fn label(&self) -> &'static str {
        match self.display {
            Unit::DrawingUnits => "drawing units",
            Unit::Millimeter => "mm",
            Unit::Centimeter => "cm",
            Unit::Meter => "m",
            Unit::Inch => "in",
            Unit::Foot => "ft",
        }
    }

    /// Convert a finite source length using a known, finite, positive ratio.
    /// Unknown or invalid ratios and non-finite results return `None`.
    pub fn to_display(&self, source_value: f64) -> Option<f64> {
        let ratio = self.display_per_source?;
        if !source_value.is_finite() || !ratio.is_finite() || ratio <= 0.0 {
            return None;
        }
        let value = source_value * ratio;
        value.is_finite().then_some(value)
    }
}

impl Transform3 {
    pub fn identity() -> Self {
        let mut m = [[0.0f64; 4]; 4];
        m[0][0] = 1.0;
        m[1][1] = 1.0;
        m[2][2] = 1.0;
        m[3][3] = 1.0;
        Transform3 { matrix: m }
    }

    pub fn translation(t: Point3) -> Self {
        let mut m = Self::identity().matrix;
        m[0][3] = t.x;
        m[1][3] = t.y;
        m[2][3] = t.z;
        Transform3 { matrix: m }
    }

    /// Uniform scale about the origin.
    pub fn scale(s: f64) -> Self {
        let mut m = Self::identity().matrix;
        m[0][0] = s;
        m[1][1] = s;
        m[2][2] = s;
        Transform3 { matrix: m }
    }

    /// Build a transform from two linear basis vectors and an origin.
    ///
    /// Column 0 is `x`, column 1 is `y`, the translation is `origin`, and column
    /// 2 is `normalize(cross(x, y))` so the frame is right-handed with a unit
    /// plane normal. The unit square `(s, t)` with `s, t` in `[0, 1]` therefore
    /// maps to `origin + x*s + y*t`.
    ///
    /// A degenerate pair (zero-length or non-finite cross product) leaves the Z
    /// column at zero rather than inventing an axis; callers that need a defined
    /// plane normal must reject that case before using the result.
    pub fn from_basis(x: Point3, y: Point3, origin: Point3) -> Self {
        let normal = {
            let c = Point3 {
                x: x.y * y.z - x.z * y.y,
                y: x.z * y.x - x.x * y.z,
                z: x.x * y.y - x.y * y.x,
            };
            let len = c.x.hypot(c.y).hypot(c.z);
            if len.is_finite() && len > 1e-24 {
                Point3 {
                    x: c.x / len,
                    y: c.y / len,
                    z: c.z / len,
                }
            } else {
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                }
            }
        };
        let mut m = [[0.0f64; 4]; 4];
        m[0][0] = x.x;
        m[1][0] = x.y;
        m[2][0] = x.z;
        m[0][1] = y.x;
        m[1][1] = y.y;
        m[2][1] = y.z;
        m[0][2] = normal.x;
        m[1][2] = normal.y;
        m[2][2] = normal.z;
        m[0][3] = origin.x;
        m[1][3] = origin.y;
        m[2][3] = origin.z;
        m[3][3] = 1.0;
        Transform3 { matrix: m }
    }

    /// Compose: apply `rhs` first, then `self`.
    pub fn matrix_mul(&self, rhs: &Transform3) -> Transform3 {
        let mut out = [[0.0f64; 4]; 4];
        for (r, row) in out.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                let mut acc = 0.0;
                for k in 0..4 {
                    acc += self.matrix[r][k] * rhs.matrix[k][c];
                }
                *cell = acc;
            }
        }
        Transform3 { matrix: out }
    }

    pub fn apply_point(&self, p: Point3) -> Point3 {
        let m = &self.matrix;
        Point3 {
            x: m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + m[0][3],
            y: m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + m[1][3],
            z: m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + m[2][3],
        }
    }

    /// Apply only the 3x3 linear part of the transform to a direction/vector:
    /// no translation is added.
    ///
    /// For a point `p`, `apply_point(p) == apply_vector(p) + translation`, and a
    /// vector is invariant under the translation column. This is what an affine
    /// map does to a direction (for example a conic's semi-diameter axes): `M·v`.
    pub fn apply_vector(&self, v: Point3) -> Point3 {
        let m = &self.matrix;
        Point3 {
            x: m[0][0] * v.x + m[0][1] * v.y + m[0][2] * v.z,
            y: m[1][0] * v.x + m[1][1] * v.y + m[1][2] * v.z,
            z: m[2][0] * v.x + m[2][1] * v.y + m[2][2] * v.z,
        }
    }

    /// Determinant of the 3x3 linear part (translation excluded).
    ///
    /// Used to reject singular mappings that cannot be inverted (audit B10).
    pub fn determinant(&self) -> f64 {
        let m = &self.matrix;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }

    /// The affine inverse, or `None` when it does not exist.
    ///
    /// Only affine transforms are invertible here: the last matrix row must be
    /// exactly `[0, 0, 0, 1]`, the 3x3 linear part must be non-singular, and
    /// every result entry must be finite. A singular, non-affine or non-finite
    /// transform returns `None` instead of an invented matrix, so callers that
    /// need a defined inverse (mapping a world point back into a block's own
    /// space, for example) must handle the refusal explicitly.
    pub fn inverse(&self) -> Option<Transform3> {
        let m = &self.matrix;
        if m[3] != [0.0, 0.0, 0.0, 1.0] {
            return None;
        }
        let (a, b, c) = (m[0][0], m[0][1], m[0][2]);
        let (d, e, f) = (m[1][0], m[1][1], m[1][2]);
        let (g, h, i) = (m[2][0], m[2][1], m[2][2]);
        let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
        if !det.is_finite() || det.abs() <= 1e-300 {
            return None;
        }
        let inv_det = 1.0 / det;
        let linear = [
            [
                (e * i - f * h) * inv_det,
                (c * h - b * i) * inv_det,
                (b * f - c * e) * inv_det,
            ],
            [
                (f * g - d * i) * inv_det,
                (a * i - c * g) * inv_det,
                (c * d - a * f) * inv_det,
            ],
            [
                (d * h - e * g) * inv_det,
                (b * g - a * h) * inv_det,
                (a * e - b * d) * inv_det,
            ],
        ];
        let translation = [m[0][3], m[1][3], m[2][3]];
        let mut out = [[0.0f64; 4]; 4];
        for (row, values) in linear.iter().enumerate() {
            out[row][..3].copy_from_slice(values);
            out[row][3] = -(values[0] * translation[0]
                + values[1] * translation[1]
                + values[2] * translation[2]);
        }
        out[3][3] = 1.0;
        let inverse = Transform3 { matrix: out };
        inverse
            .matrix
            .iter()
            .flatten()
            .all(|value| value.is_finite())
            .then_some(inverse)
    }

    /// Whether the 3x3 linear part is a similarity (uniform scale + rotation +
    /// optional mirror), i.e. it maps every circle to a circle.
    ///
    /// Judgment is ratio-based so it is independent of the transform's scale:
    /// the three column lengths must agree with each other and the columns must
    /// be mutually orthogonal. A non-uniform scale, shear or singular matrix is
    /// not uniform. This is the predicate a caller must use before assuming a
    /// `Circle`/`Arc` stays a circle (audit B23).
    /// Invalid (negative or non-finite) relative tolerances are rejected.
    pub fn is_uniform_scale(&self, tolerance: f64) -> bool {
        let scale = self.max_scale();
        if !scale.is_finite() || scale <= 0.0 || !tolerance.is_finite() || tolerance < 0.0 {
            return false;
        }
        let m = &self.matrix;
        // Normalise before squaring to avoid overflow and underflow at extreme
        // finite scales. Every normalised component has magnitude at most one.
        let col = |i: usize| Point3 {
            x: m[0][i] / scale,
            y: m[1][i] / scale,
            z: m[2][i] / scale,
        };
        let c0 = col(0);
        let c1 = col(1);
        let c2 = col(2);
        let dot3 = |a: Point3, b: Point3| a.x * b.x + a.y * b.y + a.z * b.z;
        let l0 = dot3(c0, c0).sqrt();
        let l1 = dot3(c1, c1).sqrt();
        let l2 = dot3(c2, c2).sqrt();
        if l0 == 0.0 || l1 == 0.0 || l2 == 0.0 {
            return false;
        }
        let det = c0.x * (c1.y * c2.z - c1.z * c2.y) - c1.x * (c0.y * c2.z - c0.z * c2.y)
            + c2.x * (c0.y * c1.z - c0.z * c1.y);
        if det == 0.0 {
            return false;
        }
        let rel = |a: f64, b: f64| (a - b).abs();
        if rel(l0, l1) > tolerance || rel(l1, l2) > tolerance {
            return false;
        }
        // The columns are already relative to the overall scale.
        let ortho = |a: Point3, b: Point3| dot3(a, b).abs() <= tolerance;
        ortho(c0, c1) && ortho(c1, c2) && ortho(c0, c2)
    }

    /// Largest absolute coefficient of the 3x3 linear part.
    /// This normalises scale comparisons; it is not an operator-norm bound for
    /// arbitrary rotations or shears. Non-finite coefficients are propagated.
    pub fn max_scale(&self) -> f64 {
        let m = &self.matrix;
        let mut max = 0.0f64;
        for (i, j) in [
            (0, 0),
            (0, 1),
            (0, 2),
            (1, 0),
            (1, 1),
            (1, 2),
            (2, 0),
            (2, 1),
            (2, 2),
        ] {
            if m[i][j].is_nan() {
                return f64::NAN;
            }
            max = max.max(m[i][j].abs());
        }
        max
    }
}

impl Default for Transform3 {
    fn default() -> Self {
        Self::identity()
    }
}

impl Default for Registration {
    fn default() -> Self {
        Registration {
            type_key: String::new(),
            version: 1,
            priority: 0,
            entity_types: Vec::new(),
            capabilities: Vec::new(),
        }
    }
}

impl TaskStamp {
    pub fn new(document: DocumentId, generation: u64) -> Self {
        TaskStamp {
            document,
            generation,
            object_revision: Revision(0),
            dependency_version: 0,
            configuration_version: 0,
        }
    }
}

impl SpaceId {
    pub fn is_model(&self) -> bool {
        matches!(self, SpaceId::Model)
    }
}

impl DocumentIdentity {
    /// Short human-facing identity for diagnostics.
    pub fn short(&self) -> String {
        match self {
            DocumentIdentity::Temporary(id) => format!("tmp-{id:032x}"),
            DocumentIdentity::Sha256(bytes) => {
                let mut s = String::with_capacity(16);
                for b in bytes.iter().take(8) {
                    s.push_str(&format!("{b:02x}"));
                }
                s
            }
        }
    }
}

impl Mesh {
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }
}

#[cfg(test)]
mod lib_tests;
