//! Background decode job for `POINTCLOUDATTACH` / `-POINTCLOUDATTACH`.
//!
//! Decoding a LAS/text point cloud is bounded only by the source size (up to
//! the decoder's five-million-point ceiling), so it must not run on the owner
//! tick. The shape mirrors [`super::mesh`] and `app_make2d::job`:
//!
//! * one current job per application; starting another supersedes the old one;
//! * a cancellation token is checked before and after the decode (the decoder
//!   itself is a single bounded call and is not interruptible mid-stream);
//! * a terminal result publishes only while its [`TaskStamp`] is current and the
//!   drawing's [`SceneIdentity`] still matches the snapshot the command read;
//! * live progress is a plain atomic phase block; the decoder exposes no unit
//!   count, so `done`/`total` stay `0` (indeterminate) rather than invented.
//!
//! Native hosts run the worker on a thread. `dom-canvas` has no point-cloud
//! attach path at all: `start` refuses by name (`unsupported-runtime:
//! pointcloudattach`) instead of running an inline synchronous exception.

use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread::JoinHandle;

use cad_domain::{
    CadError, CadResult, DocumentId, Point3, SceneIdentity, SemanticGeometry, TaskStamp, WorkPlane,
};

use cad_platform::CancellationToken;

use crate::point_cloud::{
    placed_point_cloud, prepare_point_cloud, PointCloudFormat, PreparedPointCloud,
};

/// The stable phases of one point-cloud attach job
/// (`cad_status.pointCloudAttachProgress.phase`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PointCloudAttachPhase {
    /// Decoding and validating the cloud bytes.
    Decode = 0,
    /// Building the placed geometry from the active UCS plane.
    Finalize = 1,
}

impl PointCloudAttachPhase {
    /// Stable machine key, never a localized label.
    pub fn key(self) -> &'static str {
        match self {
            PointCloudAttachPhase::Decode => "decode",
            PointCloudAttachPhase::Finalize => "finalize",
        }
    }

    fn from_byte(value: u8) -> Self {
        if value == PointCloudAttachPhase::Finalize as u8 {
            PointCloudAttachPhase::Finalize
        } else {
            PointCloudAttachPhase::Decode
        }
    }
}

/// One live progress reading (`cad_status.pointCloudAttachProgress`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointCloudAttachProgressSnapshot {
    pub phase: PointCloudAttachPhase,
    /// Work units finished, or `0` while the phase has no measured total.
    pub done: u64,
    /// Total work units, or `0` when the phase is indeterminate.
    pub total: u64,
}

/// The lock-free progress cell shared by the worker and the owner tick.
pub(crate) struct PointCloudAttachProgressState {
    phase: AtomicU8,
    done: AtomicU64,
    total: AtomicU64,
}

impl Default for PointCloudAttachProgressState {
    fn default() -> Self {
        PointCloudAttachProgressState {
            phase: AtomicU8::new(PointCloudAttachPhase::Decode as u8),
            done: AtomicU64::new(0),
            total: AtomicU64::new(0),
        }
    }
}

impl PointCloudAttachProgressState {
    pub(crate) fn set(&self, phase: PointCloudAttachPhase, done: u64, total: u64) {
        self.total.store(total, Ordering::Relaxed);
        self.done.store(done, Ordering::Relaxed);
        self.phase.store(phase as u8, Ordering::Relaxed);
    }

    pub(crate) fn snapshot(&self) -> PointCloudAttachProgressSnapshot {
        PointCloudAttachProgressSnapshot {
            phase: PointCloudAttachPhase::from_byte(self.phase.load(Ordering::Relaxed)),
            done: self.done.load(Ordering::Relaxed),
            total: self.total.load(Ordering::Relaxed),
        }
    }
}

/// Everything the worker needs, frozen before the job starts.
pub(crate) struct PointCloudAttachPlan {
    pub(crate) document: DocumentId,
    /// The drawing identity the command read. A later edit makes the result
    /// stale instead of attaching a cloud to a newer drawing.
    pub(crate) scene: SceneIdentity,
    /// The command's viewport (used to build the entity command at commit).
    pub(crate) viewport: cad_domain::ViewportId,
    /// The active UCS plane captured at command time.
    pub(crate) work_plane: WorkPlane,
    /// UCS-local insertion origin.
    pub(crate) origin: Point3,
    /// Uniform scale.
    pub(crate) scale: f64,
    /// Extension-admitted format hint.
    pub(crate) format: PointCloudFormat,
    /// Raw typed path (resource source / diagnostics only).
    pub(crate) path: String,
    /// Host-read source bytes.
    pub(crate) bytes: Arc<[u8]>,
}

/// The worker's decoded, placed product. The host inserts the resource and
/// creates the entity only when the plan is still current.
pub(crate) struct PointCloudAttachProduct {
    pub(crate) prepared: PreparedPointCloud,
    pub(crate) geometry: SemanticGeometry,
}

enum Terminal {
    Product(Box<PointCloudAttachProduct>),
    Failed(CadError),
}

fn next_generation() -> u64 {
    crate::tasks::next_generation()
}

/// The stable prefix of the "worker stopped without a result" refusal.
pub const POINT_CLOUD_ATTACH_WORKER_PANICKED: &str = "pointcloudattach.worker_panicked";

fn worker_panicked() -> CadError {
    CadError::Invariant(format!(
        "{POINT_CLOUD_ATTACH_WORKER_PANICKED}: the point-cloud attach worker stopped without a \
         result; the drawing is unchanged"
    ))
}

/// One running (or finished) background attach decode.
struct PointCloudAttachJob {
    stamp: TaskStamp,
    cancel: CancellationToken,
    plan: Arc<PointCloudAttachPlan>,
    progress: Arc<PointCloudAttachProgressState>,
    result: Receiver<Terminal>,
    handle: Option<JoinHandle<()>>,
    consumed: bool,
}

impl PointCloudAttachJob {
    fn cancel(&self) {
        self.cancel.cancel();
    }

    fn try_take(
        &mut self,
        current: &TaskStamp,
    ) -> CadResult<Option<(Arc<PointCloudAttachPlan>, Box<PointCloudAttachProduct>)>> {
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

impl Drop for PointCloudAttachJob {
    fn drop(&mut self) {
        if !self.consumed {
            self.cancel();
        }
        if self.handle.as_ref().is_some_and(JoinHandle::is_finished) {
            let _ = self.join();
        }
    }
}

/// One manager poll's terminal (or still-running) state.
pub(crate) enum PointCloudAttachTake {
    Idle,
    Running,
    Done {
        plan: Arc<PointCloudAttachPlan>,
        product: Box<PointCloudAttachProduct>,
    },
    Cancelled,
    Stale,
    Failed(CadError),
}

/// Owns the single current background point-cloud attach decode for one
/// application.
pub(crate) struct PointCloudAttachManager {
    current: Option<PointCloudAttachJob>,
    generation: u64,
    document: DocumentId,
}

impl PointCloudAttachManager {
    pub(crate) fn new(document: DocumentId) -> Self {
        PointCloudAttachManager {
            current: None,
            generation: 0,
            document,
        }
    }

    pub(crate) fn current_stamp(&self) -> TaskStamp {
        TaskStamp::new(self.document, self.generation)
    }

    /// Live progress while a job is held (running or finished but unpolled).
    pub(crate) fn progress(&self) -> Option<PointCloudAttachProgressSnapshot> {
        self.current.as_ref().map(|job| job.progress.snapshot())
    }

    /// Start a job, superseding any running one.
    ///
    /// The wasm build has no point-cloud attach path: it refuses by name rather
    /// than running the decode inline on the session thread.
    pub(crate) fn start(&mut self, plan: PointCloudAttachPlan) -> CadResult<TaskStamp> {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = plan;
            Err(CadError::Unsupported(
                "unsupported-runtime: pointcloudattach (this carrier has no point-cloud attach \
                 path)"
                    .into(),
            ))
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.cancel_current();
            self.document = plan.document;
            self.generation = next_generation();
            let stamp = self.current_stamp();

            let cancel = CancellationToken::default();
            let progress = Arc::new(PointCloudAttachProgressState::default());
            let (result_tx, result_rx) = mpsc::channel();
            let worker_plan = Arc::new(plan);
            let worker_cancel = cancel.clone();
            let worker_progress = progress.clone();
            let spawned = std::thread::Builder::new()
                .name(format!("yacr-pointcloud-attach-{}", stamp.generation))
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
                        "pointcloudattach.worker_spawn_failed: could not start the point-cloud \
                         attach worker: {error}"
                    )));
                }
            };

            self.current = Some(PointCloudAttachJob {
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

    pub(crate) fn poll(&mut self) -> PointCloudAttachTake {
        let current = self.current_stamp();
        let Some(mut job) = self.current.take() else {
            return PointCloudAttachTake::Idle;
        };
        match job.try_take(&current) {
            Ok(None) => {
                self.current = Some(job);
                PointCloudAttachTake::Running
            }
            Ok(Some((plan, product))) => PointCloudAttachTake::Done { plan, product },
            Err(CadError::Cancelled) => PointCloudAttachTake::Cancelled,
            Err(CadError::StaleResult) => PointCloudAttachTake::Stale,
            Err(error) => PointCloudAttachTake::Failed(error),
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
    plan: &PointCloudAttachPlan,
    progress: &PointCloudAttachProgressState,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Terminal {
    if cancelled() {
        return Terminal::Failed(CadError::Cancelled);
    }
    progress.set(PointCloudAttachPhase::Decode, 0, 0);
    let prepared = match prepare_point_cloud(Arc::clone(&plan.bytes), Some(plan.format)) {
        Ok(prepared) => prepared,
        Err(error) => return Terminal::Failed(error),
    };
    if cancelled() {
        return Terminal::Failed(CadError::Cancelled);
    }
    progress.set(PointCloudAttachPhase::Finalize, 0, 0);
    let geometry = match placed_point_cloud(&prepared, &plan.work_plane, plan.origin, plan.scale) {
        Ok(geometry) => geometry,
        Err(error) => return Terminal::Failed(error),
    };
    if cancelled() {
        return Terminal::Failed(CadError::Cancelled);
    }
    Terminal::Product(Box::new(PointCloudAttachProduct { prepared, geometry }))
}
