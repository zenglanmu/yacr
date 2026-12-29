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
