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
#[derive(Debug, Clone, PartialEq)]
pub struct LayerStateSummary {
    /// Stored name, trimmed.
    pub name: String,
    /// How many layer attribute rows the snapshot captured.
    pub layer_count: u32,
    /// Stored description (empty is the documented default).
    pub description: String,
    /// The raw `91` restore-property mask, kept verbatim.
    pub restore_mask: i32,
    /// The raw `290` space value (`0`/`1`), kept verbatim and never interpreted
    /// as a layout.
    pub space_raw: u8,
    /// Every captured layer row's stored attributes, in layer-id order.
    pub layers: Vec<LayerStateLayerSummary>,
}

/// One captured layer row of a saved state, resolved against the open drawing
/// only for its display name.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerStateLayerSummary {
    /// Persistent layer id.
    pub layer_id: u64,
    /// The open drawing's current name for the layer; `None` when the drawing no
    /// longer has that layer (the stored row itself is kept verbatim).
    pub name: Option<String>,
    pub off: bool,
    pub frozen: bool,
    pub frozen_in_new_viewport: bool,
    pub locked: bool,
    pub xref_dependent: bool,
    pub plottable: bool,
    pub color_aci: Option<u8>,
    pub color_rgb: [u8; 3],
    pub linetype: String,
    /// Raw DXF group-370 value: `-1` ByLayer, `-3` default, otherwise 1/100 mm.
    pub lineweight: i32,
    pub opacity: f32,
    pub plot_style: Option<String>,
}

/// The saved named layer states plus the store's fixed cap.
#[derive(Debug, Clone, Default, PartialEq)]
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
        let drawing = controller.drawing();
        let store = &controller.session.layer_states;
        LayerStateList {
            states: store
                .snapshots()
                .map(|snapshot| LayerStateSummary {
                    name: snapshot.name.clone(),
                    layer_count: snapshot.attributes.len() as u32,
                    description: snapshot.description.clone(),
                    restore_mask: snapshot.restore_mask,
                    space_raw: snapshot.space_raw,
                    layers: snapshot
                        .attributes
                        .iter()
                        .map(|(id, attributes)| {
                            let name = drawing
                                .as_ref()
                                .and_then(|database| database.layer(*id))
                                .map(|layer| layer.name.clone());
                            LayerStateLayerSummary {
                                layer_id: id.0 as u64,
                                name,
                                off: attributes.off,
                                frozen: attributes.frozen,
                                frozen_in_new_viewport: attributes.frozen_in_new_viewport,
                                locked: attributes.locked,
                                xref_dependent: attributes.xref_dependent,
                                plottable: attributes.plottable,
                                color_aci: attributes.color.aci,
                                color_rgb: attributes.color.rgb,
                                linetype: attributes.linetype.clone(),
                                lineweight: match attributes.lineweight {
                                    cad_db::LayerLineWeight::Hundredths(value) => i32::from(value),
                                    cad_db::LayerLineWeight::Default => -3,
                                    cad_db::LayerLineWeight::ByLayer => -1,
                                },
                                opacity: attributes.opacity,
                                plot_style: attributes.plot_style.clone(),
                            }
                        })
                        .collect(),
                })
                .collect(),
            cap: store.cap() as u32,
        }
    }
}
