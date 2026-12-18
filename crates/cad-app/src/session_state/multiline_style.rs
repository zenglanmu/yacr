//! The session half of the `.ymodel` multiline style table (`MLSTYLE`).
//!
//! AutoCAD 2024 saves the `MLSTYLE` table **in the drawing** (the named styles
//! with their spacing, plus `CMLSTYLE` naming the current one). This build
//! keeps the table on [`SessionState`] (`ml_styles`) while a document is open —
//! the live owner — and writes/reads it through the `.ymodel` header
//! (`document.json` → `variables.multiline_styles`):
//!
//! * [`HostController::capture_snapshot_input`] carries the session table and
//!   [`crate::host::SnapshotInput::build`] writes it into the snapshot header;
//! * [`HostController::install_snapshot`] restores it after the session is
//!   rebuilt from the archive.
//!
//! Element tables, caps/joins, fill and the style-library load/save are still
//! not modelled, so nothing beyond name/spacing/current is written.

use super::*;

impl SessionState {
    /// The live `MLSTYLE` table in the header block shape.
    pub(crate) fn persisted_multiline_styles(&self) -> cad_db::DocumentMultilineStyles {
        let rows: Vec<cad_db::MultilineStyleEntry> = self
            .ml_styles
            .styles()
            .iter()
            .map(|style| cad_db::MultilineStyleEntry {
                name: style.name.clone(),
                spacing: style.spacing,
            })
            .collect();
        // The session store always holds at least the default style and keeps
        // its current index in range, so this cannot refuse; a refusal would
        // mean a corrupt session store, and the fallback is the documented
        // default table rather than a half-written header.
        cad_db::DocumentMultilineStyles::new(rows, self.ml_styles.current_index())
            .unwrap_or_default()
    }

    /// Install the `MLSTYLE` table decoded from a `.ymodel` archive.
    ///
    /// The header codec has already validated every row, so this restore
    /// bypasses command authorization and Viewer/Work gates: opening a drawing
    /// must not depend on the current session mode.
    pub(crate) fn restore_multiline_styles(&mut self, styles: &cad_db::DocumentMultilineStyles) {
        self.ml_styles.install(
            styles
                .styles()
                .iter()
                .map(|style| crate::MultilineStyle {
                    name: style.name.clone(),
                    spacing: style.spacing,
                })
                .collect(),
            styles.current_index(),
        );
    }
}
