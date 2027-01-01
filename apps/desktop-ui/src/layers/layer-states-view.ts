// Pure view helpers shared by the Layer States Manager and Edit Layer State
// dialogs. They only map stored values to catalog keys or neutral placeholders;
// no value the host did not report is invented.

import type { CadLayerStateStatus } from '../cad/cad-status-types.ts';

/** The official list columns in order: Name, Space, Same as DWG, Description. */
export const LAYER_STATE_LIST_COLUMN_KEYS: readonly string[] = [
  'layers.column.name',
  'layers.states.col_space',
  'layers.states.col_same_as_dwg',
  'layers.states.col_description',
];

/** Neutral placeholder for a cell the host layer-state read does not provide. */
export const LAYER_STATE_EMPTY_CELL = '—';

/**
 * Catalog key for a stored `290` space value, or `null` when it has none.
 *
 * `0` is the documented model-space value (`LAYER_STATE_SPACE_MODEL`); `1` is
 * the non-model value imported from `.las` and is shown as Layout (no specific
 * layout name is invented). Any other/absent value renders as the empty cell.
 */
export function layerStateSpaceLabelKey(spaceRaw: unknown): string | null {
  if (spaceRaw === 0) return 'layers.states.space.model';
  if (spaceRaw === 1) return 'layers.states.space.layout';
  return null;
}

/** The layer count and restore-mask summary shown for one manager row. */
export interface LayerStateRowSummary {
  /** The captured layer count, or `null` when no real count is available. */
  readonly layerCount: number | null;
  /** The stored restore mask, or `null` when the host did not report one. */
  readonly restoreMask: number | null;
}

/**
 * Pick the row summary from the host's `cad_status.layerStates` projection,
 * falling back to the typed `cad_layer_states` row when the block is absent or
 * the state was saved after the last status snapshot. Both values are real
 * host values; a missing/mistyped value becomes `null` so the dialog renders
 * its neutral placeholder instead of a guessed number.
 */
export function layerStateRowSummaryOf(
  row: { readonly name: string; readonly layerCount: number; readonly restoreMask?: number },
  projected: readonly CadLayerStateStatus[] | undefined,
): LayerStateRowSummary {
  const match = projected?.find(state => state.name === row.name);
  const layerCount = match?.layerCount ?? row.layerCount;
  const restoreMask = match?.restoreMask ?? row.restoreMask;
  return {
    layerCount: Number.isInteger(layerCount) && layerCount >= 0 ? layerCount : null,
    restoreMask: typeof restoreMask === 'number' && Number.isInteger(restoreMask)
      ? restoreMask
      : null,
  };
}
