//! P-MESH-1a/1b command layer: mesh booleans and mesh repair.
//!
//! `UNION`/`SUBTRACT`/`INTERSECT` are the **same** user commands as the exact
//! solid booleans (ADR-0061 P-MESH-1a): the operand class decides the seam. A
//! selection of exact `AcDb3dSolid` rows goes to `SolidModeler`; a selection of
//! closed mesh rows (`SemanticGeometry::Mesh`, or an imported
//! `Body3d { kind: Unknown }` display body) goes to `MeshModeler`. Mixing the two
//! classes refuses with `boolean.operand_class_mismatch` rather than tessellating
//! an exact body into a mesh (which would silently downgrade engineering
//! geometry).
//!
//! `MESHREPAIR` (orientation) and `MESHREBUILD` (winding-number rebuild) are the
//! P-MESH-1b repair commands. They take the one selected mesh, run the repair on
//! a worker, and let the host commit the closed product in one transaction. A
//! repair result is always stored as a mesh and never as exact B-rep geometry.
//!
//! Every refusal happens before a worker starts, so the drawing, its revision,
//! the id allocator and history stay untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_utility::require_none_payload;
use crate::tasks::{is_mesh_operand, mesh_geometry, MeshJobKind, MeshJobOperand, MeshJobPlan};
use cad_kernel_adapter::{BooleanOp, MeshBooleanOp, MeshData, MeshRepairMode, MeshWindingRule};

use super::solids::{boolean_operand_brep, describe_operand, invalid};

mod mesh_type_key;
mod trim_solid;
pub use mesh_type_key::MESH_MODELER_UNSUPPORTED;
pub(crate) use mesh_type_key::{
    classify_boolean_operand, mesh_boolean_op, BooleanOperand, MESH_JOB_SETTLEMENT, MESH_TYPE_KEY,
    OUTERSHELL_MAX_INPUT_TRIANGLES, SPLITSOLID_MAX_INPUT_TRIANGLES, TRIMSOLID_MAX_INPUT_TRIANGLES,
};
