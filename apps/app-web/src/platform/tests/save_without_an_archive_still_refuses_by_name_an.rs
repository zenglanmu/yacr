#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn save_without_an_archive_still_refuses_by_name_and_writes_nothing() {
    // ADR-0041 D1/D2 + the carrier rule: a session with no `.ymodel` archive must
    // refuse SAVE with the stable marker (never a silent DXF fallback). The
    // production carrier installs one, but the seam's absence stays explicit.
    let (platform, session) = open_with_archive(BROWSER_CAPABILITIES, false);
    platform.surface().report([800.0, 600.0], 1.0);
    session
        .set_canvas_metrics([800.0, 600.0], 1.0)
        .expect("the reported surface accepts the canvas metrics");

    let error = session
        .command("SAVE")
        .expect_err("SAVE is the native archive save; this session has no adapter");
    assert!(
        error.contains(cad_ui_core::session::UNSUPPORTED_YMODEL),
        "the refusal carries the stable marker: {error}"
    );
    assert!(
        platform.downloads().is_empty(),
        "a refused SAVE must publish no download"
    );

    session
        .command("EXPORT")
        .expect("EXPORT is always the explicit lossy write path");
    assert_eq!(
        platform.downloads().len(),
        1,
        "EXPORT still publishes its download"
    );
}
#[test]
pub(crate) fn save_with_the_archive_downloads_a_reopenable_ymodel() {
    // The production carrier's SAVE: the session encodes the native archive in
    // memory (`ZipArchive` over `cad-store-zip`) and the browser adapter publishes
    // it. A second SAVE downloads again — a browser write never replaces a file in
    // place — and the downloaded bytes open as a document in a fresh session.
    let (platform, session) = open(BROWSER_CAPABILITIES);
    platform.surface().report([800.0, 600.0], 1.0);
    session
        .set_canvas_metrics([800.0, 600.0], 1.0)
        .expect("the reported surface accepts the canvas metrics");

    session.command("SAVE").expect("SAVE is admitted");
    let downloads = platform.downloads();
    assert_eq!(downloads.len(), 1, "one SAVE publishes one download");
    assert_eq!(
        downloads[0].name, "synthetic-four-lines.ymodel",
        "SAVE writes the native archive, named from the source stem"
    );
    let published = platform.files().sink().published();
    assert_eq!(published.len(), 1);
    let archive = published[0].1.clone();
    assert!(
        archive.starts_with(b"PK\x03\x04"),
        "the download is a zip container (.ymodel), not a text drawing"
    );
    assert!(
        archive.len() > 1024,
        "the archive carries the document, not an empty file: {} bytes",
        archive.len()
    );

    // A second SAVE is a second download: the browser never saves in place, so the
    // synthesized handle must not repeat the one recorded by the first save.
    session
        .command("SAVE")
        .expect("a repeated SAVE must not be mistaken for an in-place overwrite");
    assert_eq!(
        platform.downloads().len(),
        2,
        "each SAVE publishes a fresh download"
    );
    assert_eq!(platform.downloads()[1].name, "synthetic-four-lines.ymodel");

    // Reopen the first download as the **first** document of a new session: the
    // archive is installed before the bytes are delivered (a page upload before
    // `start`), so this must not refuse for want of an adapter.
    let reopened = open_ymodel("synthetic-four-lines.ymodel", &archive);
    let snapshot = reopened.snapshot(None, None, 0);
    assert_eq!(
        snapshot.document_label.as_deref(),
        Some("synthetic-four-lines.ymodel")
    );
    assert_eq!(
        snapshot.entity_count,
        Some(4),
        "the four fixture LINEs survive the archive round trip"
    );
}
/// A fresh session whose **first** document is the given `.ymodel` bytes.
pub(crate) fn open_ymodel(label: &str, bytes: &[u8]) -> CadSession {
    let platform = BrowserPlatform::new();
    platform.surface().report([800.0, 600.0], 1.0);
    let session = CadSession::from_bytes(
        options(),
        platform.host_platform(BROWSER_CAPABILITIES),
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        BytesDocument::new(label, bytes).with_archive(crate::ymodel_archive::ZipArchive::new()),
    )
    .expect("the archive opens as the first document");
    session
        .set_canvas_metrics([800.0, 600.0], 1.0)
        .expect("the reported surface accepts the canvas metrics");
    session
}
