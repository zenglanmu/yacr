#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_stale_snapshot_is_discarded_instead_of_offered() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, _now_ms) = recovery_core(files);
    let (saved_revision, loaded) = loaded_archive();
    // At the saved revision: equal is stale, not "recoverable" (D12 forbids
    // presenting anything that could roll the file back).
    let store = FakePersistence::ready(Some(offer(saved_revision)));
    core.set_document_archive(Some(SnapshotArchive::new(loaded)));
    core.set_persistence(Some(store.clone()));

    core.deliver_external_open(target(), Arc::from(b"archive bytes".to_vec()))
        .expect("the archive installs");

    assert_eq!(
        store.discarded.lock().unwrap().clone(),
        vec![key_for(YMODEL_PATH)],
        "a stale snapshot is discarded, not offered"
    );
    // The install's own status is untouched: a stale discard is silent.
    let install_status = core.last_status().expect("the open status");
    let (key, _) = catalog(&install_status);
    assert_ne!(key, "recovery.available");
    assert_ne!(key, "recovery.available_no_hint");
}
#[test]
pub(crate) fn without_a_recovery_store_nothing_is_written() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, now_ms) = recovery_core(files.clone());
    let archive = SnapshotArchive::new(loaded_archive().1);
    core.set_document_archive(Some(archive.clone()));
    // No `set_persistence`: this carrier has no durable private directory.
    assert!(core.persistence_store().is_none());
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 2.0), p(2.0, 2.0))
        .expect("edit");
    let status_before = core.last_status();

    now_ms.set(0);
    core.tick().expect("tick");
    now_ms.set(RECOVERY_INTERVAL.as_millis() as u64 * 2);
    core.tick().expect("tick");

    assert!(archive.writes().is_empty(), "nothing is encoded");
    assert_eq!(
        core.last_status(),
        status_before,
        "no per-tick status spam for a carrier without recovery"
    );
    // The open anchor is equally silent instead of failing.
    core.observe_recovery_on_install();
    assert_eq!(core.last_status(), status_before);
}
#[test]
pub(crate) fn a_failed_save_keeps_the_snapshot() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, _now_ms) = recovery_core(files.clone());
    let store = FakePersistence::ready(None);
    // The encoder refuses: the save fails after the conflict check but before any
    // bytes reach the document's file.
    core.set_document_archive(Some(SnapshotArchive::failing_write()));
    core.set_persistence(Some(store.clone()));
    files
        .disk
        .borrow_mut()
        .insert(YMODEL_PATH.to_string(), b"ORIGINAL-BYTES".to_vec());
    *core.source_target.borrow_mut() = Some(target());
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 3.0), p(3.0, 3.0))
        .expect("edit");

    core.request_save()
        .expect("the save funnel grades a status");

    assert!(files.written.borrow().is_empty(), "nothing was written");
    assert!(
        store.discarded.lock().unwrap().is_empty(),
        "a failed save must not discard the snapshot (that would delete the only copy)"
    );
    let status = core.last_status().expect("status");
    let (key, _) = catalog(&status);
    assert_eq!(key, "save.export_failed");
    assert!(
        core.controller.borrow().is_dirty(),
        "a refused save leaves the document dirty"
    );
}
#[test]
pub(crate) fn a_refusing_store_is_reported_once_per_document() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, now_ms) = recovery_core(files);
    let archive = SnapshotArchive::new(loaded_archive().1);
    let store = FakePersistence::ready(None);
    *store.save_error.lock().unwrap() = Some("recovery.store.mkdir: denied".to_string());
    core.set_document_archive(Some(archive));
    core.set_persistence(Some(store));
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 4.0), p(4.0, 4.0))
        .expect("edit");

    now_ms.set(0);
    core.tick().expect("tick");
    now_ms.set(RECOVERY_INTERVAL.as_millis() as u64);
    drive_recovery_until(&core, || {
        matches!(
            core.last_status(),
            Some(StatusMessage::Catalog { key, .. }) if key == "recovery.failed"
        )
    });
    let warning = core.last_status().expect("an explicit warning");
    let (key, args) = catalog(&warning);
    assert_eq!(key, "recovery.failed");
    assert!(
        args.get("error")
            .is_some_and(|error| error.contains("recovery.store.mkdir")),
        "{args:?}"
    );

    // The next interval fails again but the document already reported it.
    core.set_catalog_status("command.completed", &[])
        .expect("status");
    now_ms.set(RECOVERY_INTERVAL.as_millis() as u64 * 2);
    core.tick().expect("tick");
    let status = core.last_status().expect("status");
    let (key, _) = catalog(&status);
    assert_eq!(
        key, "command.completed",
        "a latched failure does not rewrite the status every interval"
    );
}
/// A record the fake store lists, with a caller-chosen key/time.
pub(crate) fn listed_record(
    key: &RecoveryKey,
    revision: Revision,
    saved_at_ms: u64,
) -> RecoveryRecord {
    RecoveryRecord {
        key: key.as_str().to_string(),
        document_uuid: Some("doc-uuid-1".to_string()),
        revision,
        display_name: Some("plan.ymodel".to_string()),
        saved_at_ms,
    }
}
#[test]
pub(crate) fn the_snapshot_list_is_the_store_list_in_its_own_order() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, _now_ms) = recovery_core(files);
    let older = RecoveryKey::from_hex("aaaa000000000001").expect("hex key");
    let newer = RecoveryKey::from_hex("bbbb000000000002").expect("hex key");
    let newest_record = listed_record(&newer, Revision(5), 2_000);
    let older_record = listed_record(&older, Revision(4), 1_000);
    let store = FakePersistence::ready(None);
    *store.listed.lock().unwrap() = vec![newest_record.clone(), older_record.clone()];
    core.set_persistence(Some(store));

    assert_eq!(
        core.list_recovery().expect("the store answers"),
        vec![newest_record, older_record],
        "the host wraps the store's list; it neither reorders nor invents a row"
    );

    // A carrier that installed no store has nothing to list — a true empty
    // answer, not a refusal.
    core.set_persistence(None);
    assert_eq!(
        core.list_recovery().expect("empty is not an error"),
        Vec::new()
    );
}
#[test]
pub(crate) fn opening_a_recovery_refuses_an_unknown_or_non_hex_key() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, _now_ms) = recovery_core(files.clone());
    let key = RecoveryKey::from_hex("0123456789abcdef").expect("hex key");
    let store = FakePersistence::ready(None);
    *store.listed.lock().unwrap() = vec![listed_record(&key, Revision(2), 5)];
    core.set_persistence(Some(store));

    // A path is never accepted: only a validated hex key can be resolved.
    let error = core
        .open_recovery("../escape")
        .expect_err("a non-hex key is refused before any path is built");
    assert!(
        error.to_string().contains("recovery.invalid_key"),
        "{error}"
    );
    let error = core
        .open_recovery("ffffffffffffffff")
        .expect_err("a hex key outside the store's list is refused");
    assert!(error.to_string().contains("recovery.unknown"), "{error}");
    assert!(
        files.opened.borrow().is_none(),
        "neither refusal reached the platform"
    );
}
#[test]
pub(crate) fn opening_a_listed_recovery_starts_the_open_at_the_store_hint() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, _now_ms) = recovery_core(files.clone());
    let key = RecoveryKey::from_hex("0123456789abcdef").expect("hex key");
    let store = FakePersistence::ready(None);
    *store.listed.lock().unwrap() = vec![listed_record(&key, Revision(7), 9)];
    core.set_persistence(Some(store));

    core.open_recovery(key.as_str())
        .expect("the snapshot opens");

    assert_eq!(
        files.opened.borrow().as_ref(),
        Some(&FileTarget::from_path(RECOVERY_HINT)),
        "the path is the store's hint, never caller input"
    );
    assert!(core.open_pending.get(), "the platform read is in flight");
}
/// `ui.recovery.intervalSeconds = 0` writes nothing even while dirty, and turns
/// "off" into a state that leaves no snapshot behind.
#[test]
pub(crate) fn a_zero_interval_disables_the_writes_and_discards_the_snapshot() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, now_ms) = recovery_core(files);
    let archive = SnapshotArchive::new(loaded_archive().1);
    let store = FakePersistence::ready(None);
    core.set_document_archive(Some(archive.clone()));
    core.set_persistence(Some(store.clone()));
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 6.0), p(6.0, 6.0))
        .expect("edit");
    assert!(core.controller.borrow().is_dirty());
    let key = core.recovery_key().expect("a dirty document has a key");

    // Turning the snapshot writer off also discards the current snapshot: a
    // stale file would otherwise still be offered at the next open.
    core.apply_setting(CadSettingKey::RecoveryInterval, CadSettingValue::Number(0))
        .unwrap();
    assert_eq!(
        store.discarded.lock().unwrap().clone(),
        vec![key.as_str().to_string()],
        "\"off\" leaves nothing behind"
    );

    for millis in [0, 60_000, 600_000] {
        now_ms.set(millis);
        core.tick().expect("tick");
    }
    assert!(
        store.saved.lock().unwrap().is_empty(),
        "a zero interval writes no snapshot even while dirty"
    );
    assert!(
        archive.writes().is_empty(),
        "nothing is even encoded while the writer is off"
    );
}
/// A changed interval is honoured on the next tick: one second writes a second
/// after the arming tick, and a later 120 s setting moves the deadline.
#[test]
pub(crate) fn a_changed_interval_is_honoured_per_tick() {
    let files = Rc::new(RecoveryFiles::default());
    let (core, now_ms) = recovery_core(files);
    let archive = SnapshotArchive::new(loaded_archive().1);
    let store = FakePersistence::ready(None);
    core.set_document_archive(Some(archive.clone()));
    core.set_persistence(Some(store.clone()));
    core.apply_setting(CadSettingKey::RecoveryInterval, CadSettingValue::Number(1))
        .unwrap();
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 7.0), p(7.0, 7.0))
        .expect("edit");

    // The first dirty tick arms the 1 s interval.
    now_ms.set(0);
    core.tick().expect("tick");
    assert!(store.saved.lock().unwrap().is_empty());
    now_ms.set(999);
    core.tick().expect("tick");
    assert!(
        store.saved.lock().unwrap().is_empty(),
        "999 ms is still inside a 1 s interval"
    );
    now_ms.set(1_000);
    drive_recovery_until(&core, || !store.saved.lock().unwrap().is_empty());
    assert_eq!(
        store.saved.lock().unwrap().len(),
        1,
        "a 1 s interval writes at the 1 s deadline, not at the 60 s default"
    );

    // A later, longer interval is read per tick and moves the next deadline.
    core.apply_setting(
        CadSettingKey::RecoveryInterval,
        CadSettingValue::Number(120),
    )
    .unwrap();
    now_ms.set(1_001);
    core.tick().expect("tick");
    now_ms.set(60_000);
    core.tick().expect("tick");
    assert_eq!(
        store.saved.lock().unwrap().len(),
        1,
        "60 s after the last attempt is inside the new 120 s interval"
    );
    now_ms.set(121_000);
    drive_recovery_until(&core, || store.saved.lock().unwrap().len() == 2);
    assert_eq!(
        store.saved.lock().unwrap().len(),
        2,
        "the 120 s interval really is honoured"
    );
}
