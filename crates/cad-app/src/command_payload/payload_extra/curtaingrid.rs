//! The typed `CURTAINGRID` payload, split out of `arch.rs` so that file stays
//! inside the 1000-line code gate.

/// `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`
/// `[PANEL <thickness>]`: one curtain-wall grid of exact mullion solids on the
/// vertical XZ plane at `y`, with no name (the host auto-names every frame),
/// and optionally one exact glazing panel per bay. The parser owns the eight
/// signed decimals and the optional `PANEL <thickness>` suffix; the host
/// validates the origin (`curtaingrid.x/y/z`), the positive sizes
/// (`curtaingrid.size`), the panel thickness and clear bays
/// (`curtaingrid.panel`), the payload shape (`curtaingrid.payload`) and the
/// combined frame + panel cap (`curtaingrid.count`).
#[derive(Debug, Clone, PartialEq)]
pub struct CurtainGridInput {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub width: f64,
    pub height: f64,
    pub spacing: f64,
    pub mullion: f64,
    pub depth: f64,
    pub panel: Option<f64>,
}
