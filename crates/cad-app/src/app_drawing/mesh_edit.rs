//! P-MESH-2/3 command layer: mesh face move/press-pull, refine, smooth and hole
//! cap.
//!
//! These commands operate on the shared, kernel-free `cad-mesh-edit` layer. They
//! never call a modelling kernel: face move and press/pull are topology edits,
//! subdivision/smoothing are local mesh operations, and hole filling is a planar
//! boundary-loop patch. A product is still a non-exact `AcDbSubDMesh`.
//!
//! Face identity comes from the persisted `Mesh.face_sources` (`skp:face:<n>` on
//! SKP imports). A mesh without source ids refuses a face edit with
//! `mesh.face_identity_unavailable`; it is never rebuilt from triangle indices and
//! called a SketchUp face.
//!
//! Every command commits all edited rows in one transaction and one undo step.
//! Derived attributes (normals, vertex colours, UVs, texture, PBR) are dropped by
//! the edit layer because it does not recompute them; that loss is explicit.

use super::*;
use crate::app_drawing::MESH_TYPE_KEY;
use crate::app_utility::require_none_payload;
use cad_history::{drawing_patch, DrawingUndoRecord};
include!("invalid_unsupported.rs");
include!("commit_mesh.rs");
