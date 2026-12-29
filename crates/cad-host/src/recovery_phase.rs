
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
