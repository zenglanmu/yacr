#![allow(unused_imports, unused_macros)]
use super::*;

/// Raw boundary-path flag bits (DXF group 92).
///
/// The importer stores the source bits verbatim: five booleans would silently
/// normalise away the bits this build does not interpret (`TEXTBOX` and the
/// poorly defined `92=1/16/0` distinction; ADR N3/U-5). Only the load-bearing
/// bits get accessors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HatchLoopFlags(pub u32);
impl HatchLoopFlags {
    pub const EXTERNAL: u32 = 1;
    pub const POLYLINE: u32 = 2;
    /// A derived boundary (the file did not store its vertices).
    pub const DERIVED: u32 = 4;
    pub const TEXTBOX: u32 = 8;
    /// A text island: the fill hole a text-shaped island carves out.
    pub const TEXT_ISLAND: u32 = 128;

    /// The raw bits (DXF group 92).
    pub fn bits(self) -> u32 {
        self.0
    }

    /// Whether the loop is a derived boundary; only such a hatch writes group
    /// 47 (ADR B3).
    pub fn derived(self) -> bool {
        self.0 & Self::DERIVED != 0
    }

    /// Whether the loop is a text box (DXF group 92 bit 8).
    pub fn textbox(self) -> bool {
        self.0 & Self::TEXTBOX != 0
    }

    /// Whether the loop is a text island (DXF group 92 bit 128).
    pub fn text_island(self) -> bool {
        self.0 & Self::TEXT_ISLAND != 0
    }
}
/// One analytic boundary edge of the source path (ADR 0018 A.1/B4).
///
/// Mirrors acadrust's edge kinds; `Polyline` paths are not analytic and are
/// represented by the loop's points/bulges instead, so this enum has no
/// polyline variant. The spline variant keeps the source control points with
/// the weight in `[2]`, exactly as the DXF record stores them.
#[derive(Debug, Clone, PartialEq)]
pub enum BoundaryEdge {
    Line {
        start: [f64; 2],
        end: [f64; 2],
    },
    CircularArc {
        center: [f64; 2],
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        ccw: bool,
    },
    EllipticArc {
        center: [f64; 2],
        /// Endpoint of the major axis relative to the centre.
        major_axis: [f64; 2],
        ratio: f64,
        start_angle: f64,
        end_angle: f64,
        ccw: bool,
    },
    Spline {
        degree: u32,
        rational: bool,
        periodic: bool,
        knots: Vec<f64>,
        /// Control points; the weight of a rational spline rides in `[2]`.
        control_points: Vec<[f64; 3]>,
        fit_points: Vec<[f64; 2]>,
        start_tangent: [f64; 2],
        end_tangent: [f64; 2],
    },
}
/// One closed boundary loop in **hatch-plane 2D** coordinates (OCS).
///
/// `points` is implicitly closed (no repeated last point) and `bulges` follows
/// the DXF convention (`tan(included_angle / 4)`); an empty `bulges` means every
/// segment is straight. `source_edges` keeps the parsed analytic edges when the
/// source carried them, so an export can write them back; a `Polyline` path (or
/// a loop built from scratch) has none and degrades to the sampled points
/// (ADR B4, declared).
#[derive(Debug, Clone, PartialEq)]
pub struct HatchLoop {
    pub points: Vec<[f64; 2]>,
    pub bulges: Vec<f64>,
    pub flags: HatchLoopFlags,
    pub source_edges: Option<Vec<BoundaryEdge>>,
}
impl HatchLoop {
    /// A loop with an explicit flag word and no analytic source edges.
    pub fn new(points: Vec<[f64; 2]>, bulges: Vec<f64>, flags: HatchLoopFlags) -> Self {
        HatchLoop {
            points,
            bulges,
            flags,
            source_edges: None,
        }
    }

    /// Whether this loop is a **fill island the drawing does not show**.
    ///
    /// A text box (`92` bit 8) or a text island (`92` bit 128) is a hole the
    /// hatch engine carved around text, not boundary geometry the author drew:
    /// the vendor drawing shows no outline there. Drawing it adds visible
    /// rectangles inside filled areas, so the *display* skips it while the loop
    /// itself is kept — the fill parity, the snap vertices and the export all
    /// still see it (ADR 0018 §B.7).
    pub fn is_text_island(&self) -> bool {
        self.flags.textbox() || self.flags.text_island()
    }

    /// Sample this loop's bulges into a dense closed 2D ring.
    ///
    /// The returned ring has no repeated last point and may contain more
    /// vertices than [`Self::points`] when the loop carries bulges. It delegates
    /// to the same sampler the fill/display derivation uses
    /// (`hatch_entity::geometry::sample_loop`), so a caller never has to
    /// re-implement the DXF bulge convention (circle bulge tests in `cad-app`
    /// rely on this staying a single implementation).
    pub fn sampled_ring(&self) -> Vec<[f64; 2]> {
        sample_loop(self)
    }
}
/// The hatch plane: the OCS normal (DXF group 210) and its elevation along that
/// normal (groups 10/20 are always 0, group 30 is the elevation).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HatchPlane {
    pub normal: Point3,
    pub elevation: f64,
}
impl Default for HatchPlane {
    fn default() -> Self {
        HatchPlane {
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            elevation: 0.0,
        }
    }
}
impl HatchPlane {
    pub fn new(normal: Point3, elevation: f64) -> Self {
        HatchPlane { normal, elevation }
    }

    /// The hatch-plane origin in world space: `normal * elevation`.
    ///
    /// The unit normal comes from [`arbitrary_axis`] (which falls back to +Z for
    /// a degenerate normal), so a degenerate plane keeps the same boundary
    /// placement the pre-P6a importer produced.
    pub(crate) fn origin(&self) -> Point3 {
        let (_, _, un) = arbitrary_axis(self.normal);
        scale3(un, self.elevation)
    }

    /// Map a hatch-plane 2D point into world space.
    pub fn to_world(&self, p: [f64; 2]) -> Point3 {
        let (ux, uy, _) = arbitrary_axis(self.normal);
        add3(self.origin(), add3(scale3(ux, p[0]), scale3(uy, p[1])))
    }

    /// Map a world point into hatch-plane 2D coordinates (the inverse of
    /// [`Self::to_world`] for points on the hatch plane).
    ///
    /// The hatch plane is the OCS frame `origin + normal * elevation`; the
    /// out-of-plane offset of a world point is discarded by construction, so a
    /// caller that moves a boundary vertex in a crossing window stays on the
    /// hatch's own plane (a purely out-of-plane displacement changes nothing).
    pub fn to_plane(&self, world: Point3) -> [f64; 2] {
        let (ux, uy, _) = arbitrary_axis(self.normal);
        let rel = sub3(world, self.origin());
        [dot3(rel, ux), dot3(rel, uy)]
    }

    /// The world point at the plane origin.
    pub fn world_origin(&self) -> Point3 {
        self.origin()
    }
}

// ---------------------------------------------------------------------------
// Style, pattern and fill (ADR 0018 A.1/A.3).
// ---------------------------------------------------------------------------
/// HATCH style (DXF group 75). Style is a **loop-set filter**, not a separate
/// fill rule: the display builder uses the accepted loops and the unchanged
/// even-odd fill (ADR A.3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HatchStyle {
    /// Odd-parity area: every accepted loop (DXF "normal").
    #[default]
    Normal,
    /// Outermost area only: drop loops at depth >= 3 (1-based).
    Outer,
    /// Through the entire area: drop loops at depth >= 2 (1-based).
    Ignore,
}
/// HATCH pattern type (DXF group 76).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HatchPatternType {
    /// A user-defined pattern (`76=0`). A file may omit the definition rows and
    /// carry only angle/spacing/double.
    #[default]
    UserDefined,
    /// A predefined pattern (`76=1`).
    Predefined,
    /// A custom pattern (`76=2`).
    Custom,
}

// ---------------------------------------------------------------------------
// The entity (ADR 0018 A.1).
// ---------------------------------------------------------------------------
/// A first-class HATCH entity.
///
/// All fields are private; the only writers are [`HatchGeometry::new`] (creation
/// path, which rejects the ADR A.3 boundary defects), [`HatchGeometry::from_import`]
/// (import path, which degrades honestly and never rejects) and
/// [`HatchGeometry::transformed`]. `display` is derived from the other fields
/// (ADR A.4 invariant).
///
/// `pattern_origin` is the pattern's **phase displacement**: a hatch-plane 2D
/// vector added to every pattern family's base point before the even-odd clip,
/// so it moves the pattern lines *and* their dash phase. Neither the DXF nor the
/// DWG hatch record has a dedicated pattern-origin group; both store the phase
/// in each definition row's base point (groups 43/44), which is what AutoCAD's
/// HATCHEDIT ORIGIN rewrites. This field is therefore the displacement from the
/// stored rows: `[0.0, 0.0]` means "the file's own origin", and the export folds
/// a non-zero value back into the rows (see `cad-connector-acadrust`'s
/// `export::hatch`), never into a field no consumer would read.
#[derive(Debug, Clone, PartialEq)]
pub struct HatchGeometry {
    pub(crate) loops: Vec<HatchLoop>,
    pub(crate) plane: HatchPlane,
    pub(crate) style: HatchStyle,
    pub(crate) fill: HatchFill,
    pub(crate) seeds: Vec<[f64; 2]>,
    pub(crate) pixel_size: Option<f64>,
    pub(crate) pattern_type: HatchPatternType,
    pub(crate) pattern_origin: [f64; 2],
    /// The recorded boundary association. The shared drawing write path rebuilds
    /// an associated hatch when one of these boundary entities is edited.
    pub(crate) assoc: Option<HatchAssociativity>,
    pub(crate) display: Vec<SemanticGeometry>,
}
