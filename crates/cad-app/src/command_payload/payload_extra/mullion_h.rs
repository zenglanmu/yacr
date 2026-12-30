//! The typed `MULLIONH` payload, split out of `arch.rs` so that file stays
//! inside the 1000-line code gate.

/// `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`: one exact
/// horizontal mullion. The parser owns joining/trimming the name; the host
/// validates coordinates, sizes and the name (`mullionh.x/y/z/size/name`).
#[derive(Debug, Clone, PartialEq)]
pub struct MullionHInput {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub length: f64,
    pub height: f64,
    pub depth: f64,
    pub name: Option<String>,
}
