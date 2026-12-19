//! The layer-state list read: the bounded named layer-state store.
//!
//! Host content only: the projection walks the session's bounded
//! [`cad_app::LayerStates`] store and never mutates it. The store is persisted
//! with the drawing (`document.json` → `variables.layer_states`), so an opened
//! archive lists the states it saved; the read itself writes nothing. The
//! store exists even with no drawing open, so no document is an empty list with
//! the real cap (`32`), never an error; a carrier with no seam still answers the
//! kind's own refusal at the wire layer.

use super::HostCore;

/// One saved named layer state the panel can list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerStateSummary {
    /// Stored name, trimmed.
    pub name: String,
    /// How many layer attribute rows the snapshot captured.
    pub layer_count: u32,
}

/// The saved named layer states plus the store's fixed cap.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerStateList {
    /// Snapshots in save order (oldest first).
    pub states: Vec<LayerStateSummary>,
    /// The maximum number of snapshots the store retains.
    pub cap: u32,
}

impl HostCore {
    /// The session's saved named layer states and the store cap.
    ///
    /// The store is session state and exists even before a drawing is opened:
    /// no document answers an empty list with the real cap, never an error.
    pub fn layer_states(&self) -> LayerStateList {
        let controller = self.controller.borrow();
        let store = &controller.session.layer_states;
        LayerStateList {
            states: store
                .snapshots()
                .map(|snapshot| LayerStateSummary {
                    name: snapshot.name.clone(),
                    layer_count: snapshot.attributes.len() as u32,
                })
                .collect(),
            cap: store.cap() as u32,
        }
    }
}
