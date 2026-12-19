//! The document-dependent capability projection of [`CadStatus`]
//! (`canNew`/`canSave`/`canPlot`).
//!
//! Split out of `cad_status.rs` for the code-size gate: the rules are a pure
//! function of the advertised host capabilities and the session's real
//! open/loading/save-pending state, so they are unit-testable without a live host.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DocumentCapabilities {
    /// See [`CadStatus::can_new`].
    pub can_new: bool,
    /// See [`CadStatus::can_save`].
    pub can_save: bool,
    /// See [`CadStatus::can_plot`].
    pub can_plot: bool,
}
/// Project the host capability flags × the live session state onto the three
/// document-dependent capability booleans.
///
/// The rules are the honest minimum, each clause backed by real host state:
///
/// * NEW needs the capability and an **idle** session (no open/import running);
///   it deliberately does **not** need a document — a blank drawing needs no
///   source file — and it stays available while the open pipeline is not ready,
///   so the user can cancel or switch files (ADR-0030 D9).
/// * SAVE/PLOT need the capability, an authoritative document, an **idle**
///   session (no open/import running and no save/plot target chooser or export
///   still pending) **and** a ready document: `document_ready` is `false` while
///   the vendor pass of a newly opened document is still applying, and writing
///   must not race it (ADR-0030 D9). The host serialises save and plot through
///   the same pending slot, so neither is advertised while the other is in
///   flight.
pub(crate) fn document_capabilities(
    capabilities: cad_platform::HostCapabilities,
    has_document: bool,
    loading: bool,
    save_pending: bool,
    document_ready: bool,
) -> DocumentCapabilities {
    let document_idle = has_document && !loading && !save_pending;
    DocumentCapabilities {
        can_new: capabilities.new && !loading,
        can_save: capabilities.save && document_idle && document_ready,
        can_plot: capabilities.plot && document_idle && document_ready,
    }
}
