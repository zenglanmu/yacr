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

/// `HOLE ... CSINK <diameter> <angle>`: the optional tapered countersink cut
/// from the same top plane before the main hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleCountersink {
    /// Countersink mouth diameter at the top face; must be finite and larger
    /// than the main hole diameter.
    pub diameter: f64,
    /// Included cone angle in degrees; must be finite and strictly inside
    /// `(0, 180)`.
    pub angle: f64,
}

/// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]` or
/// `HOLE <x> <y> <diameter> <depth|THROUGH> CSINK <diameter> <angle>`: one
/// vertical hole with an optional cylindrical counterbore or a tapered
/// countersink (never both). The `POINT` form
/// (`HOLE POINT <diameter> <depth|THROUGH> [...]`) takes the centre from one
/// selected sketch point instead; its `x`/`y` are placeholders and are not
/// read by the host.
///
/// `(x, y)` is the world-space centre on the selected body's top display
/// bounding plane; `diameter` is the cutter diameter and `depth == None` is
/// `THROUGH` (cut through the whole body with margin). With neither
/// `counterbore` nor `countersink` the old single-cylinder cut is unchanged;
/// a counterbore cuts the wider, shallower cylinder first, a countersink cuts
/// a cone frustum (top radius `diameter/2`, bottom radius main hole radius)
/// first, and then the main hole, all from the same top plane. This is still
/// not a full Hole Wizard (no face normal, tapped size or standard fastener
/// size).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleInput {
    pub x: f64,
    pub y: f64,
    pub diameter: f64,
    pub depth: Option<f64>,
    pub counterbore: Option<HoleCounterbore>,
    pub countersink: Option<HoleCountersink>,
    /// `true` for `HOLE POINT ...`: the host resolves the centre from the one
    /// selected model-space sketch point and ignores `x`/`y` (which are `0.0`
    /// placeholders). `false` keeps the old explicit-centre form unchanged.
    pub center_from_point: bool,
}
