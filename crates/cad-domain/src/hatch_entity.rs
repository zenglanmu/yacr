//! First-class HATCH entity: boundary loops in hatch-plane 2D, the pattern /
//! gradient definition, and the derived display geometry (ADR 0018 A.1–A.3).
//!
//! [`HatchGeometry`] is the single builder of a hatch's display: it is derived
//! from `loops + style + fill + plane` by [`HatchGeometry::build_display`], and
//! the only writers are [`HatchGeometry::new`] (creation path),
//! [`HatchGeometry::from_import`] (import path, which never rejects) and
//! [`HatchGeometry::transformed`]. This mirrors `DimensionGeometry`'s invariant
//! so a caller cannot store a display that disagrees with the definition.
//!
//! The fill geometry it consumes lives in [`crate::hatch`] and is reused
//! unchanged; this module only owns the entity semantics (loop set filtering by
//! style, the pattern-definition composite and the world placement). The pattern
//! and gradient definition types live in [`fill`] (re-exported here, so every
//! public path is unchanged).

#![allow(unused_imports, unused_macros)]
use crate::hatch::{
    fill_rings, gradient_vertex_colors, pattern_polylines, simplify, FillError, PatternLine,
};
use crate::{CadError, CadResult, Mesh, Point3, SemanticGeometry, Transform3};

use geometry::{add3, dot3, length3, scale3, sub3};
use geometry::{
    arbitrary_axis, column_scale, fill_tolerance, finite_point, normalize3, sample_loop,
};
use validate::{loop_depths, plane_is_usable, validate_creation};

mod fill;
mod geometry;
// The persisted restore constructor (ADR-0037 D8), split out for the code-size
// gate; a child module can reach the private fields without widening them.
mod persist;
mod validate;

pub use associativity::{HatchAssocPath, HatchAssociativity};
pub use fill::{HatchFill, HatchGradient, HatchPattern, HatchPatternLine};

// ---------------------------------------------------------------------------
// Boundary loops and their source edges (ADR 0018 A.1/A.2, B4).
// ---------------------------------------------------------------------------

mod associativity;
mod build_display;
mod hatch_loop_flags;
mod new;
mod stretch;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_origin;
pub(crate) use build_display::transform_edges;
pub use hatch_loop_flags::{
    BoundaryEdge, HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType, HatchPlane,
    HatchStyle,
};
