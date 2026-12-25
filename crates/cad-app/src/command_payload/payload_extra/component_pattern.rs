//! `COMPONENTPATTERN LINEAR` payload: the instance count and the per-step
//! offset of one linear component pattern.

use cad_domain::Point3;

/// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>`: total instances
/// (including the retained source) and the world-axis step applied to each
/// copy's placement transform.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentPatternInput {
    /// Total instance count, including every retained source (`2..=64`).
    pub count: usize,
    /// Per-step translation `(dx, dy, dz)`; finite and non-zero.
    pub offset: Point3,
}
