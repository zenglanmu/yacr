#![allow(unused_imports, unused_macros)]
use super::*;

/// One command-level constraint kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchConstraint {
    Coincident,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Equal,
    /// One driving length, fixed at the length current when the relation was
    /// created.
    Length,
    /// The driving angle between two LINEs (degrees, `(0, 180)`).
    Angle,
    /// A driving circle/arc radius.
    Radius,
    /// A driving circle/arc diameter.
    Diameter,
    /// The horizontal span of one LINE.
    HorizontalDistance,
    /// The vertical span of one LINE.
    VerticalDistance,
    /// The X coordinate of one LINE's start point.
    CoordinateX,
    /// The Y coordinate of one LINE's start point.
    CoordinateY,
    /// The X coordinate of one LINE's end point.
    CoordinateXEnd,
    /// The Y coordinate of one LINE's end point.
    CoordinateYEnd,
    /// The X coordinate of one POINT entity.
    CoordinateXPoint,
    /// The Y coordinate of one POINT entity.
    CoordinateYPoint,
    /// Two CIRCLE/ARC centers coincide.
    Concentric,
    /// The aligned distance between two points: the nearest endpoints of two
    /// LINEs, or two POINT entities. The value is the driving length.
    Distance,
    /// One LINE is tangent to one CIRCLE/ARC or one ELLIPSE. The relation row
    /// names the line and the curve (line-first); `value` stores the side
    /// (`+1`/`-1`) created from the then-current center/line geometry, or is
    /// `None` for a legacy row whose side the solver derives from the current
    /// geometry. The ELLIPSE is a constant support curve, so only the line
    /// endpoints move. Neither form constrains the tangency point along the
    /// line.
    Tangent,
    /// One POINT entity lies at the midpoint of one LINE or at the mid-sweep
    /// point of one ARC. The relation row is normalized `[point, curve]`
    /// regardless of selection order; a CIRCLE has no midpoint and the ARC
    /// sweep itself is not constrained.
    Midpoint,
    /// Two POINT entities, two LINE entities, or two CIRCLE/ARC entities are
    /// mirror images about one LINE (the axis). The relation row is normalized
    /// `[point1, point2, line]`, `[line1, line2, axis]` or `[radial1,
    /// radial2, axis]`, keeping the order in which the two mirrored entities
    /// were selected. The circle/arc form mirrors the centers and drives the
    /// two radii equal; the arc sweep is not constrained.
    Symmetric,
    /// One LINE, POINT, CIRCLE or ARC locked at its current geometry. The
    /// target values live in [`ConstraintRelation::fixed`].
    Fix,
    /// One POINT entity lies on one LINE/CIRCLE/ARC/ELLIPSE. The relation row
    /// is normalized `[point, curve]` regardless of selection order. The LINE
    /// uses its infinite line, the CIRCLE its supporting circle, the ARC its
    /// arc segment (minor 96) and the ELLIPSE its XY ellipse arc segment
    /// (minor 97: outside the signed sweep the POINT clamps to the nearer
    /// ellipse arc endpoint).
    Pierce,
}
impl SketchConstraint {
    pub fn token(self) -> &'static str {
        match self {
            Self::Coincident => "COINCIDENT",
            Self::Horizontal => "HORIZONTAL",
            Self::Vertical => "VERTICAL",
            Self::Parallel => "PARALLEL",
            Self::Perpendicular => "PERPENDICULAR",
            Self::Equal => "EQUAL",
            Self::Length => "LENGTH",
            Self::Angle => "ANGULAR",
            Self::Radius => "RADIUS",
            Self::Diameter => "DIAMETER",
            Self::HorizontalDistance => "HDIST",
            Self::VerticalDistance => "VDIST",
            Self::CoordinateX => "COORDX",
            Self::CoordinateY => "COORDY",
            Self::CoordinateXEnd => "COORDXEND",
            Self::CoordinateYEnd => "COORDYEND",
            Self::CoordinateXPoint => "COORDXPOINT",
            Self::CoordinateYPoint => "COORDYPOINT",
            Self::Concentric => "CONCENTRIC",
            Self::Distance => "DISTANCE",
            Self::Tangent => "TANGENT",
            Self::Midpoint => "MIDPOINT",
            Self::Symmetric => "SYMMETRIC",
            Self::Fix => "FIX",
            Self::Pierce => "PIERCE",
        }
    }

    pub(crate) fn needs_two(self) -> bool {
        matches!(
            self,
            Self::Coincident
                | Self::Parallel
                | Self::Perpendicular
                | Self::Equal
                | Self::Angle
                | Self::Tangent
                | Self::Pierce
        )
    }
}
/// One session-only relation, stored as entity ids so every later solve can
/// rebuild the point vector after the geometry has moved.
#[derive(Debug, Clone, PartialEq)]
pub struct ConstraintRelation {
    pub kind: SketchConstraint,
    pub entities: Vec<EntityId>,
    /// The driving value for `Length`/dimensions, or the stored side (`+1` or
    /// `-1`) for `Tangent` (LINE with CIRCLE/ARC/ELLIPSE); `None` for every
    /// other kind and for a legacy `Tangent` row.
    pub value: Option<f64>,
    /// The locked target geometry for `Fix`; empty for every other kind:
    /// `[x1, y1, x2, y2]` for a LINE, `[x, y]` for a POINT and `[cx, cy, r]`
    /// for a CIRCLE/ARC.
    pub fixed: Vec<f64>,
}
/// One line and its two point slots in the current solver vector.
pub(crate) struct SelectedLine {
    pub(crate) entity: DbEntity,
    pub(crate) start: usize,
    pub(crate) end: usize,
}
/// One CIRCLE/ARC and its center point / radius variable slots.
pub(crate) struct SelectedRadial {
    pub(crate) entity: DbEntity,
    pub(crate) center: usize,
    pub(crate) radius: usize,
}
/// One POINT entity and its point slot.
pub(crate) struct SelectedPoint {
    pub(crate) entity: DbEntity,
    pub(crate) point: usize,
}
/// One ELLIPSE entity and the ellipse constants the solver reads.
///
/// The ellipse is never a solver variable: the PIERCE and tangent-ellipse
/// residuals use these constants and move only the POINT's XY coordinates or
/// the LINE endpoints. `e1` is the unit major-axis direction projected into
/// model XY, `e2` is `cross(normal, e1)` projected into model XY (so a `-Z`
/// normal flips the sign), `a`/`b` are the semi-axes and `start`/`sweep` are
/// the entity's stored ellipse-arc angles in the same `e1`/`e2` frame.
pub(crate) struct SelectedEllipse {
    pub(crate) entity: DbEntity,
    pub(crate) center: [f64; 2],
    pub(crate) e1: [f64; 2],
    pub(crate) e2: [f64; 2],
    pub(crate) a: f64,
    pub(crate) b: f64,
    pub(crate) start: f64,
    pub(crate) sweep: f64,
}
/// The point/radius model one relation set is solved over.
pub(crate) struct SolveModel {
    pub(crate) points: Vec<[f64; 2]>,
    pub(crate) radii: Vec<f64>,
    pub(crate) lines: Vec<SelectedLine>,
    pub(crate) radials: Vec<SelectedRadial>,
    pub(crate) point_entities: Vec<SelectedPoint>,
    pub(crate) ellipses: Vec<SelectedEllipse>,
}
