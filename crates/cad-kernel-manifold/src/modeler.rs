//! The [`MeshModeler`] implementation over the pinned `manifold-rust` kernel.
//!
//! `manifold-rust` is a stateless library: a `Manifold` value is immutable
//! content, not a document handle. This modeler is therefore zero-sized and
//! `Send + Sync`; two calls share nothing and no lock of ours is needed.

#![allow(unused_imports, unused_macros)]
use cad_domain::{CadError, CadResult, Diagnostic, Point3, Registration};
use cad_kernel_adapter::{
    codes, inspect_topology_welded, MeshBooleanOp, MeshData, MeshModeler, MeshModelerCapabilities,
    MeshOperation, MeshOperationFamily, MeshOutcome, MeshRepair, MeshRepairMode, MeshRequest,
    MeshResult, MeshTopology, MeshUnsupportedReason, MeshWindingRule,
};
use manifold_rust::manifold::Manifold;
use manifold_rust::types::{BooleanEngine, Error as KernelError, MeshGL64, OpType, WindingRule};

mod boolean_with_cancel;
mod type_key;
#[cfg(target_arch = "wasm32")]
pub(crate) use boolean_with_cancel::{boolean_with_cancel, repair_with_cancel};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use boolean_with_cancel::{boolean_with_cancel, repair_with_cancel, DoneGuard};
pub(crate) use boolean_with_cancel::{failed, unsupported};
#[cfg(test)]
pub(crate) use type_key::volume_of;
pub(crate) use type_key::{
    boolean, import_mesh, mesh_from_kernel, op_type, repair, status_outcome, to_kernel_mesh,
    winding_rule, KernelRun,
};
pub use type_key::{declared_capabilities, ManifoldMeshModeler, TYPE_KEY, UPSTREAM_VERSION};
