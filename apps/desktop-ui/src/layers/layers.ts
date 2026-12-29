// The layers palette's model: the wire contract, its normalisation and the
// single-flight mutation state machine.
//
// Pure data + IPC only (no JSX, no React, no DOM), so the contract is unit
// testable without a window — the same shape `properties.mjs` and `options.mjs`
// use for the other editor surfaces.
//
// The host owns the layer table. This module never writes the DWG layer table and
// never touches a `databaseVisible` flag: `cad_set_layer_visible` is a
// **session-only temporary override**, `cad_restore_layers` drops every override,
// and `cad_set_active_layer` picks the layer new entities are drawn on.
//
// The frozen wire shape (Rust side) and the IPC types live in `layers-wire.ts`;
// the row model, the read/override wrappers and the empty state sit beside it.
// This file owns the store and the four real layer-table writes.
//
// Three consequences this module is built around:
//
//  * `accepted: true` means **queued, not applied**, so a success re-reads
//    `cad_layers()` only after the next tick — reading inside the same turn would
//    hand back the pre-mutation rows.
//  * A refusal **throws** (`layer.unknown: …`, `layer.no_document: …`,
//    `unsupported_on_surface_mode: …`). The rows are kept and the raw reason is
//    reported; nothing is retried behind the user's back.
//  * `cad_layers()` throws `cad_waiting` before a session exists. That is "not
//    ready", **not** an empty drawing: showing `layers.empty` ("No layers") there
//    would claim a drawing with no layers, so it is its own state.
//
// No drawing open answers `{ layers: [], active: null, overridden: 0 }`, and that
// empty answer is what the panel renders — no row is ever invented here.

import type { Invoke, LayerAck, LayerRow, LayersAnswer, LayersState } from './layers-wire.ts';
import { isWaitingError, reasonText } from './layers-model.ts';
import {
  aciValue, flagValue, percentValue, readHostStatusError, refreshLayers, restoreLayers, rgbValue,
  sendAck, sendCadCommand, setActiveLayer, setLayerVisible, validName,
} from './layers-commands.ts';
import {
  layerVpBaseline, layerVpRowConfirms, removeViewportOverridesCommand, vpFreezeCommand,
  vpThawAllCommands,
} from './layer-vp-actions.ts';
import type { LayerVpAction, LayerVpRemoveScope } from './layer-vp-actions.ts';
import { EMPTY_LAYERS_STATE, nextTick } from './layers-state.ts';
import type { LayersStoreOptions } from './layers-state.ts';
import { CREATE_LAYER_COMMAND, DELETE_LAYER_COMMAND, RENAME_LAYER_COMMAND, SET_LAYER_PROPERTY_COMMAND, createLayer, createLayersStore, deleteLayer, renameLayer, setLayerProperty } from "./store-create.ts";
import type { LayersStore } from "./store-create.ts";

export type {
  Invoke, InvokeArgs, LayerAck, LayerColor, LayerRow, LayersAnswer, LayersError, LayersPhase,
  LayersReadResult, LayersState,
} from './layers-wire.ts';
export { WAITING_CODE } from './layers-wire.ts';
export type { LayerTone } from './layers-model.ts';
export {
  CAD_COMMAND, CAD_STATUS_COMMAND,
  LAYERS_COMMAND, RESTORE_LAYERS_COMMAND, SET_ACTIVE_LAYER_COMMAND, SET_LAYER_VISIBLE_COMMAND,
  readHostStatusError, refreshLayers, restoreLayers, sendCadCommand, setActiveLayer, setLayerVisible,
} from './layers-commands.ts';
export {
  EMPTY_LAYERS_ANSWER, ackAdmitted, errorCode, filterLayers, isLayersCommand, isWaitingError,
  layerNameHash, layerNamePattern, layerTone, nextFocusIndex, overrideCount, parseLayerColor, parseLayersAnswer,
  visibleLayers,
} from './layers-model.ts';
export type { LayersStoreOptions } from './layers-state.ts';
export { EMPTY_LAYERS_STATE, LAYER_READ_DELAY_MS, nextTick } from './layers-state.ts';
export { CREATE_LAYER_COMMAND, DELETE_LAYER_COMMAND, RENAME_LAYER_COMMAND, SET_LAYER_PROPERTY_COMMAND, createLayer, createLayersStore, deleteLayer, renameLayer, setLayerProperty } from "./store-create.ts";
export type { LayersStore } from "./store-create.ts";
