#![allow(unused_imports, unused_macros)]
use super::*;

/// The outcome of polling an asynchronous open on a [`HostController`].
#[derive(Debug)]
pub enum AsyncOpenPoll {
    /// No job is running.
    Idle,
    /// The job is still running; `progress` is every event since the last poll.
    Running {
        progress: Vec<ImportProgress>,
        stamp: TaskStamp,
    },
    /// The job finished, was current, and its document was published. `progress`
    /// carries the events drained on this final poll (including the finish tick).
    Opened {
        opened: Box<crate::host::OpenedDrawing>,
        progress: Vec<ImportProgress>,
    },
    /// The job was cancelled or superseded; nothing was published.
    Cancelled { progress: Vec<ImportProgress> },
    /// The import failed; the previous document is untouched.
    Failed {
        error: CadError,
        progress: Vec<ImportProgress>,
    },
}
impl HostController {
    /// Start importing `bytes` on a worker thread (spec F01).
    ///
    /// `label` is remembered for the status line and the document name hint once
    /// the result is applied. The current document is **not** touched until
    /// [`HostController::poll_async_open`] publishes a current result. Starting a
    /// second open supersedes and cancels the first, so only the latest document
    /// can be published.
    ///
    /// External references are not read through this entry: it is the
    /// path-less/browser shape (`xref: None`). Hosts with a real source path use
    /// [`HostController::begin_async_open_with_xref`].
    pub fn begin_async_open(&mut self, bytes: Arc<[u8]>, label: &str) -> TaskStamp {
        self.begin_async_open_with_xref(bytes, label, None)
    }

    /// Start importing `bytes` with an external-reference policy.
    ///
    /// The options travel to the worker inside the [`ImportRequest`] itself (no
    /// new IPC surface): the same single-job supersession/cancel/terminal rules
    /// as [`HostController::begin_async_open`] apply. `None` keeps the
    /// path-less behaviour where every reference is `browser-unavailable`.
    pub fn begin_async_open_with_xref(
        &mut self,
        bytes: Arc<[u8]>,
        label: &str,
        xref: Option<Arc<XrefOptions>>,
    ) -> TaskStamp {
        self.pending_open_guard = self.drawing();
        let request = ImportRequest {
            document: self.document_id,
            database: cad_domain::DatabaseId(1),
            bytes,
            limits: cad_connector_acadrust::ImportLimits::default(),
            generation: self.session.generation,
            xref,
        };
        self.pending_open_label = Some(label.to_string());
        // Reset the UI snapshot to a fresh, tick-less running state so a stale
        // terminal state can never be shown for the new job.
        self.async_open = Some(crate::tasks::ImportProgressSnapshot::running());
        self.import_manager.start(request)
    }

    /// Cancel the running asynchronous open, if any.
    ///
    /// Keeps the job handle so the caller can still observe the terminal
    /// [`AsyncOpenPoll::Cancelled`]; the database is never published.
    pub fn cancel_async_open(&mut self) {
        self.import_manager.request_cancel();
        self.pending_open_label = None;
        if let Some(snapshot) = self.async_open.as_mut() {
            if snapshot.running {
                // Cancellation was requested; the cancel affordance must not
                // claim it can be issued again.
                snapshot.cancellable = false;
            }
        }
    }

    /// Poll the running asynchronous open.
    ///
    /// Only a result whose [`TaskStamp`] matches the manager's current stamp is
    /// published; a cancelled or superseded job yields [`AsyncOpenPoll::Cancelled`]
    /// and the current document is left untouched (F01 "旧任务丢弃").
    pub fn poll_async_open(&mut self) -> AsyncOpenPoll {
        if let Some(drawing) = &self.pending_open_guard {
            let unchanged = self
                .drawing()
                .is_some_and(|current| Arc::ptr_eq(&current, drawing));
            if !unchanged {
                self.cancel_async_open();
            }
        }
        let current = self.import_manager.current_stamp();
        let Some(job) = self.import_manager.current() else {
            // Idle: keep any retained terminal snapshot (a failure stays
            // visible) rather than clearing it to nothing.
            return AsyncOpenPoll::Idle;
        };
        let requested_cancel = job.is_cancelled();
        let progress = job.drain_progress();
        let stamp = job.stamp().clone();
        let poll = match job.try_take(&current) {
            Ok(None) => AsyncOpenPoll::Running { progress, stamp },
            Ok(Some(imported)) => match self.publish_imported(imported, &stamp) {
                Ok(opened) => {
                    self.import_manager.finish();
                    AsyncOpenPoll::Opened {
                        opened: Box::new(opened),
                        progress,
                    }
                }
                Err(error) => {
                    self.import_manager.finish();
                    AsyncOpenPoll::Failed { error, progress }
                }
            },
            Err(CadError::Cancelled) => {
                self.pending_open_label = None;
                self.import_manager.finish();
                AsyncOpenPoll::Cancelled { progress }
            }
            Err(CadError::StaleResult) => {
                // A newer job owns the slot: discard this result silently.
                self.import_manager.finish();
                AsyncOpenPoll::Cancelled { progress }
            }
            Err(error) => {
                self.import_manager.finish();
                AsyncOpenPoll::Failed { error, progress }
            }
        };
        // Project the poll into the retained UI snapshot. `from_poll` reuses the
        // previous running fields when this poll carried no new tick; a
        // cancellation request is reflected so the panel cannot offer cancel
        // twice. Idle never reaches here, so a terminal state is retained.
        let previous = self.async_open.take();
        let mut updated = crate::tasks::ImportProgressSnapshot::from_poll(&poll, previous.as_ref());
        if requested_cancel {
            if let Some(snapshot) = updated.as_mut() {
                if snapshot.running {
                    snapshot.cancellable = false;
                }
            }
        }
        self.async_open = updated;
        if !matches!(poll, AsyncOpenPoll::Running { .. }) {
            self.pending_open_guard = None;
        }
        poll
    }
}
