//! Bounded assembly slice: component inserts and component-origin mates.
//!
//! Components are ordinary block references (`SemanticGeometry::Insert`); this
//! module owns the mate graph and its placement rules. A mate always moves its
//! **second** component onto the first: coincident matches insertion points,
//! distance preserves the current direction (or, between two planar B-rep
//! faces, the current side of the first face normal) at a fixed separation,
//! and parallel copies the first component's local X axis (or keeps two
//! face/edge/axis sub-elements parallel; two linear references — axes or mesh
//! edges — only rotate about the second reference anchor). Mates are session
//! metadata written to `tables/mates.json` at the snapshot boundary (minor 37),
//! never a second copy of the drawing.

#![allow(unused_imports, unused_macros)]
use cad_db::DrawingDatabase;
use cad_domain::assembly::{MateKind, MateRow, MateTable};
use cad_domain::{BrepPlacement, BrepSurface, EntityId, Point3, SemanticGeometry, Transform3};

use crate::SessionState;

mod assembly_mate;
#[cfg(test)]
mod assembly_mate_tests;
mod mate_distance;
mod mate_flip;
mod mate_line;
mod mate_parallel;
mod mate_symmetric;
mod mate_tangent;
mod mate_tangent_cone;
mod mate_tangent_cone_cylinder;
mod mate_tangent_cone_pair;
#[cfg(test)]
mod mate_tangent_cone_pair_tests;
#[cfg(test)]
mod mate_tangent_tests;
mod transform_is_noop;
pub(crate) use assembly_mate::{
    canonical_sub_element, coincident_translation, component_insertion, cross, decode_mesh_edge,
    direction_at_angle, distance_translation, dot, edge_keys, local_x, mates_from_table,
    mates_to_table, normalized, resolve_mate_ref, retain_valid_mates, rotated_about,
    rotation_about, rotation_between, sub_element_delta, MateRef,
};
pub use assembly_mate::{AssemblyMate, AssemblyMateSpec};
pub(crate) use mate_flip::flipped_mate_delta;
pub(crate) use mate_parallel::require_parallel_pair;
pub(crate) use mate_tangent::{tangent_delta, tangent_is_plane_cylinder, tangent_pair_supported};
pub(crate) use transform_is_noop::{
    apply_mates_to_database, has_mate, insert_placement_differs, lock_rotation_angle,
    origin_angle_flip_delta, solved_mate_entities, transform_is_noop,
};
