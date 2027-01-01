//! Dimension family: subtype, DXF-equivalent definition points, the resolved
//! style snapshot that drives display, and the derived display geometry.
//!
//! This module is the **single** builder of a dimension's display geometry
//! (`display = f(definition, style)`). Both the creation path and the block-less
//! import path go through [`DimensionGeometry::synthesized`], so a caller cannot
//! hand the entity a display that disagrees with its definition (ADR 0017 A.4
//! invariant 1). A dimension whose source carries a pre-rendered anonymous block
//! uses [`DimensionGeometry::from_picture`], whose display is the external block
//! picture and therefore is not our synthesis.
//!
//! The synthesis lives in `cad-domain` (not the importer) so creation and import
//! share one builder; it was moved verbatim from the former
//! `cad-connector-acadrust::dimension` module, and the numbers it produces are
//! unchanged. `cad-domain` is the lowest layer, so the small amount of vector
//! algebra it needs is implemented locally rather than pulled from
//! `cad-geometry` (which depends on this crate).

#![allow(unused_imports, unused_macros)]
use crate::dimension_synthesis::{
    compute_measurement, is_finite_point, kind_affix, length, normalize, resolve_measurement_text,
    synthesize, SynthesizedDimension,
};
use crate::{CadError, CadResult, Mesh, Point3, SemanticGeometry, StyleId, TextAlignH, Transform3};

// The persisted restore constructor (ADR-0037 D8), split out for the code-size
// gate; it is a child module, so it can reach the private fields without
// widening them.
mod persist;

// ---------------------------------------------------------------------------
// Subtype and definition points (ADR 0017 A.3).
// ---------------------------------------------------------------------------

mod dimension_assoc;
mod dimension_break_geometry;
mod dimension_decorations;
mod dimension_geometry;
mod dimension_kind;
mod transform_child;
pub use dimension_assoc::{DimensionAssocAnchor, DimensionAssociativity};
pub use dimension_break_geometry::{
    break_gaps_for_crossings, breaks_overlap, compare_breaks, merge_breaks,
    rebuild_dimension_breaks, BreakRebuild,
};
pub(crate) use dimension_decorations::{decorate_children, validate_line_decorations};
pub use dimension_decorations::{
    DimensionBreak, DimensionBreakSource, DimensionBreakSourceKind, DimensionBreakTarget,
    DimensionJog, DIMBREAK_GAP_WIDTH, MAX_DIMENSION_BREAK_SOURCES,
};
pub use dimension_geometry::DimensionGeometry;
pub(crate) use dimension_geometry::{mapped_normal, place_text, rotation_delta};
pub(crate) use dimension_kind::DisplaySource;
pub use dimension_kind::{
    DimensionDefinition, DimensionKind, DimensionPoints, DimensionStyleValues, DimensionTextFormat,
};
pub(crate) use transform_child::{child_kind, transform_child};
