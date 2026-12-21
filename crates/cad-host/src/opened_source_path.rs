//! Host-owned record of the successfully opened source drawing.
//!
//! [`HostCore::opened_source_path`] exposes the local path of the source the
//! open funnel last installed, so shared commands can confirm that a file they
//! are asked to act on really describes the open document (`PUBLISH DSD`).
//! The value is the open funnel's `source_target`: a blank document, `NEW` and
//! `CLOSE` clear it, and a path-less/browser target has no local path.

use std::path::PathBuf;

use cad_platform::FileTarget;

use crate::HostCore;

impl HostCore {
    /// The platform target of the successfully opened source drawing, if any.
    ///
    /// Cleared by `NEW` and `CLOSE`, replaced only by a successful open.
    pub fn opened_source_target(&self) -> Option<FileTarget> {
        self.source_target.borrow().clone()
    }

    /// The local filesystem path of the successfully opened source drawing.
    ///
    /// `None` when no source is recorded, when the target is an opaque
    /// non-path handle (a browser download handle, an Android content URI) or
    /// when it is not an absolute path. Nothing is derived from
    /// `document_name_hint` and no path is guessed.
    pub fn opened_source_path(&self) -> Option<PathBuf> {
        let target = self.source_target.borrow();
        let opaque = target.as_ref()?.opaque.trim();
        if opaque.is_empty() || opaque.contains("://") {
            return None;
        }
        let path = PathBuf::from(opaque);
        if path.is_absolute() {
            Some(path)
        } else {
            None
        }
    }

    /// Record (or clear) the platform target of the opened source drawing.
    ///
    /// The open funnel already installs the target directly on a successful
    /// open; this entry exposes the same state to shared-session tests and
    /// embedders that install a document without the platform open funnel. It
    /// never touches the document itself.
    pub fn set_opened_source_target(&self, target: Option<FileTarget>) {
        *self.source_target.borrow_mut() = target;
    }
}
