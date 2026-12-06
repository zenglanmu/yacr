//! Which driving dimension `DIMCONSTRAINT` creates.

/// One `DIMCONSTRAINT` dimension kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchDimensionKind {
    /// A line length in drawing units.
    Length,
    /// The angle between two lines in degrees, in `(0, 180)`.
    Angular,
    /// A circle/arc radius.
    Radius,
    /// A circle/arc diameter.
    Diameter,
    /// The horizontal span of one line.
    HorizontalDistance,
    /// The vertical span of one line.
    VerticalDistance,
    /// The X coordinate of one line's start point.
    CoordinateX,
    /// The Y coordinate of one line's start point.
    CoordinateY,
    /// The X coordinate of one line's end point.
    CoordinateXEnd,
    /// The Y coordinate of one line's end point.
    CoordinateYEnd,
    /// The X coordinate of one POINT entity.
    CoordinateXPoint,
    /// The Y coordinate of one POINT entity.
    CoordinateYPoint,
    /// The aligned distance between two LINE nearest endpoints or two POINTs.
    Distance,
}
