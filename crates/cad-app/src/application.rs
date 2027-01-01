//! Command dispatch and view/camera commands for [`Application`].
use super::*;
use crate::app_zoom::FitResult;

impl Application {
    pub fn new() -> Self {
        Application {
            workspace: Workspace::default(),
            history: BTreeMap::new(),
            measurement: MeasurementEngine::default(),
            query: QueryService::new(),
            sql_sessions: crate::sql::SqlSessions::default(),
            vendor_representations: None,
            // No kernel is linked here: a carrier injects its modeler (ADR-0036
            // phase C1). Without one every primitive command refuses by name.
            solid_modeler: None,
            // Likewise the display mesher (P2.1c part 1): without it a body keeps
            // the neutral tessellator and a NURBS face stays a missing face.
            solid_tessellator: None,
            // Adopted from the first plan's document at `start`.
            solid_booleans: crate::tasks::SolidBooleanManager::new(cad_domain::DocumentId(0)),
            // No mesh kernel is linked here either: a carrier injects its mesh
            // modeler (ADR-0061). Without one every mesh boolean/repair refuses
            // by name with `unsupported-runtime: mesh-modeler`.
            mesh_modeler: None,
            mesh_jobs: crate::tasks::MeshJobManager::new(cad_domain::DocumentId(0)),
            // One background MAKE2D job. It is document-neutral (it only reads a
            // snapshot and writes ordinary rows), so no kernel injection decides
            // whether the command exists.
            make2d_jobs: crate::app_make2d::Make2DManager::new(cad_domain::DocumentId(0)),
            // One background point-cloud decode/validate job for POINTCLOUDATTACH.
            point_cloud_attach_jobs: crate::tasks::PointCloudAttachManager::new(
                cad_domain::DocumentId(0),
            ),
            // DRAWVIEW ROTATE records for DRAWMODELITEMS (persisted table).
            drawing_view_rotations: BTreeMap::new(),
            // VIEWBASE/VIEWPROJ records for VIEWUPDATE (persisted table).
            drawing_view_records: BTreeMap::new(),
            // Pending typed WBLOCK bytes for the session's host write.
            wblock_output: None,
            // Pending typed FLATSHOT EXPORT bytes for the session's host write.
            flatshot_output: None,
        }
    }

    /// Inject (or clear) the solid modeler this application uses.
    ///
    /// Carrier-owned composition: `cad-app` never builds a modeler, and the
    /// seam is trait-only so no kernel type crosses it. The host calls this once
    /// while wiring its session; `None` restores the honest
    /// `unsupported-runtime: solid-modeler` answer.
    pub fn set_solid_modeler(
        &mut self,
        modeler: Option<Arc<dyn cad_kernel_adapter::SolidModeler>>,
    ) {
        self.solid_modeler = modeler;
    }

    /// Start the controller's single background boolean (ADR-0036 phase C2).
    ///
    /// `Err` means the worker thread could not be created; the manager stays
    /// empty and nothing was written.
    pub(crate) fn start_solid_boolean(
        &mut self,
        plan: crate::tasks::SolidBooleanPlan,
        modeler: Arc<dyn cad_kernel_adapter::SolidModeler>,
    ) -> CadResult<()> {
        // A mesh job and an exact boolean share the one background slot from the
        // user's point of view; refuse rather than queue behind it.
        if self.mesh_jobs.is_running() {
            return Err(CadError::Unsupported(
                "solid.boolean_busy: a mesh operation is running; wait for it to settle before \
                 starting a solid boolean"
                    .into(),
            ));
        }
        // The display mesher rides along with the modeler: the worker tessellates
        // its own result, so the injected one (or `None`) must cross with it.
        let tessellator = self.solid_tessellator.clone();
        self.solid_booleans
            .start(plan, modeler, tessellator)
            .map(|_| ())
    }

    /// Whether a background solid boolean is currently running.
    ///
    /// The C1 primitive creates and the C3a body MASSPROP refuse while it is
    /// true: they call the same modeler synchronously, so sharing the kernel
    /// mutex would block the command thread instead of failing fast
    /// (`solid.boolean_busy` / `massprop.kernel_busy`).
    pub(crate) fn solid_boolean_running(&self) -> bool {
        self.solid_booleans.is_running()
    }

    /// Whether this carrier injected a solid modeler (ADR-0036 phase C1).
    ///
    /// The host uses it to fail a solid tool **at tool start**, before any
    /// click, instead of letting the user pick an edge on a carrier that can
    /// never chamfer it. The modeler itself stays private: callers only need to
    /// know whether the capability exists.
    pub fn has_solid_modeler(&self) -> bool {
        self.solid_modeler.is_some()
    }

    /// Inject (or clear) the solid tessellator this application draws bodies with.
    ///
    /// Carrier-owned composition, exactly like [`Self::set_solid_modeler`]: the
    /// seam is trait-only, so no kernel type crosses into `cad-app`. `None` (the
    /// default) keeps the neutral tessellator: a NURBS face is then reported as a
    /// missing face by name, never drawn falsely.
    pub fn set_solid_tessellator(
        &mut self,
        tessellator: Option<Arc<dyn cad_kernel_adapter::SolidTessellator>>,
    ) {
        self.solid_tessellator = tessellator;
    }

    /// Whether this carrier injected a display mesher (P2.1c part 1).
    pub fn has_solid_tessellator(&self) -> bool {
        self.solid_tessellator.is_some()
    }

    /// Take the background boolean's terminal state (never commits).
    pub(crate) fn poll_solid_boolean_take(&mut self) -> crate::tasks::SolidBooleanTake {
        self.solid_booleans.poll()
    }

    /// Ask a running boolean to stop at its next operation boundary; the slot is
    /// kept so the terminal `Cancelled` state is still observable.
    pub(crate) fn cancel_solid_boolean(&mut self) {
        self.solid_booleans.request_cancel();
    }

    /// Cancel and release a running boolean without a terminal report. Used when
    /// the document is replaced or closed: no later poll may publish it.
    pub(crate) fn abort_solid_boolean(&mut self) {
        self.solid_booleans.cancel();
    }

    /// Inject (or clear) the mesh modeler this application uses (ADR-0061).
    ///
    /// Carrier-owned composition, exactly like [`Self::set_solid_modeler`]:
    /// `cad-app` links no mesh kernel and the seam is trait-only, so no kernel
    /// type crosses into this crate. `None` restores the honest
    /// `unsupported-runtime: mesh-modeler` answer.
    pub fn set_mesh_modeler(&mut self, modeler: Option<Arc<dyn cad_kernel_adapter::MeshModeler>>) {
        self.mesh_modeler = modeler;
    }

    /// Whether this carrier injected a mesh modeler (ADR-0061).
    pub fn has_mesh_modeler(&self) -> bool {
        self.mesh_modeler.is_some()
    }

    /// Start the controller's single background mesh boolean/repair job.
    ///
    /// Mesh booleans and exact solid booleans mutually exclude each other: the
    /// two workers would otherwise compete for the same command surface and
    /// history ordering. A busy slot is a named refusal, not a queue.
    pub(crate) fn start_mesh_job(
        &mut self,
        plan: crate::tasks::MeshJobPlan,
        modeler: Arc<dyn cad_kernel_adapter::MeshModeler>,
    ) -> CadResult<()> {
        if self.solid_booleans.is_running() {
            return Err(CadError::Unsupported(
                "mesh.kernel_busy: a solid boolean is running; wait for it to settle before \
                 starting a mesh operation"
                    .into(),
            ));
        }
        self.mesh_jobs.start(plan, modeler).map(|_| ())
    }

    /// Whether a background mesh job is currently running.
    pub fn mesh_job_running(&self) -> bool {
        self.mesh_jobs.is_running()
    }

    /// Take the mesh job's terminal state (never commits).
    pub(crate) fn poll_mesh_job_take(&mut self) -> crate::tasks::MeshJobTake {
        self.mesh_jobs.poll()
    }

    /// Ask a running mesh job to stop; the slot is kept so the terminal
    /// `Cancelled` state stays observable.
    pub(crate) fn cancel_mesh_job(&mut self) {
        self.mesh_jobs.request_cancel();
    }

    /// Cancel and release a running mesh job without a terminal report. Used
    /// when the document is replaced or closed.
    pub(crate) fn abort_mesh_job(&mut self) {
        self.mesh_jobs.cancel();
    }

    /// Execute a command. This is the single entry point shared by UI and CLI.
    pub fn execute(
        &mut self,
        session: &mut SessionState,
        command: Command,
    ) -> CadResult<CommandOutcome> {
        session.authorize(command.id)?;
        if session.document != command.document {
            return Err(CadError::StaleResult);
        }
        // `HPGAPTOL` is a session value, but the dependent HATCH rebuild hook runs
        // inside `cad-db`'s shared write path. Mirror the current session value
        // onto the document drawing for this command so a boundary edit (MOVE,
        // STRETCH, grip, trim, parameter/constraint replay, ...) rebuilds a
        // bridged `LINE`/`ARC` chain with the same tolerance rule as creation;
        // `0` keeps the old no-bridge behaviour. The field is transient (never
        // serialized), so a document loaded/reopened starts at `0`.
        self.sync_hatch_gap_tolerance(command.document, session.hpgap_tol());
        // A continuous pan/orbit run keeps one view-history step until a
        // different command arrives. An explicitly bracketed gesture (the host's
        // `phase begin`…`end`, e.g. pinch) owns its boundary: its own Pan,
        // Orbit and Zoom sub-commands merge into the open step, and only an
        // unrelated command (or the explicit end / a cancel) closes it.
        // Everything else keeps the legacy rule: any command other than
        // Pan/Orbit closes the run, so VIEWBACK/VIEWFORWARD and discrete
        // zoom/standard views start from a clean boundary.
        let continuous = matches!(command.id, CommandId::Pan | CommandId::Orbit)
            || matches!(
                command.id,
                CommandId::Extended(
                    crate::ExtendedCommandId::ThreeDPan | crate::ExtendedCommandId::ThreeDOrbit
                )
            );
        if session.navigation_gesture_open() {
            // Only the continuous `ZoomAt` sample (a pinch's zoom half) belongs
            // to the gesture; a discrete `ZOOM PREVIOUS`/`ZOOM WINDOW`/... is an
            // unrelated command and closes the bracket like any other.
            let gesture_subcommand = continuous
                || (matches!(command.id, CommandId::Zoom)
                    && matches!(&command.payload, CommandPayload::ZoomAt { .. }));
            if !gesture_subcommand {
                session.end_navigation_gesture();
            }
        } else if !continuous {
            session.end_navigation_step();
        }
        // Cheap Arc snapshot of the pre-command drawing: used after a
        // successful command to report the dependent HATCH rebuild/loss
        // diagnostics (the database layer already performed the update inside
        // the command's own transaction).
        let before = self
            .workspace
            .documents
            .get(&command.document)
            .map(|document| document.drawing.clone());
        let mut outcome = if let Some(outcome) = self.dispatch_extended(session, &command)? {
            outcome
        } else if let Some(result) = self.dispatch_session_commands(session, &command)? {
            result
        } else if let Some(result) = self.dispatch_view_commands(session, &command)? {
            result
        } else if let Some(result) = self.dispatch_edit_commands(session, &command)? {
            result
        } else {
            return Err(CadError::Invariant(format!(
                "unhandled command {:?}",
                command.id
            )));
        };
        if !matches!(command.id, CommandId::Undo | CommandId::Redo) {
            if let (Some(before), Some(document)) =
                (before, self.workspace.documents.get(&command.document))
            {
                crate::app_drawing::hatch_rebind::extend_outcome_diagnostics(
                    before.as_ref(),
                    document.drawing.as_ref(),
                    &mut outcome,
                );
                crate::app_drawing::dimension_rebind::extend_outcome_diagnostics(
                    before.as_ref(),
                    document.drawing.as_ref(),
                    &mut outcome,
                );
            }
        }
        Ok(outcome)
    }

    /// Mirror the session `HPGAPTOL` onto the drawing's transient
    /// `hatch_gap_tolerance` field when it differs (a no-op for the default `0`).
    ///
    /// The field is command input for the `cad-db` HATCH rebuild hook, not
    /// document state; it is only set when the value actually changes, so the
    /// `Arc` is not cloned per command in the common case.
    pub(crate) fn sync_hatch_gap_tolerance(&mut self, document: DocumentId, tolerance: f64) {
        let stored = self
            .workspace
            .documents
            .get(&document)
            .map(|document| document.drawing.hatch_gap_tolerance());
        if stored == Some(tolerance) {
            return;
        }
        if let Some(document) = self.workspace.documents.get_mut(&document) {
            std::sync::Arc::make_mut(&mut document.drawing).set_hatch_gap_tolerance(tolerance);
        }
    }
}

// The view/camera half of `Application` (2026-11-12): split out so this file
// stays inside the 1000-line code gate. The inherent impl is unchanged.
#[path = "application_view.rs"]
mod view;

#[path = "application_edit_dispatch.rs"]
mod edit_dispatch;
#[path = "application_session_dispatch.rs"]
mod session_dispatch;
#[path = "application_view_dispatch.rs"]
mod view_dispatch;
