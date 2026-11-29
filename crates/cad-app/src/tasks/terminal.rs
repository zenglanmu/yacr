#![allow(unused_imports, unused_macros)]
use super::*;

/// How a job reached its terminal state.
pub(crate) enum Terminal {
    /// The import finished and produced a database.
    Imported(Box<ImportedDrawing>),
    /// The import failed with a real error (corrupt data, limits, ...).
    Failed(CadError),
}
/// Monotonic source of job generations shared by every manager in a process.
///
/// A generation alone is not an identity: the published result carries a full
/// [`TaskStamp`] (document + generation), and the manager compares the whole
/// stamp so a job for another document can never be accepted here.
pub(crate) static JOB_GENERATION: AtomicU64 = AtomicU64::new(1);
pub(crate) fn next_generation() -> u64 {
    JOB_GENERATION.fetch_add(1, Ordering::Relaxed)
}
/// A running (or finished) background import.
///
/// The progress receiver is drained by the host; completed work is joined once.
/// Dropping live work requests cancellation and detaches, never joining a parser
/// on the event loop. Native hosts keep one slot until terminal before reopening.
pub struct ImportJob {
    stamp: TaskStamp,
    cancel: CancellationToken,
    progress: Receiver<ImportProgress>,
    result: Receiver<Terminal>,
    handle: Option<JoinHandle<()>>,
    /// Set once the terminal result has been taken (or the result was discarded
    /// as stale), so a second `try_take` cannot resurrect it.
    consumed: bool,
}
impl ImportJob {
    /// The stamp the eventual result will carry.
    pub fn stamp(&self) -> &TaskStamp {
        &self.stamp
    }

    /// Ask the worker to stop at the next phase/batch boundary.
    ///
    /// Safe to call repeatedly and from any thread. The worker still yields a
    /// terminal `Cancelled` result; callers that cancel because they superseded
    /// the job typically discard it via [`ImportManager`].
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// Whether the host has asked this job to stop.
    pub fn is_cancelled(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// Drain every progress event queued so far, in emission order.
    ///
    /// Never blocks. A disconnected channel (worker gone) simply yields no more
    /// events; the terminal state is delivered through [`ImportJob::try_take`].
    pub fn drain_progress(&self) -> Vec<ImportProgress> {
        let mut out = Vec::new();
        while let Ok(p) = self.progress.try_recv() {
            out.push(p);
        }
        out
    }

    /// Take the terminal result if the worker has finished.
    ///
    /// * `Ok(Some(imported))` — finished successfully *and still current*.
    /// * `Ok(None)` — still running.
    /// * `Err(CadError::Cancelled)` — the job was cancelled; nothing publishes.
    /// * `Err(CadError::StaleResult)` — a newer job is current; discard.
    /// * `Err(other)` — the import genuinely failed.
    pub fn try_take(&mut self, current: &TaskStamp) -> CadResult<Option<ImportedDrawing>> {
        if self.consumed {
            return Ok(None);
        }
        match self.result.try_recv() {
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => {
                // The thread is gone but produced no terminal value: treat it as
                // a cancelled job, never as a silent success.
                self.consumed = true;
                self.join();
                Err(CadError::Cancelled)
            }
            Ok(terminal) => {
                self.consumed = true;
                self.join();
                if self.cancel.is_cancelled() {
                    return Err(CadError::Cancelled);
                }
                // Stale-result guard: the stamp must match the manager's current
                // stamp *and* the job's own stamp, so a result for a superseded
                // document/generation is never published (F01 "旧任务丢弃").
                if current != &self.stamp {
                    return Err(CadError::StaleResult);
                }
                match terminal {
                    Terminal::Imported(drawing) => Ok(Some(*drawing)),
                    Terminal::Failed(e) => Err(e),
                }
            }
        }
    }

    fn join(&mut self) {
        if let Some(handle) = self.handle.take() {
            // The worker has already produced its terminal value, so this never
            // blocks on live work.
            let _ = handle.join();
        }
    }
}
impl Drop for ImportJob {
    fn drop(&mut self) {
        if !self.consumed {
            self.cancel();
        }
        if self.handle.as_ref().is_some_and(JoinHandle::is_finished) {
            self.join();
        }
        // Abandoned work owns its immutable input and observes cancellation;
        // dropping the handle detaches rather than blocking the event loop.
    }
}
/// The phase-boundary progress sink the worker uses.
///
/// A closed receiver (host dropped the job) is not an error: the import simply
/// stops being observable. The worker still runs to a terminal state so
/// cancellation/publish guards stay deterministic.
pub(crate) fn worker_progress(
    sender: Sender<ImportProgress>,
) -> impl ImportProgressSink + Send + 'static {
    move |progress: ImportProgress| {
        let _ = sender.send(progress);
    }
}
/// Owns the single current background import for one host.
///
/// The manager enforces "one current job": starting another cancels the old and
/// advances the generation, so the old job's stamp can no longer match and its
/// result is discarded even if it slips past cancellation.
pub struct ImportManager {
    current: Option<ImportJob>,
    generation: u64,
    document: DocumentId,
}
impl ImportManager {
    /// A manager for `document`, with no job running.
    pub fn new(document: DocumentId) -> Self {
        ImportManager {
            current: None,
            generation: 0,
            document,
        }
    }
    /// The stamp the current job's result must carry to be published.
    pub fn current_stamp(&self) -> TaskStamp {
        TaskStamp::new(self.document, self.generation)
    }

    /// Whether a job is running (its terminal result not yet taken).
    pub fn is_running(&self) -> bool {
        self.current.is_some()
    }

    /// Start an import, superseding any running job.
    ///
    /// Returns the new job's stamp. The worker thread is detached from the UI
    /// thread; the host drains it through the returned [`ImportJob`].
    pub fn start(&mut self, request: ImportRequest) -> TaskStamp {
        self.cancel_current();
        self.generation = next_generation();
        let stamp = self.current_stamp();

        let cancel = CancellationToken::default();
        let (progress_tx, progress_rx) = mpsc::channel();
        let (result_tx, result_rx) = mpsc::channel();
        let worker_cancel = cancel.clone();
        let worker_stamp = stamp.clone();

        let handle = std::thread::Builder::new()
            .name(format!("yacr-import-{}", stamp.generation))
            .spawn(move || {
                let importer = FormatImporter::new();
                let cancelled = {
                    let token = worker_cancel.clone();
                    move || token.is_cancelled()
                };
                let sink = worker_progress(progress_tx);
                let terminal = match importer.import_with_progress(&request, &cancelled, &sink) {
                    Ok(drawing) => Terminal::Imported(Box::new(drawing)),
                    Err(e) => Terminal::Failed(e),
                };
                // The receiver may already be gone (superseded + dropped). That
                // is fine: the terminal value is simply lost, which is exactly
                // what "stale result discarded" means.
                let _ = result_tx.send(terminal);
                let _ = worker_stamp;
            })
            .expect("spawn import worker thread");

        self.current = Some(ImportJob {
            stamp: stamp.clone(),
            cancel,
            progress: progress_rx,
            result: result_rx,
            handle: Some(handle),
            consumed: false,
        });
        stamp
    }

    /// The current job, if any, for draining progress / taking the result.
    pub fn current(&mut self) -> Option<&mut ImportJob> {
        self.current.as_mut()
    }

    /// Cancel and drop the current job; its result can no longer be published.
    ///
    /// Unlike the cancellation token, this also releases the slot: no further
    /// poll can observe the job at all. Superseding uses this path.
    pub fn cancel(&mut self) {
        self.cancel_current();
    }

    /// Flip the cancellation token of the current job but keep its handle, so
    /// the host can still poll the terminal `Cancelled` result.
    pub fn request_cancel(&self) {
        if let Some(job) = self.current.as_ref() {
            job.cancel();
        }
    }

    /// Clear a job whose result was successfully published.
    ///
    /// Distinct from [`ImportManager::cancel`] only in intent: the job already
    /// reached its terminal state, so this just releases the slot without
    /// flipping cancellation (which would be misleading).
    pub fn finish(&mut self) {
        self.current = None;
    }

    fn cancel_current(&mut self) {
        if let Some(job) = self.current.take() {
            job.cancel();
            // Dropping live work detaches; cancellation prevents publication.
            drop(job);
        }
    }
}
/// How a background import reached its terminal state, for a UI.
///
/// This is a projection of [`AsyncOpenPoll`]'s terminal variants with the
/// payload a progress panel needs; it never invents a state the worker did not
/// report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportTerminal {
    /// The import finished, was current, and its document was published.
    /// `entities` is the real entity count of the published database.
    Opened { entities: usize },
    /// The job was cancelled or superseded; nothing was published.
    Cancelled,
    /// The import failed with the real importer error.
    Failed { error: CadError },
}
/// The stable machine key of an [`ImportPhase`] (e.g. `"entities"`).
///
/// This keeps phase labels in the UI catalog keyed by a locale-independent
/// string, so the UI layer never has to depend on the importer crate.
pub fn import_phase_key(phase: ImportPhase) -> &'static str {
    match phase {
        ImportPhase::Reading => "reading",
        ImportPhase::Parsing => "parsing",
        ImportPhase::Tables => "tables",
        ImportPhase::Entities => "entities",
        ImportPhase::Resolving => "resolving",
        ImportPhase::Finishing => "finishing",
    }
}
/// A UI-facing, locale-independent snapshot of the asynchronous open (F01).
///
/// This is the pollable form the host UI binds to: it carries only real
/// values, so a UI can render an indeterminate bar when `entities_total` is
/// `None` and omit a byte count that was never measured. A host that does not
/// use the snapshot path can keep driving [`AsyncOpenPoll`] directly.
///
/// Terminal states are retained (so a failure stays visible); a new
/// [`HostController::begin_async_open`] supersedes them, and a genuinely idle
/// controller reports `None` from [`HostController::async_open_snapshot`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportProgressSnapshot {
    /// Whether an import is still running (false once terminal).
    pub running: bool,
    /// Latest real phase, or `None` before the first tick is observed.
    ///
    /// Never guessed: a job that has not emitted a tick yet reports no phase
    /// rather than a fabricated `Reading`.
    pub phase: Option<ImportPhase>,
    /// Entities normalised/inserted so far (real; `0` before the first tick).
    pub entities_done: usize,
    /// Total entities expected, when the format exposes it. Stays `None`
    /// otherwise, so a UI must render an indeterminate bar.
    pub entities_total: Option<usize>,
    /// Source bytes known so far, only when actually measurable.
    pub bytes: Option<u64>,
    /// Whether a cancel request can still be issued (false once requested or
    /// once the job reached a terminal state).
    pub cancellable: bool,
    /// Terminal outcome, if the job has finished.
    pub terminal: Option<ImportTerminal>,
}
impl ImportProgressSnapshot {
    /// The stable machine key of the latest phase (e.g. `"entities"`), if any.
    ///
    /// Locale-independent, so a UI crate can map it to a catalog label without
    /// depending on the importer crate.
    pub fn phase_key(&self) -> Option<&'static str> {
        self.phase.map(import_phase_key)
    }

    /// A running snapshot before any progress tick has arrived.
    pub fn running() -> Self {
        ImportProgressSnapshot {
            running: true,
            phase: None,
            entities_done: 0,
            entities_total: None,
            bytes: None,
            cancellable: true,
            terminal: None,
        }
    }

    /// A running snapshot reflecting one real progress tick.
    pub fn from_progress(progress: &ImportProgress, cancellable: bool) -> Self {
        ImportProgressSnapshot {
            running: true,
            phase: Some(progress.phase),
            entities_done: progress.entities_done,
            entities_total: progress.entities_total,
            bytes: progress.bytes,
            cancellable,
            terminal: None,
        }
    }

    /// A terminal snapshot. `cancellable` is always false once terminal.
    pub fn terminal(terminal: ImportTerminal) -> Self {
        ImportProgressSnapshot {
            running: false,
            phase: None,
            entities_done: 0,
            entities_total: None,
            bytes: None,
            cancellable: false,
            terminal: Some(terminal),
        }
    }

    /// Project one [`AsyncOpenPoll`] result into a snapshot.
    ///
    /// `previous` supplies the running fields when a poll carries no new tick
    /// (so an observed phase/count is never lost or invented). `Idle` yields
    /// `None`: there is genuinely nothing asynchronous to show.
    ///
    /// This is the single mapping from the manager's poll to the UI snapshot,
    /// so the two cannot drift.
    pub fn from_poll(
        poll: &AsyncOpenPoll,
        previous: Option<&ImportProgressSnapshot>,
    ) -> Option<Self> {
        match poll {
            AsyncOpenPoll::Idle => None,
            AsyncOpenPoll::Running { progress, .. } => {
                let mut snapshot = previous
                    .filter(|snapshot| snapshot.running)
                    .cloned()
                    .unwrap_or_else(ImportProgressSnapshot::running);
                if let Some(last) = progress.last() {
                    snapshot.phase = Some(last.phase);
                    snapshot.entities_done = last.entities_done;
                    snapshot.entities_total = last.entities_total;
                    // A later tick without a byte count must not erase one that
                    // was already measured.
                    snapshot.bytes = last.bytes.or(snapshot.bytes);
                }
                Some(snapshot)
            }
            AsyncOpenPoll::Opened { opened, .. } => {
                Some(ImportProgressSnapshot::terminal(ImportTerminal::Opened {
                    entities: opened.entities,
                }))
            }
            AsyncOpenPoll::Cancelled { .. } => {
                Some(ImportProgressSnapshot::terminal(ImportTerminal::Cancelled))
            }
            AsyncOpenPoll::Failed { error, .. } => {
                Some(ImportProgressSnapshot::terminal(ImportTerminal::Failed {
                    error: error.clone(),
                }))
            }
        }
    }
}
