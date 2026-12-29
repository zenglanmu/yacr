//! Focused validation for drawing writes.
//!
//! The import builder is deliberately permissive: it records whatever the file
//! holds and reports completeness. The **write** path is different — a new or
//! edited entity must be safe to store, render and measure, so it is validated
//! before any state changes ([`crate::DrawingDatabase::apply_drawing_changes`]).
//!
//! There was no reusable geometry validator in `cad-domain` or `cad-db`, so this
//! module adds one. It is intentionally conservative: it rejects non-finite
//! coordinates and obvious degenerate cases (zero radius, collapsed axes, empty
//! polylines, malformed meshes, singular insert transforms) rather than storing
//! geometry that cannot be drawn. It does not attempt to be a full geometric
//! kernel check.
//!
//! Thresholds are fixed and documented rather than configurable: they are
//! existence checks (`> 0`, not "close to zero"), so a tolerance parameter would
//! only make the contract harder to reason about. `TolerancePolicy` is the
//! policy knob for *computation* (snapping, intersection, join); it is not the
//! right instrument for deciding whether a value is representable.

use cad_domain::*;

use crate::drawing::EntityGeometryCheck;
use crate::entity::DbEntity;
use crate::mesh_validation::{validate_mesh, validate_texture_references};

mod attribute;
mod geometry;
pub use attribute::*;
include!("min_geometry.rs");
