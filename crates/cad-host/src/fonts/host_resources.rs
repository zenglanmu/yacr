#![allow(unused_imports, unused_macros)]
use super::*;

/// Why the DesignCenter drawing-file bridge could not deliver bytes.
///
/// Distinct variants keep the stable refusal codes honest: a runtime with no
/// filesystem is not a missing file, an unreadable file is not a missing one,
/// and an over-limit file is reported with its real size and the limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostDrawingFileError {
    /// This runtime has no filesystem for user-named files (a browser/wasm
    /// carrier without a host bridge).
    Unavailable,
    /// The path does not resolve to an existing regular file.
    Missing(String),
    /// The file exists but could not be read (permissions, I/O, not a regular
    /// file).
    Unreadable(String),
    /// The file is larger than the caller's bound.
    TooLarge { size: u64, limit: u64 },
}

/// How a host installs the shaping fonts and raster images a drawing references,
/// and reads a resource file the user names on the CAD command line.
///
/// The core calls the two installers from the open funnel ([`HostCore::deliver_open`]
/// and the asynchronous publish in `poll_loading`); a host supplies its strategy
/// when it builds the [`HostCore`]. A strategy that cannot resolve a resource must
/// refuse explicitly (`Unsupported`) rather than silently no-op.
pub trait HostResources {
    /// (Re)load the shaping fonts the current drawing references onto `view`.
    fn install_fonts(&self, core: &HostCore, render: &RenderSessionHandle) -> CadResult<()>;

    /// (Re)load the drawing's raster images onto `view`.
    fn install_images(&self, core: &HostCore, render: &RenderSessionHandle) -> CadResult<()>;

    /// Read one **user-named** host file, outside the drawing open/save funnels.
    ///
    /// This is the one channel a typed command has to a path the user typed
    /// (`HATCHEDIT PATTERNFILE <path.pat>`): the command line is parsed in the
    /// session, which must stay filesystem-free (it is also compiled to wasm), so
    /// the strategy that already owns native file access supplies the bytes.
    ///
    /// The default refuses with [`NamedFileError::Unavailable`]: a runtime with no
    /// filesystem (the browser) must say so instead of answering "missing file".
    /// Native hosts override this and read through `cad_platform::read_named_file`.
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        let _ = path;
        Err(NamedFileError::Unavailable)
    }

    /// Read one **user-named drawing file** for the DesignCenter content index,
    /// bounded by the caller's own limit.
    ///
    /// Drawings are routinely larger than the 1 MiB text-file bound of
    /// [`Self::read_named_file`], so the DesignCenter read has its own bridge
    /// with an explicit `max_bytes`. The default delegates to
    /// [`Self::read_named_file`] and applies the size bound to the returned
    /// bytes: a carrier (or test fixture) that already serves the user-named
    /// file bridge behaves unchanged, and a runtime with no filesystem still
    /// answers [`HostDrawingFileError::Unavailable`] (the session turns that
    /// into `unsupported-runtime: designCenterContent`). The native strategy
    /// overrides this to apply the bound before reading.
    fn read_named_drawing_file(
        &self,
        path: &Path,
        max_bytes: u64,
    ) -> Result<Arc<[u8]>, HostDrawingFileError> {
        match self.read_named_file(path) {
            Ok(bytes) if bytes.len() as u64 > max_bytes => Err(HostDrawingFileError::TooLarge {
                size: bytes.len() as u64,
                limit: max_bytes,
            }),
            Ok(bytes) => Ok(bytes),
            Err(NamedFileError::Unavailable) => Err(HostDrawingFileError::Unavailable),
            Err(NamedFileError::Missing(reason)) => Err(HostDrawingFileError::Missing(reason)),
            Err(NamedFileError::Unreadable(reason)) => {
                Err(HostDrawingFileError::Unreadable(reason))
            }
        }
    }

    /// Write one **user-named** host file, the write counterpart of
    /// [`Self::read_named_file`] (`TABLEEXPORT <path.csv>`).
    ///
    /// The same rule applies in the other direction: the session owns the typed
    /// grammar and the bytes, the strategy owns the filesystem, and a runtime
    /// without one refuses with [`NamedFileError::Unavailable`] rather than
    /// reporting success for a file nobody wrote. Native hosts override this and
    /// write atomically through `cad_platform::write_named_file`.
    fn write_named_file(&self, path: &Path, bytes: &[u8]) -> Result<(), NamedFileError> {
        let _ = (path, bytes);
        Err(NamedFileError::Unavailable)
    }

    /// List one **user-named** host folder for the DesignCenter Folders view.
    ///
    /// Bounded and read-only: entry names, whether each entry is a folder, and
    /// the size when the host can report it without following a symbolic link.
    /// Nothing is read recursively and no file content is touched.
    ///
    /// The default refuses with [`cad_platform::DirectoryError::Unavailable`]: a
    /// runtime with no filesystem (the browser) must say so instead of answering
    /// "empty folder". Native hosts override this and list through
    /// `cad_platform::list_directory`.
    fn list_directory(
        &self,
        path: &Path,
        limit: usize,
    ) -> Result<cad_platform::DirectoryListing, cad_platform::DirectoryError> {
        let _ = (path, limit);
        Err(cad_platform::DirectoryError::Unavailable)
    }

    /// Whether this strategy has a real user-named file bridge.
    ///
    /// The action recorder (ADR-0056) must know **before** it offers a start/stop
    /// or a management read whether the bytes can reach a file at all: a browser
    /// carrier has no filesystem, so it refuses the whole recorder with
    /// `unsupported-runtime: action-recorder` instead of claiming an in-memory
    /// macro it can never save. The default is the honest `false`; every native
    /// strategy overrides it.
    fn supports_named_files(&self) -> bool {
        false
    }

    /// The external-reference read policy for the currently open drawing.
    ///
    /// `-XREF RELOAD` / `-XREF PATH` re-read the referenced drawing through the
    /// same policy the open-time importer uses: the allowed root is the open
    /// drawing's own directory, the carrier supplies the bytes and the lexical
    /// path policy (`check_xref_path`) plus canonical containment still apply.
    /// The default is `None`: a runtime with no filesystem refuses the re-read
    /// as `xref.<op>_browser_unavailable`, never as a missing file.
    fn xref_options(&self, core: &HostCore) -> Option<Arc<cad_app::host::XrefOptions>> {
        let _ = core;
        None
    }

    /// The bounded user-named drawing reader for the `ADCINSERT` build command.
    ///
    /// The default is `None`: a runtime with no filesystem (the browser) refuses
    /// the command as `adcinsert.no-file-access`, never as a missing file. Native
    /// strategies provide a reader with the same regular-file and size bound as
    /// the DesignCenter content read; the command layer never opens a file itself.
    fn design_center_insert_source(&self) -> Option<Arc<dyn cad_app::DesignCenterFileSource>> {
        None
    }
}
/// The host status key for a font/image installation failure.
///
/// One stable key for both resource kinds: the UI localises by key, so the
/// budget/failure text never leaks platform prose. A successful font install
/// retires a stale occurrence of this key (see [`HostCore::install_fonts`]).
pub(crate) const RESOURCE_FAILED_STATUS: &str = "fonts.failed";
/// A strategy for a host that resolves resources through its own path (or does
/// not model them yet). Installing is refused explicitly, never a silent no-op.
pub struct UnsupportedResources;
impl HostResources for UnsupportedResources {
    fn install_fonts(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Err(CadError::Unsupported(
            "font loading is not wired for this host yet".into(),
        ))
    }

    fn install_images(&self, _core: &HostCore, _render: &RenderSessionHandle) -> CadResult<()> {
        Err(CadError::Unsupported(
            "image loading is not wired for this host yet".into(),
        ))
    }
}
impl HostCore {
    /// (Re)load shaping fonts through the host strategy.
    ///
    /// A **successful** install supersedes an earlier `fonts.failed` status: that
    /// status is what the session's stale-resource guard watches, so leaving it
    /// behind after a later document's fonts loaded would clear the freshly
    /// installed engine and keep `cad_status.error` stale. A failed install keeps
    /// its explicit status (the strategy or the open funnel records it).
    pub fn install_fonts(&self) -> CadResult<()> {
        let outcome = self.resources.install_fonts(self, &self.render);
        if outcome.is_ok() {
            self.clear_stale_font_failure();
        }
        outcome
    }

    /// Replace a stale `fonts.failed` catalog status after a successful load.
    ///
    /// Only that one key is retired: a command/open failure recorded by another
    /// path is a different fact and stays visible.
    fn clear_stale_font_failure(&self) {
        let stale = matches!(
            self.last_status(),
            Some(StatusMessage::Catalog { ref key, .. }) if key == RESOURCE_FAILED_STATUS
        );
        if stale {
            self.clear_last_status();
        }
    }

    /// The last real shaping-font load outcome for the **open document**, if any.
    ///
    /// Public so a host outside this crate (the `dom-canvas` browser host
    /// resolves its own fonts) can publish the report it actually loaded. A
    /// document replacement clears it; the engine-scoped rows survive internally
    /// so a reused engine can republish them ([`Self::reused_font_report`]).
    pub fn last_font_report(&self) -> Option<cad_platform::fonts::FontLoadReport> {
        self.last_font_report.borrow().clone()
    }

    /// Publish the real shaping-font load outcome (see [`Self::last_font_report`]).
    ///
    /// This is the **document-scoped** projection; the engine-scoped copy that a
    /// reused engine republishes is written only by a real load.
    pub fn set_last_font_report(&self, report: cad_platform::fonts::FontLoadReport) {
        *self.last_font_report.borrow_mut() = Some(report);
    }

    /// Remember the real load that produced the installed engine.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn set_engine_font_report(&self, report: cad_platform::fonts::FontLoadReport) {
        *self.engine_font_report.borrow_mut() = Some(report);
    }

    /// Drop the published font report (document replaced/closed).
    pub fn clear_last_font_report(&self) {
        *self.last_font_report.borrow_mut() = None;
        *self.engine_font_report.borrow_mut() = None;
    }

    /// Clear the document-scoped report only, keeping the installed engine's own
    /// real load for reuse after the replacement.
    pub(crate) fn clear_document_font_report(&self) {
        *self.last_font_report.borrow_mut() = None;
    }

    /// (Re)load the drawing's raster images through the host strategy.
    ///
    /// The requested **normalised key set** is recorded after the attempt so a
    /// later committed edit can cheaply tell whether anything changed; an
    /// unchanged set is never decoded again by [`Self::sync_images_if_changed`].
    pub fn install_images(&self) -> CadResult<()> {
        let outcome = self.resources.install_images(self, &self.render);
        *self.last_image_keys.borrow_mut() = requested_image_keys(self);
        outcome
    }

    /// Reinstall the drawing's images after a committed edit **iff** the set of
    /// referenced logical image keys changed.
    ///
    /// This is the `IMAGEATTACH`-without-reopen path: the open funnel installs
    /// the resources once, but a command that adds, removes or retargets an image
    /// entity changes the request set, and the installed [`DecodedImageCache`]
    /// would otherwise be stale until the drawing was reopened. The check is a
    /// set comparison only; an unchanged set does no decoding.
    pub(crate) fn sync_images_if_changed(&self) -> CadResult<()> {
        let requested = requested_image_keys(self);
        if !image_keys_changed(&self.last_image_keys.borrow(), &requested) {
            return Ok(());
        }
        self.install_images()
    }

    /// Install fonts when a committed command introduced the drawing's first
    /// text after the open funnel already ran.
    ///
    /// Opening a drawing without text installs no engine (the optimisation), but
    /// creating its first dimension afterwards makes the measurement text
    /// shapeable: without this the new text stays an unshaped primitive and is
    /// not drawn. The check is a cheap `fonts().is_some()` first, so a drawing
    /// that already has an engine (or still has no text) is untouched.
    pub(crate) fn ensure_fonts_for_text(&self) -> CadResult<()> {
        if self.render.fonts().is_some() {
            return Ok(());
        }
        let text_needed = self
            .controller
            .borrow()
            .drawing()
            .map(|drawing| cad_platform::fonts::needs_text_shaping(drawing.as_ref()))
            .unwrap_or(false);
        if text_needed {
            self.install_fonts()?;
        }
        Ok(())
    }
}
/// The normalised image-key set the current drawing references.
///
/// Two sources, both normalised to the identity the decoded cache stores with
/// [`cad_resources::ResourceKey`]:
///
/// * file-based `Image` keys go through [`cad_resources::image_resource_key`]
///   (an unsafe key that yields no normalised form is kept verbatim so a change
///   from one unsafe reference to another is still noticed);
/// * the document's own mesh textures (ADR-0038 D3) are already canonical
///   content keys, so they enter as `ResourceKey(key)`.
///
/// A document with only mesh textures must still produce a non-empty set: it is
/// the set that decides whether the cache is (re)installed after a committed
/// edit.
pub(crate) fn requested_image_keys(
    core: &HostCore,
) -> std::collections::BTreeSet<cad_resources::ResourceKey> {
    core.controller
        .borrow()
        .drawing()
        .map(|drawing| {
            let mut keys: std::collections::BTreeSet<cad_resources::ResourceKey> =
                cad_platform::images::requested_images(drawing.as_ref())
                    .into_iter()
                    .map(|key| {
                        cad_resources::image_resource_key(&key)
                            .unwrap_or(cad_resources::ResourceKey(key))
                    })
                    .collect();
            keys.extend(
                drawing
                    .textures()
                    .map(|(key, _)| cad_resources::ResourceKey(key.to_string())),
            );
            keys
        })
        .unwrap_or_default()
}
/// Whether a committed edit changed the drawing's image-key set.
///
/// Pure and order-independent: the caller only reinstalls when this is `true`,
/// so an unchanged set never triggers a decode pass.
pub(crate) fn image_keys_changed(
    installed: &std::collections::BTreeSet<cad_resources::ResourceKey>,
    requested: &std::collections::BTreeSet<cad_resources::ResourceKey>,
) -> bool {
    installed != requested
}
/// Native desktop resource strategy: the sibling `fonts/`/`images/` package.
///
/// Not available on wasm (no filesystem); the browser resolves its own resources.
#[cfg(not(target_arch = "wasm32"))]
pub struct DesktopResources;
#[cfg(not(target_arch = "wasm32"))]
impl HostResources for DesktopResources {
    /// (Re)load shaping fonts for the current drawing.
    ///
    /// Reads the sibling `fonts/` package (or `--fonts-dir`), merges explicit
    /// `--font` entries and installs a best-effort system default face as the
    /// first fallback.
    fn install_fonts(&self, core: &HostCore, render: &RenderSessionHandle) -> CadResult<()> {
        let (requested, text_needed) = core
            .controller
            .borrow()
            .drawing()
            .map(|drawing| {
                (
                    cad_platform::fonts::requested_fonts(drawing.as_ref()),
                    cad_platform::fonts::needs_text_shaping(drawing.as_ref()),
                )
            })
            .unwrap_or_default();
        let (engine, report) = core.load_font_engine(&requested, text_needed)?;
        match engine {
            Some(engine) => {
                // TXTEXP outlines with the same faces the display shapes with.
                // The first installation wins, so every later document reuses the
                // already-loaded engine instead of changing typefaces mid-session.
                cad_app::install_outline_fonts(engine.clone());
                render.set_fonts(Some(engine));
            }
            None => {
                render.set_fonts(None);
            }
        }
        // Keep the real per-face outcome, including a drawing with no text and no
        // named font (that report is the honest "nothing was needed/loaded", not
        // a stale previous document's rows). `load_font_engine` already published
        // it on every path; this keeps the strategy self-contained.
        core.set_last_font_report(report.clone());
        // A locale with no available face is a named gap (stable code), never a
        // silent Latin substitution. Recorded once per open, deduplicated.
        core.record_font_diagnostics(&report);
        Ok(())
    }

    /// (Re)load the drawing's raster images for the current document.
    ///
    /// Document-owned mesh textures are decoded first straight from `cad-db`
    /// (ADR-0038 D10: no filesystem access, same `ResourceLimits`); the file
    /// references are then resolved under the drawing's own directory (then an
    /// explicit `--images-dir`) and decoded through the shared platform loader.
    /// The cache is installed on the view. A texture-only drawing still installs
    /// one — the "no images at all" early return requires **both** sources to be
    /// empty. Unresolved/undecodable keys (either source) are retained in
    /// `last_image_report` and surfaced by the diagnostics drawer, never silently
    /// dropped and never replaced by a placeholder.
    fn install_images(&self, core: &HostCore, render: &RenderSessionHandle) -> CadResult<()> {
        let drawing = core.controller.borrow().drawing();
        let Some(drawing) = drawing else {
            render.set_images(None);
            *core.last_image_report.borrow_mut() = None;
            return Ok(());
        };
        // ADR-0114 P1b: give the renderer the document's compressed texture
        // bytes so a bounded decoded-cache miss can be re-decoded on demand.
        // Content-addressed keys make this a plain map, not a `cad-db` handle.
        let sources: std::collections::HashMap<_, _> = drawing
            .textures()
            .map(|(key, bytes)| {
                (
                    cad_resources::ResourceKey(key.to_string()),
                    std::sync::Arc::clone(bytes),
                )
            })
            .collect();
        render.set_texture_sources((!sources.is_empty()).then(|| std::sync::Arc::new(sources)));
        let requested = cad_platform::images::requested_images(drawing.as_ref());
        let owns_textures = cad_platform::images::has_document_textures(drawing.as_ref());
        if requested.is_empty() && !owns_textures {
            render.set_images(None);
            *core.last_image_report.borrow_mut() = None;
            return Ok(());
        }
        let drawing_dir = core
            .drawing_path
            .borrow()
            .as_ref()
            .and_then(|path| path.parent())
            .filter(|dir| !dir.as_os_str().is_empty())
            .map(std::path::Path::to_path_buf);
        let (cache, report) = cad_platform::images::local::load_image_cache_for_document(
            drawing.as_ref(),
            &requested,
            drawing_dir.as_deref(),
            core.options.images_dir.as_deref(),
            &cad_resources::ResourceLimits::default(),
        )?;
        if cache.is_empty() {
            render.set_images(None);
        } else {
            render.set_images(Some(cache));
        }
        *core.last_image_report.borrow_mut() = Some(report);
        Ok(())
    }

    /// Read one user-named host file (a `.pat` pattern library named on the
    /// command line) through the platform carrier.
    ///
    /// The path is read exactly as typed. The policy (a regular file, the
    /// [`cad_platform::NAMED_FILE_MAX_BYTES`] bound) lives in
    /// `cad_platform::read_named_file`, so the same rules apply to every native
    /// host and a browser cannot claim them.
    fn read_named_file(&self, path: &Path) -> Result<Arc<[u8]>, NamedFileError> {
        cad_platform::read_named_file(path)
    }

    /// Read one user-named drawing file for the DesignCenter content index.
    ///
    /// Uses the same regular-file rule as the platform bridge but applies the
    /// caller's drawing bound (the 1 MiB text-file limit would refuse ordinary
    /// drawings) and reports an over-limit file as
    /// [`HostDrawingFileError::TooLarge`] instead of an arbitrary read error.
    #[cfg(not(target_arch = "wasm32"))]
    fn read_named_drawing_file(
        &self,
        path: &Path,
        max_bytes: u64,
    ) -> Result<Arc<[u8]>, HostDrawingFileError> {
        let metadata = std::fs::metadata(path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                HostDrawingFileError::Missing(format!("no such file: {}", path.display()))
            } else {
                HostDrawingFileError::Unreadable(format!(
                    "metadata failed for {}: {error}",
                    path.display()
                ))
            }
        })?;
        if !metadata.is_file() {
            return Err(HostDrawingFileError::Unreadable(format!(
                "not a regular file: {}",
                path.display()
            )));
        }
        if metadata.len() > max_bytes {
            return Err(HostDrawingFileError::TooLarge {
                size: metadata.len(),
                limit: max_bytes,
            });
        }
        let bytes = std::fs::read(path).map_err(|error| {
            HostDrawingFileError::Unreadable(format!("read failed for {}: {error}", path.display()))
        })?;
        Ok(Arc::from(bytes.into_boxed_slice()))
    }

    /// Write one user-named host file (a `TABLEEXPORT <path.csv>` destination)
    /// through the platform carrier.
    ///
    /// The policy (an existing parent directory, the size bound, an atomic
    /// temp-file rename) lives in `cad_platform::write_named_file`, so every native
    /// host writes exactly the same way and a browser cannot claim a write.
    fn write_named_file(&self, path: &Path, bytes: &[u8]) -> Result<(), NamedFileError> {
        cad_platform::write_named_file(path, bytes)
    }

    /// List one user-named folder for the DesignCenter Folders view through the
    /// platform carrier.
    ///
    /// The policy (a folder, the entry bound, no recursion, no content reads,
    /// no symlink traversal) lives in `cad_platform::list_directory`, so every
    /// native host lists the same way and a browser cannot claim a listing.
    fn list_directory(
        &self,
        path: &Path,
        limit: usize,
    ) -> Result<cad_platform::DirectoryListing, cad_platform::DirectoryError> {
        cad_platform::list_directory(path, limit)
    }

    fn supports_named_files(&self) -> bool {
        true
    }

    /// Native external-reference policy for runtime `-XREF RELOAD` / `-XREF PATH`.
    ///
    /// Only a document opened from a real local path gets a loader; the allowed
    /// root is that drawing's directory (never the home or process directory),
    /// and the loader's canonical containment check stops a symlink escaping it.
    fn xref_options(&self, core: &HostCore) -> Option<Arc<cad_app::host::XrefOptions>> {
        let path = core.opened_source_path()?;
        let dir = path.parent()?.to_path_buf();
        if dir.as_os_str().is_empty() || !dir.is_dir() {
            return None;
        }
        let source: Arc<dyn cad_resources::XrefFileSource> =
            Arc::new(cad_platform::FsXrefSource::new(vec![dir.clone()]));
        Some(Arc::new(cad_app::host::XrefOptions {
            source,
            drawing_dir: dir.clone(),
            roots: vec![dir],
            max_depth: cad_resources::ResourceLimits::default().max_xref_depth,
            total_bytes_budget: 128 * 1024 * 1024,
            visretain_mode: core.vis_retain_mode(),
            // The application replaces this with the open drawing's live
            // session XREFOVERRIDE before loading and merging.
            xref_override: false,
        }))
    }

    /// Bounded user-named drawing reader for `ADCINSERT`.
    ///
    /// The user names the source file in the typed command, so the read is the
    /// exact path as given (no xref root containment): a regular file within the
    /// caller's byte bound, refused by name otherwise.
    fn design_center_insert_source(&self) -> Option<Arc<dyn cad_app::DesignCenterFileSource>> {
        Some(Arc::new(DesktopDesignCenterSource))
    }
}

/// Native reader behind [`DesktopResources::design_center_insert_source`].
#[cfg(not(target_arch = "wasm32"))]
struct DesktopDesignCenterSource;

#[cfg(not(target_arch = "wasm32"))]
impl cad_app::DesignCenterFileSource for DesktopDesignCenterSource {
    fn read(
        &self,
        path: &Path,
        max_bytes: u64,
    ) -> Result<Option<Arc<[u8]>>, cad_app::DesignCenterFileError> {
        let metadata = std::fs::metadata(path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                cad_app::DesignCenterFileError::Missing(format!("no such file: {}", path.display()))
            } else {
                cad_app::DesignCenterFileError::Unreadable(format!(
                    "metadata failed for {}: {error}",
                    path.display()
                ))
            }
        })?;
        if !metadata.is_file() {
            return Err(cad_app::DesignCenterFileError::Unreadable(format!(
                "not a regular file: {}",
                path.display()
            )));
        }
        if metadata.len() > max_bytes {
            return Err(cad_app::DesignCenterFileError::TooLarge {
                size: metadata.len(),
                limit: max_bytes,
            });
        }
        let bytes = std::fs::read(path).map_err(|error| {
            cad_app::DesignCenterFileError::Unreadable(format!(
                "read failed for {}: {error}",
                path.display()
            ))
        })?;
        Ok(Some(Arc::from(bytes.into_boxed_slice())))
    }
}
