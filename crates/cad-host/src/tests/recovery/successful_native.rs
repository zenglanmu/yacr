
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
