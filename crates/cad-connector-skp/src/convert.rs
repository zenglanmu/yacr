//! `skpwright::Model` -> world-space neutral meshes.
//!
//! `skpwright` hands back one materialized [`skpwright::Mesh`] per geometry run
//! (vertices already in **metres**, faces as ordered vertex rings with holes)
//! plus a composed scene of [`skpwright::Node`]s carrying row-major 4x4 world
//! transforms. This module turns that into the adapter's unit of insertion: one
//! [`PlacedMesh`] per (placement, effective material) group, with flat
//! per-face normals and every face triangulated in its own plane.
//!
//! Two decisions are deliberate:
//!
//! * **Faces are triangulated per face, with their own vertices.** SketchUp
//!   faces are flat and independently painted, so sharing vertices between
//!   faces would force one normal and one colour onto different planes. The
//!   extra vertices are the price of flat shading and exact per-material
//!   grouping.
//! * **Holes use the workspace's own even-odd filler**
//!   ([`cad_domain::hatch::fill_rings`]). It validates its output area against
//!   the ring nesting, so a face whose rings are degenerate is **skipped and
//!   reported**, never filled with an invented approximation.
//!
//! Real `MeshEdge` records are carried alongside (ADR-0049): a material group
//! whose visible face rings are all backed by records becomes a
//! [`cad_domain::Body3d`] body with its own boundary edges, and the remaining
//! visible records become standalone wire bodies. [`crate::edges`] owns that
//! filtering and indexing; this module only decides the carrier.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_connector_core::{ImportLimits, MeshImport};
use cad_domain::hatch::{fill_rings, triangulate};
use cad_domain::{CadError, Mesh, Point3, Revision, SubElementId};

use crate::edges::{extend_face_ring_pairs, Boundary, EdgeStats, RunEdges, VertexPair};
use crate::texture::{self, TextureSlots};
use skpwright::UvXform;

mod emit_face;
mod max_depth;
mod place_run;
#[cfg(test)]
mod tests;
pub use emit_face::determinant3;
pub(crate) use emit_face::{
    apply_direction, apply_point, cross, dot, ear_fill, emit_face, even_odd_fill, point, shoelace,
    triangle_area_2d, unit, FaceFill,
};
pub use max_depth::{
    read_scene, FaceSkip, PlacedEdges, PlacedMesh, SkpScene, SkpStats, DEFAULT_MAX_MESH_EDGES,
    MAX_DEPTH,
};
pub(crate) use max_depth::{walk, IDENTITY};
pub(crate) use place_run::{
    check_edge_budget, check_face_budget, group_faces, place_run, GroupBuffers,
};
pub use place_run::{material_style, style_of};
