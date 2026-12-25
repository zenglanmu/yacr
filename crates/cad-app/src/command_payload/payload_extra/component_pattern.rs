//! `COMPONENTPATTERN` payload: the instance count and the pattern mode of one
//! linear or circular component pattern.

use cad_domain::Point3;

/// How each copy of one component pattern is placed relative to its source.
#[derive(Debug, Clone, PartialEq)]
pub enum ComponentPatternMode {
    /// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>`: per-step world-axis
    /// translation composed on the right of the source placement
    /// (`source.transform * T(i * offset)`).
    Linear {
        /// Per-step translation `(dx, dy, dz)`; finite and non-zero.
        offset: Point3,
    },
    /// `COMPONENTPATTERN CIRCULAR <count> <angle_deg> <cx> <cy> <cz>`: a
    /// world-space rotation about the world Z axis through `(cx, cy, cz)`
    /// composed on the left of the source placement (`R * source.transform`).
    Circular {
        /// Total sweep in degrees; finite, non-zero and at most 360 in
        /// magnitude.
        angle_deg: f64,
        /// A point on the world Z rotation axis; finite.
        center: Point3,
    },
}

/// `COMPONENTPATTERN`: total instances (including every retained source) and
/// the pattern mode with its mode-specific arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentPatternInput {
    /// Total instance count, including every retained source (`2..=64`).
    pub count: usize,
    /// Linear or circular placement rule.
    pub mode: ComponentPatternMode,
}
