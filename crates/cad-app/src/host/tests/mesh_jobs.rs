//! P-MESH-1a/1b host commit: the background mesh job publishes once.
//!
//! These contracts drive the real worker (thread + cancellation token) with a
//! fake mesh modeler, then commit through the real `HostController` poll path:
//! one transaction, one undo step, operands gone, the product stored as a mesh
//! (never `Body3d { Solid, Exact }`). The real kernel is exercised by
//! `cad-kernel-manifold` and `cad-cli-tools/tests/mesh_real_samples.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::host::MeshJobPoll;
use crate::tasks::{MeshJobKind, MeshJobOperand, MeshJobPlan};
use crate::{CommandId, CommandPayload};
use cad_kernel_adapter::{
    codes, inspect_topology_welded, MeshBooleanOp, MeshData, MeshModeler, MeshModelerCapabilities,
    MeshOperation, MeshOutcome, MeshRepair, MeshRepairMode, MeshRequest, MeshResult,
    MeshWindingRule,
};
use std::sync::Arc;

mod fake_mesh_modeler;
mod outer_shell_commits_one_mesh_row_and_one_undo_st;
pub(crate) use fake_mesh_modeler::{
    a_cancelled_mesh_job_never_publishes, a_mesh_boolean_commits_one_mesh_row_and_one_undo_step,
    a_mesh_repair_commits_a_closed_mesh_and_reports_partial,
    an_edited_operand_discards_the_mesh_result_as_stale, an_open_mesh_refusal_publishes_nothing,
    controller_with, cube_data, drawing_with, entity, entity_count, p, plan, revision, undo_depth,
    wait, FakeMeshModeler,
};
pub(crate) use outer_shell_commits_one_mesh_row_and_one_undo_st::{
    outer_shell_commits_one_mesh_row_and_one_undo_step_through_the_command,
    split_solid_commits_two_pieces_and_keeps_the_cutter,
    trim_solid_keeps_the_cutter_and_replaces_only_the_target,
};
