#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn sync_drain_open_and_external_open_share_the_terminal_snapshot() {
    // The external-delivery path.
    let core = core();
    let (bytes, _report) = core.controller.borrow().export_dxf().unwrap();
    core.deliver_external_open(FileTarget::from_path("/tmp/a.dxf"), Arc::from(bytes))
        .unwrap();
    assert!(matches!(
        core.import_snapshot().unwrap().terminal,
        Some(ImportTerminal::Opened { .. })
    ));

    // The `drain_files` (FileEvent::Opened) path uses the same pipeline, so it
    // must produce the same terminal snapshot rather than a separate/omitted one.
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), false);
    core.begin_open_attempt();
    core.open_pending.set(true);
    let (bytes, _report) = core.controller.borrow().export_dxf().unwrap();
    files.events.borrow_mut().push(FileEvent::Opened {
        target: FileTarget::from_path("/tmp/b.dxf"),
        bytes: Arc::from(bytes),
    });
    core.drain_files().unwrap();
    assert!(matches!(
        core.import_snapshot().unwrap().terminal,
        Some(ImportTerminal::Opened { .. })
    ));
}
#[test]
pub(crate) fn worker_running_snapshot_wins_over_any_sync_terminal() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), true);
    let (bytes, _report) = core.controller.borrow().export_dxf().unwrap();
    core.deliver_external_open(FileTarget::from_path("/tmp/w.dxf"), Arc::from(bytes))
        .unwrap();

    let snapshot = core.import_snapshot().expect("async running snapshot");
    assert!(
        snapshot.running,
        "the real async snapshot wins and is not polluted by a sync terminal"
    );
}

// --- P3 platform latest: snapshot scoped to the current open attempt ---------
#[test]
pub(crate) fn old_async_terminal_does_not_mask_a_new_open_attempt() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), true);
    let (bytes, _report) = core.controller.borrow().export_dxf().unwrap();

    // Attempt 1: a worker publishes a terminal.
    core.begin_open_attempt();
    core.open_pending.set(true);
    files.events.borrow_mut().push(FileEvent::Opened {
        target: FileTarget::from_path("/tmp/one.dxf"),
        bytes: Arc::from(bytes.clone()),
    });
    core.drain_files().unwrap();
    drive_until_idle(&core);
    assert!(
        matches!(
            &core.import_snapshot().unwrap().terminal,
            Some(ImportTerminal::Opened { .. })
        ),
        "attempt 1 shows its own terminal"
    );

    // Attempt 2: a new picker must show a real running snapshot, never attempt
    // 1's retained worker terminal.
    core.request_open().unwrap();
    let snapshot = core.import_snapshot().expect("new picker snapshot");
    assert!(
        snapshot.running,
        "the new picker hides the old worker terminal: {snapshot:?}"
    );

    // Attempt 2 continues into a worker: running, then its own terminal.
    files.events.borrow_mut().push(FileEvent::Opened {
        target: FileTarget::from_path("/tmp/two.dxf"),
        bytes: Arc::from(bytes),
    });
    core.drain_files().unwrap();
    assert!(
        core.import_snapshot().unwrap().running,
        "the new worker reports a real running snapshot"
    );
    drive_until_idle(&core);
    assert!(matches!(
        &core.import_snapshot().unwrap().terminal,
        Some(ImportTerminal::Opened { .. })
    ));
}
#[test]
pub(crate) fn new_sync_terminal_is_not_masked_by_an_ineligible_old_async_terminal() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), true);
    let (bytes, _report) = core.controller.borrow().export_dxf().unwrap();

    // Attempt 1: worker terminal retained in the controller.
    core.begin_open_attempt();
    core.open_pending.set(true);
    files.events.borrow_mut().push(FileEvent::Opened {
        target: FileTarget::from_path("/tmp/one.dxf"),
        bytes: Arc::from(bytes),
    });
    core.drain_files().unwrap();
    drive_until_idle(&core);
    assert!(matches!(
        &core.import_snapshot().unwrap().terminal,
        Some(ImportTerminal::Opened { .. })
    ));

    // A new attempt with its own real synchronous terminal must be shown even
    // though the controller still retains attempt 1's async terminal.
    core.begin_open_attempt();
    *core.sync_terminal.borrow_mut() =
        Some(ImportProgressSnapshot::terminal(ImportTerminal::Opened {
            entities: 3,
        }));
    let snapshot = core.import_snapshot().expect("new sync terminal");
    assert!(
        matches!(&snapshot.terminal, Some(ImportTerminal::Opened { entities }) if *entities == 3),
        "the new attempt's own terminal wins over the ineligible old async one: {snapshot:?}"
    );
}
