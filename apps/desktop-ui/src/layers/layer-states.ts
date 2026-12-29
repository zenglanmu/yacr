// The Layer States Manager's wire contract, normalisation and typed
// `LAYERSTATE …` command builders.
//
// The host owns the bounded named-layer-state store (`crates/cad-app/
// src/layer_states.rs`, cap 32). This module is a view plus a command writer:
// it reads the structured `cad_layer_states` host read and sends one
// `LAYERSTATE SAVE|UPDATE|RENAME|RESTORE|DELETE …` line through the one shared
// command funnel, so every write keeps the host's own `layerstate.*` reasons.
//
// The snapshot contains layer attributes, the active layer and temporary
// visibility overrides, and it is saved with the drawing: the host writes the
// store into `.ymodel` `document.json` → `variables.layer_states` on save and
// restores it on open. Nothing here invents a state or converts a refusal into
// success.
//
// `Update` is the typed `LAYERSTATE UPDATE <name> [DESCRIPTION …] [MASK …]`
// option: the host requires the selected state to exist, re-captures the
// current layer table and appends the snapshot as the newest one, keeping or
// replacing its description/restore mask. `Rename` is
// `LAYERSTATE RENAME <old> <new>` (in place, order and metadata kept).
// [`confirmLayerStateUpdate`] and [`confirmLayerStateRename`] check the host's
// read-back instead of trusting the queued write. `RESTORE` applies only the
// checked bits of the state's restore mask (or an explicitly supplied mask) and
// leaves unchecked properties at their current values; the dialog verifies the
// result against the live layer table with [`confirmLayerStateRestore`].

import { refreshLayers } from './layers-commands.ts';
import type { LayerRow as LiveLayerRow } from './layers-wire.ts';
import { LAYERSTATE_COMMAND, LAYER_STATES_COMMAND, LAYER_STATE_MANAGER_ACTIONS, LAYER_STATE_MASK_ALL, LAYER_STATE_PROPERTY_BITS, LAYER_STATE_PROPERTY_COUNT, LAYER_STATE_PROPERTY_LABEL_KEYS, LAYER_STATE_RESTORE_OPTION_LABEL_KEYS, LEGACY_MASK_ROWS, fileStateName, isInt32, lasPath, layerStateCommand, layerStateExportCommand, layerStateImportCommand, layerStateMaskHasBit, layerStateMaskUnknownBits, layerStateRestoreCommand, layerStateRowReportsMask, layerStateSaveCommand, metadataSuffix, normalizeLayerStateDescription, parseLayerStateLayerRow, parseLayerStatesAnswer, quotedToken, readLayerStates, recordOf, stateNameToken, toggleLayerStateMaskBit } from "./command-invoke.ts";
import type { Invoke, InvokeArgs, LayerStateAction, LayerStateLayerRow, LayerStateManagerAction, LayerStateManagerActionId, LayerStateManagerActionKind, LayerStateRow, LayerStatesAnswer } from "./command-invoke.ts";
import { RESTORE_CHECKABLE, confirmLayerStateExportStatus, confirmLayerStateImport, confirmLayerStateImportStatus, confirmLayerStateRename, confirmLayerStateRestore, confirmLayerStateUpdate, findLayerStateRow, isLayerStateError, layerStateRenameCommand, layerStateUpdateCommand, liveLayerCount, parseLayerStateFileStatus, pollLayerStates, readLayerStatesAfterTick, reasonText, restoreLayerStateAndConfirm, savedColorHex, savedLineweightText, savedTransparencyText, sleep } from "./update-command.ts";
import type { LayerStateFileStatus, LayerStateImportVerdict, LayerStateRenameVerdict, LayerStateRestoreVerdict, LayerStateUpdateVerdict } from "./update-command.ts";
export { LAYERSTATE_COMMAND, LAYER_STATES_COMMAND, LAYER_STATE_MANAGER_ACTIONS, LAYER_STATE_MASK_ALL, LAYER_STATE_PROPERTY_BITS, LAYER_STATE_PROPERTY_COUNT, LAYER_STATE_PROPERTY_LABEL_KEYS, LAYER_STATE_RESTORE_OPTION_LABEL_KEYS, layerStateCommand, layerStateExportCommand, layerStateImportCommand, layerStateMaskHasBit, layerStateMaskUnknownBits, layerStateRestoreCommand, layerStateRowReportsMask, layerStateSaveCommand, normalizeLayerStateDescription, parseLayerStatesAnswer, readLayerStates, toggleLayerStateMaskBit } from "./command-invoke.ts";
export type { Invoke, InvokeArgs, LayerStateAction, LayerStateLayerRow, LayerStateManagerAction, LayerStateManagerActionId, LayerStateManagerActionKind, LayerStateRow, LayerStatesAnswer } from "./command-invoke.ts";
export { confirmLayerStateExportStatus, confirmLayerStateImport, confirmLayerStateImportStatus, confirmLayerStateRename, confirmLayerStateRestore, confirmLayerStateUpdate, findLayerStateRow, isLayerStateError, layerStateRenameCommand, layerStateUpdateCommand, liveLayerCount, parseLayerStateFileStatus, pollLayerStates, readLayerStatesAfterTick, reasonText, restoreLayerStateAndConfirm, sleep } from "./update-command.ts";
export type { LayerStateFileStatus, LayerStateImportVerdict, LayerStateRenameVerdict, LayerStateRestoreVerdict, LayerStateUpdateVerdict } from "./update-command.ts";
