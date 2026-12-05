//! Host-side settlement of the background `MAKE2D` job.
//!
//! The command starts the frozen plan; this module is the other half: poll the
//! application once, commit a current product in one transaction, and report the
//! terminal state the host turns into a status line. The worker never touches
//! `cad-db`, the session or the renderer.

use cad_domain::CadError;

use super::*;

/// The outcome of polling the background `MAKE2D` job once.
#[derive(Debug)]
pub enum Make2DJobPoll {
    /// No Make 2D job is current.
    Idle,
    /// The worker is still running; progress rides `cad_status.make2dProgress`.
    Running,
    /// The product was committed in one transaction.
    Done {
        visible: usize,
        hidden: usize,
        section: usize,
        insert_references: usize,
    },
    /// The host cancelled the job; nothing was published.
    Cancelled,
    /// The result was discarded because the drawing changed while it ran.
    Stale,
    /// The job genuinely failed; the drawing is untouched.
    Failed { error: CadError },
}

impl HostController {
    /// Poll the background `MAKE2D` job and commit a current, non-stale product.
    ///
    /// The drawing is never modified unless `Done` is returned.
    pub fn poll_make2d_job(&mut self) -> Make2DJobPoll {
        match self.application.poll_make2d_job_take() {
            crate::app_make2d::Make2DTake::Idle => Make2DJobPoll::Idle,
            crate::app_make2d::Make2DTake::Running => Make2DJobPoll::Running,
            crate::app_make2d::Make2DTake::Cancelled => Make2DJobPoll::Cancelled,
            crate::app_make2d::Make2DTake::Stale => Make2DJobPoll::Stale,
            crate::app_make2d::Make2DTake::Failed(error) => Make2DJobPoll::Failed { error },
            crate::app_make2d::Make2DTake::Done { plan, product } => {
                match self.application.commit_make2d_job(&plan, &product) {
                    Ok(commit) => Make2DJobPoll::Done {
                        visible: commit.visible,
                        hidden: commit.hidden,
                        section: commit.section,
                        insert_references: product.insert_references,
                    },
                    Err(CadError::StaleResult) => Make2DJobPoll::Stale,
                    Err(error) => Make2DJobPoll::Failed { error },
                }
            }
        }
    }

    /// Live `MAKE2D` progress, or `None` when no job is current.
    ///
    /// Plain atomics: the owner tick reads this without taking the worker's
    /// channel or any lock.
    pub fn make2d_progress(&self) -> Option<crate::Make2DProgressSnapshot> {
        self.application.make2d_progress()
    }

    /// Ask the running Make 2D job to stop; the slot is kept so the next poll
    /// reports [`Make2DJobPoll::Cancelled`]; nothing is published.
    pub fn cancel_make2d_job(&mut self) {
        self.application.cancel_make2d_job();
    }
}
