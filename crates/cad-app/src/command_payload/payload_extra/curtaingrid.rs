//! The typed `CURTAINGRID` payload, split out of `arch.rs` so that file stays
//! inside the 1000-line code gate.

/// `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`:
/// one curtain-wall grid of exact mullion solids on the vertical XZ plane at
/// `y`, with no name (the host auto-names every frame). The parser owns the
/// eight signed decimals; the host validates the origin (`curtaingrid.x/y/z`),
/// the positive sizes (`curtaingrid.size`), the payload shape
/// (`curtaingrid.payload`) and the frame cap (`curtaingrid.count`).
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
}
