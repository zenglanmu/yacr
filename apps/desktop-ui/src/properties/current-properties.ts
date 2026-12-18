// Host-backed "current properties" shown by the Properties palette when nothing
// is selected (AutoCAD 2024: "If no objects are selected, you can view and
// change the current properties to be used for all new objects").
//
// Only facts this build really stores are modelled: the session `COLOR` token
// projected as `cad_status.currentProperties.colorAci` and the active layer from
// the shared layers store. Linetype/lineweight/transparency have no session
// token in this build, so they are deliberately absent (the palette hint says
// so) rather than invented as ByLayer values.
import type { Translator } from '../i18n.ts';
import type { LayersState } from '../layers/layers-wire.ts';

/** `256` is the session ByLayer token; `0` is ByBlock; `1..=255` are ACI. */
export const CURRENT_COLOR_BYLAYER = 256;
export const CURRENT_COLOR_BYBLOCK = 0;

/** The wire spelling the shared ColorField/ColorChooser understand. */
export function currentColorValue(aci: number): string {
  return `aci:${aci}`;
}

/** The localized label beside the swatch (never a guessed colour name). */
export function currentColorLabel(t: Translator, aci: number): string {
  if (!Number.isSafeInteger(aci) || aci < 0 || aci > 256) return t('properties.current.unknown');
  if (aci === CURRENT_COLOR_BYLAYER) return t('color.symbol.bylayer');
  if (aci === CURRENT_COLOR_BYBLOCK) return t('color.symbol.byblock');
  return t('color.index', { index: aci });
}

/**
 * Translate one ColorChooser pick into the typed `COLOR` command this build
 * accepts (one ACI in `0..=256`, or the two symbolic words). Anything else
 * answers `null`, so no malformed command is sent.
 */
export function currentColorCommand(picked: string): string | null {
  const text = picked.trim();
  if (text === 'ByLayer' || text === 'ByBlock') return `COLOR ${text}`;
  const match = /^aci:(\d{1,3})$/.exec(text);
  if (!match) return null;
  const aci = Number(match[1]);
  if (!Number.isSafeInteger(aci) || aci < 0 || aci > 256) return null;
  return `COLOR ${aci}`;
}

/** The active layer name from the shared layers store, or `''` before a read. */
export function currentLayerName(state: LayersState | null | undefined): string {
  if (!state) return '';
  const current = state.layers.find(row => row.current)?.name;
  if (current) return current;
  return typeof state.active === 'string' ? state.active : '';
}
