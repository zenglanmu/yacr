//! P-MESH-1a/1b command contracts: operand classification and job start.
//!
//! A fake [`MeshModeler`] stands in for the kernel (`cad-app` links no mesh
//! kernel), exactly like `tests::drawing::solids_bool` does for exact booleans.
//! The worker is real (thread + cancellation token); the commit path is covered
//! by `host::tests::mesh_jobs`.
//!
//! Every refusal here happens **before** the job starts, so the drawing, its
//! revision, the id allocator and history stay untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tasks::MeshJobTake;
use cad_kernel_adapter::{
    codes, inspect_topology_welded, MeshBooleanOp, MeshData, MeshModeler, MeshModelerCapabilities,
    MeshOperation, MeshOutcome, MeshRepair, MeshRequest, MeshResult, MeshTopology,
};
use std::sync::{Arc, Mutex};

mod fake_mesh_modeler;
mod mesh_jobs_and_exact_booleans_mutually_exclude;
mod split_solid_starts_one_job_and_produces_two_prod;
pub(crate) use fake_mesh_modeler::{
    a_carrier_without_a_mesh_modeler_refuses_by_name,
    an_open_mesh_refusal_is_reported_by_the_worker, app_with_entities, app_with_meshes,
    attach_modeler, cube_data, cube_mesh, domain_mesh, entity_count, exact_entity, invalid_text,
    mesh_entity, meshrepair_needs_exactly_one_mesh, meshrepair_refuses_a_non_mesh_row,
    mixed_exact_and_mesh_operands_refuse_by_class, p, select,
    union_of_two_meshes_starts_a_mesh_boolean_job, unsupported_text, FakeMeshModeler,
};
pub(crate) use mesh_jobs_and_exact_booleans_mutually_exclude::{
    mesh_jobs_and_exact_booleans_mutually_exclude, open_mesh_entity,
    outer_shell_needs_two_bodies_and_writes_nothing_without_one,
    outer_shell_refuses_an_exact_solid_operand_by_name,
    outer_shell_refuses_an_open_shell_before_the_kernel,
    outer_shell_refuses_without_a_mesh_modeler_and_over_budget,
    outer_shell_starts_one_union_job_over_two_closed_meshes,
    trim_solid_refuses_invalid_operands_before_the_kernel,
    trim_solid_refuses_without_a_modeler_and_over_budget,
    trim_solid_starts_one_subtract_job_and_keeps_the_cutters, StubSolidModeler,
};
pub(crate) use split_solid_starts_one_job_and_produces_two_prod::{
    split_solid_refuses_invalid_operands_before_the_kernel,
    split_solid_refuses_without_a_modeler_and_over_budget,
    split_solid_starts_one_job_and_produces_two_products,
};
