//! Dimension display synthesis: `display = f(definition, style)`.
//!
//! Split out of `dimension.rs` to keep that file under the file-size limit.
//! The synthesis was moved verbatim from the former
//! `cad-connector-acadrust::dimension` module, and the numbers it produces are
//! unchanged; the local vector algebra exists because `cad-domain` cannot
//! depend on `cad-geometry` (which depends on this crate).

#![allow(unused_imports, unused_macros)]
use crate::dimension::{DimensionDefinition, DimensionKind, DimensionPoints, DimensionStyleValues};
use crate::{CadError, CadResult, Mesh, Point3, SemanticGeometry};

// ---------------------------------------------------------------------------
// Local vector algebra (cad-domain cannot depend on cad-geometry).
// ---------------------------------------------------------------------------

mod angular_lines_synthesis;
mod arc_jog;
mod sub;
mod synthesize;
mod text_format;
pub use angular_lines_synthesis::{angular_lines_synthesis, ordinate_synthesis};
pub(crate) use angular_lines_synthesis::{
    angular_synthesis_rays, line_intersection, outward_endpoint, wrap_positive,
};
pub(crate) use arc_jog::{arc_length_synthesis, large_radial_synthesis};
pub(crate) use sub::{
    add, distance, dot, is_finite_point, length, normalize, scale, sub, text_offset,
};
pub use sub::{
    angular_synthesis, arrowhead, line_between, linear_synthesis, perpendicular, project_onto_line,
    radial_synthesis, readable_angle, SynthesizedDimension,
};
pub(crate) use synthesize::{compute_measurement, synthesize};
pub(crate) use text_format::{apply_postfix, kind_affix};
pub use text_format::{format_measurement, resolve_measurement_text};
