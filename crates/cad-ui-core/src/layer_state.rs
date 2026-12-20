//! The layer-state list read's wire row: `cad_layer_states` /
//! `kind: "layerStates"`.
//!
//! Each saved named layer state carries its name, layer count, stored
//! description, raw restore mask, raw space value and the captured layer
//! attribute rows, plus the store's fixed cap. Named layer states live in the
//! session's bounded store (`document.json` → `variables.layer_states`), so the
//! host projection reads that store and no document answers an empty list with
//! the real cap. Saving/updating/renaming/restoring/deleting is not this read:
//! those dispatch the existing `LAYERSTATE` / `LAYERSTATESAVE` command path.
//!
//! A carrier with no seam answers [`LAYER_STATES_UNSUPPORTED`] instead of an
//! empty list that would read as "this session has no layer states".

use serde::{Deserialize, Serialize};

/// The wire spelling of the layer-states request kind.
pub const LAYER_STATES_KIND: &str = "layerStates";

/// Stable refusal for a carrier with no layer-states lane.
pub const LAYER_STATES_UNSUPPORTED: &str = "unsupported-runtime: layerStates";

/// One captured layer row of a saved state, with the stored attributes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerStateLayerRow {
    /// Persistent layer id (`LayerId` truncated to the wire's `u64` spelling).
    pub layer_id: u64,
    /// The open drawing's current name for the layer; `null` when the drawing no
    /// longer has that layer.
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
    /// Raw DXF group-370 lineweight: `-1` ByLayer, `-3` default, else 1/100 mm.
    pub lineweight: i32,
    pub opacity: f32,
    pub plot_style: Option<String>,
}

fn default_restore_mask() -> i32 {
    cad_db::LAYER_STATE_RESTORE_MASK_ALL
}

/// One saved named layer state row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerStateRow {
    /// Stored name, trimmed.
    pub name: String,
    /// How many layer attribute rows the snapshot captured.
    pub layer_count: u32,
    /// Stored description (empty is the documented default and omitted from
    /// `document.json`).
    #[serde(default)]
    pub description: String,
    /// The stored `91` restore-property mask, kept verbatim (default: all
    /// eleven bits, `0x7FF`).
    #[serde(default = "default_restore_mask")]
    pub restore_mask: i32,
    /// The raw `290` space value (`0`/`1`), kept verbatim and never interpreted
    /// as a layout.
    #[serde(default)]
    pub space_raw: u8,
    /// Captured layer rows in layer-id order.
    #[serde(default)]
    pub layers: Vec<LayerStateLayerRow>,
}

/// The saved named layer states plus the store's fixed cap.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerStatesResponse {
    /// Snapshots in save order (oldest first).
    pub states: Vec<LayerStateRow>,
    /// The maximum number of snapshots the store retains.
    pub cap: u32,
}

impl LayerStatesResponse {
    /// Project the host's read onto the wire row.
    pub fn from_host(list: cad_host::LayerStateList) -> Self {
        LayerStatesResponse {
            states: list
                .states
                .into_iter()
                .map(|row| LayerStateRow {
                    name: row.name,
                    layer_count: row.layer_count,
                    description: row.description,
                    restore_mask: row.restore_mask,
                    space_raw: row.space_raw,
                    layers: row
                        .layers
                        .into_iter()
                        .map(|layer| LayerStateLayerRow {
                            layer_id: layer.layer_id,
                            name: layer.name,
                            off: layer.off,
                            frozen: layer.frozen,
                            frozen_in_new_viewport: layer.frozen_in_new_viewport,
                            locked: layer.locked,
                            xref_dependent: layer.xref_dependent,
                            plottable: layer.plottable,
                            color_aci: layer.color_aci,
                            color_rgb: layer.color_rgb,
                            linetype: layer.linetype,
                            lineweight: layer.lineweight,
                            opacity: layer.opacity,
                            plot_style: layer.plot_style,
                        })
                        .collect(),
                })
                .collect(),
            cap: list.cap,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_host::{LayerStateLayerSummary, LayerStateList, LayerStateSummary};

    #[test]
    fn from_host_maps_the_wire_shape_with_camel_case_keys() {
        let wire = LayerStatesResponse::from_host(LayerStateList {
            states: vec![LayerStateSummary {
                name: "Plan A".into(),
                layer_count: 5,
                description: "notes".into(),
                restore_mask: 363,
                space_raw: 1,
                layers: vec![LayerStateLayerSummary {
                    layer_id: 3,
                    name: Some("WALLS".into()),
                    off: true,
                    frozen: false,
                    frozen_in_new_viewport: false,
                    locked: false,
                    xref_dependent: false,
                    plottable: true,
                    color_aci: Some(1),
                    color_rgb: [255, 0, 0],
                    linetype: "Continuous".into(),
                    lineweight: -1,
                    opacity: 1.0,
                    plot_style: None,
                }],
            }],
            cap: 32,
        });
        assert_eq!(wire.cap, 32);
        assert_eq!(wire.states.len(), 1);
        assert_eq!(wire.states[0].name, "Plan A");
        assert_eq!(wire.states[0].layer_count, 5);
        assert_eq!(wire.states[0].description, "notes");
        assert_eq!(wire.states[0].restore_mask, 363);
        assert_eq!(wire.states[0].space_raw, 1);
        assert_eq!(wire.states[0].layers[0].layer_id, 3);
        assert_eq!(wire.states[0].layers[0].name.as_deref(), Some("WALLS"));
        assert_eq!(wire.states[0].layers[0].lineweight, -1);

        let value = serde_json::to_value(&wire).expect("serialize");
        assert_eq!(
            value,
            serde_json::json!({
                "states": [{
                    "name": "Plan A",
                    "layerCount": 5,
                    "description": "notes",
                    "restoreMask": 363,
                    "spaceRaw": 1,
                    "layers": [{
                        "layerId": 3,
                        "name": "WALLS",
                        "off": true,
                        "frozen": false,
                        "frozenInNewViewport": false,
                        "locked": false,
                        "xrefDependent": false,
                        "plottable": true,
                        "colorAci": 1,
                        "colorRgb": [255, 0, 0],
                        "linetype": "Continuous",
                        "lineweight": -1,
                        "opacity": 1.0,
                        "plotStyle": null
                    }]
                }],
                "cap": 32
            })
        );
        let decoded: LayerStatesResponse = serde_json::from_value(value).expect("decode");
        assert_eq!(decoded, wire);
    }

    #[test]
    fn an_empty_list_keeps_the_real_cap() {
        let wire = LayerStatesResponse::from_host(LayerStateList {
            states: Vec::new(),
            cap: 32,
        });
        assert_eq!(
            serde_json::to_value(&wire).expect("serialize"),
            serde_json::json!({ "states": [], "cap": 32 })
        );
    }

    #[test]
    fn an_old_answer_row_decodes_with_the_documented_metadata_defaults() {
        let decoded: LayerStatesResponse = serde_json::from_value(serde_json::json!({
            "states": [{ "name": "Legacy", "layerCount": 2 }],
            "cap": 32
        }))
        .expect("legacy answer decodes");
        let row = &decoded.states[0];
        assert_eq!(row.description, "");
        assert_eq!(row.restore_mask, cad_db::LAYER_STATE_RESTORE_MASK_ALL);
        assert_eq!(row.space_raw, 0);
        assert!(row.layers.is_empty());
    }
}
