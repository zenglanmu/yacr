//! Cross-drawing named page-setup import (`PSETUPIN LIST|FROM`).
//!
//! The host owns the file/archive half of `PSETUPIN`:
//!
//! * it reads a source `.ymodel` through the platform file seam
//!   (`PlatformFiles::begin_open_target`), reusing the carrier's own file reader
//!   (no 1 MiB `read_named_file` cap);
//! * it decodes the delivered bytes only through the installed
//!   [`cad_platform::DocumentArchive`] — the same seam `.ymodel` open uses, so
//!   an older/future/corrupt archive is refused by its own `ymodel.*` marker;
//! * it hydrates the decoded snapshot in isolation (never replacing the open
//!   drawing) and reads its `variables.page_setups` library;
//! * it merges the selected rows into the current session library through
//!   [`cad_app::PageSetupLibrary::import_from`], which is atomic and header-only
//!   (one dirty-marked header edit, no undo step, exactly like
//!   `PAGESETUP SAVE`).
//!
//! Bounds and lifecycle:
//!
//! * the file bytes are refused above [`crate::page_setups::PAGE_SETUP_IMPORT_MAX_BYTES`]
//!   before any decode;
//! * the other file events are left to the ordinary open/save funnels; while an
//!   import read is pending its `FileEvent::Opened`/failure is consumed here and
//!   never opens the source as a document;
//! * `CancelLoading` aborts a pending import; the late platform event is
//!   swallowed instead of being reclassified as an open.
//!
//! Honest boundary: the read itself is the carrier's async file worker, but the
//! archive decode/merge runs in the delivery gesture on the owner thread (the
//! same synchronous decode `.ymodel` open uses today). Size-bounded; no
//! incremental decode progress is claimed for this phase.

use super::*;
use crate::page_setups::{
    page_setup_summary, PageSetupImportSource, PageSetupImportStatus, PAGE_SETUP_IMPORT_MAX_BYTES,
    PAGE_SETUP_IMPORT_PATH_MAX_BYTES,
};
use cad_app::LayoutPayload;
use cad_platform::{FileEvent, FilePurpose};

/// One pending cross-drawing page-setup request.
#[derive(Debug, Clone)]
pub(crate) enum PageSetupImportRequest {
    List {
        path: String,
    },
    Import {
        path: String,
        names: Vec<String>,
        redefine: bool,
    },
}

impl PageSetupImportRequest {
    fn path(&self) -> &str {
        match self {
            Self::List { path } | Self::Import { path, .. } => path,
        }
    }

    fn with_trimmed_path(self) -> Self {
        match self {
            Self::List { path } => Self::List {
                path: path.trim().to_string(),
            },
            Self::Import {
                path,
                names,
                redefine,
            } => Self::Import {
                path: path.trim().to_string(),
                names,
                redefine,
            },
        }
    }
}

#[derive(Debug)]
enum PendingPageSetupImport {
    Reading {
        request: PageSetupImportRequest,
        guard: Option<Arc<cad_db::DrawingDatabase>>,
    },
    /// Cancelled while the platform read was in flight: the next open event is
    /// swallowed so it can never install the source as the open document.
    Cancelled,
}

/// Session-owned state of the last page-setup import/list request.
#[derive(Default)]
pub(crate) struct PageSetupImportStore {
    pending: Option<PendingPageSetupImport>,
    active: bool,
    revision: u64,
    source: Option<PageSetupImportSource>,
    error: Option<String>,
    imported: Vec<String>,
    redefined: Vec<String>,
    applied: bool,
}

impl HostCore {
    /// Dispatch one host-owned `PSETUPIN LIST|FROM` command, or `None`.
    pub(crate) fn dispatch_page_setup_import(
        &self,
        command: &Command,
        none: &Arc<CommandOutcome>,
    ) -> Option<CadResult<Option<Arc<CommandOutcome>>>> {
        let CommandPayload::Layout(payload) = &command.payload else {
            return None;
        };
        let request = match payload.as_ref() {
            LayoutPayload::PageSetupImportList { source } => PageSetupImportRequest::List {
                path: source.clone(),
            },
            LayoutPayload::PageSetupImport {
                source,
                names,
                redefine,
            } => PageSetupImportRequest::Import {
                path: source.clone(),
                names: names.clone(),
                redefine: *redefine,
            },
            _ => return None,
        };
        Some(match self.begin_page_setup_import(request) {
            Ok(()) => {
                self.record_raw_trace(command.id, Ok(Arc::clone(none)));
                Ok(None)
            }
            Err(error) => {
                let text = error_message(&error);
                self.record_page_setup_import_refusal(text);
                self.record_raw_trace(command.id, Err(error.clone()));
                Err(error)
            }
        })
    }

    /// The import state projected into the next `cad_page_setups` read.
    pub(crate) fn page_setup_import_status(&self) -> Option<PageSetupImportStatus> {
        let store = self.page_setup_import.borrow();
        if store.revision == 0
            && store.source.is_none()
            && store.error.is_none()
            && store.imported.is_empty()
            && store.redefined.is_empty()
            && !store.applied
            && !store.active
        {
            return None;
        }
        Some(PageSetupImportStatus {
            active: store.active,
            revision: store.revision,
            source_path: store.source.as_ref().map(|source| source.path.clone()),
            setups: store
                .source
                .as_ref()
                .map(|source| source.setups.clone())
                .unwrap_or_default(),
            error: store.error.clone(),
            imported: store.imported.clone(),
            redefined: store.redefined.clone(),
            applied: store.applied,
        })
    }

    fn begin_page_setup_import(&self, request: PageSetupImportRequest) -> CadResult<()> {
        let request = request.with_trimmed_path();
        let path = request.path();
        if path.is_empty() {
            return Err(CadError::InvalidInput(
                "psetupin.invalid_source: PSETUPIN needs a non-empty .ymodel source path".into(),
            ));
        }
        if path.len() > PAGE_SETUP_IMPORT_PATH_MAX_BYTES {
            return Err(CadError::InvalidInput(format!(
                "psetupin.invalid_source: the source path is {} bytes; at most \
                 {PAGE_SETUP_IMPORT_PATH_MAX_BYTES} is supported",
                path.len()
            )));
        }
        if path.chars().any(char::is_control) {
            return Err(CadError::InvalidInput(
                "psetupin.invalid_source: the source path contains a control character".into(),
            ));
        }
        if !policy::is_ymodel_name(path) {
            return Err(CadError::InvalidInput(
                "psetupin.source_not_ymodel: this build imports named page setups only from a \
                 .ymodel archive; nothing was changed"
                    .into(),
            ));
        }
        if self.document_archive().is_none() {
            return Err(CadError::Unsupported(
                policy::UNSUPPORTED_YMODEL.to_string(),
            ));
        }
        let guard = {
            let controller = self.controller.borrow();
            let drawing = controller.drawing();
            if matches!(request, PageSetupImportRequest::Import { .. }) && drawing.is_none() {
                return Err(CadError::InvalidInput(
                    "psetupin.no_document: open a drawing before importing page setups".into(),
                ));
            }
            drawing
        };
        if self.open_pending.get() || self.save_pending() || self.loading() {
            return Err(CadError::InvalidInput(
                "psetupin.busy: a file interaction is already in progress".into(),
            ));
        }
        {
            let mut store = self.page_setup_import.borrow_mut();
            if store.active || store.pending.is_some() {
                return Err(CadError::InvalidInput(
                    "psetupin.busy: a page-setup import is already in progress".into(),
                ));
            }
            store.pending = Some(PendingPageSetupImport::Reading {
                request: request.clone(),
                guard,
            });
            store.active = true;
            store.error = None;
            store.imported.clear();
            store.redefined.clear();
            store.applied = false;
            store.revision = store.revision.saturating_add(1);
        }
        let target = FileTarget::from_path(path);
        if let Err(error) = self.files.begin_open_target(&target) {
            let text = format!("psetupin.read_failed: {error}");
            self.fail_page_setup_import(text.clone());
            return Err(CadError::InvalidInput(text));
        }
        // A synchronous platform delivers within `begin_open_target`; the drain
        // completes the request inside this gesture. An async carrier leaves the
        // pending state for the next owner tick.
        self.drain_files()?;
        Ok(())
    }

    /// Consume one platform file event belonging to a pending page-setup import.
    ///
    /// Returns `true` when the event was consumed here (the ordinary open
    /// funnel must not see it).
    pub(crate) fn handle_page_setup_import_event(&self, event: &FileEvent) -> bool {
        if self.page_setup_import.borrow().pending.is_none() {
            return false;
        }
        match event {
            FileEvent::Opened { target, bytes } => {
                let pending = self.page_setup_import.borrow_mut().pending.take();
                if let Some(PendingPageSetupImport::Reading { request, guard }) = pending {
                    self.deliver_page_setup_import(request, guard, target, bytes);
                }
                true
            }
            FileEvent::Cancelled {
                purpose: FilePurpose::Open,
            } => {
                let pending = self.page_setup_import.borrow_mut().pending.take();
                if matches!(pending, Some(PendingPageSetupImport::Reading { .. })) {
                    self.fail_page_setup_import(
                        "psetupin.cancelled: the source read was cancelled".into(),
                    );
                }
                true
            }
            FileEvent::Failed {
                purpose: FilePurpose::Open,
                reason,
            } => {
                let pending = self.page_setup_import.borrow_mut().pending.take();
                if matches!(pending, Some(PendingPageSetupImport::Reading { .. })) {
                    self.fail_page_setup_import(format!("psetupin.read_failed: {reason}"));
                }
                true
            }
            _ => false,
        }
    }

    /// Abort a pending import/list on `CancelLoading`.
    pub(crate) fn cancel_page_setup_import(&self) {
        let mut store = self.page_setup_import.borrow_mut();
        if store.pending.is_none() {
            return;
        }
        store.pending = Some(PendingPageSetupImport::Cancelled);
        store.active = false;
        store.applied = false;
        store.imported.clear();
        store.redefined.clear();
        store.error = Some("psetupin.cancelled: the page-setup source read was cancelled".into());
        store.revision = store.revision.saturating_add(1);
        drop(store);
        self.full_dirty.set(true);
    }

    fn fail_page_setup_import(&self, error: String) {
        let mut store = self.page_setup_import.borrow_mut();
        store.pending = None;
        store.active = false;
        store.error = Some(error);
        store.applied = false;
        store.imported.clear();
        store.redefined.clear();
        store.revision = store.revision.saturating_add(1);
        drop(store);
        self.full_dirty.set(true);
    }

    /// Record a refused admission without clobbering an already-active read.
    fn record_page_setup_import_refusal(&self, error: String) {
        let mut store = self.page_setup_import.borrow_mut();
        if store.active || store.pending.is_some() {
            return;
        }
        store.error = Some(error);
        store.applied = false;
        store.imported.clear();
        store.redefined.clear();
        store.revision = store.revision.saturating_add(1);
        drop(store);
        self.full_dirty.set(true);
    }

    fn deliver_page_setup_import(
        &self,
        request: PageSetupImportRequest,
        guard: Option<Arc<cad_db::DrawingDatabase>>,
        _target: &FileTarget,
        bytes: &Arc<[u8]>,
    ) {
        let path = request.path().to_string();
        let result = self.decode_page_setup_source(&guard, bytes);
        let setups = match result {
            Ok(setups) => setups,
            Err(error) => {
                self.fail_page_setup_import(error);
                return;
            }
        };
        let source_projection: Vec<PageSetupSummary> =
            setups.iter().map(page_setup_summary).collect();
        let source = PageSetupImportSource {
            path: path.clone(),
            setups: source_projection,
        };
        match request {
            PageSetupImportRequest::List { .. } => {
                let mut store = self.page_setup_import.borrow_mut();
                store.source = Some(source);
                store.error = None;
                store.applied = false;
                store.imported.clear();
                store.redefined.clear();
                store.active = false;
                store.revision = store.revision.saturating_add(1);
                drop(store);
                self.full_dirty.set(true);
            }
            PageSetupImportRequest::Import {
                names, redefine, ..
            } => {
                let merged = {
                    let mut controller = self.controller.borrow_mut();
                    match controller
                        .session
                        .page_setups
                        .import_from(&setups, &names, redefine)
                    {
                        Ok(outcome) => {
                            controller.sync_file_settings_dirty();
                            let message = format!(
                                "PSETUPIN: imported {} page setup(s) ({}) and redefined {} ({}) \
                                 from {path:?}",
                                outcome.added.len(),
                                outcome.added.join(", "),
                                outcome.redefined.len(),
                                outcome.redefined.join(", ")
                            );
                            controller.last_status = message;
                            Ok(outcome)
                        }
                        Err(error) => Err(error_message(&error)),
                    }
                };
                match merged {
                    Ok(outcome) => {
                        let mut store = self.page_setup_import.borrow_mut();
                        store.source = Some(source);
                        store.error = None;
                        store.imported = outcome.added;
                        store.redefined = outcome.redefined;
                        store.applied = true;
                        store.active = false;
                        store.revision = store.revision.saturating_add(1);
                    }
                    Err(error) => {
                        self.fail_page_setup_import(error);
                    }
                }
                self.full_dirty.set(true);
            }
        }
    }

    fn decode_page_setup_source(
        &self,
        guard: &Option<Arc<cad_db::DrawingDatabase>>,
        bytes: &[u8],
    ) -> Result<Vec<cad_db::NamedPageSetup>, String> {
        let current = self.controller.borrow().drawing();
        let unchanged = match (guard, &current) {
            (Some(before), Some(now)) => Arc::ptr_eq(before, now),
            (None, None) => true,
            _ => false,
        };
        if !unchanged {
            return Err(
                "psetupin.stale: the drawing changed while the source archive was being read; \
                 nothing was imported"
                    .into(),
            );
        }
        if bytes.len() as u64 > PAGE_SETUP_IMPORT_MAX_BYTES {
            return Err(format!(
                "psetupin.source_too_large: {} bytes exceeds the {PAGE_SETUP_IMPORT_MAX_BYTES}-byte \
                 source archive limit; nothing was imported",
                bytes.len()
            ));
        }
        let Some(archive) = self.document_archive() else {
            return Err(policy::UNSUPPORTED_YMODEL.to_string());
        };
        let loaded = archive.read(bytes).map_err(|error| {
            format!(
                "psetupin.source_invalid: {}: {}",
                error.marker, error.detail
            )
        })?;
        let drawing =
            cad_db::DrawingDatabase::from_snapshot(&loaded.snapshot).map_err(|error| {
                format!(
                    "psetupin.source_invalid: {}: {}",
                    error.marker, error.detail
                )
            })?;
        Ok(drawing.page_setups().setups().to_vec())
    }
}

fn error_message(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(text)
        | CadError::Unsupported(text)
        | CadError::Invariant(text)
        | CadError::ResourceMissing(text)
        | CadError::CorruptData(text)
        | CadError::GpuFailure(text) => text.clone(),
        CadError::NotImplemented(_) => "not implemented".to_string(),
        other => format!("{other:?}"),
    }
}
