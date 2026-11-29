#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_failed_save_reports_the_reason_and_writes_nothing() {
    let dir = fresh_dir("save-fail-dir");
    let target = dir.join("never.ymodel");
    let chooser: SaveChooser =
        Arc::new(|_, labels, _| FileChooserOutcome::Failed(labels.picker_failed("dialog down")));
    let files = files_with_save(cancelled_open(), chooser);

    files
        .begin_save(SavePurpose::SaveYmodel, "plan.ymodel")
        .unwrap();
    match wait_event(&files).as_slice() {
        [FileEvent::Failed { purpose, reason }] => {
            assert_eq!(*purpose, FilePurpose::Save(SavePurpose::SaveYmodel));
            assert!(reason.contains("dialog down"), "reason: {reason}");
        }
        other => panic!("expected Failed, got {other:?}"),
    }
    assert!(!target.exists(), "a failed chooser writes no file");
    assert!(std::fs::read_dir(&dir).unwrap().next().is_none());
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn a_save_without_a_chooser_fails_explicitly_instead_of_inventing_a_path() {
    let files = files_with(cancelled_open());
    files
        .begin_save(SavePurpose::SaveYmodel, "plan.ymodel")
        .unwrap();
    match wait_event(&files).as_slice() {
        [FileEvent::Failed { purpose, reason }] => {
            assert_eq!(*purpose, FilePurpose::Save(SavePurpose::SaveYmodel));
            assert!(!reason.is_empty());
        }
        other => panic!("expected Failed, got {other:?}"),
    }
}
#[test]
pub(crate) fn write_atomic_keeps_the_previous_bytes_in_a_bak_and_replaces_the_target() {
    let dir = fresh_dir("write-bak-dir");
    let target = dir.join("drawing.ymodel");
    let backup = dir.join("drawing.ymodel.bak");
    let files = files_with(cancelled_open());

    // A first save has nothing to back up, so it must not invent one.
    files
        .write_atomic(&FileTarget::from_path(&target.to_string_lossy()), b"v1")
        .unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"v1");
    assert!(!backup.exists(), "no .bak for a file that did not exist");
    assert!(temp_leftovers(&dir).is_empty());

    // The second save keeps the previous bytes, byte for byte.
    files
        .write_atomic(&FileTarget::from_path(&target.to_string_lossy()), b"v2")
        .unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"v2");
    assert_eq!(std::fs::read(&backup).unwrap(), b"v1");

    // A third save rotates the backup; the stale one must not survive, and the
    // target is replaced (not renamed away and recreated) with exact bytes.
    files
        .write_atomic(&FileTarget::from_path(&target.to_string_lossy()), b"v3")
        .unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"v3");
    assert_eq!(std::fs::read(&backup).unwrap(), b"v2");
    assert!(
        temp_leftovers(&dir).is_empty(),
        "a save leaves no temp files behind, backup or not"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn a_failed_write_leaves_the_target_untouched() {
    let files = files_with(cancelled_open());

    // The target directory does not exist: the temp file cannot be created, so
    // the write fails explicitly and no target appears.
    let dir = temp_path("missing-write-dir");
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("out.dxf");
    match files.write_atomic(&FileTarget::from_path(&path.to_string_lossy()), b"x") {
        Err(CadError::InvalidInput(message)) => {
            assert!(
                message.contains(&dir.to_string_lossy().into_owned()),
                "the error must name the path: {message}"
            );
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
    assert!(!path.exists(), "a failed write must not create the target");

    // An existing target that cannot be replaced: the temp file is written and
    // synced, then the replace fails. The target's previous content (here: the
    // directory itself and its child) must be intact and the temp file removed.
    let dir = fresh_dir("unreplaceable-target-dir");
    let target = dir.join("occupied.dxf");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("keep.txt"), b"keep").unwrap();
    let error = files
        .write_atomic(&FileTarget::from_path(&target.to_string_lossy()), b"new")
        .expect_err("replacing a directory with a file must fail");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert!(target.is_dir(), "the old target survives a failed write");
    assert_eq!(std::fs::read(target.join("keep.txt")).unwrap(), b"keep");
    assert!(
        temp_leftovers(&dir).is_empty(),
        "no partial temp file remains"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
