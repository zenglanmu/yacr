#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn write_atomic_writes_exact_bytes_and_leaves_no_temp_file() {
    let dir = temp_path("write-dir");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let files = files_with(cancelled_open());

    // Over a non-existent file.
    let fresh = dir.join("fresh.dxf");
    files
        .write_atomic(
            &FileTarget::from_path(&fresh.to_string_lossy()),
            b"fresh-bytes",
        )
        .unwrap();
    assert_eq!(std::fs::read(&fresh).unwrap(), b"fresh-bytes");
    assert!(temp_leftovers(&dir).is_empty());

    // Over an existing (longer) file: exact replacement, no truncation residue.
    let existing = dir.join("existing.dxf");
    std::fs::write(&existing, b"old-and-much-longer").unwrap();
    files
        .write_atomic(&FileTarget::from_path(&existing.to_string_lossy()), b"new")
        .unwrap();
    assert_eq!(std::fs::read(&existing).unwrap(), b"new");
    assert!(temp_leftovers(&dir).is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn the_previous_file_is_kept_as_a_backup_before_the_replacement() {
    let dir = temp_path("bak-dir");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let files = files_with(cancelled_open());
    let target = dir.join("drawing.ymodel");
    let backup = dir.join("drawing.ymodel.bak");

    // A first save has nothing to back up, so it must not invent one.
    files
        .write_atomic(&FileTarget::from_path(&target.to_string_lossy()), b"v1")
        .unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"v1");
    assert!(!backup.exists(), "no .bak for a file that did not exist");

    // The second save keeps the previous bytes, byte for byte.
    files
        .write_atomic(&FileTarget::from_path(&target.to_string_lossy()), b"v2")
        .unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"v2");
    assert_eq!(std::fs::read(&backup).unwrap(), b"v1");

    // A third save rotates the backup; the stale one must not survive.
    files
        .write_atomic(&FileTarget::from_path(&target.to_string_lossy()), b"v3")
        .unwrap();
    assert_eq!(std::fs::read(&backup).unwrap(), b"v2");
    assert!(
        temp_leftovers(&dir).is_empty(),
        "a save leaves no temp files behind, backup or not"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn write_atomic_into_a_missing_directory_is_an_explicit_error() {
    let dir = temp_path("missing-write-dir");
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("out.dxf");
    let files = files_with(cancelled_open());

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
}
/// ADR-0041 D4: an **export** over an existing file is allowed and the previous
/// bytes are kept in `<name>.<ext>.bak`.
///
/// This is a platform-level contract: `cad_host`'s synthetic save platforms
/// record `write_atomic` calls in memory and cannot model the on-disk backup, so
/// the smallest harness that can express it is the real Linux `atomic_replace`
/// behind [`PlatformFiles::write_atomic`]. The extension is `.dxf` (an export
/// target, not `.ymodel`) to pin that the guarantee covers every write — the
/// opened source may be the file the user overwrites.
#[test]
pub(crate) fn export_over_an_existing_file_keeps_the_previous_bytes_in_a_bak() {
    let dir = temp_path("export-bak-dir");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("plan.dxf");
    let backup = dir.join("plan.dxf.bak");
    std::fs::write(&source, b"previous-dxf-bytes").unwrap();
    let files = files_with(cancelled_open());
    files.set_source(Some(&FileTarget::from_path(&source.to_string_lossy())));

    files
        .write_atomic(
            &FileTarget::from_path(&source.to_string_lossy()),
            b"exported-dxf-bytes",
        )
        .expect("overwriting the opened source is an explicit, allowed export");

    assert_eq!(std::fs::read(&source).unwrap(), b"exported-dxf-bytes");
    assert_eq!(
        std::fs::read(&backup).unwrap(),
        b"previous-dxf-bytes",
        "the previous bytes survive in <name>.<ext>.bak"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn surface_metrics_set_and_clear() {
    let surface = ReactSurface::new();
    assert_eq!(surface.surface(), None);
    let metrics = SurfaceMetrics {
        logical: [960.0, 439.0],
        origin: [0.0, 0.0],
        scale: 1.0,
        safe_insets: [0.0; 4],
    };
    surface.set_metrics(metrics);
    assert_eq!(surface.surface(), Some(metrics));
    surface.clear();
    assert_eq!(surface.surface(), None);
}
#[test]
pub(crate) fn config_absent_unreadable_and_persist_roundtrip() {
    // Absent path is normal, not a failure.
    let absent = temp_path("absent-config.json");
    let _ = std::fs::remove_file(&absent);
    let store = ReactConfigStore::new(absent.clone(), temp_path("absent-pref.json"));
    assert_eq!(store.load_config(), ConfigLoad::Absent);

    // A directory is unreadable, reported as a diagnostic.
    let dir = temp_path("a-directory");
    std::fs::create_dir_all(&dir).unwrap();
    let store = ReactConfigStore::new(dir.clone(), dir.clone());
    assert!(matches!(store.load_config(), ConfigLoad::Unreadable { .. }));
    assert!(matches!(
        store.load_preference(),
        ConfigLoad::Unreadable { .. }
    ));

    // A real path persists atomically and reads back.
    let pref = temp_path("pref.json");
    let store = ReactConfigStore::new(absent, pref.clone());
    store.persist_preference("{\"k\":1}").unwrap();
    match store.load_preference() {
        ConfigLoad::Text { text, .. } => assert_eq!(text, "{\"k\":1}"),
        other => panic!("expected Text, got {other:?}"),
    }
    let _ = std::fs::remove_file(&pref);
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
pub(crate) fn non_persistent_store_refuses_persistence_explicitly() {
    let store = ReactConfigStore::non_persistent();
    assert_eq!(store.load_config(), ConfigLoad::Absent);
    assert!(matches!(
        store.persist_preference("{}"),
        Err(CadError::Unsupported(_))
    ));
}
/// The renderer backend preference is read through the same store every
/// other user preference uses, and every failure mode is a silent `None`
/// (the presenter then uses `auto`) rather than an invented value.
#[test]
pub(crate) fn wgpu_backend_preference_reads_the_durable_store() {
    let absent = temp_path("absent-wgpu-pref.json");
    let _ = std::fs::remove_file(&absent);
    let store = ReactConfigStore::new(temp_path("unused-config.json"), absent);
    assert_eq!(wgpu_backend_preference(&store), None);

    let preferences = [
        (r#"{"wgpu_backend":"dx12"}"#, Some("dx12")),
        (r#"{"wgpu_backend":"vulkan"}"#, Some("vulkan")),
        (r#"{"wgpu_backend":"auto"}"#, Some("auto")),
        // A nested projection is tolerated, the root key is canonical.
        (r#"{"ui":{"wgpu_backend":"dx12"}}"#, Some("dx12")),
        // Unknown tokens are returned verbatim; the renderer resolves them
        // to `auto` (one parser owns the wire contract).
        (r#"{"wgpu_backend":"gl"}"#, Some("gl")),
        // Absent key, non-string value and malformed JSON are all `None`.
        (r#"{"interaction":{"snapEnabled":true}}"#, None),
        (r#"{"wgpu_backend":1}"#, None),
        (r#"not json"#, None),
    ];
    for (text, expected) in preferences {
        assert_eq!(
            backend_preference_from_json(text),
            expected.map(str::to_string),
            "{text} must extract {expected:?}"
        );
    }

    // End-to-end through the durable store (the path the host reads).
    let path = temp_path("wgpu-pref.json");
    let store = ReactConfigStore::new(temp_path("unused-config.json"), path.clone());
    store
        .persist_preference(r#"{"wgpu_backend":"dx12"}"#)
        .unwrap();
    assert_eq!(wgpu_backend_preference(&store), Some("dx12".to_string()));
    let _ = std::fs::remove_file(&path);
}
/// The portal filter must offer every extension the dispatcher can read, and it
/// must keep the bracketed case-insensitive style for each of them.
///
/// `.rfa`/`.rft` are selectable **on purpose**: the importer's
/// `import.rvt.family_no_geometry` refusal is more useful than a file the user
/// cannot pick at all. `.skp` is the SketchUp preview lane. No test here asserts
/// the old DWG/DXF-only list.
#[test]
pub(crate) fn open_chooser_globs_cover_the_importer_set() {
    for extension in [
        "dwg", "dxf", "obj", "stl", "ply", "off", "coff", "step", "stp", "ifc", "rvt", "rte",
        "rfa", "rft", "skp", "dgn",
    ] {
        assert!(
            OPEN_EXTENSIONS.contains(&extension),
            "{extension} must be selectable"
        );
    }
    assert_eq!(case_insensitive_glob("dwg"), "*.[dD][wW][gG]");
    assert_eq!(case_insensitive_glob("obj"), "*.[oO][bB][jJ]");
    assert_eq!(case_insensitive_glob("coff"), "*.[cC][oO][fF][fF]");
    assert_eq!(case_insensitive_glob("stp"), "*.[sS][tT][pP]");
    assert_eq!(case_insensitive_glob("skp"), "*.[sS][kK][pP]");
}
/// The recent hint is the drawing's parent directory (a real one), and the next
/// open chooser receives it. A target whose parent is not a directory clears the
/// hint instead of inventing one.
#[test]
pub(crate) fn the_recent_location_is_the_parent_directory_and_feeds_the_chooser() {
    let directory = temp_path("recent-dir");
    std::fs::create_dir_all(&directory).unwrap();
    let drawing = directory.join("plan.dwg");
    std::fs::write(&drawing, b"not read by this test").unwrap();

    let seen: Arc<Mutex<Option<PathBuf>>> = Arc::new(Mutex::new(None));
    let recorded = seen.clone();
    let chooser: FileChooser = Arc::new(move |_, initial| {
        *recorded.lock().unwrap() = initial.map(Path::to_path_buf);
        FileChooserOutcome::Cancelled
    });
    let files = files_with(chooser);
    let target = FileTarget::from_path(&drawing.to_string_lossy());

    assert_eq!(
        files.recent_location(&target),
        Some(directory.to_string_lossy().into_owned())
    );
    files.set_recent_target(Some(&target));
    files.begin_open().unwrap();
    let _ = wait_event(&files);
    assert_eq!(seen.lock().unwrap().as_deref(), Some(directory.as_path()));

    // A stale path is not a directory: the hint clears, no fabricated folder.
    files.set_recent_target(Some(&FileTarget::from_path("/nonexistent/dir/plan.dwg")));
    files.begin_open().unwrap();
    let _ = wait_event(&files);
    assert_eq!(*seen.lock().unwrap(), None);

    let _ = std::fs::remove_dir_all(&directory);
}
