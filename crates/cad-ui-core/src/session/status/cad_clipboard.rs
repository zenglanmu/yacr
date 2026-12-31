//! The additive `cad_status.clipboard` block (the session's in-process clipboard).
//!
//! The clipboard is the host's own session state
//! (`cad_app::SessionState::clipboard_len`), never the OS clipboard: `COPYCLIP`/
//! `CUTCLIP` replace its entries, `COPYBASE`/`CUTBASE` capture them with a base
//! point, the pastes keep them, and replacing the document (open/new) clears
//! them so a paste can never cross drawings.
//!
//! The chrome reads the same length to gate the drawing-area shortcut menu's
//! three paste rows: an empty clipboard disables `PASTECLIP`/`PASTEORIG`/
//! `PASTEBLOCK` with the catalog's `draw.error.clipboard_empty` sentence and a
//! non-empty one enables them. The block is additive and optional on the wire:
//! a carrier with no session (the probe/unsupported status) and an older host
//! omit it entirely, which the chrome reads as "not published" and leaves the
//! paste decision to the host rather than inventing an empty clipboard.

use serde::Serialize;

/// The session's in-process clipboard (`cad_status.clipboard`, additive block).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadClipboard {
    /// Number of entities currently held in the in-process clipboard (`0` means
    /// nothing to paste). A real count from the session, never an estimate.
    pub length: u64,
}
