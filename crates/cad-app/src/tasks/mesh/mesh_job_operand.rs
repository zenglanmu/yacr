#![allow(unused_imports, unused_macros)]
use super::*;

/// One operand as it existed when the mesh command started.
///
/// The frozen row is **moved** into the plan, never cloned: `DbEntity` carries
/// the source mesh, so a clone here would duplicate every vertex/triangle on
/// the command thread before the worker even starts. The neutral
/// [`MeshData`](cad_kernel_adapter::MeshData) view is derived once inside the
/// worker ([`Self::mesh`]); the same row is the exact snapshot the host compares
/// before publishing.
#[derive(Debug)]
pub(crate) struct MeshJobOperand {
    pub(crate) id: EntityId,
    pub(crate) revision: Revision,
    /// The immutable row the host compares before publishing.
    pub(crate) snapshot: DbEntity,
}
impl MeshJobOperand {
    /// Take ownership of one validated mesh row (no geometry clone).
    pub(crate) fn new(entity: DbEntity) -> Self {
        MeshJobOperand {
            id: entity.id,
            revision: entity.object.revision,
            snapshot: entity,
        }
    }

    /// The neutral triangle data handed to the kernel, derived on the worker.
    ///
    /// The caller validated the row before starting the job; `None` here means
    /// the frozen plan no longer describes a mesh and is an invariant failure,
    /// never a silent success.
    pub(crate) fn mesh(&self) -> Option<MeshData> {
        mesh_operand_data(&self.snapshot)
    }

    /// Vertex/triangle counts without copying the buffers.
    ///
    /// Used by the dom-canvas synchronous budget, which runs on the command
    /// thread and must not clone a whole mesh just to size it.
    #[cfg(any(target_arch = "wasm32", test))]
    fn geometry_counts(&self) -> (usize, usize) {
        mesh_geometry(&self.snapshot)
            .map(|mesh| (mesh.vertices.len(), mesh.triangles.len()))
            .unwrap_or((0, 0))
    }
}
/// The domain mesh behind a mesh-ish row, or `None`.
///
/// This accepts the two shapes the importers actually produce:
///
/// * `SemanticGeometry::Mesh` (STL/OBJ/PLY/OFF and any `.ymodel` mesh row);
/// * `Body3d { kind: Unknown, exact: Unavailable }` whose display mesh is the
///   only geometry (the SKP preview body, ADR-0049).
///
/// A `Sheet`/`Wire` body, or a body with exact geometry, is **not** a mesh
/// operand: a sheet has no volume and an exact body must go through the solid
/// seam, never be silently tessellated.
pub(crate) fn mesh_geometry(entity: &DbEntity) -> Option<&cad_domain::Mesh> {
    match &entity.geometry {
        SemanticGeometry::Mesh(mesh) if !mesh.triangles.is_empty() && !mesh.vertices.is_empty() => {
            Some(mesh)
        }
        SemanticGeometry::Body3d(body)
            if body.kind == BodyKind::Unknown
                && body.exact_brep().is_none()
                && !body.display.mesh.triangles.is_empty()
                && !body.display.mesh.vertices.is_empty() =>
        {
            Some(&body.display.mesh)
        }
        _ => None,
    }
}
/// The neutral triangle view of a mesh-ish row, or `None`.
///
/// The worker calls this once per operand; the buffers are copied into the
/// kernel-neutral `MeshData` only here, never on the command thread.
pub(crate) fn mesh_operand_data(entity: &DbEntity) -> Option<MeshData> {
    mesh_geometry(entity)
        .map(|mesh| MeshData::from_parts(mesh.vertices.clone(), mesh.triangles.clone()))
}
/// Whether this row is a mesh operand, without copying its geometry.
///
/// Classification runs on the command thread; building [`MeshData`] here would
/// clone the whole vertex/triangle buffers just to answer a yes/no question.
pub(crate) fn is_mesh_operand(entity: &DbEntity) -> bool {
    mesh_geometry(entity).is_some()
}
/// What the worker should compute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MeshJobKind {
    /// Union/subtract/intersect of two or more closed meshes.
    Boolean(MeshBooleanOp),
    /// Orientation or winding-number rebuild of one closed mesh.
    Repair {
        mode: MeshRepairMode,
        rule: MeshWindingRule,
    },
    /// SketchUp Solid Tools **Split**: cut the target (operand 0) by the union
    /// of the cutters (operands 1..), producing an **outside** and an **inside**
    /// piece; every cutter row is kept untouched.
    Split,
    /// SketchUp Solid Tools **Trim**: subtract the cutters (operands 1..) from
    /// the target (operand 0) and keep every cutter row untouched.
    ///
    /// The kernel operation is the same subtract fold as `Boolean(Subtract)`;
    /// only the commit differs (it deletes the target alone and keeps the
    /// cutters), so the kind is the single authority for both halves.
    Trim,
}
impl MeshJobKind {
    /// The stable lower-case tag used in a diagnostic/code prefix.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            MeshJobKind::Boolean(op) => op.as_str(),
            MeshJobKind::Repair { mode, .. } => mode.as_str(),
            MeshJobKind::Split => "split",
            MeshJobKind::Trim => "trim",
        }
    }
}
/// Everything the worker needs, frozen before the job starts.
///
/// Deliberately not `Clone`: the plan owns the only frozen copies of the
/// operand rows, and the manager shares the plan itself through `Arc`. Cloning
/// it would duplicate every operand's geometry.
#[derive(Debug)]
pub(crate) struct MeshJobPlan {
    pub(crate) document: DocumentId,
    pub(crate) kind: MeshJobKind,
    pub(crate) layer: LayerId,
    pub(crate) space: SpaceId,
    pub(crate) draw_order: i64,
    /// A boolean carries two or more; a repair carries exactly one.
    pub(crate) operands: Vec<MeshJobOperand>,
}
/// The largest total operand triangle count a **synchronous** dom-canvas mesh
/// job may carry.
///
/// `dom-canvas` has no worker thread, so the kernel runs inline on the session
/// thread and blocks the page for the whole call. This cap is a **liveness
/// guard**, not a performance target or a claim that a job at the limit is
/// fast: it refuses inputs that are obviously too large to finish inside an
/// interactive stall, with the stable `mesh.sync_budget` marker. The number is
/// deliberately conservative and may be raised only with measured browser
/// evidence (ADR-0061, dom-canvas exception).
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) const MESH_SYNC_MAX_TRIANGLES: usize = 200_000;
/// The stable refusal when a synchronous dom-canvas mesh job is over budget.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) const MESH_SYNC_BUDGET: &str = "mesh.sync_budget";
/// Refuse a dom-canvas mesh job whose frozen operands exceed the synchronous
/// budget.
///
/// Reads the rows in place (`geometry_counts` does not clone) because this runs
/// on the command thread. Oversized work is a named refusal before the kernel
/// is called, never a page that hangs until the browser kills it.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn sync_budget_refusal(plan: &MeshJobPlan) -> Option<CadError> {
    let mut vertices = 0usize;
    let mut triangles = 0usize;
    for operand in &plan.operands {
        let (operand_vertices, operand_triangles) = operand.geometry_counts();
        vertices = vertices.saturating_add(operand_vertices);
        triangles = triangles.saturating_add(operand_triangles);
    }
    if triangles <= MESH_SYNC_MAX_TRIANGLES {
        return None;
    }
    Some(CadError::Unsupported(format!(
        "{MESH_SYNC_BUDGET}: the selected meshes total {triangles} triangles \
         ({vertices} vertices); the synchronous dom-canvas kernel accepts at most \
         {MESH_SYNC_MAX_TRIANGLES} triangles. Split the operands or use a native carrier."
    )))
}
/// How the worker reached its terminal state.
pub(crate) enum Terminal {
    Product {
        mesh: MeshData,
        topology: MeshTopologyReport,
        /// The **inside** piece of a split (`Some`); `None` for every other job.
        /// Boxed: a second mesh product would otherwise dominate this enum.
        second: Option<Box<(MeshData, MeshTopologyReport)>>,
        repair: Option<MeshRepair>,
        diagnostics: Vec<Diagnostic>,
    },
    Failed(CadError),
}
pub(crate) fn next_generation() -> u64 {
    super::super::next_generation()
}
/// The stable prefix of the "worker stopped without a result" refusal.
pub const MESH_JOB_WORKER_PANICKED: &str = "mesh.worker_panicked";
pub(crate) fn worker_panicked() -> CadError {
    CadError::Invariant(format!(
        "{MESH_JOB_WORKER_PANICKED}: the mesh worker stopped without a result; the drawing is unchanged"
    ))
}
/// One running (or finished) background mesh job.
pub(crate) struct MeshJob {
    pub(crate) stamp: TaskStamp,
    pub(crate) cancel: CancellationToken,
    pub(crate) plan: Arc<MeshJobPlan>,
    pub(crate) result: Receiver<Terminal>,
    pub(crate) handle: Option<JoinHandle<()>>,
    pub(crate) consumed: bool,
}
impl MeshJob {
    pub(crate) fn plan(&self) -> &Arc<MeshJobPlan> {
        &self.plan
    }

    pub(crate) fn cancel(&self) {
        self.cancel.cancel();
    }

    pub(crate) fn try_take(&mut self, current: &TaskStamp) -> CadResult<Option<Terminal>> {
        if self.consumed {
            return Ok(None);
        }
        match self.result.try_recv() {
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => {
                // A disconnect without a value means the worker panicked; it is
                // never reported as a user cancel. A requested cancel is only a
                // cancel when the thread really exited with a value.
                self.consumed = true;
                self.join()?;
                if self.cancel.is_cancelled() {
                    Err(CadError::Cancelled)
                } else {
                    Err(worker_panicked())
                }
            }
            Ok(terminal) => {
                self.consumed = true;
                self.join()?;
                if self.cancel.is_cancelled() {
                    return Err(CadError::Cancelled);
                }
                if current != &self.stamp {
                    return Err(CadError::StaleResult);
                }
                Ok(Some(terminal))
            }
        }
    }

    fn join(&mut self) -> CadResult<()> {
        let Some(handle) = self.handle.take() else {
            return Ok(());
        };
        handle.join().map_err(|_| worker_panicked())
    }
}
impl Drop for MeshJob {
    fn drop(&mut self) {
        if !self.consumed {
            self.cancel();
        }
        if self.handle.as_ref().is_some_and(JoinHandle::is_finished) {
            let _ = self.join();
        }
    }
}
/// The terminal (or still-running) state of one manager poll.
#[derive(Debug)]
pub(crate) enum MeshJobTake {
    Idle,
    Running,
    Done {
        plan: Arc<MeshJobPlan>,
        mesh: MeshData,
        topology: MeshTopologyReport,
        /// The inside piece of a split, or `None` for a single-product job.
        second: Option<Box<(MeshData, MeshTopologyReport)>>,
        /// Present for a repair product (`Partial`); `None` for a boolean.
        repair: Option<MeshRepair>,
        diagnostics: Vec<Diagnostic>,
    },
    Cancelled,
    Stale,
    Failed(CadError),
}
/// Owns the single current background mesh job for one controller.
pub(crate) struct MeshJobManager {
    pub(crate) current: Option<MeshJob>,
    pub(crate) generation: u64,
    pub(crate) document: DocumentId,
}
