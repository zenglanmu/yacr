//! `MAKE2D`: a static 2D projection of the model with hidden-line removal.
//!
//! The command is domain-neutral on purpose: it reads only `cad-db` model-space
//! geometry, so the concept, mechanical and BIM profiles all reach the same
//! implementation through one [`CommandId`]. It writes ordinary flat `Polyline`
//! rows to model space, which means the result is saved in the `.ymodel`,
//! undoable as one step and usable by every carrier without a second format.
//!
//! # Background job
//!
//! A real model can make this expensive: the 38 MB RVT sample used for the
//! 2026-12-05 report spent ~2.2 s collecting 3.5 M display triangles and ~99 s
//! classifying 2.2 M candidate edges. The command therefore only validates the
//! request and starts one background job ([`job`]); the owner tick polls it,
//! exposes live progress through `cad_status.make2dProgress` and commits the
//! finished product in one transaction. Native hosts use a worker thread;
//! `dom-canvas` runs the same job inline because wasm has no OS thread.
//!
//! # What it does
//!
//! * orthographic projection along `TOP`, `BOTTOM`, `FRONT`, `BACK`, `RIGHT` or
//!   `LEFT`;
//! * optional cut at a world coordinate on the view axis, which removes the
//!   material between the viewer and the cut and writes the section boundary on
//!   its own layer; if no coordinate is given, an active document section plane
//!   aligned with the view is used automatically;
//! * visible and (optionally) hidden lines on separate layers, resolved by a
//!   tessellation-based hidden-line pass over the stored display triangles.
//!
//! # Explicit boundaries
//!
//! This is not an exact B-rep hidden-line algorithm: the occlusion surface is
//! the stored display tessellation, and visibility boundaries are sampled at a
//! bounded paper step. Smooth-surface silhouettes are therefore as accurate as
//! the tessellator that produced the body. `INSERT` block references are not
//! traversed (their model-space triangles are not expanded here); the result is
//! a static copy with no associative update.

mod commit;
mod compute;
pub(crate) mod geom;
pub(crate) mod hlr;
mod job;
#[cfg(test)]
mod tests;

use crate::*;

use cad_domain::{CadResult, Diagnostic};

pub(crate) use commit::Make2DCommit;
pub(crate) use job::{Make2DManager, Make2DPlan, Make2DProduct, Make2DTake};
pub use job::{Make2DPhase, Make2DProgressSnapshot, MAKE2D_WORKER_PANICKED};

/// One `MAKE2D` request.
#[derive(Debug, Clone, PartialEq)]
pub struct Make2DInput {
    /// `TOP`, `BOTTOM`, `FRONT`, `BACK`, `RIGHT` or `LEFT`.
    pub direction: String,
    /// World coordinate on the view axis; `None` uses an active aligned section
    /// plane, else no cut.
    pub cut: Option<f64>,
    /// Whether the hidden-line layer is written.
    pub hidden: bool,
}

impl Default for Make2DInput {
    fn default() -> Self {
        Make2DInput {
            direction: "TOP".into(),
            cut: None,
            hidden: false,
        }
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    /// `MAKE2D [TOP|BOTTOM|FRONT|BACK|RIGHT|LEFT] [CUT <coordinate>]
    /// [VISIBLE|HIDDEN|BOTH]`: start one static 2D projection.
    pub(crate) fn make_2d(
        &mut self,
        _session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Make2D(input) => input.clone(),
            CommandPayload::None => Make2DInput::default(),
            _ => {
                return Err(invalid(
                    "make2d.payload",
                    "MAKE2D takes a Make2D { direction, cut, hidden } payload",
                ))
            }
        };
        let direction = input.direction.trim().to_ascii_uppercase();
        if geom::ViewAxes::from_direction(&direction).is_none() {
            return Err(invalid(
                "make2d.direction",
                format!(
                    "MAKE2D supports TOP, BOTTOM, FRONT, BACK, RIGHT and LEFT; got {}",
                    input.direction
                ),
            ));
        }
        if input.cut.is_some_and(|cut| !cut.is_finite()) {
            return Err(invalid("make2d.cut", "the cut coordinate must be finite"));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        if !compute::has_projectable_geometry(&drawing) {
            return Err(invalid(
                "make2d.empty",
                "MAKE2D needs model-space display triangles or curves",
            ));
        }
        let scene = drawing.scene_identity();
        let plan = Make2DPlan {
            document: document_id,
            scene,
            drawing,
            input: input.clone(),
        };
        self.start_make2d_job(plan)?;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: compute::STARTED_CODE.into(),
                message: format!(
                    "MAKE2D {direction}: projection started; progress is reported by \
                     make2dProgress while the job runs and the visible/hidden/section layers are \
                     written when it settles"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    pub(crate) fn start_make2d_job(&mut self, plan: Make2DPlan) -> CadResult<()> {
        self.make2d_jobs.start(plan).map(|_| ())
    }

    /// Take the job's terminal state; a finished product is committed here.
    pub(crate) fn poll_make2d_job_take(&mut self) -> Make2DTake {
        self.make2d_jobs.poll()
    }

    pub(crate) fn make2d_progress(&self) -> Option<Make2DProgressSnapshot> {
        self.make2d_jobs.progress()
    }

    /// Cancel and release a running job without a terminal report.
    pub(crate) fn abort_make2d_job(&mut self) {
        self.make2d_jobs.cancel();
    }

    /// Ask a running job to stop; the slot is kept so the next poll reports
    /// `Cancelled`.
    pub(crate) fn cancel_make2d_job(&mut self) {
        self.make2d_jobs.request_cancel();
    }

    /// Commit one current product in a single transaction and one undo step.
    pub(crate) fn commit_make2d_job(
        &mut self,
        plan: &Make2DPlan,
        product: &Make2DProduct,
    ) -> CadResult<Make2DCommit> {
        commit::commit(self, plan, product)
    }
}
