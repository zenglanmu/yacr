#![allow(unused_imports, unused_macros)]
use super::*;

/// A drawing supplied as bytes, plus the label the status line shows.
///
/// `label` is the source file name (`report.dwg`, `unsaved-1.dwg`): it becomes
/// both the status `documentLabel` and the `FileTarget` display name, and it is
/// **never** treated as a path — a browser has no directory to resolve a sibling
/// `fonts/`/`images/` package from.
///
/// `archive` is the carrier's `.ymodel` container adapter (ADR-0037 D16). It is
/// installed on the host core **before** the bytes are delivered, so a carrier
/// whose first document is itself an archive (a page upload) decodes it instead
/// of refusing the `.ymodel` target for want of an adapter. `None` keeps the
/// host's explicit `unsupported-runtime: ymodel` refusal.
#[derive(Clone)]
pub struct BytesDocument<'a> {
    /// Source label shown by the status line (must not be blank).
    pub label: &'a str,
    /// The raw drawing bytes.
    pub bytes: &'a [u8],
    /// The carrier's native document archive, installed before the delivery.
    pub archive: Option<Arc<dyn DocumentArchive>>,
}
impl<'a> BytesDocument<'a> {
    /// A document with no archive adapter (the host refuses a `.ymodel` target).
    pub fn new(label: &'a str, bytes: &'a [u8]) -> Self {
        Self {
            label,
            bytes,
            archive: None,
        }
    }

    /// The same document with the carrier's `.ymodel` adapter installed first.
    pub fn with_archive(mut self, archive: Arc<dyn DocumentArchive>) -> Self {
        self.archive = Some(archive);
        self
    }
}
impl CadSession {
    /// Build the session over a drawing that arrives as **bytes**.
    ///
    /// Same composition as [`CadSession::new`] — host core, startup config, then
    /// the resource installs and the document — with two differences that the
    /// carrier forces:
    ///
    /// 1. **The clock is injected.** `HostOptions`/`HostCore` install a default
    ///    monotonic clock only off wasm32; on a wasm target `HostCore::new`
    ///    deliberately installs *none*, so any queued command would be refused
    ///    with "request clock is not configured for this host". The caller passes
    ///    its platform clock (`performance.now()` in the browser, any monotonic
    ///    millisecond source on a native host) and it is validated and installed
    ///    before a single request can be queued.
    /// 2. **The document arrives as bytes**, delivered through the host's own
    ///    funnel ([`cad_host::HostCore::deliver_external_open`]): a real parse
    ///    failure returns `Err` and leaves the previous document alone; nothing
    ///    is turned into an empty success.
    ///
    /// The carrier archive in [`BytesDocument::archive`] is installed **before**
    /// that delivery: the same bytes may be the native `.ymodel` container, and
    /// the host must be able to decode the first document instead of refusing it
    /// for want of an adapter.
    ///
    /// `options.drawing` must be `None`: naming a path here would be a second,
    /// contradictory document source, so it is refused explicitly instead of one
    /// of the two silently winning.
    ///
    /// No surface is required at construction (the browser reports its canvas
    /// metrics after the first layout). Until it does,
    /// [`CadSession::tick`] refuses with the host's explicit `Cancelled` — a CAD
    /// frame is never rendered against a fabricated size.
    pub fn from_bytes(
        options: HostOptions,
        platform: HostPlatform,
        render: RenderSessionHandle,
        clock: RequestClock,
        document: BytesDocument<'_>,
    ) -> CadResult<Self> {
        if options.drawing.is_some() {
            return Err(CadError::InvalidInput(
                "bytes session: HostOptions.drawing must be None (the document is the given bytes)"
                    .into(),
            ));
        }
        if document.label.trim().is_empty() {
            return Err(CadError::InvalidInput(
                "bytes session: a non-empty document label is required".into(),
            ));
        }
        let core = HostCore::new(options, platform, render)?;
        // Before any queued request: without an installed clock the pump refuses
        // pending work rather than inventing an elapsed time.
        core.set_request_clock(clock)?;
        // The archive seam is installed before the bytes are delivered, so a
        // carrier whose first document is the native container (a page upload)
        // can decode it. No archive keeps the host's named refusal.
        core.set_document_archive(document.archive.clone());
        // Startup config diagnostics are retained on the core, not fatal.
        let _startup_diagnostics = core.load_startup();
        // A strategy that cannot resolve a resource refuses explicitly, so a real
        // failure is propagated instead of being hidden behind a demo document.
        core.install_fonts()?;
        core.install_images()?;
        // The label is *the* handle for a file that has no path: it is what the
        // status line shows and what a save would suggest. It is never resolved
        // against the filesystem (the platform refuses every file operation).
        let target = FileTarget {
            display_name: document.label.to_string(),
            opaque: document.label.to_string(),
        };
        core.deliver_external_open(target, Arc::from(document.bytes))?;
        Ok(Self::wrap(core))
    }

    /// Build the session with **no document** (the start page).
    ///
    /// This is the production carrier's first state: the page shows its start
    /// panel and the session holds no `cad-db` document until the user opens one
    /// through [`Self::open_bytes`]. The composition is the same as
    /// [`Self::from_bytes`] minus the delivery step: the injected clock, startup
    /// config, fonts/images and the carrier archive are installed exactly once, so
    /// a later `open_bytes` is an ordinary replacement (and the archive can decode
    /// a first `.ymodel` upload).
    ///
    /// `options.drawing` must be `None` and `options.document_at_start` must be
    /// [`StartDocument::Empty`]; anything else would contradict "no document" and
    /// is refused instead of silently winning.
    pub fn from_empty(
        options: HostOptions,
        platform: HostPlatform,
        render: RenderSessionHandle,
        clock: RequestClock,
        archive: Option<Arc<dyn DocumentArchive>>,
    ) -> CadResult<Self> {
        if options.drawing.is_some() {
            return Err(CadError::InvalidInput(
                "empty session: HostOptions.drawing must be None (there is no document)".into(),
            ));
        }
        if options.document_at_start != StartDocument::Empty {
            return Err(CadError::InvalidInput(
                "empty session: HostOptions.document_at_start must be StartDocument::Empty".into(),
            ));
        }
        let core = HostCore::new(options, platform, render)?;
        core.set_request_clock(clock)?;
        core.set_document_archive(archive);
        let _startup_diagnostics = core.load_startup();
        core.install_fonts()?;
        core.install_images()?;
        // A no-op for `StartDocument::Empty` (and no configured drawing), kept for
        // the same startup sequence as every other session entry.
        core.open_configured_drawing()?;
        Ok(Self::wrap(core))
    }

    /// Replace the open document with new **bytes**, in place.
    ///
    /// This is the carrier's second open: [`CadSession::from_bytes`] builds the
    /// session, and this replaces the document inside it, through the **same**
    /// host funnel the desktop `open` uses
    /// ([`cad_host::HostCore::deliver_external_open`]). Nothing about the session
    /// is rebuilt: the render session, its attached device, the platform adapters,
    /// the command log and the import counter all stay, exactly as on the desktop
    /// hosts where opening a second file is a document replacement, not a new
    /// session.
    ///
    /// # Atomicity
    ///
    /// A refused delivery returns `Err` and leaves the previous document alone
    /// (the host's own contract: the parse failure is reported without publishing
    /// or advancing the document epoch). The caller's live session therefore keeps
    /// its pixels and stays navigable, which is what makes an over-budget or
    /// unparseable file a refusal instead of a blank canvas.
    ///
    /// # What it does not do
    ///
    /// It runs **no** memory budget: an ADR 0025 input-byte or wasm-heap budget
    /// belongs to the host that owns the linear memory (`apps/app-web` measures the
    /// module heap) and must be checked *before* calling this — a check after the
    /// delivery cannot undo it. It also adds no import pipeline of its own: the
    /// sync-vs-worker choice stays the host's advertised
    /// [`cad_platform::HostCapabilities::import_worker`].
    pub fn open_bytes(&self, label: &str, bytes: &[u8]) -> CadResult<()> {
        if label.trim().is_empty() {
            return Err(CadError::InvalidInput(
                "bytes open: a non-empty document label is required".into(),
            ));
        }
        // The label is the handle for a file that has no path (see
        // [`CadSession::from_bytes`]); it is never resolved on a filesystem.
        let target = FileTarget {
            display_name: label.to_string(),
            opaque: label.to_string(),
        };
        self.core.deliver_external_open(target, Arc::from(bytes))
    }
}
