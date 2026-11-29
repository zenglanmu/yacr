//! Topology census, position welding and boundary-loop extraction for triangle
//! meshes (ADR-0061 P-MESH-2/3).
//!
//! This module is kernel-free: it operates on [`cad_domain::Mesh`] and never
//! names a modelling crate. Its job is to answer the questions the edit and hole
//! fill layers must not guess:
//!
//! * how many boundary / non-manifold edges a mesh has;
//! * which boundary loops exist;
//! * which triangles belong to one persisted `Mesh.face_sources` key;
//! * whether a face region is a single planar disk.
//!
//! Positions are welded **bitwise** (the common STL/SKP duplicate-vertex case),
//! exactly like the kernel seam's pre-flight census. Near-coincident vertices are
//! the kernel's decision, not this layer's.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_domain::{CadResult, Mesh, Point3, SubElementId};

use crate::{invalid, unsupported};

mod face_region;
mod welded_mesh;
pub(crate) use face_region::{bbox_diagonal, plane_deviation};
pub use face_region::{face_region, face_region_union, newell_normal};
pub use welded_mesh::{
    boundary_loops, classify, edge_for_key, edges, face_region_triangles, region_boundary_loops,
    weld, FaceRegion, MeshClass, MeshEdge, TopologyReport, WeldedMesh,
};
pub(crate) use welded_mesh::{canonical_bits, directed_edges, edge_counts, loops_from, undirected};
