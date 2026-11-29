#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn failed_async_publish_keeps_the_current_document() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), true);
    let demo_id = core.controller.borrow().drawing().unwrap().id();
    core.begin_open_attempt();
    core.open_pending.set(true);
    // Invalid bytes: the background import must fail and publish nothing.
    files.events.borrow_mut().push(FileEvent::Opened {
        target: FileTarget::from_path("/tmp/not-a-drawing.dwg"),
        bytes: Arc::from(vec![0u8, 1, 2, 3]),
    });
    core.drain_files().unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while core.loading() {
        assert!(
            std::time::Instant::now() < deadline,
            "import worker did not finish"
        );
        core.poll_loading().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(
        core.controller.borrow().drawing().unwrap().id(),
        demo_id,
        "a failed import must keep the current document"
    );
    assert!(!core.presenting_open.get(), "presentation must be cleared");
}
#[test]
pub(crate) fn synchronous_delivered_open_arms_the_guard_with_the_platform_target() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), false);
    // Valid, importable bytes: round-trip the demo drawing through the lossy DXF
    // export so the synchronous install can succeed.
    let (bytes, _report) = core.controller.borrow().export_dxf().unwrap();
    core.begin_open_attempt();
    core.open_pending.set(true);
    let target = FileTarget {
        display_name: "drawing.dxf".into(),
        opaque: "saf://handle/42".into(),
    };
    files.events.borrow_mut().push(FileEvent::Opened {
        target: target.clone(),
        bytes: Arc::from(bytes),
    });
    core.drain_files().unwrap();
    assert_eq!(
        files.source.borrow().as_ref(),
        Some(&target),
        "the guard arms with the platform's opaque handle, not the display name"
    );
}

// --- external-reference wiring ----------------------------------------------
// Hand-written minimal AC1015 DXF (no vendor sample): one xref block named BASE
// with the xref flag (70 = 4) and path group 1, plus one model-space INSERT.
pub(crate) const HOST_XREF_DXF: &str = "\
0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nBLOCK_RECORD\n5\n1\n100\nAcDbSymbolTable\n70\n1\n\
0\nBLOCK_RECORD\n5\n1F\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n70\n0\n\
0\nBLOCK_RECORD\n5\n1B\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nBASE\n70\n0\n\
0\nENDTAB\n0\nENDSEC\n\
0\nSECTION\n2\nBLOCKS\n\
0\nBLOCK\n5\n21\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nBASE\n70\n4\n10\n0.0\n20\n0.0\n30\n0.0\n3\nBASE\n1\nbase.dxf\n\
0\nENDBLK\n5\n22\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n\
0\nINSERT\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockReference\n2\nBASE\n10\n0.0\n20\n0.0\n30\n0.0\n\
0\nENDSEC\n0\nEOF\n";
// A minimal referenced drawing with a single model-space LINE.
pub(crate) const REFERENCED_LINE_DXF: &str = "\
0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
0\nSECTION\n2\nTABLES\n0\nENDSEC\n\
0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n\
0\nLINE\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n1.0\n21\n0.0\n31\n0.0\n\
0\nENDSEC\n0\nEOF\n";
pub(crate) fn xref_temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-host-xref-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}
/// Write a host drawing and its sibling referenced file; returns the host path.
pub(crate) fn write_xref_pair(dir: &Path) -> PathBuf {
    std::fs::write(dir.join("base.dxf"), REFERENCED_LINE_DXF).expect("write referenced file");
    let host = dir.join("host.dxf");
    std::fs::write(&host, HOST_XREF_DXF).expect("write host drawing");
    host
}
pub(crate) fn reference_status(core: &HostCore) -> cad_db::ExternalReferenceStatus {
    core.controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .external_reference("BASE")
        .expect("the reference is recorded")
        .status
}
#[test]
pub(crate) fn a_synchronous_open_resolves_xrefs_from_the_drawing_directory() {
    use cad_db::ExternalReferenceStatus;

    let dir = xref_temp_dir("sync");
    let host = write_xref_pair(&dir);
    let bytes: Arc<[u8]> = Arc::from(HOST_XREF_DXF.as_bytes().to_vec().into_boxed_slice());

    let files = Rc::new(FakeFiles::default());
    let core = core_with(files, false);
    core.deliver_external_open(FileTarget::from_path(&host.to_string_lossy()), bytes)
        .expect("the synchronous open succeeds");
    assert_eq!(reference_status(&core), ExternalReferenceStatus::Loaded);

    std::fs::remove_dir_all(&dir).ok();
}
#[test]
pub(crate) fn an_async_open_resolves_xrefs_from_the_drawing_directory() {
    use cad_db::ExternalReferenceStatus;

    let dir = xref_temp_dir("async");
    let host = write_xref_pair(&dir);
    let bytes: Arc<[u8]> = Arc::from(HOST_XREF_DXF.as_bytes().to_vec().into_boxed_slice());

    let files = Rc::new(FakeFiles::default());
    let core = core_with(files, true);
    core.deliver_external_open(FileTarget::from_path(&host.to_string_lossy()), bytes)
        .expect("the async open starts");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    // Wait for the import job itself (not the render presentation): the fake
    // render session never becomes "current", so `loading()` could keep a
    // presentation flag set even after the database publishes.
    while core
        .controller
        .borrow()
        .async_open_snapshot()
        .is_some_and(|snapshot| snapshot.running)
    {
        assert!(
            std::time::Instant::now() < deadline,
            "import worker did not finish"
        );
        core.poll_loading().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(reference_status(&core), ExternalReferenceStatus::Loaded);

    std::fs::remove_dir_all(&dir).ok();
}
#[test]
pub(crate) fn an_open_without_a_real_path_keeps_references_unavailable() {
    use cad_db::ExternalReferenceStatus;

    let bytes: Arc<[u8]> = Arc::from(HOST_XREF_DXF.as_bytes().to_vec().into_boxed_slice());
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files, false);
    core.deliver_external_open(
        FileTarget {
            display_name: "host.dxf".into(),
            opaque: String::new(),
        },
        bytes,
    )
    .expect("the path-less open succeeds");
    assert_eq!(
        reference_status(&core),
        ExternalReferenceStatus::BrowserUnavailable
    );
}

// --- EXPORT: target extension selects the writer, overwriting is allowed -----
/// A save platform whose chosen target (when set) is synthesized synchronously,
/// recording the suggested name/purpose and every write.
#[derive(Default)]
pub(crate) struct RecordingSaveFiles {
    pub(crate) calls: RefCell<Vec<(SavePurpose, String)>>,
    events: RefCell<Vec<FileEvent>>,
    pub(crate) written: RefCell<Vec<(String, Vec<u8>)>>,
    pub(crate) chosen: RefCell<Option<FileTarget>>,
}
impl RecordingSaveFiles {
    pub(crate) fn new() -> Self {
        Self {
            calls: RefCell::new(Vec::new()),
            events: RefCell::new(Vec::new()),
            written: RefCell::new(Vec::new()),
            chosen: RefCell::new(None),
        }
    }
}
impl PlatformFiles for RecordingSaveFiles {
    fn begin_open(&self) -> CadResult<()> {
        Ok(())
    }
    fn begin_open_target(&self, _target: &FileTarget) -> CadResult<()> {
        Ok(())
    }
    fn begin_save(&self, purpose: SavePurpose, default_name: &str) -> CadResult<()> {
        self.calls
            .borrow_mut()
            .push((purpose, default_name.to_string()));
        if let Some(target) = self.chosen.borrow().clone() {
            self.events
                .borrow_mut()
                .push(FileEvent::SaveTarget { purpose, target });
        }
        Ok(())
    }
    fn write_atomic(&self, target: &FileTarget, bytes: &[u8]) -> CadResult<()> {
        self.written
            .borrow_mut()
            .push((target.display_name.clone(), bytes.to_vec()));
        Ok(())
    }
    fn set_source(&self, _target: Option<&FileTarget>) {}
    fn poll(&self) -> Vec<FileEvent> {
        std::mem::take(&mut *self.events.borrow_mut())
    }
}
/// Open `path` from bytes produced by the DWG exporter (synthetic source).
pub(crate) fn open_dwg_source(core: &HostCore, path: &str) {
    let (bytes, _report) = core.controller.borrow().export_dwg().unwrap();
    core.deliver_external_open(FileTarget::from_path(path), Arc::from(bytes))
        .expect("the synthetic DWG source opens");
    assert_eq!(
        core.source_target
            .borrow()
            .as_ref()
            .map(|t| t.opaque.as_str()),
        Some(path),
        "the successful open arms the host-side source identity"
    );
}
#[test]
pub(crate) fn a_dwg_target_writes_experimental_dwg_bytes_and_warns() {
    let files = Rc::new(RecordingSaveFiles::new());
    *files.chosen.borrow_mut() = Some(FileTarget::from_path("/tmp/plan-export.dwg"));
    let core = core_with_caps(files.clone(), capabilities(false));
    open_dwg_source(&core, "/tmp/plan.dwg");

    core.request_export().unwrap();
    assert!(!core.save_pending.get());
    let written = files.written.borrow();
    assert_eq!(written.len(), 1, "exactly one file is written");
    assert_eq!(written[0].0, "/tmp/plan-export.dwg");
    assert!(
        written[0].1.starts_with(b"AC10"),
        "the written file is DWG binary, not DXF text: {:?}",
        &written[0].1[..written[0].1.len().min(6)]
    );
    let status = core.last_status().expect("the export grades a status");
    let (key, args) = catalog(&status);
    assert!(
        key == "save.dwg_exported_experimental" || key == "save.dwg_exported_partial",
        "a DWG write always states the experimental boundary: {key}"
    );
    assert_eq!(args.get("path"), Some(&"/tmp/plan-export.dwg".to_string()));
    if key == "save.dwg_exported_partial" {
        assert!(args.contains_key("converted") && args.contains_key("dropped"));
    }
}
#[test]
pub(crate) fn exporting_over_the_opened_dwg_source_is_allowed() {
    // ADR-0041 D4: choosing the opened source as the export target is a
    // deliberate user action, not a refusal. The host writes it (the platform's
    // atomic write keeps the previous bytes in `<name>.<ext>.bak`; that half is
    // pinned by the Linux platform test) and grades the experimental DWG status.
    let files = Rc::new(RecordingSaveFiles::new());
    *files.chosen.borrow_mut() = Some(FileTarget::from_path("/tmp/plan.dwg"));
    let core = core_with_caps(files.clone(), capabilities(false));
    open_dwg_source(&core, "/tmp/plan.dwg");

    core.request_export().unwrap();
    let written = files.written.borrow();
    assert_eq!(written.len(), 1, "the source target is written");
    assert_eq!(written[0].0, "/tmp/plan.dwg");
    assert!(
        written[0].1.starts_with(b"AC10"),
        "the overwritten target holds DWG bytes"
    );
    drop(written);
    let status = core.last_status().unwrap();
    let (key, _) = catalog(&status);
    assert!(
        key == "save.dwg_exported_experimental" || key == "save.dwg_exported_partial",
        "the DWG status still names the experimental boundary: {key}"
    );
}
#[test]
pub(crate) fn exporting_to_a_dot_path_spelling_of_the_source_is_allowed() {
    // The normalized-path backstop is gone with the refusal: a different lexical
    // spelling of the same file is an ordinary target now.
    let files = Rc::new(RecordingSaveFiles::new());
    *files.chosen.borrow_mut() = Some(FileTarget::from_path("/tmp/./plan.dwg"));
    let core = core_with_caps(files.clone(), capabilities(false));
    open_dwg_source(&core, "/tmp/plan.dwg");

    core.request_export().unwrap();
    assert_eq!(
        files.written.borrow().len(),
        1,
        "the target is written, not refused"
    );
}
#[test]
pub(crate) fn a_connector_save_as_writes_registry_bytes_and_grades_its_own_status() {
    // A mesh document (the committed STL fixture imports as one model-space
    // mesh) is written through the registry for both a neutral-mesh key and
    // IFC. The status must name the connector format instead of the DXF wording.
    for (extension, magic) in [("stl", None), ("ifc", Some(&b"ISO-10303-21;"[..]))] {
        let files = Rc::new(RecordingSaveFiles::new());
        let target = format!("/tmp/mesh-export.{extension}");
        *files.chosen.borrow_mut() = Some(FileTarget::from_path(&target));
        let core = core_with_caps(files.clone(), capabilities(false));
        let fixture =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/stl/synthetic-quad.stl");
        let bytes = std::fs::read(&fixture).expect("committed STL fixture");
        core.deliver_external_open(FileTarget::from_path("/tmp/source.stl"), Arc::from(bytes))
            .expect("the STL fixture imports as a mesh document");
        // IFC (and SKP) refuse to guess a source length unit; STL carries none.
        core.controller
            .borrow_mut()
            .set_units(cad_domain::UnitContext::from_meter())
            .unwrap();

        core.request_export().unwrap();
        assert!(
            !core.save_pending.get(),
            "{extension}: the target is drained"
        );
        let written = files.written.borrow();
        assert_eq!(written.len(), 1, "{extension}: exactly one file is written");
        assert_eq!(written[0].0, target);
        assert!(
            !written[0].1.is_empty(),
            "{extension}: a connector export wrote no bytes"
        );
        if let Some(magic) = magic {
            assert!(
                written[0].1.starts_with(magic),
                "{extension}: bytes must start with {magic:?}"
            );
        }
        drop(written);

        let status = core.last_status().expect("the export grades a status");
        let (key, args) = catalog(&status);
        assert!(
            key == "save.exported_connector" || key == "save.exported_connector_partial",
            "{extension}: the status must name the connector export, got {key}"
        );
        assert_eq!(args.get("path"), Some(&target));
        assert_eq!(
            args.get("format"),
            Some(&extension.to_string()),
            "{extension}: the status names the connector key"
        );
        if key == "save.exported_connector_partial" {
            assert!(args.contains_key("converted") && args.contains_key("dropped"));
        }
    }
}
#[test]
pub(crate) fn a_connector_save_records_its_export_report_on_the_document() {
    let files = Rc::new(RecordingSaveFiles::new());
    *files.chosen.borrow_mut() = Some(FileTarget::from_path("/tmp/mesh-export.stl"));
    let core = core_with_caps(files.clone(), capabilities(false));
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/stl/synthetic-quad.stl");
    let bytes = std::fs::read(&fixture).expect("committed STL fixture");
    core.deliver_external_open(FileTarget::from_path("/tmp/source.stl"), Arc::from(bytes))
        .expect("the STL fixture imports as a mesh document");
    let before = document_compat(&core).len();

    core.request_export().unwrap();
    assert_eq!(files.written.borrow().len(), 1);

    let compat = document_compat(&core);
    assert_eq!(
        compat.len(),
        before + 1,
        "a successful export appends exactly one compat record"
    );
    let record = compat.last().expect("the export record");
    assert_eq!(record["connector"], "stl");
    assert_eq!(record["direction"], "export");
}
