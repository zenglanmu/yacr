#![allow(unused_imports, unused_macros)]
use super::*;

impl MeshJobManager {
    pub(crate) fn new(document: DocumentId) -> Self {
        MeshJobManager {
            current: None,
            generation: 0,
            document,
        }
    }

    pub(crate) fn current_stamp(&self) -> TaskStamp {
        TaskStamp::new(self.document, self.generation)
    }

    pub(crate) fn is_running(&self) -> bool {
        self.current.is_some()
    }

    /// Start a mesh job, superseding any running one.
    ///
    /// Native hosts run the frozen plan on a worker thread and keep the owner
    /// tick responsive. `dom-canvas` has no thread: the wasm build runs the same
    /// plan **inline** on the session thread, bounded by
    /// [`MESH_SYNC_MAX_TRIANGLES`] and the stable `mesh.sync_budget` refusal.
    /// That exception is deliberate (ADR-0061): there is no mid-call cancel and
    /// the page is blocked while the kernel runs.
    pub(crate) fn start(
        &mut self,
        plan: MeshJobPlan,
        modeler: Arc<dyn MeshModeler>,
    ) -> CadResult<TaskStamp> {
        #[cfg(target_arch = "wasm32")]
        {
            // Before superseding anything: an oversized synchronous job is
            // refused by name, leaving the previous job (if any) untouched.
            if let Some(error) = sync_budget_refusal(&plan) {
                return Err(error);
            }
            self.start_inline(plan, modeler)
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.cancel_current();
            self.document = plan.document;
            self.generation = next_generation();
            let stamp = self.current_stamp();

            let cancel = CancellationToken::default();
            let (result_tx, result_rx) = mpsc::channel();
            let worker_plan = Arc::new(plan);
            let worker_cancel = cancel.clone();
            let worker_stamp = stamp.clone();
            let spawned = std::thread::Builder::new()
                .name(format!("yacr-mesh-job-{}", stamp.generation))
                .spawn({
                    let plan = worker_plan.clone();
                    move || {
                        let cancelled = {
                            let token = worker_cancel.clone();
                            move || token.is_cancelled()
                        };
                        let terminal = run_job(&plan, modeler.as_ref(), &worker_stamp, &cancelled);
                        let _ = result_tx.send(terminal);
                    }
                });
            let handle = match spawned {
                Ok(handle) => Some(handle),
                Err(error) => {
                    return Err(CadError::ResourceMissing(format!(
                        "mesh.worker_spawn_failed: could not start the mesh worker: {error}"
                    )));
                }
            };

            self.current = Some(MeshJob {
                stamp,
                cancel,
                plan: worker_plan,
                result: result_rx,
                handle,
                consumed: false,
            });
            Ok(self.current_stamp())
        }
    }

    /// Run one frozen plan on the current thread (`dom-canvas` / contract test).
    ///
    /// The terminal value goes into the same channel the worker path uses, so
    /// `poll` keeps the existing cancellation/staleness checks and the host keeps
    /// the one-transaction commit. There is no watcher thread: the kernel sees a
    /// cancellation token only before and after the call.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn start_inline(
        &mut self,
        plan: MeshJobPlan,
        modeler: Arc<dyn MeshModeler>,
    ) -> CadResult<TaskStamp> {
        self.cancel_current();
        self.document = plan.document;
        self.generation = next_generation();
        let stamp = self.current_stamp();

        let cancel = CancellationToken::default();
        let (result_tx, result_rx) = mpsc::channel();
        let worker_plan = Arc::new(plan);
        let worker_cancel = cancel.clone();
        let cancelled = move || worker_cancel.is_cancelled();
        let terminal = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_job(&worker_plan, modeler.as_ref(), &stamp, &cancelled)
        }))
        .unwrap_or_else(|_| Terminal::Failed(worker_panicked()));
        let _ = result_tx.send(terminal);

        self.current = Some(MeshJob {
            stamp,
            cancel,
            plan: worker_plan,
            result: result_rx,
            handle: None,
            consumed: false,
        });
        Ok(self.current_stamp())
    }

    pub(crate) fn poll(&mut self) -> MeshJobTake {
        let current = self.current_stamp();
        let Some(mut job) = self.current.take() else {
            return MeshJobTake::Idle;
        };
        let plan = job.plan().clone();
        match job.try_take(&current) {
            Ok(None) => {
                self.current = Some(job);
                MeshJobTake::Running
            }
            Ok(Some(Terminal::Product {
                mesh,
                topology,
                second,
                repair,
                diagnostics,
            })) => MeshJobTake::Done {
                plan,
                mesh,
                topology,
                second,
                repair,
                diagnostics,
            },
            Ok(Some(Terminal::Failed(error))) => MeshJobTake::Failed(error),
            Err(CadError::Cancelled) => MeshJobTake::Cancelled,
            Err(CadError::StaleResult) => MeshJobTake::Stale,
            Err(error) => MeshJobTake::Failed(error),
        }
    }

    pub(crate) fn request_cancel(&self) {
        if let Some(job) = self.current.as_ref() {
            job.cancel();
        }
    }

    pub(crate) fn cancel(&mut self) {
        self.cancel_current();
    }

    fn cancel_current(&mut self) {
        if let Some(job) = self.current.take() {
            job.cancel();
            drop(job);
        }
    }
}
/// Run one frozen plan through the mesh seam.
pub(crate) fn run_job(
    plan: &MeshJobPlan,
    modeler: &dyn MeshModeler,
    stamp: &TaskStamp,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Terminal {
    match plan.kind {
        MeshJobKind::Boolean(op) => run_boolean(plan, op, modeler, stamp, cancelled),
        // Trim is the same subtract fold; the commit keeps the cutters.
        MeshJobKind::Trim => run_boolean(plan, MeshBooleanOp::Subtract, modeler, stamp, cancelled),
        MeshJobKind::Split => run_split(plan, modeler, stamp, cancelled),
        MeshJobKind::Repair { mode, rule } => {
            run_repair(plan, mode, rule, modeler, stamp, cancelled)
        }
    }
}
/// Fold a boolean left; `SUBTRACT` keeps the first operand as the minuend.
pub(crate) fn run_boolean(
    plan: &MeshJobPlan,
    op: MeshBooleanOp,
    modeler: &dyn MeshModeler,
    stamp: &TaskStamp,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Terminal {
    if plan.operands.len() < 2 {
        return Terminal::Failed(CadError::Invariant(
            "mesh.boolean_invalid_plan: a mesh boolean needs at least two operands".into(),
        ));
    }
    // Derive each operand's neutral view lazily on the worker: only the
    // accumulator and the current right operand are alive at once. The first
    // mesh is moved into the accumulator instead of cloned.
    let mut operands = plan.operands.iter();
    let Some(first) = operands.next() else {
        return Terminal::Failed(CadError::Invariant(
            "mesh.boolean_invalid_plan: a mesh boolean needs at least two operands".into(),
        ));
    };
    let Some(mut accumulated) = first.mesh() else {
        return Terminal::Failed(CadError::Invariant(
            "mesh.boolean_invalid_plan: a frozen operand is no longer a mesh".into(),
        ));
    };
    let mut diagnostics = Vec::new();
    for operand in operands {
        if cancelled() {
            return Terminal::Failed(CadError::Cancelled);
        }
        let Some(mesh) = operand.mesh() else {
            return Terminal::Failed(CadError::Invariant(
                "mesh.boolean_invalid_plan: a frozen operand is no longer a mesh".into(),
            ));
        };
        match boolean_product(modeler, op, &accumulated, &mesh, stamp, cancelled) {
            Ok((mesh, notes)) => {
                accumulated = mesh;
                diagnostics.extend(notes);
            }
            Err(error) => return Terminal::Failed(error),
        }
    }
    if cancelled() {
        return Terminal::Failed(CadError::Cancelled);
    }
    finish_product(accumulated, None, diagnostics)
}
/// Repair one closed mesh. The seam's answer is `Partial` by contract, and the
/// product is still a mesh (never exact B-rep).
pub(crate) fn run_repair(
    plan: &MeshJobPlan,
    mode: MeshRepairMode,
    rule: MeshWindingRule,
    modeler: &dyn MeshModeler,
    stamp: &TaskStamp,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Terminal {
    let Some(operand) = plan.operands.first() else {
        return Terminal::Failed(CadError::Invariant(
            "mesh.repair_invalid_plan: a repair needs exactly one mesh".into(),
        ));
    };
    if plan.operands.len() != 1 {
        return Terminal::Failed(CadError::Invariant(
            "mesh.repair_invalid_plan: a repair needs exactly one mesh".into(),
        ));
    }
    if cancelled() {
        return Terminal::Failed(CadError::Cancelled);
    }
    let Some(mesh) = operand.mesh() else {
        return Terminal::Failed(CadError::Invariant(
            "mesh.repair_invalid_plan: a frozen operand is no longer a mesh".into(),
        ));
    };
    let request = MeshRequest {
        stamp: stamp.clone(),
        operation: MeshOperation::Repair {
            mesh: &mesh,
            mode,
            rule,
        },
    };
    let result = match execute_mesh(modeler, &request, cancelled) {
        Ok(result) => result,
        Err(error) => return Terminal::Failed(error),
    };
    match result.outcome {
        MeshOutcome::Partial {
            mesh,
            repair,
            diagnostics,
        } => finish_product(mesh, Some(repair), diagnostics),
        MeshOutcome::Success { mesh, .. } => {
            // The seam's contract says a repair is always `Partial`; if an
            // implementation disagrees, the mesh is still usable but the report
            // is absent, so the host must not claim what was repaired.
            finish_product(mesh, None, Vec::new())
        }
        MeshOutcome::Unsupported { reason } => Terminal::Failed(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        MeshOutcome::Failed {
            diagnostics: failure,
        } => Terminal::Failed(CadError::Unsupported(format!(
            "mesh.repair_failed: {}",
            failure_message(&failure)
        ))),
    }
}
/// Run one boolean operation and map the kernel outcome to a mesh product.
///
/// Shared by the fold (`run_boolean`) and the split (union/subtract/intersect
/// against the cutter union), so every boolean answer is interpreted exactly
/// once.
pub(crate) fn boolean_product(
    modeler: &dyn MeshModeler,
    op: MeshBooleanOp,
    left: &MeshData,
    right: &MeshData,
    stamp: &TaskStamp,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<(MeshData, Vec<Diagnostic>), CadError> {
    let request = MeshRequest {
        stamp: stamp.clone(),
        operation: MeshOperation::Boolean { op, left, right },
    };
    let result = execute_mesh(modeler, &request, cancelled)?;
    match result.outcome {
        MeshOutcome::Success {
            mesh, diagnostics, ..
        } => Ok((mesh, diagnostics)),
        MeshOutcome::Partial { .. } => Err(CadError::Invariant(
            "mesh.boolean_unexpected_repair: the modeler answered a boolean with a repair product"
                .into(),
        )),
        MeshOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        MeshOutcome::Failed { diagnostics } => Err(CadError::Unsupported(format!(
            "mesh.boolean_failed: {}",
            failure_message(&diagnostics)
        ))),
    }
}
