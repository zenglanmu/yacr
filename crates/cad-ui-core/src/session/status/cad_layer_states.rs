//! The additive `cad_status.layerStates` block (the session's saved named layer
//! states).
//!
//! The bounded named-layer-state store is live session state
//! (`cad_app::SessionState::layer_states`, cap 32, persisted in `.ymodel`
//! `document.json` → `variables.layer_states`). Every live session publishes
//! it: an empty store is a real `states: []` with the store's `capacity` (32),
//! never an omitted block. A carrier with no session (probe/unsupported status)
//! omits the additive block, which the chrome reads as "not published".
//!
//! The block is a summary only: name, description, layer count and restore
//! mask in save order. It carries no current-state name because the store does
//! not track one; the manager shows its neutral placeholder rather than
//! inventing a state.

use serde::Serialize;

/// One saved named layer state in `cad_status.layerStates.states[]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadLayerStateStatus {
    /// Stored name, trimmed (the store never retains an empty name).
    pub name: String,
    /// Stored description; empty is the documented default and is published
    /// verbatim.
    pub description: String,
    /// How many layer attribute rows the snapshot captured.
    pub layer_count: u32,
    /// Stored `91` restore-property mask, kept verbatim. Optional on the wire
    /// for older hosts; a live session always publishes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restore_mask: Option<i32>,
}

/// The session's saved named layer states (`cad_status.layerStates`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadLayerStates {
    /// Snapshots in save order (oldest first).
    pub states: Vec<CadLayerStateStatus>,
    /// The maximum number of snapshots the store retains (`32`).
    pub capacity: u32,
}
