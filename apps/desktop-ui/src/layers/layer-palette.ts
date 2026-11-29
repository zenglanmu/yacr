// The layers palette's shared presentation model: the one inline form, its hint
// id and the first-read skeleton. Split out of `LayersPalette.tsx` (and shared
// with the modules split out of it) so every part agrees on the same shape; no
// component or behaviour lives here.
import { errorCode } from './layers.ts';
import type { LayerRow } from './layers.ts';
import type { LayersState } from './layers.ts';
import type { Translator } from '../i18n.ts';
import { layerErrorKey } from './layer-labels.ts';

/** The three skeleton bars of a first read. */
export const SKELETON_ROWS = [0, 1, 2];

/** The create field's hint, referenced by `aria-describedby`. */
export const NEW_LAYER_HINT_ID = 'layers-new-hint';

/** Which inline form the palette has open (at most one at a time). */
export type LayerForm =
  | { readonly kind: 'create' }
  | { readonly kind: 'rename'; readonly layer: string }
  | { readonly kind: 'delete'; readonly layer: string };

/** The row's classes: visibility, the host's current layer and an open edit. */
export function rowClass(layer: LayerRow, editing: boolean): string {
  return [
    'layers__row',
    layer.visible ? '' : 'is-hidden',
    layer.current ? 'is-current' : '',
    editing ? 'is-editing' : '',
  ].filter(Boolean).join(' ');
}

/**
 * The one line the layers palette shows for a refusal.
 *
 * A refusal the panel made itself (a blank name) comes first, because that is
 * the attempt still on screen; then a refused write, named by its stable code;
 * then a failed read with the host's own words. `null` when there is nothing to
 * say — the same precedence the palette has always used.
 */
export function layersPaletteMessage(
  t: Translator,
  draftError: string | null,
  error: LayersState['error'],
): string | null {
  if (draftError) return t(draftError);
  if (!error) return null;
  if (error.kind !== 'mutation') return t('layers.read_failed', { reason: error.reason });
  const key = layerErrorKey(errorCode(error.reason));
  return key ? t(key) : t('layers.write_failed', { reason: error.reason });
}
