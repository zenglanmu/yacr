//! The typed `MULLION` payload, split out of `arch.rs` so that file stays
//! inside the 1000-line code gate.

/// `MULLION <x> <y> <z> <height> <width> <depth> [name...]`: one exact
/// vertical mullion. The parser owns joining/trimming the name; the host
/// validates coordinates, sizes and the name (`mullion.x/y/z/size/name`).
#[derive(Debug, Clone, PartialEq)]
pub struct MullionInput {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub height: f64,
    pub width: f64,
    pub depth: f64,
    pub name: Option<String>,
}
