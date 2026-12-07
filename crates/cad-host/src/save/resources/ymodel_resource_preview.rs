#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    /// The resources the open document references, resolved through the host's
    /// effective directories, plus its self-containment flag.
    ///
    /// Read-only: no file is read into the document, nothing is written and no
    /// revision moves. This is exactly what the preview command serves. A carrier
    /// that installed no native archive refuses by name (`unsupported-runtime:
    /// ymodel`): it has no `.ymodel` file to describe.
    pub fn ymodel_resource_preview(&self) -> CadResult<ResourcePreview> {
        if self.document_archive().is_none() {
            return Err(CadError::Unsupported(
                policy::UNSUPPORTED_YMODEL.to_string(),
            ));
        }
        let controller = self.controller.borrow();
        let Some(drawing) = controller.drawing() else {
            return Ok(ResourcePreview::default());
        };
        Ok(ResourcePreview {
            // The document slot is the live policy; the database's flag is the
            // archive/import seed only.
            policy: controller.embed_resources(),
            entries: self.resolve_candidates(drawing.as_ref()),
        })
    }

    /// Store the self-containment flag on the open document (ADR-0040 D3).
    ///
    /// Returns whether it changed (one revision when it did). This is the
    /// `cad_set_embed_resources` write path; the document, not a host preference,
    /// owns the rule, so `document.json` carries it and a save of an unchanged
    /// document is byte-identical. No archive means no file could carry the flag,
    /// so that carrier refuses instead of storing an unpersistable choice.
    pub fn set_embed_resources(&self, embed: bool) -> CadResult<bool> {
        if self.document_archive().is_none() {
            return Err(CadError::Unsupported(
                policy::UNSUPPORTED_YMODEL.to_string(),
            ));
        }
        self.controller.borrow_mut().set_embed_resources(embed)
    }

    /// Collect and store the document's external resources before a `.ymodel`
    /// save (ADR-0040 D13).
    /// A no-op when the document does not embed resources (D3: byte-identical
    /// archives for every document that never opted in). No failure of this
    /// method may fail the save: every refusal is returned as a report.
    pub(crate) fn collect_ymodel_resources(&self) -> ResourceReport {
        let preview = match self.ymodel_resource_preview() {
            Ok(preview) => preview,
            // Unreachable on the save path (it refuses long before this without an
            // archive), but a report keeps even that a skipped outcome, never a
            // failed save.
            Err(error) => {
                return ResourceReport {
                    failure: Some(error_text(&error)),
                    ..ResourceReport::default()
                }
            }
        };
        if !preview.policy {
            return ResourceReport::default();
        }
        let mut report = ResourceReport::default();
        let mut accepted: Vec<BundledResource> = Vec::new();
        let total = &mut report;
        let mut total_bytes = 0_u64;
        // `(kind, name) → key` for this pass, so two names for one payload and
        // one name for two payloads are both refused here instead of at the
        // database (which would fail the whole insert).
        let mut names: BTreeMap<(BundledKind, String), String> = BTreeMap::new();
        let mut keys: BTreeMap<(BundledKind, String), String> = BTreeMap::new();
        {
            let binding = self.controller.borrow();
            let Some(drawing) = binding.drawing() else {
                return ResourceReport::default();
            };
            for candidate in &preview.entries {
                if candidate.embedded {
                    // Already `cad-db` state: the save keeps it, no file is read
                    // and no revision moves (content addressing, D7).
                    total.embedded += 1;
                    total.bytes += candidate.size;
                    continue;
                }
                if !candidate.found() {
                    total.skip(
                        candidate.kind,
                        &candidate.name,
                        candidate.reason.unwrap_or(markers::RESOURCE_UNAVAILABLE),
                    );
                    continue;
                }
                if candidate.size > RESOURCE_BUDGET_ENTRY_BYTES {
                    total.skip(
                        candidate.kind,
                        &candidate.name,
                        markers::RESOURCE_BUDGET_ENTRY,
                    );
                    continue;
                }
                let Some(path) = candidate.resolved.as_ref() else {
                    continue;
                };
                let bytes: Arc<[u8]> = match std::fs::read(path) {
                    Ok(bytes) if !bytes.is_empty() => Arc::from(bytes.into_boxed_slice()),
                    // A file that vanished or became unreadable between the
                    // preview and the read is a miss, not an empty resource.
                    _ => {
                        total.skip(
                            candidate.kind,
                            &candidate.name,
                            markers::RESOURCE_UNAVAILABLE,
                        );
                        continue;
                    }
                };
                if total_bytes.saturating_add(bytes.len() as u64) > RESOURCE_BUDGET_TOTAL_BYTES {
                    total.skip(
                        candidate.kind,
                        &candidate.name,
                        markers::RESOURCE_BUDGET_TOTAL,
                    );
                    continue;
                }
                let Some(ext) =
                    extension_of(path).filter(|ext| candidate.kind.allows_extension(ext))
                else {
                    total.skip(
                        candidate.kind,
                        &candidate.name,
                        markers::RESOURCE_UNSUPPORTED_KIND,
                    );
                    continue;
                };
                let key = format!("{}.{ext}", sha256_prefix(&bytes));
                if conflicting(&names, &keys, candidate.kind, &candidate.name, &key)
                    || drawing
                        .resource_name(candidate.kind, &key)
                        .is_some_and(|existing| existing != candidate.name)
                    || drawing
                        .resource_key_for_name(candidate.kind, &candidate.name)
                        .is_some_and(|existing| existing != key)
                {
                    total.skip(
                        candidate.kind,
                        &candidate.name,
                        markers::RESOURCE_NAME_CONFLICT,
                    );
                    continue;
                }
                names.insert((candidate.kind, candidate.name.clone()), key.clone());
                keys.insert((candidate.kind, key.clone()), candidate.name.clone());
                total_bytes += bytes.len() as u64;
                accepted.push(BundledResource {
                    kind: candidate.kind,
                    key,
                    name: candidate.name.clone(),
                    source: candidate.source.clone(),
                    bytes,
                });
            }
        }
        if accepted.is_empty() {
            return report;
        }
        // Content addressing makes this idempotent: a second save that accepts the
        // same keys inserts nothing and therefore does not move the revision.
        match self
            .controller
            .borrow_mut()
            .insert_bundled_resources(&accepted)
        {
            Ok(_) => {
                report.embedded = accepted.len();
                report.bytes = total_bytes;
            }
            Err(error) => {
                report.failure = Some(error_text(&error));
            }
        }
        report
    }

    /// Resolve every referenced resource through the host's effective directories.
    fn resolve_candidates(&self, drawing: &DrawingDatabase) -> Vec<ResourceCandidate> {
        let drawing_dir = self
            .drawing_path
            .borrow()
            .as_ref()
            .and_then(|path| path.parent())
            .filter(|dir| !dir.as_os_str().is_empty())
            .map(Path::to_path_buf);
        let fonts_dir = self.effective_fonts_dir();
        let images_dir = self.options.images_dir.clone();
        let mut out = Vec::new();

        // Fonts: the drawing names them by bare file name; the host's effective
        // `fonts/` package (or `--fonts-dir`) is the one place they resolve.
        for name in cad_platform::fonts::requested_fonts(drawing) {
            out.push(already_embedded(
                drawing,
                font_candidate(&name, fonts_dir.as_deref()),
            ));
        }

        // External references: only a reference the importer resolved has bytes to
        // copy (D4: a row exists exactly for those).
        for reference in drawing.external_references() {
            out.push(already_embedded(
                drawing,
                xref_candidate(reference, drawing_dir.as_deref()),
            ));
        }

        // Rasters: the same resolution the display uses (drawing directory first,
        // then the explicit `images/` pack); `cad:Image.file` may be an absolute
        // source path, which `resolve_image_file` refuses as unsafe, so the raw
        // spelling is tried as a plain file next (D9).
        let roots: Vec<PathBuf> = drawing_dir
            .iter()
            .cloned()
            .chain(images_dir.iter().cloned())
            .collect();
        for name in cad_platform::images::requested_images(drawing) {
            out.push(already_embedded(drawing, image_candidate(&name, &roots)));
        }
        out
    }
}
/// Mark a candidate the document already carries, so nothing is read for it.
///
/// The document is the authority for its own bytes (D5): once a resource is in
/// `cad-db`, a save keeps it whether or not the host file still exists, and the
/// preview reports it as available with the size the archive will carry. A file
/// copy that happens to still exist is deliberately ignored — the document wins
/// over the host (D9), so the size shown is the size stored.
pub(crate) fn already_embedded(
    drawing: &DrawingDatabase,
    candidate: ResourceCandidate,
) -> ResourceCandidate {
    let Some(key) = drawing.resource_key_for_name(candidate.kind, &candidate.name) else {
        return candidate;
    };
    let Some(bytes) = drawing.resource(candidate.kind, key) else {
        return candidate;
    };
    ResourceCandidate {
        source: drawing
            .resource_source(candidate.kind, key)
            .map(str::to_string)
            .or(candidate.source),
        size: bytes.len() as u64,
        embedded: true,
        reason: None,
        ..candidate
    }
}
/// Whether `(kind, name)` or `(kind, key)` was already claimed differently in
/// this collection pass.
pub(crate) fn conflicting(
    names: &BTreeMap<(BundledKind, String), String>,
    keys: &BTreeMap<(BundledKind, String), String>,
    kind: BundledKind,
    name: &str,
    key: &str,
) -> bool {
    names
        .get(&(kind, name.to_string()))
        .is_some_and(|existing| existing != key)
        || keys
            .get(&(kind, key.to_string()))
            .is_some_and(|existing| existing != name)
}
pub(crate) fn font_candidate(name: &str, fonts_dir: Option<&Path>) -> ResourceCandidate {
    let candidate = ResourceCandidate {
        kind: BundledKind::Font,
        name: name.to_string(),
        source: None,
        resolved: None,
        size: 0,
        embedded: false,
        reason: None,
    };
    let Some(file) = bare_file_name(name) else {
        return candidate.unresolved(markers::RESOURCE_UNAVAILABLE);
    };
    if extension_of(Path::new(file)).is_none_or(|ext| !BundledKind::Font.allows_extension(&ext)) {
        return candidate.unresolved(markers::RESOURCE_UNSUPPORTED_KIND);
    }
    let Some(dir) = fonts_dir else {
        return candidate.unresolved(markers::RESOURCE_UNAVAILABLE);
    };
    readable(candidate, dir.join(file))
}
pub(crate) fn xref_candidate(
    reference: &cad_db::ExternalReference,
    drawing_dir: Option<&Path>,
) -> ResourceCandidate {
    let candidate = ResourceCandidate {
        kind: BundledKind::Xref,
        name: reference.name.clone(),
        source: reference.resolved_path.clone(),
        resolved: None,
        size: 0,
        embedded: false,
        reason: None,
    };
    let Some(resolved) = reference.resolved_path.as_ref() else {
        return candidate.unresolved(markers::RESOURCE_UNAVAILABLE);
    };
    let path = Path::new(resolved);
    let path = match drawing_dir {
        Some(dir) if path.is_relative() => dir.join(path),
        _ => path.to_path_buf(),
    };
    if extension_of(&path).is_none_or(|ext| !BundledKind::Xref.allows_extension(&ext)) {
        return candidate.unresolved(markers::RESOURCE_UNSUPPORTED_KIND);
    }
    readable(candidate, path)
}
pub(crate) fn image_candidate(name: &str, roots: &[PathBuf]) -> ResourceCandidate {
    let candidate = ResourceCandidate {
        kind: BundledKind::Image,
        name: name.to_string(),
        source: None,
        resolved: None,
        size: 0,
        embedded: false,
        reason: None,
    };
    let resolved = resolve_image_path(roots, name);
    let Some(path) = resolved else {
        return candidate.unresolved(markers::RESOURCE_UNAVAILABLE);
    };
    if extension_of(&path).is_none_or(|ext| !BundledKind::Image.allows_extension(&ext)) {
        return candidate.unresolved(markers::RESOURCE_UNSUPPORTED_KIND);
    }
    let candidate = ResourceCandidate {
        source: Some(path.to_string_lossy().to_string()),
        ..candidate
    };
    readable(candidate, path)
}
/// The file an `IMAGE` reference resolves to, if any.
///
/// The display resolution first (safe relative key, case-insensitive scan), then
/// the raw spelling when it is an absolute source path: the document carries the
/// path it was imported with (D9), and copying that file's bytes is the honest
/// read. A browser has no filesystem, so it always answers `None` — the collector
/// simply reports a miss there (and the web carrier refuses the whole command
/// before it ever gets here).
pub(crate) fn resolve_image_path(roots: &[PathBuf], name: &str) -> Option<PathBuf> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(Some(path)) = cad_platform::images::local::resolve_image_file(roots, name) {
        return Some(path);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = roots;
    let path = Path::new(name);
    (path.is_absolute() && path.is_file()).then(|| path.to_path_buf())
}
/// Fill in `resolved`/`size` when `path` is a readable regular file.
///
/// The file is opened (not read to the end): the dialog's "found" means the bytes
/// can be read, and a per-file metadata length is what the size column shows.
pub(crate) fn readable(candidate: ResourceCandidate, path: PathBuf) -> ResourceCandidate {
    match std::fs::metadata(&path) {
        Ok(meta) if meta.is_file() => match std::fs::File::open(&path) {
            Ok(_) => ResourceCandidate {
                source: candidate
                    .source
                    .or_else(|| Some(path.to_string_lossy().to_string())),
                resolved: Some(path),
                size: meta.len(),
                ..candidate
            },
            Err(_) => candidate.unresolved(markers::RESOURCE_UNAVAILABLE),
        },
        _ => candidate.unresolved(markers::RESOURCE_UNAVAILABLE),
    }
}
