#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const YMODEL_PATH: &str = "/tmp/plan.ymodel";
pub(crate) const RECOVERY_HINT: &str = "/home/user/.config/yacr/recovery/0123.ymodel";
/// What one `save_recovery` call saw.
#[derive(Debug, Clone)]
pub(crate) struct SavedSnapshot {
    key: String,
    revision: Revision,
    bytes: Vec<u8>,
    document_uuid: Option<String>,
}
/// A fake recovery store: records what the host asked for, answers `load` with a
/// canned snapshot.
#[derive(Default)]
pub(crate) struct FakePersistence {
    pub(crate) saved: Mutex<Vec<SavedSnapshot>>,
    pub(crate) discarded: Mutex<Vec<String>>,
    loaded: Mutex<Option<RecoverySnapshot>>,
    /// What `list_recovery` answers.
    pub(crate) listed: Mutex<Vec<RecoveryRecord>>,
    /// The key the last `load_recovery` was asked for.
    loaded_for: Mutex<Option<String>>,
    /// When set, every `save_recovery` refuses with this reason.
    pub(crate) save_error: Mutex<Option<String>>,
    hint: Option<String>,
}
impl FakePersistence {
    pub(crate) fn ready(loaded: Option<RecoverySnapshot>) -> Arc<FakePersistence> {
        Arc::new(FakePersistence {
            loaded: Mutex::new(loaded),
            hint: Some(RECOVERY_HINT.to_string()),
            ..FakePersistence::default()
        })
    }
}
impl Persistence for FakePersistence {
    fn save_recovery(&self, record: &RecoveryRecord, bytes: &[u8]) -> CadResult<()> {
        if let Some(reason) = self.save_error.lock().unwrap().clone() {
            return Err(CadError::Unsupported(reason));
        }
        self.saved.lock().unwrap().push(SavedSnapshot {
            key: record.key.clone(),
            revision: record.revision,
            bytes: bytes.to_vec(),
            document_uuid: record.document_uuid.clone(),
        });
        Ok(())
    }

    fn load_recovery(&self, key: &RecoveryKey) -> CadResult<Option<RecoverySnapshot>> {
        *self.loaded_for.lock().unwrap() = Some(key.as_str().to_string());
        Ok(self.loaded.lock().unwrap().clone())
    }

    fn recovery_hint(&self, _key: &RecoveryKey) -> Option<String> {
        self.hint.clone()
    }

    fn list_recovery(&self) -> CadResult<Vec<RecoveryRecord>> {
        Ok(self.listed.lock().unwrap().clone())
    }

    fn discard_recovery(&self, key: &RecoveryKey) -> CadResult<()> {
        self.discarded
            .lock()
            .unwrap()
            .push(key.as_str().to_string());
        Ok(())
    }
}
/// A test gate that holds `SnapshotArchive::write` until released.
#[derive(Default)]
pub(crate) struct WriteGate {
    open: Mutex<bool>,
    wake: std::sync::Condvar,
}
impl WriteGate {
    pub(crate) fn wait(&self) {
        let mut open = self.open.lock().unwrap();
        while !*open {
            open = self.wake.wait(open).unwrap();
        }
    }

    pub(crate) fn release(&self) {
        *self.open.lock().unwrap() = true;
        self.wake.notify_all();
    }
}

/// A fake carrier archive: one canned decode result and a configurable encoder.
pub(crate) struct SnapshotArchive {
    read: Result<LoadedArchive, ArchiveError>,
    fail_write: bool,
    writes: Mutex<Vec<Revision>>,
    gate: Option<Arc<WriteGate>>,
}
impl SnapshotArchive {
    pub(crate) fn new(loaded: LoadedArchive) -> Arc<SnapshotArchive> {
        Arc::new(SnapshotArchive {
            read: Ok(loaded),
            fail_write: false,
            writes: Mutex::new(Vec::new()),
            gate: None,
        })
    }

    pub(crate) fn failing_write() -> Arc<SnapshotArchive> {
        Arc::new(SnapshotArchive {
            read: Err(ArchiveError::new("ymodel.invalid_document", "unused")),
            fail_write: true,
            writes: Mutex::new(Vec::new()),
            gate: None,
        })
    }

    /// An encoder that blocks inside `write` until the returned gate is released.
    pub(crate) fn blocking_write(loaded: LoadedArchive) -> (Arc<SnapshotArchive>, Arc<WriteGate>) {
        let gate = Arc::new(WriteGate::default());
        let archive = Arc::new(SnapshotArchive {
            read: Ok(loaded),
            fail_write: false,
            writes: Mutex::new(Vec::new()),
            gate: Some(gate.clone()),
        });
        (archive, gate)
    }

    pub(crate) fn writes(&self) -> Vec<Revision> {
        self.writes.lock().unwrap().clone()
    }
}
impl DocumentArchive for SnapshotArchive {
    fn read(&self, _bytes: &[u8]) -> Result<LoadedArchive, ArchiveError> {
        self.read.clone()
    }

    fn write(&self, request: &ArchiveWrite<'_>) -> Result<ArchiveBytes, ArchiveError> {
        if let Some(gate) = &self.gate {
            gate.wait();
        }
        if self.fail_write {
            return Err(ArchiveError::new(
                "ymodel.invalid_document",
                "the encoder refused",
            ));
        }
        self.writes.lock().unwrap().push(request.snapshot.revision);
        Ok(ArchiveBytes {
            bytes: b"RECOVERY-ARCHIVE-BYTES".to_vec(),
            saved_revision: request.snapshot.revision,
        })
    }
}
/// A platform with a tiny in-memory disk and a synchronous save target.
#[derive(Default)]
pub(crate) struct RecoveryFiles {
    events: RefCell<Vec<FileEvent>>,
    pub(crate) disk: RefCell<BTreeMap<String, Vec<u8>>>,
    pub(crate) written: RefCell<Vec<String>>,
    source: RefCell<Option<FileTarget>>,
    /// The target the last `begin_open_target` saw.
    pub(crate) opened: RefCell<Option<FileTarget>>,
}
impl PlatformFiles for RecoveryFiles {
    fn begin_open(&self) -> CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, target: &FileTarget) -> CadResult<()> {
        *self.opened.borrow_mut() = Some(target.clone());
        Ok(())
    }
    fn begin_save(&self, purpose: SavePurpose, default_name: &str) -> CadResult<()> {
        let target = match self.source.borrow().as_ref() {
            Some(source) => source.clone(),
            None => FileTarget {
                display_name: default_name.to_string(),
                opaque: format!("/tmp/{default_name}"),
            },
        };
        self.events
            .borrow_mut()
            .push(FileEvent::SaveTarget { purpose, target });
        Ok(())
    }
    fn write_atomic(&self, target: &FileTarget, bytes: &[u8]) -> CadResult<()> {
        self.written.borrow_mut().push(target.display_name.clone());
        self.disk
            .borrow_mut()
            .insert(target.opaque.clone(), bytes.to_vec());
        Ok(())
    }
    fn set_source(&self, target: Option<&FileTarget>) {
        *self.source.borrow_mut() = target.cloned();
    }
    fn read_target(&self, target: &FileTarget) -> Result<Vec<u8>, String> {
        self.disk
            .borrow()
            .get(&target.opaque)
            .cloned()
            .ok_or_else(|| "read-target: not found".to_string())
    }
    fn poll(&self) -> Vec<FileEvent> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
}
pub(crate) fn target() -> FileTarget {
    FileTarget {
        display_name: "plan.ymodel".to_string(),
        opaque: YMODEL_PATH.to_string(),
    }
}
pub(crate) fn manifest(saved_revision: Revision) -> ManifestSummary {
    ManifestSummary {
        format: FormatVersion {
            read: 1,
            write: 1,
            minor: 0,
        },
        document_uuid: "doc-uuid-1".to_string(),
        open_revision: Revision(0),
        saved_revision,
        foreign_entries: Vec::new(),
    }
}
/// A real snapshot of a real one-line document, produced by the same
/// `snapshot_document` the save path uses, plus the manifest that would have
/// produced it (so the installed document is not dirty).
pub(crate) fn loaded_archive() -> (Revision, LoadedArchive) {
    let mut source =
        cad_app::host::HostController::with_blank_document([800.0, 600.0]).expect("blank session");
    source.create_line(p(0.0, 0.0), p(10.0, 0.0)).expect("line");
    let snapshot = source.snapshot_document().expect("snapshot");
    let revision = snapshot.revision;
    let manifest = manifest(revision);
    (revision, LoadedArchive { snapshot, manifest })
}
/// A core over the fake files, with a controllable monotonic clock.
pub(crate) fn recovery_core(files: Rc<RecoveryFiles>) -> (HostCore, Rc<Cell<u64>>) {
    let mut core = core_with_caps(files, capabilities(false));
    let now_ms = Rc::new(Cell::new(0_u64));
    let clock = now_ms.clone();
    let base = std::time::Instant::now();
    core.set_recovery_clock_for_test(Rc::new(move || {
        base + std::time::Duration::from_millis(clock.get())
    }));
    (core, now_ms)
}
/// Drive the recovery tick until `done` holds (the worker runs on a real
/// thread, so the owner only polls).
pub(crate) fn drive_recovery_until(core: &HostCore, mut done: impl FnMut() -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        core.tick_recovery();
        if done() {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the recovery worker did not settle"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}
/// The key the host derives for `opaque`, computed independently of
/// `HostCore::recovery_key`.
pub(crate) fn key_for(opaque: &str) -> String {
    RecoveryKey::from_hex(&crate::sha256_hex(opaque.as_bytes()))
        .expect("hex")
        .as_str()
        .to_string()
}
pub(crate) fn offer(record_revision: Revision) -> RecoverySnapshot {
    RecoverySnapshot {
        record: RecoveryRecord {
            // The fake store answers any key; the host must still ask for the
            // derived one (asserted separately).
            key: key_for(YMODEL_PATH),
            document_uuid: Some("doc-uuid-1".to_string()),
            revision: record_revision,
            display_name: Some("plan.ymodel".to_string()),
            saved_at_ms: 0,
        },
        bytes: b"RECOVERY-ARCHIVE-BYTES".to_vec(),
    }
}
#[test]
pub(crate) fn a_dirty_document_snapshots_once_per_interval() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, now_ms) = recovery_core(files.clone());
    let archive = SnapshotArchive::new(loaded_archive().1);
    let store = FakePersistence::ready(None);
    core.set_document_archive(Some(archive.clone()));
    core.set_persistence(Some(store.clone()));

    // One real edit: the document is dirty at revision 1.
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 5.0), p(5.0, 5.0))
        .expect("edit");
    let revision = core
        .controller
        .borrow()
        .drawing()
        .expect("drawing")
        .revision();
    assert!(core.controller.borrow().is_dirty());
    let key = core.recovery_key().expect("a dirty document has a key");

    // The first dirty tick only arms the interval.
    core.tick().expect("tick");
    assert!(
        store.saved.lock().unwrap().is_empty(),
        "no snapshot before the interval elapses"
    );

    now_ms.set(59_999);
    core.tick().expect("tick");
    assert!(
        store.saved.lock().unwrap().is_empty(),
        "59.999 s is still inside the interval"
    );

    now_ms.set(RECOVERY_INTERVAL.as_millis() as u64);
    drive_recovery_until(&core, || !store.saved.lock().unwrap().is_empty());
    let saved = store.saved.lock().unwrap().clone();
    assert_eq!(saved.len(), 1, "exactly one snapshot at the deadline");
    assert_eq!(
        saved[0].revision, revision,
        "the snapshot is the current revision, from the save path's own encode"
    );
    assert_eq!(saved[0].key, key.as_str(), "filed under the document's key");
    assert_eq!(saved[0].bytes, b"RECOVERY-ARCHIVE-BYTES");
    assert_eq!(
        saved[0].document_uuid,
        core.controller
            .borrow()
            .persistence()
            .and_then(|state| state.document_uuid.clone()),
        "the snapshot records the document identity, not an invented one"
    );
    assert_eq!(
        archive.writes(),
        vec![revision],
        "the encode went through the carrier archive"
    );

    // A second tick inside the next interval writes nothing more.
    now_ms.set(RECOVERY_INTERVAL.as_millis() as u64 + 1);
    core.tick().expect("tick");
    assert_eq!(store.saved.lock().unwrap().len(), 1);
}
#[test]
pub(crate) fn a_clean_document_never_snapshots() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, now_ms) = recovery_core(files);
    let archive = SnapshotArchive::new(loaded_archive().1);
    let store = FakePersistence::ready(None);
    core.set_document_archive(Some(archive.clone()));
    core.set_persistence(Some(store.clone()));
    assert!(!core.controller.borrow().is_dirty(), "nothing was edited");

    for millis in [0, 60_000, 600_000] {
        now_ms.set(millis);
        core.tick().expect("tick");
    }

    assert!(
        store.saved.lock().unwrap().is_empty(),
        "a clean document has nothing to recover"
    );
    assert!(archive.writes().is_empty(), "nothing is even encoded");
}
#[test]
pub(crate) fn a_blocked_encode_returns_from_the_tick_and_publishes_progress() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, now_ms) = recovery_core(files);
    let (archive, gate) = SnapshotArchive::blocking_write(loaded_archive().1);
    let store = FakePersistence::ready(None);
    core.set_document_archive(Some(archive));
    core.set_persistence(Some(store.clone()));
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 6.0), p(6.0, 6.0))
        .expect("edit");

    now_ms.set(0);
    core.tick_recovery();
    now_ms.set(RECOVERY_INTERVAL.as_millis() as u64);
    let started = std::time::Instant::now();
    core.tick_recovery();
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "submitting the recovery encode must not block the owner tick"
    );
    assert!(
        core.recovery_progress().is_some(),
        "the worker's live phase is exposed while it runs"
    );
    assert!(
        store.saved.lock().unwrap().is_empty(),
        "nothing is written while the encoder is blocked"
    );

    // A later tick while the worker is still blocked also returns immediately.
    let again = std::time::Instant::now();
    core.tick_recovery();
    assert!(again.elapsed() < std::time::Duration::from_secs(1));
    assert!(core.recovery_progress().is_some());

    gate.release();
    drive_recovery_until(&core, || {
        !store.saved.lock().unwrap().is_empty() && core.recovery_progress().is_none()
    });
    assert_eq!(store.saved.lock().unwrap().len(), 1);
    assert!(
        core.recovery_progress().is_none(),
        "the running block is cleared on the terminal outcome"
    );
}

#[test]
pub(crate) fn an_edit_during_the_encode_keeps_the_snapshot() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, now_ms) = recovery_core(files);
    let (archive, gate) = SnapshotArchive::blocking_write(loaded_archive().1);
    let store = FakePersistence::ready(None);
    core.set_document_archive(Some(archive));
    core.set_persistence(Some(store.clone()));
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 8.0), p(8.0, 8.0))
        .expect("edit");

    now_ms.set(0);
    core.tick_recovery();
    now_ms.set(RECOVERY_INTERVAL.as_millis() as u64);
    core.tick_recovery();
    let captured = core
        .controller
        .borrow()
        .drawing()
        .expect("drawing")
        .revision();
    // An edit while the worker is encoding advances the document revision. It
    // must not invalidate the in-flight snapshot: only identity + saved-revision
    // are checked on completion.
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 9.0), p(9.0, 9.0))
        .expect("concurrent edit");
    gate.release();
    drive_recovery_until(&core, || !store.saved.lock().unwrap().is_empty());
    let saved = store.saved.lock().unwrap().clone();
    assert_eq!(saved.len(), 1);
    assert_eq!(
        saved[0].revision, captured,
        "the snapshot carries the revision captured at submit time"
    );
}

#[test]
pub(crate) fn a_save_cancels_the_in_flight_encode_before_it_writes() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, now_ms) = recovery_core(files);
    let (archive, gate) = SnapshotArchive::blocking_write(loaded_archive().1);
    let store = FakePersistence::ready(None);
    core.set_document_archive(Some(archive));
    core.set_persistence(Some(store.clone()));
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 10.0), p(10.0, 10.0))
        .expect("edit");

    now_ms.set(0);
    core.tick_recovery();
    now_ms.set(RECOVERY_INTERVAL.as_millis() as u64);
    core.tick_recovery();
    let key = core.recovery_key().expect("key");
    core.discard_recovery(Some(&key));
    gate.release();
    drive_recovery_until(&core, || core.recovery_progress().is_none());
    assert!(
        store.saved.lock().unwrap().is_empty(),
        "a cancelled encode must not write the store"
    );
    assert!(core.recovery_progress().is_none());
}

#[test]
pub(crate) fn a_successful_native_save_discards_the_snapshot() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, _now_ms) = recovery_core(files.clone());
    let store = FakePersistence::ready(None);
    core.set_document_archive(Some(SnapshotArchive::new(loaded_archive().1)));
    core.set_persistence(Some(store.clone()));
    // The document was opened from this target, so the snapshot is filed under
    // the target's key. The fake disk holds the file we are saving over.
    files
        .disk
        .borrow_mut()
        .insert(YMODEL_PATH.to_string(), b"ORIGINAL-BYTES".to_vec());
    *core.source_target.borrow_mut() = Some(target());
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 1.0), p(1.0, 1.0))
        .expect("edit");

    core.request_save()
        .expect("the save funnel grades a status");

    assert_eq!(
        files.written.borrow().len(),
        1,
        "the document's own file was written"
    );
    assert_eq!(
        store.discarded.lock().unwrap().clone(),
        vec![key_for(YMODEL_PATH)],
        "the snapshot for the current key is discarded after the write"
    );
    let status = core.last_status().expect("status");
    let (key, _) = catalog(&status);
    assert_eq!(
        key, "save.exported_ymodel",
        "a clean save keeps its ordinary status"
    );
}
#[test]
pub(crate) fn a_newer_snapshot_is_offered_when_the_document_installs() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, _now_ms) = recovery_core(files);
    let (saved_revision, loaded) = loaded_archive();
    let newer = Revision(saved_revision.0 + 6);
    let store = FakePersistence::ready(Some(offer(newer)));
    core.set_document_archive(Some(SnapshotArchive::new(loaded)));
    // Installed before the open, exactly like the carrier bootstrap: the install
    // anchor itself must find the record.
    core.set_persistence(Some(store.clone()));

    core.deliver_external_open(target(), Arc::from(b"archive bytes".to_vec()))
        .expect("the archive installs");

    assert_eq!(
        store.loaded_for.lock().unwrap().as_deref(),
        Some(key_for(YMODEL_PATH).as_str()),
        "the record is looked up under the opened target's key"
    );
    let status = core.last_status().expect("a status");
    let (key, args) = catalog(&status);
    assert_eq!(key, "recovery.available");
    assert_eq!(
        args.get("path").map(String::as_str),
        Some(RECOVERY_HINT),
        "the status names the file to open"
    );
    let expected_revision = newer.0.to_string();
    assert_eq!(
        args.get("revision").map(String::as_str),
        Some(expected_revision.as_str())
    );
    assert!(
        store.discarded.lock().unwrap().is_empty(),
        "a newer snapshot is offered, never discarded"
    );
}
