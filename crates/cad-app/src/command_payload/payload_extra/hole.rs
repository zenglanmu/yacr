//! `HOLE` typed payload.

/// `HOLE <x> <y> <diameter> <depth|THROUGH>`: one simple vertical hole.
///
/// `(x, y)` is the world-space centre on the selected body's top display
/// bounding plane; `diameter` is the cutter diameter and `depth == None` is
/// `THROUGH` (cut through the whole body with margin). This is the first slice
/// of a hole feature: one vertical cylinder cut into an exact solid body. It is
/// not a Hole Wizard (no sketch point, face normal, counterbore or standard
/// fastener size).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleInput {
    pub x: f64,
    pub y: f64,
    pub diameter: f64,
    pub depth: Option<f64>,
}
