#![allow(unused_imports, unused_macros)]
use super::*;

/// Session state for one synchronous xref tree.
///
/// The public [`XrefOptions`] stays a plain five-field policy value (so callers
/// may build it with a struct literal). The per-tree byte budget and active
/// path stack live here instead. Resolution is synchronous and recursion happens
/// on the importing thread, so a thread-local session is sufficient and no
/// shared owner is needed. A root resolution creates it and clears it with an
/// RAII guard; nested imports inherit it.
pub(crate) struct XrefSession {
    budget: u64,
    stack: Vec<PathBuf>,
    /// The host drawing's own normalized path for a runtime reload/change-path.
    /// It is never pushed onto the nesting stack (that would inflate the depth
    /// of the reloaded drawing's own nested rows), but a nested reference that
    /// resolves back to it is still a cycle.
    root: Option<PathBuf>,
}
/// Clears the thread-local session when the *root* resolution finishes.
pub(crate) struct XrefSessionGuard {
    owner: bool,
}
impl Drop for XrefSessionGuard {
    fn drop(&mut self) {
        if self.owner {
            XREF_SESSION.with(|session| *session.borrow_mut() = None);
        }
    }
}
pub(crate) fn session_start(total_bytes_budget: u64) -> XrefSessionGuard {
    session_start_rooted(None, total_bytes_budget)
}
/// Start a session whose cycle check also recognizes `root` as the host
/// drawing, without counting it as a nesting level.
pub(crate) fn session_start_rooted(
    root: Option<PathBuf>,
    total_bytes_budget: u64,
) -> XrefSessionGuard {
    let owner = XREF_SESSION.with(|session| {
        let mut slot = session.borrow_mut();
        if slot.is_some() {
            false
        } else {
            *slot = Some(XrefSession {
                budget: total_bytes_budget,
                stack: Vec::new(),
                root,
            });
            true
        }
    });
    XrefSessionGuard { owner }
}
pub(crate) fn session_depth() -> usize {
    XREF_SESSION.with(|session| {
        session
            .borrow()
            .as_ref()
            .map_or(0, |session| session.stack.len())
    })
}
pub(crate) fn session_remaining() -> u64 {
    XREF_SESSION.with(|session| {
        session
            .borrow()
            .as_ref()
            .map_or(0, |session| session.budget)
    })
}
/// Charge `bytes` before parsing. Returns `false` when the budget is spent.
pub(crate) fn session_try_charge(bytes: u64) -> bool {
    XREF_SESSION.with(|session| {
        let mut slot = session.borrow_mut();
        let Some(session) = slot.as_mut() else {
            return false;
        };
        if bytes > session.budget {
            return false;
        }
        session.budget -= bytes;
        true
    })
}
pub(crate) fn session_contains(path: &Path) -> bool {
    XREF_SESSION.with(|session| {
        session
            .borrow()
            .as_ref()
            .is_some_and(|session| {
                session.stack.iter().any(|entry| entry == path)
                    || session.root.as_ref().is_some_and(|root| root == path)
            })
    })
}
pub(crate) fn session_push(path: PathBuf) {
    XREF_SESSION.with(|session| {
        if let Some(session) = session.borrow_mut().as_mut() {
            session.stack.push(path);
        }
    });
}
pub(crate) fn session_pop() {
    XREF_SESSION.with(|session| {
        if let Some(session) = session.borrow_mut().as_mut() {
            let _ = session.stack.pop();
        }
    });
}
/// Current xref nesting depth: the number of referenced files currently being
/// imported. The host drawing is depth `0`.
pub(crate) fn xref_current_depth() -> usize {
    session_depth()
}
/// Map an xref status to the render support scale.
///
/// `Loaded` is not forced here: its members decide the block's status through
/// the normal fixpoint. Every non-loaded state is an explicit loss, so it can
/// propagate through nested INSERTs and never become `Verified`.
pub(crate) fn xref_support_status(status: ExternalReferenceStatus) -> SupportStatus {
    match status {
        ExternalReferenceStatus::Loaded => SupportStatus::Verified,
        ExternalReferenceStatus::Unloaded | ExternalReferenceStatus::SkippedOverlay => {
            SupportStatus::Partial
        }
        ExternalReferenceStatus::Missing
        | ExternalReferenceStatus::BrowserUnavailable
        | ExternalReferenceStatus::RefusedPath
        | ExternalReferenceStatus::Cycle
        | ExternalReferenceStatus::DepthExceeded
        | ExternalReferenceStatus::Unsupported => SupportStatus::Unsupported,
    }
}
impl<'a> ImporterBuilder<'a> {
    /// Resolve every xref block of the drawing being imported.
    ///
    /// Called after [`ImporterBuilder::read_entities`] and before
    /// [`ImporterBuilder::resolve_block_status`]. Nested imports recursively
    /// invoke the same importer with a deeper [`XrefOptions`].
    pub(crate) fn resolve_xrefs(&mut self) -> CadResult<()> {
        let options = self.request.xref.clone();
        // A root resolution owns the thread-local session; nested imports find
        // it already active and inherit the same budget/stack.
        let _session = session_start(
            options
                .as_ref()
                .map_or(DEFAULT_XREF_BYTE_BUDGET, |options| {
                    options.total_bytes_budget
                }),
        );
        let depth = session_depth();
        let ids: Vec<BlockId> = self.xref_blocks.keys().copied().collect();
        for id in ids {
            self.check_cancelled()?;
            let Some(info) = self.xref_blocks.get(&id).cloned() else {
                continue;
            };
            // A disabled attachment is never read. It stays `Unloaded` and the
            // INSERT reports that state (see `insert_semantics`).
            if info.unloaded {
                self.push_xref_diagnostic(
                    "import.xref_unloaded",
                    &info,
                    "attachment is marked unloaded; file was not read",
                );
                self.finish_xref(id, ExternalReferenceStatus::Unloaded, None, None, depth)?;
                continue;
            }
            // No loader policy: the browser/no-filesystem shape. The row was
            // already recorded as BrowserUnavailable by `read_blocks`. This
            // check precedes the empty-path check so an empty-path xref with no
            // loader stays BrowserUnavailable and its INSERT message agrees
            // with the row.
            let Some(options) = options.clone() else {
                self.push_xref_diagnostic(
                    "import.xref_unavailable",
                    &info,
                    "this runtime has no external-reference file source",
                );
                continue;
            };
            if info.raw_path.trim().is_empty() {
                self.push_xref_diagnostic(
                    "import.xref_missing",
                    &info,
                    "attachment declares no file path",
                );
                self.finish_xref(
                    id,
                    ExternalReferenceStatus::Missing,
                    None,
                    Some("empty path".into()),
                    depth,
                )?;
                continue;
            }
            let limits = ResourceLimits {
                max_xref_depth: options.max_depth,
                ..ResourceLimits::default()
            };
            if limits.check_xref_depth(Some(&info.name), depth).is_err() {
                self.push_xref_diagnostic(
                    "import.xref_depth",
                    &info,
                    &format!(
                        "nesting depth {depth} exceeds the configured maximum {}",
                        options.max_depth
                    ),
                );
                self.finish_xref(
                    id,
                    ExternalReferenceStatus::DepthExceeded,
                    None,
                    Some(format!("depth {depth} > {}", options.max_depth)),
                    depth,
                )?;
                continue;
            }
            // Overlays are only skipped when they are nested. A top-level
            // overlay is an ordinary attachment.
            if depth > 0 && info.overlay {
                self.push_xref_diagnostic(
                    "import.xref_overlay_skipped",
                    &info,
                    "nested overlay is not resolved",
                );
                self.finish_xref(
                    id,
                    ExternalReferenceStatus::SkippedOverlay,
                    None,
                    Some("nested overlay".into()),
                    depth,
                )?;
                continue;
            }
            let normalized =
                match check_xref_path(&info.raw_path, &options.drawing_dir, &options.roots) {
                    XrefPathVerdict::Allowed { normalized } => normalized,
                    XrefPathVerdict::Refused { reason } => {
                        self.push_xref_diagnostic(
                            "import.xref_refused",
                            &info,
                            &format!("path refused ({reason})"),
                        );
                        self.finish_xref(
                            id,
                            ExternalReferenceStatus::RefusedPath,
                            None,
                            Some(reason.to_string()),
                            depth,
                        )?;
                        continue;
                    }
                };
            self.check_cancelled()?;
            if session_contains(&normalized) {
                self.push_xref_diagnostic(
                    "import.xref_cycle",
                    &info,
                    "reference cycle detected; not recursing",
                );
                self.finish_xref(
                    id,
                    ExternalReferenceStatus::Cycle,
                    None,
                    Some("cycle".into()),
                    depth,
                )?;
                continue;
            }

            match options.source.read(&normalized) {
                Ok(None) => {
                    self.push_xref_diagnostic(
                        "import.xref_unavailable",
                        &info,
                        "carrier has no filesystem for external references",
                    );
                    self.finish_xref(
                        id,
                        ExternalReferenceStatus::BrowserUnavailable,
                        None,
                        Some("no carrier filesystem".into()),
                        depth,
                    )?;
                }
                Ok(Some(bytes)) => {
                    // Charge before parsing; the full file must fit the
                    // remaining tree budget or it is not parsed at all.
                    if !session_try_charge(bytes.len() as u64) {
                        self.push_xref_diagnostic(
                            "import.xref_budget",
                            &info,
                            &format!(
                                "referenced file is {} bytes, over the remaining byte budget",
                                bytes.len()
                            ),
                        );
                        self.finish_xref(
                            id,
                            ExternalReferenceStatus::Unsupported,
                            None,
                            Some("xref byte budget exhausted".into()),
                            depth,
                        )?;
                        continue;
                    }
                    session_push(normalized.clone());
                    let nested_request = ImportRequest {
                        document: DocumentId(0),
                        database: DatabaseId(0),
                        bytes: Arc::clone(&bytes),
                        limits: self.request.limits,
                        generation: self.request.generation,
                        xref: Some(Arc::new(options.nested(&normalized, session_remaining()))),
                    };
                    // Progress is intentionally not forwarded: the nested
                    // entity counts belong to a different document and would
                    // make the host bar jump backwards. Cancellation is.
                    let nested =
                        AcadrustImporter::default().import(&nested_request, self.cancelled);
                    session_pop();
                    match nested {
                        Err(CadError::Cancelled) => return Err(CadError::Cancelled),
                        Err(error) => {
                            self.push_xref_diagnostic(
                                "import.xref_unreadable",
                                &info,
                                &format!("referenced drawing could not be decoded: {error}"),
                            );
                            self.finish_xref(
                                id,
                                ExternalReferenceStatus::Unsupported,
                                Some(normalized.display().to_string()),
                                Some(error.to_string()),
                                depth,
                            )?;
                        }
                        Ok(drawing) => {
                            let empty_model = !drawing
                                .database
                                .entities()
                                .any(|entity| matches!(entity.space, SpaceId::Model));
                            self.splice_xref(id, &info, &drawing)?;
                            self.finish_xref(
                                id,
                                ExternalReferenceStatus::Loaded,
                                Some(normalized.display().to_string()),
                                None,
                                depth,
                            )?;
                            if empty_model {
                                self.push_xref_diagnostic(
                                    "import.xref_empty",
                                    &info,
                                    "referenced drawing has no model-space geometry",
                                );
                            }
                        }
                    }
                }
                Err(error) => {
                    let (status, code) = match &error {
                        XrefSourceError::Refused(_) => {
                            (ExternalReferenceStatus::RefusedPath, "import.xref_refused")
                        }
                        XrefSourceError::Missing(_) => {
                            (ExternalReferenceStatus::Missing, "import.xref_unreadable")
                        }
                        XrefSourceError::Unreadable(_) => (
                            ExternalReferenceStatus::Unsupported,
                            "import.xref_unreadable",
                        ),
                    };
                    self.push_xref_diagnostic(
                        code,
                        &info,
                        &format!("referenced file could not be read: {error}"),
                    );
                    self.finish_xref(
                        id,
                        status,
                        Some(normalized.display().to_string()),
                        Some(error.reason().to_string()),
                        depth,
                    )?;
                }
            }
        }
        Ok(())
    }
}
