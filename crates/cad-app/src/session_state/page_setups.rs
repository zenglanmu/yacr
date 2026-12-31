//! The session half of the `.ymodel` named page-setup library (`PAGESETUP`).
//!
//! AutoCAD saves the named page-setup library **in the drawing**. This build
//! keeps the bounded store on [`SessionState`] (`page_setups`) while a document
//! is open — the live owner — and writes/reads it through the `.ymodel` header
//! (`document.json` → `variables.page_setups`):
//!
//! * [`HostController::capture_snapshot_input`] carries the session store and
//!   [`crate::host::SnapshotInput::build`] writes it into the snapshot header;
//! * [`HostController::install_snapshot`] restores it after the session is
//!   rebuilt from the archive.
//!
//! The block is the archive seed only: `new` builds a fresh session (an empty
//! library), and an import builds a fresh session seeded from **its own**
//! imported database (`publish_imported` restores the DXF/DWG
//! `ACAD_PLOTSETTINGS` library the connector read) — neither inherits the
//! previous document's page setups. A library entry whose layout was deleted
//! afterwards stays stored — it holds plot fields, not a layout reference — so
//! the conversion here filters nothing.

use super::*;

impl SessionState {
    /// The live named page setups in the header block shape.
    pub(crate) fn persisted_page_setups(&self) -> cad_db::DocumentPageSetups {
        self.page_setups.document_block()
    }

    /// Install the named page setups decoded from a `.ymodel` archive.
    ///
    /// The header codec has already validated the names, their uniqueness, the
    /// cap and every plot field, so this restore bypasses command authorization
    /// and Viewer/Work gates: opening a drawing must not depend on the current
    /// session mode.
    pub(crate) fn restore_page_setups(&mut self, setups: &cad_db::DocumentPageSetups) {
        self.page_setups.install(setups.setups().to_vec());
    }
}
