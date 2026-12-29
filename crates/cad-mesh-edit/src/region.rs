//! Mesh edit products: face-region move/press-pull, subdivision and smoothing.
//!
//! Every operation is content-in/content-out on [`cad_domain::Mesh`]. The result
//! keeps the persisted `face_sources` where the triangle still represents the
//! same source face; derived display attributes (normals, vertex colours, UVs,
//! texture, PBR) are dropped because this layer does not recompute them. That is
//! deliberate honesty: a stale normal or UV would be worse than "not carried".

use std::collections::{BTreeMap, BTreeSet};

use cad_domain::{CadResult, Mesh, Point3, SubElementId};

use crate::topology::{
    classify, edge_for_key, face_region_union, weld, FaceRegion, MeshClass, WeldedMesh,
};
use crate::{invalid, unsupported};
include!("move_faces.rs");
include!("subdivide_midpoint.rs");
