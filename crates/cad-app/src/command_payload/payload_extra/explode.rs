//! `EXPLODEASSEMBLY` direction payload.

/// `EXPLODEASSEMBLY <dx> <dy> <dz>`: the world-space translation direction
/// applied to every selected top-level model-space INSERT component.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExplodeInput {
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
}
