//! The session half of the `.ymodel` named layer states (`LAYERSTATE`).
//!
//! AutoCAD saves the named layer states **in the drawing**. This build keeps the
//! bounded store on [`SessionState`] (`layer_states`) while a document is open —
//! the live owner — and writes/reads it through the `.ymodel` header
//! (`document.json` → `variables.layer_states`):
//!
//! * [`HostController::capture_snapshot_input`] carries the session store and
//!   [`crate::host::SnapshotInput::build`] writes it into the snapshot header;
//! * [`HostController::install_snapshot`] restores it after the session is
//!   rebuilt from the archive.
//!
//! The block is the archive seed only: `new` builds a fresh session (an empty
//! store), and an import builds a fresh session seeded from **its own**
//! imported database (`publish_imported` restores the DXF/DWG
//! `ACAD_LAYERSTATES` dictionary the connector read) — neither inherits the
//! previous document's states. A state whose layer was deleted after it was
//! saved stays stored — `LAYERSTATE RESTORE` skips the missing rows and reports
//! them (a missing saved active layer leaves the current layer unchanged), so
//! the conversion here does not filter rows.

use super::*;

impl SessionState {
    /// The live named layer states in the header block shape.
    pub(crate) fn persisted_layer_states(&self) -> cad_db::DocumentLayerStates {
        let states: Vec<cad_db::NamedLayerStateRecord> = self
            .layer_states
            .snapshots()
            .map(|snapshot| cad_db::NamedLayerStateRecord {
                name: snapshot.name.clone(),
                description: snapshot.description.clone(),
                restore_mask: snapshot.restore_mask,
                space_raw: snapshot.space_raw,
                attributes: snapshot.attributes.clone(),
                active_layer: snapshot.active_layer,
                overrides: snapshot.overrides.iter().collect(),
            })
            .collect();
        // The session store keeps trimmed, unique names inside its cap and every
        // snapshot is captured from the drawing's own layer rows, so this cannot
        // refuse; a refusal would mean a corrupt session store, and the fallback
        // is the documented empty store rather than a half-written header.
        cad_db::DocumentLayerStates::new(states).unwrap_or_default()
    }

    /// Install the named layer states decoded from a `.ymodel` archive.
    ///
    /// The header codec has already validated names, uniqueness, the cap and the
    /// layer references, so this restore bypasses command authorization and
    /// Viewer/Work gates: opening a drawing must not depend on the current
    /// session mode.
    pub(crate) fn restore_layer_states(&mut self, states: &cad_db::DocumentLayerStates) {
        self.layer_states.install(
            states
                .states()
                .iter()
                .map(|state| crate::NamedLayerState {
                    name: state.name.clone(),
                    description: state.description.clone(),
                    restore_mask: state.restore_mask,
                    space_raw: state.space_raw,
                    attributes: state.attributes.clone(),
                    active_layer: state.active_layer,
                    overrides: crate::layers::LayerOverrideSet::from_map(state.overrides.clone()),
                })
                .collect(),
        );
    }
}
