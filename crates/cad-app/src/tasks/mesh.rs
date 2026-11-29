//! P-MESH-1a/1b: one mesh job for mesh booleans and mesh repair.
//!
//! The shape mirrors [`super::solid::SolidBooleanManager`] exactly: one current
//! job per controller, a frozen plan, a live cancellation token, and a terminal
//! value that only publishes when its [`TaskStamp`] is still current. The
//! difference is what crosses the execution boundary:
//!
//! * the kernel seam is [`cad_kernel_adapter::MeshModeler`] (never
//!   `SolidModeler`), so the result is always a triangle mesh;
//! * the product is **not** exact B-rep geometry and the host never stores it as
//!   `Body3d { Solid, Exact }` (ADR-0061 D4);
//! * a boolean and a repair share this one slot, so the two mesh operations can
//!   never run at once and a document replacement/close aborts both.
//!
//! Native hosts run the frozen plan on a worker thread. `dom-canvas` has no OS
//! thread, so its wasm build runs the same plan **inline on the session thread**
//! (the deliberate ADR-0061 exception): the UI is blocked for the call, there is
//! no mid-call cancellation, and oversized operands are refused by
//! [`sync_budget_refusal`] before the kernel starts.
//!
//! The worker (or the synchronous wasm call) owns an immutable snapshot of every
//! operand. The host re-checks the exact rows (revision **and** full entity)
//! before committing, so an edit made while the job ran discards the result
//! instead of deleting newer geometry. A cancelled or superseded result never
//! touches `cad-db`.

#![allow(unused_imports, unused_macros)]
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread::JoinHandle;

use cad_db::DbEntity;
use cad_domain::{
    BodyKind, CadError, CadResult, Diagnostic, DocumentId, EntityId, LayerId, Revision,
    SemanticGeometry, SpaceId, TaskStamp,
};
use cad_kernel_adapter::{
    codes, execute_mesh, MeshBooleanOp, MeshData, MeshModeler, MeshOperation, MeshOutcome,
    MeshRepair, MeshRepairMode, MeshRequest, MeshTopology, MeshTopologyReport, MeshWindingRule,
};

use cad_platform::CancellationToken;

#[cfg(test)]
mod tests {
    use super::*;
    use cad_db::DbObject;
    use cad_domain::{Mesh, ObjectId, Point3};

    fn plan_with_triangles(triangles: usize) -> MeshJobPlan {
        let entity = DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbSubDMesh".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Mesh(Mesh {
                vertices: vec![Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                }],
                triangles: vec![[0, 0, 0]; triangles],
                ..Default::default()
            }),
            draw_order: 0,
        };
        MeshJobPlan {
            document: DocumentId(1),
            kind: MeshJobKind::Repair {
                mode: MeshRepairMode::Orientation,
                rule: MeshWindingRule::Positive,
            },
            layer: LayerId(0),
            space: SpaceId::Model,
            draw_order: 0,
            operands: vec![MeshJobOperand::new(entity)],
        }
    }

    #[test]
    fn the_sync_budget_refuses_only_above_its_triangle_limit() {
        assert!(sync_budget_refusal(&plan_with_triangles(MESH_SYNC_MAX_TRIANGLES)).is_none());

        let over = plan_with_triangles(MESH_SYNC_MAX_TRIANGLES + 1);
        match sync_budget_refusal(&over) {
            Some(CadError::Unsupported(text)) => {
                assert!(text.contains(MESH_SYNC_BUDGET), "{text}");
                assert!(text.contains(&(MESH_SYNC_MAX_TRIANGLES + 1).to_string()));
                assert!(text.contains(&MESH_SYNC_MAX_TRIANGLES.to_string()));
            }
            other => panic!("expected a named sync-budget refusal, got {other:?}"),
        }
    }

    /// A modeler that always refuses, so the inline path can be exercised
    /// without a kernel (the terminal mapping is the contract under test).
    struct RefusingModeler;

    impl MeshModeler for RefusingModeler {
        fn registration(&self) -> cad_domain::Registration {
            cad_domain::Registration {
                type_key: "test.refusing-mesh".into(),
                version: 1,
                priority: 1,
                entity_types: Vec::new(),
                capabilities: Vec::new(),
            }
        }

        fn capabilities(&self) -> cad_kernel_adapter::MeshModelerCapabilities {
            cad_kernel_adapter::MeshModelerCapabilities::all()
        }

        fn execute(
            &self,
            request: &MeshRequest<'_>,
            _cancelled: &(dyn Fn() -> bool + Sync),
        ) -> CadResult<cad_kernel_adapter::MeshResult> {
            Ok(cad_kernel_adapter::MeshResult {
                stamp: request.stamp.clone(),
                outcome: MeshOutcome::Unsupported {
                    reason: cad_kernel_adapter::MeshUnsupportedReason {
                        code: "mesh.test_refusal",
                        operation: request.operation.family(),
                        detail: "the refusing modeler never computes".into(),
                    },
                },
            })
        }
    }

    #[test]
    fn the_inline_path_feeds_the_existing_poll_contract() {
        let mut manager = MeshJobManager::new(DocumentId(1));
        let stamp = manager
            .start_inline(plan_with_triangles(1), Arc::new(RefusingModeler))
            .expect("the inline path must accept a valid plan");
        assert_eq!(stamp, manager.current_stamp());

        match manager.poll() {
            MeshJobTake::Failed(CadError::Unsupported(text)) => {
                assert!(text.contains("mesh.test_refusal"), "{text}");
            }
            other => panic!("expected the modeler refusal through poll, got {other:?}"),
        }
    }
}
mod mesh_job_operand;
pub(crate) mod new;
mod run_split;
pub use mesh_job_operand::MESH_JOB_WORKER_PANICKED;
pub(crate) use mesh_job_operand::{
    is_mesh_operand, mesh_geometry, mesh_operand_data, next_generation, worker_panicked, MeshJob,
    MeshJobKind, MeshJobManager, MeshJobOperand, MeshJobPlan, MeshJobTake, Terminal,
};
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use mesh_job_operand::{sync_budget_refusal, MESH_SYNC_BUDGET, MESH_SYNC_MAX_TRIANGLES};
pub(crate) use new::{boolean_product, run_boolean, run_job, run_repair};
pub(crate) use run_split::{
    closed_topology, failure_message, finish_product, finish_split, run_split,
};
