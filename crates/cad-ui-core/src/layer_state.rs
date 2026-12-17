//! The layer-state list read's wire row: `cad_layer_states` /
//! `kind: "layerStates"`.
//!
//! The panel needs only what it lists: each saved named layer state's name and
//! how many layer rows it captured, plus the store's fixed cap. Named layer
//! states are session snapshots (no document table), so the host projection
//! reads the session's bounded store and no document answers an empty list with
//! the real cap. Saving/restoring/deleting is not this read: those dispatch the
//! existing `LAYERSTATE` / `LAYERSTATESAVE` command path.
//!
//! A carrier with no seam answers [`LAYER_STATES_UNSUPPORTED`] instead of an
//! empty list that would read as "this session has no layer states".

use serde::{Deserialize, Serialize};

/// The wire spelling of the layer-states request kind.
pub const LAYER_STATES_KIND: &str = "layerStates";

/// Stable refusal for a carrier with no layer-states lane.
pub const LAYER_STATES_UNSUPPORTED: &str = "unsupported-runtime: layerStates";

/// One saved named layer state row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerStateRow {
    /// Stored name, trimmed.
    pub name: String,
    /// How many layer attribute rows the snapshot captured.
    pub layer_count: u32,
}

/// The saved named layer states plus the store's fixed cap.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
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
                })
                .collect(),
            cap: list.cap,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_host::{LayerStateList, LayerStateSummary};

    #[test]
    fn from_host_maps_the_wire_shape_with_camel_case_keys() {
        let wire = LayerStatesResponse::from_host(LayerStateList {
            states: vec![LayerStateSummary {
                name: "Plan A".into(),
                layer_count: 5,
            }],
            cap: 32,
        });
        assert_eq!(wire.cap, 32);
        assert_eq!(wire.states.len(), 1);
        assert_eq!(wire.states[0].name, "Plan A");
        assert_eq!(wire.states[0].layer_count, 5);

        let value = serde_json::to_value(&wire).expect("serialize");
        assert_eq!(
            value,
            serde_json::json!({
                "states": [{ "name": "Plan A", "layerCount": 5 }],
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
}
