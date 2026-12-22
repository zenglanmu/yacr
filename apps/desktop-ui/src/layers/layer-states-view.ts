// Pure view helpers shared by the Layer States Manager and Edit Layer State
// dialogs. They only map stored values to catalog keys or neutral placeholders;
// no value the host did not report is invented.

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
