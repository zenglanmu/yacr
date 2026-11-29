#![allow(unused_imports, unused_macros)]
use super::*;

/// The compiled-in synthetic fixture: four lines, **no text and no image**.
pub(crate) const SYNTHETIC: &[u8] =
    include_bytes!("../../../../../fixtures/dwg/synthetic-four-lines.dwg");
pub(crate) const SYNTHETIC_LABEL: &str = "synthetic-four-lines.dwg";
/// A monotonic millisecond clock (the host-target stand-in for
/// `performance.now()`). Strictly increasing, so the pump's non-decreasing
/// validation is exercised for real rather than passing on a constant.
pub(crate) fn monotonic_clock() -> RequestClock {
    let millis = Cell::new(0.0_f64);
    Rc::new(move || {
        let now = millis.get();
        millis.set(now + 0.05);
        now
    })
}
pub(crate) fn options() -> HostOptions {
    HostOptions {
        fonts: Vec::new(),
        fonts_dir: None,
        images_dir: None,
        headless: false,
        // The document is the bytes; naming a path here would be a second source.
        drawing: None,
        // test fixture: the synthetic bytes are opened explicitly afterwards
        document_at_start: StartDocument::Demo,
        size: [800.0, 600.0],
    }
}
/// Open the synthetic fixture through the browser adapters. `capabilities` is
/// what the carrier advertises, so a test can prove the projection is real.
///
/// The production carrier installs its `.ymodel` archive with the first document
/// (`crate::live`), so these sessions do too unless a test asks otherwise.
pub(crate) fn open(capabilities: HostCapabilities) -> (BrowserPlatform, CadSession) {
    open_with_archive(capabilities, true)
}
/// [`open`] with the archive seam explicitly present or absent.
pub(crate) fn open_with_archive(
    capabilities: HostCapabilities,
    archive: bool,
) -> (BrowserPlatform, CadSession) {
    let platform = BrowserPlatform::new();
    let document = BytesDocument::new(SYNTHETIC_LABEL, SYNTHETIC);
    let document = if archive {
        document.with_archive(crate::ymodel_archive::ZipArchive::new())
    } else {
        document
    };
    let session = CadSession::from_bytes(
        options(),
        platform.host_platform(capabilities),
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        document,
    )
    .expect("the synthetic fixture opens from bytes through the browser adapters");
    (platform, session)
}

// ---------------------------------------------------------------- file contract
/// The browser file adapter over the host-testable sink.
pub(crate) fn browser_files() -> BrowserFiles<RecordingSink> {
    BrowserFiles::new(RecordingSink::new())
}
pub(crate) fn download_target(name: &str) -> FileTarget {
    FileTarget {
        display_name: name.to_string(),
        opaque: format!("download://1/{name}"),
    }
}
#[test]
pub(crate) fn begin_save_synthesizes_a_download_target_for_the_purpose() {
    let files = browser_files();
    files
        .begin_save(SavePurpose::SaveExport, "drawing.dxf")
        .expect("the browser synthesizes the save target");
    files
        .begin_save(SavePurpose::Plot, "drawing.svg")
        .expect("the browser synthesizes the plot target");

    let events = files.poll();
    assert_eq!(events.len(), 2, "exactly one event per begin_save");
    match &events[0] {
        FileEvent::SaveTarget { purpose, target } => {
            assert_eq!(*purpose, SavePurpose::SaveExport);
            assert_eq!(target.display_name, "drawing.dxf");
            assert_eq!(target.opaque, "download://1/drawing.dxf");
        }
        other => panic!("expected a SaveTarget, got {other:?}"),
    }
    match &events[1] {
        FileEvent::SaveTarget { purpose, target } => {
            assert_eq!(*purpose, SavePurpose::Plot);
            assert_eq!(target.display_name, "drawing.svg");
            assert_eq!(target.opaque, "download://2/drawing.svg");
        }
        other => panic!("expected a SaveTarget, got {other:?}"),
    }
}
#[test]
pub(crate) fn begin_save_refuses_a_blank_name_instead_of_inventing_one() {
    let files = browser_files();
    let error = files
        .begin_save(SavePurpose::SaveExport, "   ")
        .expect_err("a blank download name is refused");
    assert!(
        matches!(error, CadError::InvalidInput(ref reason) if reason.contains("default_name")),
        "a blank name is an explicit refusal: {error:?}"
    );
    assert!(
        files.poll().is_empty(),
        "a refused begin_save queues no fabricated target"
    );
}
#[test]
pub(crate) fn write_atomic_publishes_the_exact_bytes_and_records_the_download() {
    const BYTES: &[u8] = b"0\nSECTION\n0\nEOF\n";
    let files = browser_files();
    files
        .write_atomic(&download_target("drawing.dxf"), BYTES)
        .expect("the recording sink accepts the write");

    assert_eq!(
        files.sink().published(),
        vec![("drawing.dxf".to_string(), BYTES.to_vec())],
        "the sink receives the exact name and bytes"
    );
    assert_eq!(
        files.downloads(),
        vec![DownloadRecord {
            name: "drawing.dxf".to_string(),
            len: BYTES.len(),
        }]
    );
}
#[test]
pub(crate) fn poll_drains_each_event_exactly_once() {
    let files = browser_files();
    files.begin_save(SavePurpose::SaveExport, "a.dxf").unwrap();
    files.begin_save(SavePurpose::Plot, "b.svg").unwrap();
    assert_eq!(files.poll().len(), 2);
    assert!(
        files.poll().is_empty(),
        "a drained event is never replayed to the next poll"
    );
}
#[test]
pub(crate) fn open_operations_still_refuse_with_the_filesystem_prefix() {
    let files = browser_files();
    let refusals = [
        files.begin_open().unwrap_err(),
        files
            .begin_open_target(&download_target("drawing.dwg"))
            .unwrap_err(),
    ];
    for error in refusals {
        let CadError::Unsupported(reason) = error else {
            panic!("a browser open must be an explicit Unsupported refusal");
        };
        assert!(
            reason.starts_with(UNSUPPORTED_FILESYSTEM),
            "the reason must carry the stable prefix: {reason}"
        );
        assert!(
            reason.contains("picker") && reason.contains("open_bytes"),
            "the refusal names the page picker and the bytes entry: {reason}"
        );
        assert!(
            !reason.contains('。') && reason.is_ascii(),
            "technical reasons stay ASCII: {reason}"
        );
    }
    // No open was ever admitted, so the drain is honestly empty (never a pending
    // event the host would wait for).
    assert!(files.poll().is_empty());
}
#[test]
pub(crate) fn set_source_round_trips_but_never_gates_a_write() {
    // ADR-0041 D4: overwriting is allowed on every carrier, so the browser keeps
    // the opened label for diagnostics only and refuses nothing on its account.
    let files = browser_files();
    let target = download_target("drawing.dwg");
    files.set_source(Some(&target));
    assert_eq!(files.source(), Some(target.clone()));
    files
        .write_atomic(&target, b"replaced")
        .expect("a write over the opened name is allowed");
    files.set_source(None);
    assert_eq!(files.source(), None);
}
#[test]
pub(crate) fn the_platform_exposes_the_downloads_it_published() {
    let platform = BrowserPlatform::new();
    platform
        .files()
        .write_atomic(&download_target("drawing.dxf"), b"dxf")
        .expect("the host carrier records the write");
    assert_eq!(
        platform.downloads(),
        vec![DownloadRecord {
            name: "drawing.dxf".to_string(),
            len: 3,
        }]
    );
}
#[test]
pub(crate) fn the_browser_capabilities_advertise_save_plot_and_new() {
    // The constant's own values (const-evaluated: a `true` here is a claim the
    // carrier keeps — the session exports, the download adapter publishes, and
    // the session installs a blank document locally).
    const { assert!(BROWSER_CAPABILITIES.save, "the session performs SAVE") };
    const { assert!(BROWSER_CAPABILITIES.plot, "the session performs PLOT") };
    const {
        assert!(
            !BROWSER_CAPABILITIES.open,
            "the page's picker owns selection; the session does not open"
        )
    };
    const {
        assert!(
            BROWSER_CAPABILITIES.new,
            "the session installs a blank document locally, no picker needed"
        )
    };
    const {
        assert!(
            !BROWSER_CAPABILITIES.import_worker,
            "an open runs on the calling thread in wasm"
        )
    };

    // The projection the chrome reads follows the same constant.
    let (_platform, session) = open(BROWSER_CAPABILITIES);
    let status = session.snapshot(None, None, 0);
    assert!(status.can_save && status.can_plot);
    assert!(status.can_new && !status.can_open);
}
#[test]
pub(crate) fn a_real_new_command_installs_a_blank_untitled_document() {
    // The whole browser New funnel, end to end on the host: the session opens the
    // synthetic fixture, NEW is admitted by the real router, and the shared
    // controller replaces the document with a fresh blank one — no picker, no
    // filesystem, no fabricated data.
    let (platform, session) = open(BROWSER_CAPABILITIES);
    let before = session.snapshot(None, None, 0);
    assert_eq!(before.document_label.as_deref(), Some(SYNTHETIC_LABEL));
    assert!(
        before.entity_count.unwrap_or(0) > 0,
        "the imported fixture has entities: {:?}",
        before.entity_count
    );

    // The host funnel requires a mapped surface before any command (an unmapped
    // canvas is an explicit `Cancelled`, never an invented size).
    platform.surface().report([800.0, 600.0], 1.0);
    session
        .set_canvas_metrics([800.0, 600.0], 1.0)
        .expect("the reported surface accepts the canvas metrics");

    session.command("NEW").expect("NEW is admitted");

    let after = session.snapshot(None, None, 0);
    assert_eq!(after.document_label.as_deref(), Some("untitled"));
    assert_eq!(
        after.entity_count,
        Some(0),
        "a blank document has no entities"
    );
    assert!(after.can_new, "NEW needs no source file");
    assert!(after.can_fit, "a blank document can be refit");
}
#[test]
pub(crate) fn a_real_export_command_publishes_one_dxf_download() {
    // The browser's write path end to end on the host: the export funnel runs
    // inside the command (the synchronous-target rule) and the finished DXF
    // reaches the download sink. SAVE is the separate `.ymodel` path (see the
    // archive tests below).
    let platform = BrowserPlatform::new();
    platform.surface().report([800.0, 600.0], 1.0);
    let session = CadSession::from_bytes(
        options(),
        platform.host_platform(BROWSER_CAPABILITIES),
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        BytesDocument::new(SYNTHETIC_LABEL, SYNTHETIC),
    )
    .expect("the synthetic fixture opens through the browser adapters");
    session
        .set_canvas_metrics([800.0, 600.0], 1.0)
        .expect("the reported surface accepts the canvas metrics");
    session.command("EXPORT").expect("EXPORT is admitted");
    let downloads = platform.downloads();
    assert_eq!(
        downloads.len(),
        1,
        "exactly one export publishes one download"
    );
    assert_eq!(
        downloads[0].name, "synthetic-four-lines.dxf",
        "the export target is the document stem with the DXF extension"
    );
    let published = platform.files().sink().published();
    assert_eq!(published.len(), 1);
    assert!(
        published[0].1.windows(7).any(|window| window == b"SECTION"),
        "the download is an ASCII DXF document"
    );
}
#[test]
pub(crate) fn a_real_plot_command_publishes_one_svg_download() {
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/plot/a4-layout.dwg");
    let bytes = std::fs::read(&fixture).expect("committed plot fixture");
    let platform = BrowserPlatform::new();
    platform.surface().report([800.0, 600.0], 1.0);
    let session = CadSession::from_bytes(
        options(),
        platform.host_platform(BROWSER_CAPABILITIES),
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        BytesDocument::new("a4-layout.dwg", &bytes),
    )
    .expect("the plot fixture opens through the browser adapters");
    session.command("PLOT").expect("PLOT is admitted");

    let published = platform.files().sink().published();
    assert_eq!(
        published.len(),
        1,
        "exactly one plot publishes one download"
    );
    assert!(
        published[0].0.ends_with(".svg"),
        "the default plot format is svg: {}",
        published[0].0
    );
    assert!(
        published[0].1.windows(4).any(|window| window == b"<svg"),
        "the download is a real SVG document, not an empty file"
    );
}

// -------------------------------------------------------------- config contract
#[test]
pub(crate) fn the_config_store_is_in_memory_and_never_persistent() {
    let store = MemoryConfigStore::new();
    // The contract this store advertises about itself.
    let persistent = MemoryConfigStore::PERSISTENT;
    assert!(!persistent, "the store never claims durability");
    // A first run: nothing stored, nothing invented.
    assert_eq!(store.load_config(), ConfigLoad::Absent);
    assert_eq!(store.load_preference(), ConfigLoad::Absent);

    store.store_config("{}");
    store
        .persist_preference(r#"{"interaction":{"snapEnabled":false}}"#)
        .unwrap();
    assert!(
        matches!(store.load_config(), ConfigLoad::Text { path, .. } if path == MEMORY_CONFIG_PATH)
    );
    assert!(matches!(
        store.load_preference(),
        ConfigLoad::Text { path, .. } if path == MEMORY_PREFERENCE_PATH
    ));

    // A reload (a fresh store) starts empty: the value never claimed durability.
    let reloaded = MemoryConfigStore::new();
    assert_eq!(reloaded.load_config(), ConfigLoad::Absent);
    assert_eq!(reloaded.load_preference(), ConfigLoad::Absent);
}

// ------------------------------------------------------------- surface contract
#[test]
pub(crate) fn the_surface_is_none_before_the_first_report() {
    let surface = ReportedSurface::new();
    assert!(surface.surface().is_none());
    surface.report([640.0, 480.0], 1.5);
    let metrics = surface.surface().expect("a reported surface is mapped");
    assert_eq!(metrics.logical, [640.0, 480.0]);
    assert_eq!(metrics.scale, 1.5);
    assert_eq!(metrics.safe_insets, [0.0; 4]);
    // A clone shares the cell (one value, not a copy that can drift).
    assert_eq!(surface.clone().surface(), Some(metrics));
    surface.clear();
    assert!(surface.surface().is_none());
}

// ----------------------------------------------------------- resource contract
