//! Selection identity and read-only property extraction (spec F05).
//!
//! A selection is a list of [`SelectionRef`]s. Its identity is
//! `(entity, instance_path)`: two INSERT references to the same block entity at
//! different placements are **different** selected objects, and a sub-element
//! (for example one mesh face) is distinct again. Nothing here mutates the DWG;
//! a selection only chooses what to inspect on the CPU side.
//!
//! Property extraction is a pure read over [`DrawingDatabase`]: given a
//! `SelectionRef` it produces a small, ordered set of [`PropertyRow`]s
//! (id/handle/type/layer/space plus geometry-specific basics). Unknown or
//! unsupported geometry yields an explicit row rather than invented values.
//!
//! Multi-selection reports the **intersection** of the row keys: only
//! properties common to every selected object are listed, each carrying one
//! value when all refs agree or an explicit mixed marker otherwise. Keys that
//! exist on only some selected objects are not listed (no fabricated blanks).

#![allow(unused_imports, unused_macros)]
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{
    EntityId, HatchFill, InstancePath, MLeaderContentKind, Point3, SelectionRef, SemanticGeometry,
    SpaceId,
};
use std::borrow::Cow;
use std::collections::BTreeSet;

#[cfg(test)]
#[path = "tests/selection_tests.rs"]
mod tests;

mod cycle_candidates;
#[cfg(test)]
#[path = "tests/selection_display_tests.rs"]
mod display_tests;
mod extract;
mod geometry_property_rows;
mod max_enum_options;
pub use cycle_candidates::{selection_cycle_candidate_rows, SelectionCycleCandidate};
pub(crate) use extract::{
    display_property_rows, editable_text, editable_text_source, identity_handle, is_addressable,
    layer_label, space_label,
};
pub use extract::{entity_property_rows, enum_options, property_row_editable};
pub use geometry_property_rows::model_ref;
pub(crate) use geometry_property_rows::{distance, geometry_property_rows, point_label};
pub use max_enum_options::{
    PropertyGroup, PropertyKind, PropertyRow, SelectionProperties, SelectionSet, MAX_ENUM_OPTIONS,
};
