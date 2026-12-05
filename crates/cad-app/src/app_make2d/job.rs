//! The background job for `MAKE2D`.
//!
//! `MAKE2D` walks every stored display triangle and every candidate edge, and
//! its hidden-line pass is unbounded in both: the user's 38 MB RVT sample needed
//! ~99 s in classification alone. Running that on the owner tick froze the whole
//! chrome, so the geometry now runs in one background job exactly like the solid
//! and mesh kernels (ADR-0036 P1 / ADR-0061):
//!
//! * one current job per application; starting another supersedes the old one;
//! * a cancellation token is checked at bounded intervals inside collect and
//!   classification;
//! * a terminal result publishes only while its [`TaskStamp`] is current and the
//!   drawing's [`SceneIdentity`] still matches the snapshot the worker read;
//! * live progress is exposed as plain atomics, so the owner tick reads it
//!   without a lock and the UI can show a real phase/percentage.
//!
//! Native hosts run the job on a worker thread. `dom-canvas` has no OS thread:
//! the wasm build runs the same job **inline** on the session thread (the same
//! deliberate exception ADR-0061 records for mesh jobs), so the page is blocked
//! while it runs and only the terminal completion notice is reachable there.

use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread::JoinHandle;

use cad_db::DrawingDatabase;
use cad_domain::{CadError, CadResult, DocumentId, Point3, SceneIdentity, TaskStamp};

use cad_platform::CancellationToken;

use super::Make2DInput;

/// The stable phases of one `MAKE2D` job (`make2dProgress.phase`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Make2DPhase {
    /// Scanning model-space entities into display triangles and edges.
    Collect = 0,
    /// Sampling every candidate segment against the occlusion grid.
    Classify = 1,
}

impl Make2DPhase {
    /// Stable machine key, never a localized label.
    pub fn key(self) -> &'static str {
        match self {
            Make2DPhase::Collect => "collect",
            Make2DPhase::Classify => "classify",
        }
    }

    fn from_byte(value: u8) -> Self {
        if value == Make2DPhase::Classify as u8 {
            Make2DPhase::Classify
        } else {
            Make2DPhase::Collect
        }
    }
}

/// One live progress reading (`cad_status.make2dProgress`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Make2DProgressSnapshot {
    pub phase: Make2DPhase,
    /// Work units already finished in this phase.
    pub done: u64,
    /// Total work units of this phase, or `0` while it is still being measured.
    pub total: u64,
}

/// The lock-free progress cell shared by the worker and the owner tick.
pub(crate) struct Make2DProgressState {
    phase: AtomicU8,
    done: AtomicU64,
    total: AtomicU64,
}

impl Default for Make2DProgressState {
    fn default() -> Self {
        Make2DProgressState {
            phase: AtomicU8::new(Make2DPhase::Collect as u8),
            done: AtomicU64::new(0),
            total: AtomicU64::new(0),
        }
    }
}

impl Make2DProgressState {
    pub(crate) fn set(&self, phase: Make2DPhase, done: u64, total: u64) {
        // Publish `total` before `done` so a reader can never see done > total
        // for a phase it has not observed yet.
        self.total.store(total, Ordering::Relaxed);
        self.done.store(done, Ordering::Relaxed);
        self.phase.store(phase as u8, Ordering::Relaxed);
    }

    pub(crate) fn snapshot(&self) -> Make2DProgressSnapshot {
        Make2DProgressSnapshot {
            phase: Make2DPhase::from_byte(self.phase.load(Ordering::Relaxed)),
            done: self.done.load(Ordering::Relaxed),
            total: self.total.load(Ordering::Relaxed),
        }
    }
}

/// Everything the worker needs, frozen before the job starts.
pub(crate) struct Make2DPlan {
    pub(crate) document: DocumentId,
    /// The drawing identity the output was computed from. A later edit makes the
    /// result stale instead of writing it onto the newer drawing.
    pub(crate) scene: SceneIdentity,
    pub(crate) drawing: DrawingDatabase,
    pub(crate) input: Make2DInput,
}

/// The worker's world-space product. The host adds layers and entities only when
/// the plan is still current.
pub(crate) struct Make2DProduct {
    /// Visible runs (section boundary included, exactly like the synchronous
    /// command wrote it).
    pub(crate) visible: Vec<Vec<Point3>>,
    /// Hidden runs, empty unless the request asked for them.
    pub(crate) hidden: Vec<Vec<Point3>>,
    /// The section boundary on its own layer.
    pub(crate) section: Vec<Vec<Point3>>,
    /// `INSERT` block references the pass skipped (block definitions are not
    /// traversed); the host names this in its completion notice.
    pub(crate) insert_references: usize,
}

enum Terminal {
    Product(Box<Make2DProduct>),
    Failed(CadError),
}

/// Monotonic job generations, shared with the other managers in this process.
fn next_generation() -> u64 {
    crate::tasks::next_generation()
}

/// One running (or finished) background `MAKE2D`.
struct Make2DJob {
    stamp: TaskStamp,
    cancel: CancellationToken,
    plan: Arc<Make2DPlan>,
    progress: Arc<Make2DProgressState>,
    result: Receiver<Terminal>,
    handle: Option<JoinHandle<()>>,
    consumed: bool,
}

impl Make2DJob {
    fn cancel(&self) {
        self.cancel.cancel();
    }

    fn try_take(
        &mut self,
        current: &TaskStamp,
    ) -> CadResult<Option<(Arc<Make2DPlan>, Box<Make2DProduct>)>> {
        if self.consumed {
            return Ok(None);
        }
        match self.result.try_recv() {
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => {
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
                match terminal {
                    Terminal::Product(product) => Ok(Some((self.plan.clone(), product))),
                    Terminal::Failed(error) => Err(error),
                }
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

impl Drop for Make2DJob {
    fn drop(&mut self) {
        if !self.consumed {
            self.cancel();
        }
        if self.handle.as_ref().is_some_and(JoinHandle::is_finished) {
            let _ = self.join();
        }
    }
}

/// The stable prefix of the "worker stopped without a result" refusal.
pub const MAKE2D_WORKER_PANICKED: &str = "make2d.worker_panicked";

fn worker_panicked() -> CadError {
    CadError::Invariant(format!(
        "{MAKE2D_WORKER_PANICKED}: the Make 2D worker stopped without a result; the drawing is unchanged"
    ))
}

/// One manager poll's terminal (or still-running) state.
pub(crate) enum Make2DTake {
    Idle,
    Running,
    Done {
        plan: Arc<Make2DPlan>,
        product: Box<Make2DProduct>,
    },
    Cancelled,
    Stale,
    Failed(CadError),
}

/// Owns the single current background `MAKE2D` for one application.
pub(crate) struct Make2DManager {
    current: Option<Make2DJob>,
    generation: u64,
    document: DocumentId,
}

impl Make2DManager {
    pub(crate) fn new(document: DocumentId) -> Self {
        Make2DManager {
            current: None,
            generation: 0,
            document,
        }
    }

    pub(crate) fn current_stamp(&self) -> TaskStamp {
        TaskStamp::new(self.document, self.generation)
    }

    pub(crate) fn progress(&self) -> Option<Make2DProgressSnapshot> {
        self.current.as_ref().map(|job| job.progress.snapshot())
    }

    /// Start a job, superseding any running one.
    pub(crate) fn start(&mut self, plan: Make2DPlan) -> CadResult<TaskStamp> {
        #[cfg(target_arch = "wasm32")]
        {
            self.start_inline(plan)
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.cancel_current();
            self.document = plan.document;
            self.generation = next_generation();
            let stamp = self.current_stamp();

            let cancel = CancellationToken::default();
            let progress = Arc::new(Make2DProgressState::default());
            let (result_tx, result_rx) = mpsc::channel();
            let worker_plan = Arc::new(plan);
            let worker_cancel = cancel.clone();
            let worker_progress = progress.clone();
            let spawned = std::thread::Builder::new()
                .name(format!("yacr-make2d-{}", stamp.generation))
                .spawn({
                    let plan = worker_plan.clone();
                    move || {
                        let cancelled = {
                            let token = worker_cancel.clone();
                            move || token.is_cancelled()
                        };
                        let terminal = run_job(&plan, worker_progress.as_ref(), &cancelled);
                        let _ = result_tx.send(terminal);
                    }
                });
            let handle = match spawned {
                Ok(handle) => Some(handle),
                Err(error) => {
                    return Err(CadError::ResourceMissing(format!(
                        "make2d.worker_spawn_failed: could not start the Make 2D worker: {error}"
                    )));
                }
            };

            self.current = Some(Make2DJob {
                stamp,
                cancel,
                plan: worker_plan,
                progress,
                result: result_rx,
                handle,
                consumed: false,
            });
            Ok(self.current_stamp())
        }
    }

    /// Run one frozen plan on the current thread (`dom-canvas` / contract test).
    ///
    /// The terminal value goes through the same channel as the worker path, so
    /// `poll` keeps its cancellation/staleness checks and the host keeps the
    /// one-transaction commit. There is no repaint while this call runs.
    #[cfg(any(target_arch = "wasm32", test))]
    #[allow(dead_code)] // wasm calls it; a native test build only compiles it.
    pub(crate) fn start_inline(&mut self, plan: Make2DPlan) -> CadResult<TaskStamp> {
        self.cancel_current();
        self.document = plan.document;
        self.generation = next_generation();
        let stamp = self.current_stamp();

        let cancel = CancellationToken::default();
        let progress = Arc::new(Make2DProgressState::default());
        let (result_tx, result_rx) = mpsc::channel();
        let worker_plan = Arc::new(plan);
        let worker_cancel = cancel.clone();
        let cancelled = move || worker_cancel.is_cancelled();
        let terminal = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_job(&worker_plan, progress.as_ref(), &cancelled)
        }))
        .unwrap_or_else(|_| Terminal::Failed(worker_panicked()));
        let _ = result_tx.send(terminal);

        self.current = Some(Make2DJob {
            stamp,
            cancel,
            plan: worker_plan,
            progress,
            result: result_rx,
            handle: None,
            consumed: false,
        });
        Ok(self.current_stamp())
    }

    pub(crate) fn poll(&mut self) -> Make2DTake {
        let current = self.current_stamp();
        let Some(mut job) = self.current.take() else {
            return Make2DTake::Idle;
        };
        match job.try_take(&current) {
            Ok(None) => {
                self.current = Some(job);
                Make2DTake::Running
            }
            Ok(Some((plan, product))) => Make2DTake::Done { plan, product },
            Err(CadError::Cancelled) => Make2DTake::Cancelled,
            Err(CadError::StaleResult) => Make2DTake::Stale,
            Err(error) => Make2DTake::Failed(error),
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

fn run_job(
    plan: &Make2DPlan,
    progress: &Make2DProgressState,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Terminal {
    match super::compute::compute(plan, progress, cancelled) {
        Ok(product) => Terminal::Product(Box::new(product)),
        Err(error) => Terminal::Failed(error),
    }
}
