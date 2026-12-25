//! `HOLE` typed payload.

/// `HOLE ... CBORE <diameter> <depth>`: the optional cylindrical counterbore
/// cut from the same top plane before the main hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleCounterbore {
    /// Counterbore cutter diameter; must be finite and larger than the main
    /// hole diameter.
    pub diameter: f64,
    /// Counterbore cutter depth along -Z; must be finite, positive and, when
    /// the main hole is blind, shallower than the main blind depth.
    pub depth: f64,
}

/// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]`: one
/// vertical hole with an optional cylindrical counterbore.
///
/// `(x, y)` is the world-space centre on the selected body's top display
/// bounding plane; `diameter` is the cutter diameter and `depth == None` is
/// `THROUGH` (cut through the whole body with margin). `counterbore == None`
/// is the old single-cylinder cut; `Some` cuts the wider, shallower cylinder
/// first and then the main hole, both from the same top plane. This is still
/// not a Hole Wizard (no sketch point, face normal, countersink, tapped size
/// or standard fastener size).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleInput {
    pub x: f64,
    pub y: f64,
    pub diameter: f64,
    pub depth: Option<f64>,
    pub counterbore: Option<HoleCounterbore>,
}
