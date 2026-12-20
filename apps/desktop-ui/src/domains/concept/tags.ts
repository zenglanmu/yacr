// Pure presentation helpers for the concept profile's Tags panel.
//
// In this profile a tag is a drawing layer: the `cad_layers` answer from the
// shared layers store is the one authority for the names, the current layer and
// effective visibility. Nothing here invents a row, a current layer or a
// visibility flip; the helpers only select what the host already reported and
// map a refusal through the existing layer copy.
import type { Translator } from '../../i18n.ts';
import { layersPaletteMessage } from '../../layers/layer-palette.ts';
import type { LayersState, LayerRow } from '../../layers/layers.ts';

/** The current tag the host reports: its `active` name, else a row's `current` flag. */
export function currentConceptTag(state: Pick<LayersState, 'active' | 'layers'>): string | null {
  if (typeof state.active === 'string' && state.active !== '') return state.active;
  return state.layers.find(layer => layer.current)?.name ?? null;
}

/** The next effective visibility for one row: the inverse of what the host reported. */
export function toggledVisibility(row: Pick<LayerRow, 'visible'>): boolean {
  return row.visible !== true;
}

/** The one refusal line for this panel (same host codes and fallbacks as the Layers palette). */
export function conceptTagsMessage(t: Translator, error: LayersState['error']): string | null {
  return layersPaletteMessage(t, null, error);
}

/** What the list area should show when there is no row to paint. */
export type ConceptTagsEmpty = 'loading' | 'waiting' | 'empty' | 'read_failed' | 'ready';

/**
 * Map the store's state word onto this panel's display case.
 *
 * `idle`/`loading` are the first-read window; `waiting` is the host's
 * `cad_waiting` (no session yet, not an empty drawing); a failed first read is
 * its own `read_failed` case (the refusal line above the list carries the host's
 * words); and an answered-but-empty table is `empty`, never a placeholder row.
 */
export function conceptTagsEmptyState(state: Pick<LayersState, 'phase' | 'layers'>): ConceptTagsEmpty {
  if (state.phase === 'idle' || state.phase === 'loading') return 'loading';
  if (state.phase === 'waiting') return 'waiting';
  if (state.phase === 'error' && state.layers.length === 0) return 'read_failed';
  if (state.layers.length === 0) return 'empty';
  return 'ready';
}
