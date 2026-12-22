#![allow(unused_imports, unused_macros)]
use super::*;

/// The status argument for a failed solid boolean.
///
/// A worker panic is reported as its stable code only: the task seam drops the
/// panic payload, so nothing internal can leak into the status line.
pub(crate) fn solid_boolean_error_text(error: &CadError) -> String {
    match error {
        CadError::Invariant(reason)
            if reason.starts_with(cad_app::tasks::SOLID_BOOLEAN_WORKER_PANICKED) =>
        {
            // Generic sentence: the panic payload was dropped at the task seam and
            // must not be reconstructed here.
            "the solid boolean worker stopped unexpectedly; the drawing is unchanged".to_string()
        }
        other => error_text(other),
    }
}
/// How a failed mesh job is shown: a worker panic is a stable generic sentence
/// (the payload is never reconstructed), every other error keeps its text.
pub(crate) fn mesh_job_error_text(error: &CadError) -> String {
    match error {
        CadError::Invariant(reason)
            if reason.starts_with(cad_app::tasks::MESH_JOB_WORKER_PANICKED) =>
        {
            "the mesh worker stopped unexpectedly; the drawing is unchanged".to_string()
        }
        other => error_text(other),
    }
}
/// How a failed point-cloud attach is shown: the decode's `pointcloud.*`
/// marker is kept verbatim (the stable refusal the model/diagnostics key on),
/// and a worker panic becomes the same generic sentence as the other jobs.
pub(crate) fn point_cloud_attach_error_text(error: &CadError) -> String {
    match error {
        CadError::Invariant(reason)
            if reason.starts_with(cad_app::tasks::POINT_CLOUD_ATTACH_WORKER_PANICKED) =>
        {
            "the point-cloud attach worker stopped unexpectedly; the drawing is unchanged"
                .to_string()
        }
        CadError::CorruptData(reason)
        | CadError::InvalidInput(reason)
        | CadError::Unsupported(reason) => reason.clone(),
        other => error_text(other),
    }
}
/// Default total byte budget for every external reference in one open (1 GiB).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const XREF_TOTAL_BYTES_BUDGET: u64 = 1024 * 1024 * 1024;
/// Build the import-only external-reference policy for a delivered target.
///
/// Only a native open from a real filesystem path gets a loader. The allowed
/// root is the host drawing's own directory — never the home directory or the
/// process current directory; an absolute reference outside it is refused by
/// the importer's lexical path policy, and the loader's canonical containment
/// check stops a symlink inside that root from escaping. Browser/external-byte
/// opens without a path keep `None` (every reference is `browser-unavailable`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn xref_options_for(
    target: &FileTarget,
    visretain_mode: u16,
) -> Option<Arc<XrefOptions>> {
    if target.opaque.is_empty() {
        return None;
    }
    // A non-filesystem opaque handle (a SAF `content://` URI, a browser handle)
    // has no filesystem directory to root an xref loader at. Deriving a `Path`
    // from it would invent a bogus containment root, so the honest answer is "no
    // xref policy" (every reference is reported unavailable).
    if target.opaque.contains("://") {
        return None;
    }
    let dir = Path::new(&target.opaque).parent()?;
    if dir.as_os_str().is_empty() || !dir.is_dir() {
        return None;
    }
    let dir = dir.to_path_buf();
    let source: Arc<dyn cad_resources::XrefFileSource> =
        Arc::new(FsXrefSource::new(vec![dir.clone()]));
    Some(Arc::new(XrefOptions {
        source,
        drawing_dir: dir.clone(),
        roots: vec![dir],
        max_depth: cad_resources::ResourceLimits::default().max_xref_depth,
        total_bytes_budget: XREF_TOTAL_BYTES_BUDGET,
        visretain_mode,
        // XREFOVERRIDE is saved in the drawing being opened and the source
        // header reader does not expose it; open-time resolution keeps 0 until
        // the host can read the incoming drawing's setting.
        xref_override: false,
    }))
}
/// A wasm carrier has no filesystem handle for an open target: no policy.
#[cfg(target_arch = "wasm32")]
pub(crate) fn xref_options_for(
    _target: &FileTarget,
    _visretain_mode: u16,
) -> Option<Arc<XrefOptions>> {
    None
}
/// What [`HostCore::open_path`] did with an explicit path.
///
/// A carrier-facing OS open ("open with"/double-click) needs to distinguish
/// "started" from "another file interaction owns the slot right now": the macOS
/// host keeps a bounded queue instead of silently dropping the user's file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathOpenOutcome {
    /// The platform read was started; the document arrives through `poll_files`.
    Started,
    /// A save is pending or a load is already running; nothing changed.
    Busy,
}
