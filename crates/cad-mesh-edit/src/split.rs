//! Split one planar source face along a segment drawn on it (SketchUp's
//! "drawing a line on a face splits it" behaviour).
//!
//! The operation is content-in/content-out on [`cad_domain::Mesh`]. The face is
//! addressed by its persisted `Mesh.face_sources` key, exactly like move/
//! press-pull/erase: triangle indices are never treated as face identity.
//!
//! # What it does
//!
//! * projects the segment onto the face plane and requires it to cross the face
//!   boundary exactly twice (an endpoint on the boundary counts);
//! * inserts a new mesh vertex where the segment crosses a boundary edge, and
//!   splits the adjacent triangle on the other side of that edge so the mesh
//!   stays conforming (no T-junction);
//! * triangulates the two boundary chains, keeps the original key on one side
//!   and gives the other side a deterministic derived key;
//! * leaves every other triangle, vertex and face untouched.
//!
//! # What it deliberately does not do
//!
//! * a dangling edge (an endpoint strictly inside the face) does not split it;
//! * a segment that crosses a non-convex boundary more than twice is refused
//!   rather than guessed;
//! * the drawn `LINE` entity is not merged into the mesh: the mesh gets the new
//!   boundary edge, the source line row stays as drawn (there is no edge-identity
//!   merge in this layer).

use std::collections::{BTreeMap, BTreeSet};

use cad_domain::{CadResult, Mesh, Point3, SubElementId};

use crate::topology::{classify, edge_for_key, face_region, weld, MeshClass};
use crate::{invalid, unsupported};
include!("face_split.rs");
include!("normalize_distance2.rs");
