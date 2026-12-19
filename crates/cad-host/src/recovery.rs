//! The recovery-snapshot lifecycle (ADR-0037 D12 "恢复快照生命周期").
//!
//! An explicit-save document loses every edit since the last save if the process
//! dies. A recovery snapshot bounds that window: while a document is dirty the
//! host writes the same archive it *would* have saved into a carrier-private
//! directory, at most once per [`RECOVERY_INTERVAL`]. Restore needs no command
//! and no dialog — the snapshot is an ordinary `.ymodel`, so the user opens it
//! through the existing OPEN path.
//!
//! The rules that keep this from becoming a rollback mechanism:
//!
//! * written **only while dirty**, at most once per interval, from the same
//!   `snapshot_document()` the save path uses;
//! * **discarded after a successful save** (a stale snapshot offered at the next
//!   start would silently undo saved work);
//! * offered only when `record.revision > saved_revision`; a snapshot at or
//!   below the saved revision is stale by definition and is discarded.
//!
//! Timing follows the hover dwell: a deadline checked once per tick, no timer
//! thread, on the crate's monotonic [`Instant`](crate::Instant). The encode and
//! store run on a background worker; the tick only captures the immutable input,
//! submits it, and polls the terminal state/progress.
//!
//! Nothing here ever writes the document's own file: the store is a separate
//! `cad_platform::Persistence` capability, and a failure is a status (and, for
//! the periodic write, one report per document) — never a failed command.

use super::*;
use cad_platform::{Persistence, RecoveryKey, RecoveryRecord};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// The stable phases of one recovery snapshot encode.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryPhase {
    Snapshot,
    Encode,
    Write,
}

#[cfg(not(target_arch = "wasm32"))]
impl RecoveryPhase {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Snapshot => "snapshot",
            Self::Encode => "encode",
            Self::Write => "write",
        }
    }
}

/// Live progress of the background recovery writer.
///
/// `done`/`total` are `0/0` while a phase has no measured unit (the archive
/// encoder does not expose one), the same indeterminate convention as
/// `CadMake2DProgress`.
#[derive(Debug, Clone)]
pub struct RecoveryProgressSnapshot {
    pub phase: String,
    pub done: u64,
    pub total: u64,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone)]
pub(crate) struct RecoveryProgress {
    phase: RecoveryPhase,
}

#[cfg(not(target_arch = "wasm32"))]
impl RecoveryProgress {
    fn new() -> Self {
        Self {
            phase: RecoveryPhase::Snapshot,
        }
    }

    fn snapshot(&self) -> RecoveryProgressSnapshot {
        RecoveryProgressSnapshot {
            phase: self.phase.key().to_string(),
            done: 0,
            total: 0,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) type RecoveryWorker = cad_app::background::LatestTask<RecoveryInput, RecoveryEncoded>;

/// One immutable encode request; every field is `Send` so it crosses to the
/// worker without the owner-thread `HostController`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct RecoveryInput {
    snapshot: cad_app::host::SnapshotInput,
    archive: Arc<dyn cad_platform::DocumentArchive>,
    store: Arc<dyn Persistence>,
    key: RecoveryKey,
    document_uuid: Option<String>,
    display_name: String,
    open_revision: u64,
    cancel: Arc<AtomicBool>,
    progress: Arc<std::sync::Mutex<RecoveryProgress>>,
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct RecoveryEncoded {
    key: RecoveryKey,
    revision: cad_domain::Revision,
    resources_omitted: bool,
    result: Result<(), String>,
}

/// The job the owner tick is waiting on.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct RecoveryInFlight {
    key: RecoveryKey,
    construction_nonce: u64,
    document_uuid: Option<String>,
    store: Arc<dyn Persistence>,
    cancel: Arc<AtomicBool>,
    generation: u64,
}

#[cfg(not(target_arch = "wasm32"))]
fn run_recovery(input: RecoveryInput) -> RecoveryEncoded {
    let key = input.key;
    let set_phase = |phase| {
        if let Ok(mut progress) = input.progress.lock() {
            progress.phase = phase;
        }
    };
    set_phase(RecoveryPhase::Snapshot);
    let snapshot = match input.snapshot.build() {
        Ok(snapshot) => snapshot,
        Err(error) => {
            return RecoveryEncoded {
                key,
                revision: input.snapshot.revision(),
                resources_omitted: false,
                result: Err(error_text(&error)),
            };
        }
    };
    let (snapshot, resources_omitted) = recovery_snapshot(snapshot);
    let revision = snapshot.revision;
    set_phase(RecoveryPhase::Encode);
    let dirty = cad_db::ChangeScope::default();
    let request = cad_platform::ArchiveWrite {
        snapshot: &snapshot,
        dirty: &dirty,
        previous: None,
        document_uuid: input.document_uuid.as_deref(),
        open_revision: input.open_revision,
        saved_at: None,
    };
    let encoded = match input.archive.write(&request) {
        Ok(encoded) => encoded,
        Err(error) => {
            return RecoveryEncoded {
                key,
                revision,
                resources_omitted,
                result: Err(format!("{}: {}", error.marker, error.detail)),
            };
        }
    };
    if input.cancel.load(Ordering::SeqCst) {
        return RecoveryEncoded {
            key,
            revision: encoded.saved_revision,
            resources_omitted,
            result: Err("recovery.cancelled".to_string()),
        };
    }
    set_phase(RecoveryPhase::Write);
    let record = RecoveryRecord {
        key: key.as_str().to_string(),
        document_uuid: input.document_uuid.clone(),
        // The revision the bytes claim, not the one requested.
        revision: encoded.saved_revision,
        display_name: (!input.display_name.is_empty()).then_some(input.display_name.clone()),
        saved_at_ms: 0,
    };
    let result = input
        .store
        .save_recovery(&record, &encoded.bytes)
        .map_err(|error| error_text(&error));
    RecoveryEncoded {
        key,
        revision: encoded.saved_revision,
        resources_omitted,
        result,
    }
}

/// The documented **default** recovery interval: 60 s, the ADR's "at most once
/// per minute" (short enough that a crash costs a minute of work, long enough
/// that a normal editing session does not rewrite a multi-megabyte archive on
/// every tick).
///
/// It is no longer the value the writer uses; the effective preference
/// (`ui.recovery.intervalSeconds`, [`cad_app::viewer_config::DEFAULT_RECOVERY_INTERVAL_SECONDS`])
/// is read per tick, and `0` disables the writes. This constant stays as the
/// schema default and the value a config-less caller documents.
pub const RECOVERY_INTERVAL: Duration =
    Duration::from_secs(cad_app::viewer_config::DEFAULT_RECOVERY_INTERVAL_SECONDS as u64);

impl HostCore {
    /// Install (or clear) the carrier's recovery-snapshot store.
    ///
    /// Carrier-owned, exactly like [`Self::set_document_archive`]: a browser or
    /// Android SAF carrier has no durable private directory, so it installs
    /// nothing and the host writes no snapshot. There is deliberately no
    /// [`cad_platform::NoRecovery`] default installed here — "this carrier has no
    /// recovery" and "recovery broke here" are different facts, and only the
    /// latter can be reported honestly from this layer.
    pub fn set_persistence(&self, persistence: Option<Arc<dyn Persistence>>) {
        // A snapshot encoded for the previous store must never be written after
        // the carrier swaps the destination.
        self.cancel_recovery();
        *self.persistence.borrow_mut() = persistence;
    }

    /// The installed recovery store, if the carrier supplied one.
    pub fn persistence_store(&self) -> Option<Arc<dyn Persistence>> {
        self.persistence.borrow().clone()
    }

    /// Every snapshot the installed store offers, newest first (possibly empty).
    ///
    /// A carrier that installed no store has nothing to list, so the answer is
    /// the empty list — the same true answer [`Persistence::list_recovery`]'s
    /// default gives, and not a refusal: the caller renders a list, and "no
    /// snapshots here" is one of its states.
    ///
    /// A store that cannot read its own directory propagates its error: that is
    /// "there may be work that cannot be seen", which must never be shown as
    /// "nothing to recover".
    pub fn list_recovery(&self) -> CadResult<Vec<RecoveryRecord>> {
        let Some(store) = self.persistence_store() else {
            return Ok(Vec::new());
        };
        store.list_recovery()
    }

    /// Start opening the snapshot filed under `key`.
    ///
    /// `key` is the **only** input: it is validated as a [`RecoveryKey`] (hex
    /// only, so it can never name a path) and then looked up in the store's own
    /// list, so a crafted key cannot make the host open an arbitrary file. The
    /// path comes from [`Persistence::recovery_hint`] — the store's answer, never
    /// the caller's — and the open follows the ordinary `begin_open_target`
    /// funnel with the same admission rules as [`Self::open_recent`].
    pub fn open_recovery(&self, key: &str) -> CadResult<()> {
        // The snapshot being opened must not race an in-flight write to the same
        // key (a torn pair is read as "nothing newer", but cancelling is exact).
        self.cancel_recovery();
        let key = RecoveryKey::from_hex(key).ok_or_else(|| {
            CadError::InvalidInput(format!("recovery.invalid_key: {key:?} is not a hex key"))
        })?;
        let available = self.list_recovery()?;
        if !available.iter().any(|record| record.key == key.as_str()) {
            return Err(CadError::InvalidInput(format!(
                "recovery.unknown: {} is not an available snapshot",
                key.as_str()
            )));
        }
        let Some(store) = self.persistence_store() else {
            // Unreachable while `list_recovery` returned the key from a store, but
            // keep the explicit refusal instead of unwrapping.
            return Err(CadError::Unsupported(
                "recovery.unknown: no recovery store is installed".into(),
            ));
        };
        let Some(path) = store.recovery_hint(&key) else {
            // No filesystem path (a browser handle, a SAF URI): the host cannot
            // turn this key into something the open funnel can read, so it says
            // so rather than inventing a path.
            return Err(CadError::Unsupported(format!(
                "recovery.no_hint: {} has no openable location on this carrier",
                key.as_str()
            )));
        };
        // Same admission rules as the chooser funnel: an open never races a save
        // and never overlaps another load.
        if self.save_pending() {
            return Err(CadError::Unsupported(
                "file operation already in progress".into(),
            ));
        }
        if !self.options.headless && self.loading() {
            return Ok(());
        }
        let target = FileTarget::from_path(&path);
        self.begin_open_attempt();
        self.open_pending.set(true);
        if let Err(error) = self.files.begin_open_target(&target) {
            self.open_pending.set(false);
            return Err(error);
        }
        self.drain_files()?;
        if self.open_pending.get() {
            if !self.options.headless {
                self.set_catalog_status("linux.picker_waiting", &[])?;
            }
        } else {
            self.grade_pending_open()?;
        }
        Ok(())
    }

    /// The stable key this document's snapshot is filed under, when there is one.    ///
    /// A hash of the opened target's opaque handle first — that is the file the
    /// user names, and it survives a restart — then a hash of the document uuid
    /// (a never-saved document has no file yet). `None` means nothing stable to
    /// key on, so no snapshot is written: an unnamed document must not collide
    /// with another unnamed one.
    ///
    /// The key is hex because it becomes a file name on every native carrier
    /// ([`RecoveryKey::from_hex`] rejects anything else, so it cannot escape the
    /// store's directory).
    pub(crate) fn recovery_key(&self) -> Option<RecoveryKey> {
        let target = self.source_target.borrow().clone();
        if let Some(target) = target.filter(|target| !target.opaque.is_empty()) {
            return RecoveryKey::from_hex(&sha256_hex(target.opaque.as_bytes()));
        }
        let uuid = {
            let controller = self.controller.borrow();
            controller.persistence()?.document_uuid.clone()?
        };
        RecoveryKey::from_hex(&sha256_hex(format!("uuid:{uuid}").as_bytes()))
    }

    /// The effective recovery interval from the preference (ADR-0037 D12).
    ///
    /// Read per tick, so a settings write takes effect on the next tick without
    /// rescheduling anything. `0` means "off" and is returned as
    /// [`Duration::ZERO`].
    fn recovery_interval(&self) -> Duration {
        Duration::from_secs(u64::from(
            self.viewer_config
                .borrow()
                .effective()
                .ui
                .recovery
                .interval_seconds,
        ))
    }

    /// One tick of the periodic snapshot writer.
    ///
    /// Infallible by design: it runs inside the timer tick, where an error would
    /// turn a routine "the recovery directory is not writable" into a failed
    /// tick. The encode/store work runs on a background worker; this tick only
    /// captures the immutable input, submits it, and polls the previous job.
    ///
    /// The interval is armed by the first dirty tick and enforced per tick after
    /// it, which is what makes "nothing at t=0, one snapshot at t=<interval>"
    /// true without a background timer. `intervalSeconds = 0` disables the
    /// writes entirely and leaves no interval armed.
    pub(crate) fn tick_recovery(&self) {
        // The worker mailbox only holds the latest job; poll before submitting
        // so a completed outcome is never overwritten by a new submission.
        self.poll_recovery_completion();

        let interval = self.recovery_interval();
        if interval.is_zero() {
            // "Off" writes nothing and keeps nothing armed, so turning it back
            // on starts from a full interval rather than an inherited deadline.
            self.signal_recovery_cancel();
            self.recovery.borrow_mut().last_attempt = None;
            return;
        }
        if !self.document_ready() {
            // The vendor pass of a newly installed document has not persisted its
            // rows yet; a snapshot now would be a baseline missing them
            // (ADR-0030 D9). Do not arm the interval until the document is ready.
            self.signal_recovery_cancel();
            return;
        }
        // A direct session mutation of a file-level setting, the named UCS
        // table or the named layer-state store (for example through the
        // command-line argument path) may not have marked the header dirty yet;
        // sync before asking. The recovery snapshot itself carries the live
        // session values, exactly like a durable save.
        self.controller.borrow_mut().sync_file_settings_dirty();
        if !self.controller.borrow().is_dirty() {
            // Clean: nothing to snapshot, and the next edit starts a fresh
            // interval instead of inheriting one that expired while there was
            // nothing to save. Keep an in-flight completion observable so a
            // write that raced a save is cleaned by the saved-revision rule.
            self.signal_recovery_cancel();
            self.recovery.borrow_mut().last_attempt = None;
            return;
        }
        let Some(store) = self.persistence_store() else {
            self.cancel_recovery();
            return;
        };
        let Some(archive) = self.document_archive() else {
            self.cancel_recovery();
            return;
        };
        let Some(key) = self.recovery_key() else {
            self.cancel_recovery();
            return;
        };

        #[cfg(not(target_arch = "wasm32"))]
        {
            {
                let state = self.recovery.borrow();
                if state.in_flight.is_some() || state.worker_failed {
                    return;
                }
            }
            let now = (self.recovery_now)();
            let due = {
                let mut state = self.recovery.borrow_mut();
                match state.last_attempt {
                    Some(at) if now.saturating_duration_since(at) < interval => false,
                    Some(_) => true,
                    None => {
                        // Arm the interval; the first snapshot is one interval away.
                        state.last_attempt = Some(now);
                        false
                    }
                }
            };
            if !due {
                return;
            }

            let (snapshot, persistence, display_name) = {
                let controller = self.controller.borrow();
                let Some(persistence) = controller.persistence().cloned() else {
                    return;
                };
                let Ok(snapshot) = controller.capture_snapshot_input(None) else {
                    let error = CadError::InvalidInput("no document is open".into());
                    self.note_recovery_failure(&key, &error);
                    return;
                };
                (snapshot, persistence, controller.document_name_hint.clone())
            };
            let construction_nonce = snapshot.drawing().scene_identity().construction_nonce;
            let document_uuid = persistence.document_uuid.clone();
            let open_revision = persistence
                .open_revision
                .map_or(u64::MAX, |revision| revision.0);
            let cancel = Arc::new(AtomicBool::new(false));
            let progress = Arc::new(std::sync::Mutex::new(RecoveryProgress::new()));
            let input = RecoveryInput {
                snapshot,
                archive,
                store: Arc::clone(&store),
                key: key.clone(),
                document_uuid: document_uuid.clone(),
                display_name,
                open_revision,
                cancel: Arc::clone(&cancel),
                progress: Arc::clone(&progress),
            };

            let mut state = self.recovery.borrow_mut();
            if state.worker.is_none() {
                match cad_app::background::LatestTask::new("yacr-recovery-snapshot", run_recovery) {
                    Ok(worker) => state.worker = Some(worker),
                    Err(error) => {
                        state.worker_failed = true;
                        drop(state);
                        if let Err(error) = self
                            .set_external_status(format!("recovery.worker_unavailable: {error}"))
                        {
                            self.note_post_commit_error(&error);
                        }
                        return;
                    }
                }
            }
            let worker = state.worker.as_ref().expect("created above");
            let generation = worker.submit(input);
            // Record the attempt before the (fallible) encode, so a failing
            // store is retried once per interval, not once per tick.
            state.last_attempt = Some(now);
            state.in_flight = Some(RecoveryInFlight {
                key,
                construction_nonce,
                document_uuid,
                store,
                cancel,
                generation,
            });
            state.progress = Some(progress);
        }

        #[cfg(target_arch = "wasm32")]
        {
            // A wasm carrier that installs a recovery store cannot use an OS
            // worker. Refuse by name instead of blocking the browser thread with
            // a synchronous encode (rule 10).
            let _ = (store, archive, key);
            if !self.recovery.borrow().worker_failed {
                self.recovery.borrow_mut().worker_failed = true;
                if let Err(error) =
                    self.set_external_status("recovery.worker_unavailable: wasm32".to_string())
                {
                    self.note_post_commit_error(&error);
                }
            }
        }
    }

    /// Live progress of the background recovery writer, or `None` when idle.
    pub fn recovery_progress(&self) -> Option<RecoveryProgressSnapshot> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let progress = self.recovery.borrow().progress.clone()?;
            progress.lock().ok().map(|progress| progress.snapshot())
        }
        #[cfg(target_arch = "wasm32")]
        {
            None
        }
    }

    /// Cancel any in-flight encode and clear its progress.
    ///
    /// The worker may already be inside `snapshot_at`/`archive.write`; the
    /// cancel flag is checked before the store write, and a write that raced the
    /// cancel is discarded by the completion's revision rule.
    pub(crate) fn cancel_recovery(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut state = self.recovery.borrow_mut();
            if let Some(worker) = state.worker.as_ref() {
                worker.cancel();
            }
            if let Some(in_flight) = state.in_flight.take() {
                in_flight.cancel.store(true, Ordering::SeqCst);
            }
            state.progress = None;
        }
    }

    /// Flag an in-flight encode as superseded without dropping its completion.
    ///
    /// `discard_recovery` uses this: the worker may already be inside the store
    /// write, so the completion still has to be observed and cleaned up if it
    /// raced the durable save.
    fn signal_recovery_cancel(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let state = self.recovery.borrow();
            if let Some(in_flight) = state.in_flight.as_ref() {
                in_flight.cancel.store(true, Ordering::SeqCst);
            }
        }
    }

    /// Take the worker's terminal outcome (native only).
    fn poll_recovery_completion(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (completed, failure) = {
                let state = self.recovery.borrow();
                let Some(worker) = state.worker.as_ref() else {
                    return;
                };
                (worker.take_completed(), worker.take_failure())
            };
            if let Some((generation, encoded)) = completed {
                let in_flight = {
                    let mut state = self.recovery.borrow_mut();
                    let Some(in_flight) = state.in_flight.take() else {
                        return;
                    };
                    state.progress = None;
                    in_flight
                };
                if generation != in_flight.generation {
                    return;
                }
                match encoded.result {
                    Err(reason) if reason == "recovery.cancelled" => {}
                    Err(reason) => {
                        self.note_recovery_failure(&encoded.key, &CadError::Unsupported(reason))
                    }
                    Ok(()) => self.accept_recovered(in_flight, encoded),
                }
                return;
            }
            if let Some((generation, text)) = failure {
                let in_flight = {
                    let mut state = self.recovery.borrow_mut();
                    let Some(in_flight) = state.in_flight.take() else {
                        return;
                    };
                    state.progress = None;
                    in_flight
                };
                if generation != in_flight.generation {
                    return;
                }
                self.note_recovery_failure(
                    &in_flight.key,
                    &CadError::Unsupported(format!("recovery.worker: {text}")),
                );
            }
        }
    }

    /// Decide whether a completed recovery write still describes this document.
    ///
    /// The encode can take seconds, so a concurrent edit must **not** invalidate
    /// it: only the document identity, the store/key, readiness, and
    /// `snapshot.revision > saved_revision` are checked. A save that raced the
    /// write leaves a stale file whose revision is at/below `saved_revision`;
    /// it is discarded here.
    #[cfg(not(target_arch = "wasm32"))]
    fn accept_recovered(&self, in_flight: RecoveryInFlight, encoded: RecoveryEncoded) {
        let current = {
            let controller = self.controller.borrow();
            let saved_revision = controller.persistence().map(|state| state.saved_revision);
            let document_uuid = controller
                .persistence()
                .and_then(|state| state.document_uuid.clone());
            let nonce = controller
                .drawing()
                .map(|drawing| drawing.scene_identity().construction_nonce);
            (saved_revision, document_uuid, nonce)
        };
        let current_key = self.recovery_key();
        let same_store = self
            .persistence_store()
            .is_some_and(|store| Arc::ptr_eq(&store, &in_flight.store));
        let stale = current_key.as_ref() != Some(&encoded.key)
            || !same_store
            || current.1 != in_flight.document_uuid
            || current.2 != Some(in_flight.construction_nonce)
            || current.0.is_some_and(|saved| encoded.revision <= saved)
            || !self.document_ready();
        if stale {
            if same_store && current.0.is_some_and(|saved| encoded.revision <= saved) {
                let _ = self.discard_recovery(Some(&encoded.key));
            }
            return;
        }
        self.recovery.borrow_mut().failed_key = None;
        if !self.recovery.borrow().saved_reported {
            self.recovery.borrow_mut().saved_reported = true;
            self.record_status("recovery.saved", &[]);
        }
        if encoded.resources_omitted && !self.recovery.borrow().resources_omitted_reported {
            self.recovery.borrow_mut().resources_omitted_reported = true;
            // A technical status, not a catalog key: this lane does not own the
            // i18n catalog, and the stable marker is what a diagnostic keys on.
            // The line says what was left out and what still keeps the bytes.
            let text = format!(
                "{}: recovery snapshots never pack external resources; \
                 the document's own .ymodel keeps them",
                cad_domain::ymodel::markers::RECOVERY_RESOURCES_OMITTED
            );
            if let Err(error) = self.set_external_status(text) {
                self.note_post_commit_error(&error);
            }
        }
    }

    /// Discard the snapshot filed under `key` after a durable save.
    ///
    /// Returns the store's reason when it refused. The caller keeps the save a
    /// success regardless — the bytes are on disk, and a snapshot left behind can
    /// only be discarded as stale at the next open, never offered (the revision
    /// rule in [`Self::observe_recovery_on_install`]) — but it reports the
    /// refusal instead of hiding it.
    ///
    /// `key` is the key the snapshot was written under, captured **before** the
    /// save mutates `source_target`: a first save (uuid key → path key) and a
    /// Save As would otherwise look for the snapshot under the new name and leave
    /// the old one behind.
    pub(crate) fn discard_recovery(&self, key: Option<&RecoveryKey>) -> Option<String> {
        // A durable save or a stale discard invalidates any encode still in
        // flight. Signal the cancel before touching the store, but keep the job
        // observable: a write that raced the signal is discarded again by the
        // completion's `revision <= saved_revision` rule.
        self.signal_recovery_cancel();
        let store = self.persistence_store()?;
        let key = key?;
        match store.discard_recovery(key) {
            Ok(()) => {
                self.recovery.borrow_mut().failed_key = None;
                None
            }
            Err(error) => Some(error_text(&error)),
        }
    }

    /// Offer (or discard) an existing snapshot for the document just installed.
    ///
    /// Called once per document install, after `note_document_replaced` **and**
    /// after `source_target` names the new document (the key is derived from it).
    ///
    /// * `record.revision > saved_revision` — the snapshot holds work the file
    ///   does not: report it, naming the file to open.
    /// * `record.revision <= saved_revision` — stale; discard silently. Offering
    ///   it would be the rollback D12 forbids.
    /// * a store that cannot read it — an explicit status: there *may* be work
    ///   that cannot be read, which is never silence.
    ///
    /// A carrier with no store is silent: there is nothing to read, and calling
    /// that "unavailable" on every open of every carrier would be noise.
    pub(crate) fn observe_recovery_on_install(&self) {
        // The previous document's in-flight encode must not outlive the install
        // (and must not race the load/discard below).
        self.cancel_recovery();
        let Some(store) = self.persistence_store() else {
            return;
        };
        let Some(key) = self.recovery_key() else {
            return;
        };
        let saved_revision = {
            let controller = self.controller.borrow();
            match controller.persistence() {
                Some(persistence) => persistence.saved_revision,
                None => return,
            }
        };
        let snapshot = match store.load_recovery(&key) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.record_status("recovery.unavailable", &[("error", &error_text(&error))]);
                return;
            }
        };
        let Some(snapshot) = snapshot else {
            return;
        };
        if snapshot.record.revision > saved_revision {
            let revision = snapshot.record.revision.0.to_string();
            match store.recovery_hint(&key) {
                Some(path) => {
                    self.record_status(
                        "recovery.available",
                        &[("path", &path), ("revision", &revision)],
                    );
                }
                None => {
                    // No filesystem path (a SAF URI, a browser handle): name the
                    // snapshot rather than inventing a location for it.
                    let name = snapshot
                        .record
                        .display_name
                        .clone()
                        .unwrap_or_else(|| key.as_str().to_string());
                    self.record_status(
                        "recovery.available_no_hint",
                        &[("name", &name), ("revision", &revision)],
                    );
                }
            }
            return;
        }
        if let Err(error) = store.discard_recovery(&key) {
            self.record_status("recovery.discard_failed", &[("error", &error_text(&error))]);
        }
    }

    /// Report one snapshot failure per document, then stay quiet.
    ///
    /// The latch is keyed on the document's recovery key and cleared by a
    /// successful write, a successful discard, or a document replacement — so a
    /// repaired store reports again, while a permanently broken one costs one
    /// status line.
    #[cfg(not(target_arch = "wasm32"))]
    fn note_recovery_failure(&self, key: &RecoveryKey, error: &CadError) {
        {
            let mut state = self.recovery.borrow_mut();
            if state.failed_key.as_ref() == Some(key) {
                return;
            }
            state.failed_key = Some(key.clone());
        }
        self.record_status("recovery.failed", &[("error", &error_text(error))]);
    }
}

/// The snapshot a recovery write stores: the document **without** its bundled
/// external resources (ADR-0040 D11).
///
/// Returns the snapshot plus whether anything was dropped, so the caller can
/// publish `recovery.resources_omitted` rather than dropping it silently. The
/// self-containment flag is cleared too: the snapshot packs nothing, and a
/// `true` there would claim otherwise (and would force a minor-5 archive for a
/// file with no resources, D12).
///
/// The mapping table is removed with the payloads: leaving its rows behind would
/// name `resources/<kind>/<key>` entries the archive no longer carries, which the
/// reader refuses as `ymodel.invalid_document`.
#[cfg(not(target_arch = "wasm32"))]
fn recovery_snapshot(mut snapshot: cad_db::DocumentSnapshot) -> (cad_db::DocumentSnapshot, bool) {
    let omitted = snapshot.header.embed_resources || !snapshot.resources.is_empty();
    snapshot.header.embed_resources = false;
    snapshot.resources.clear();
    snapshot.resource_names.clear();
    snapshot.resource_sources.clear();
    snapshot.tables.rows.remove(&cad_db::TableKind::Resources);
    (snapshot, omitted)
}
