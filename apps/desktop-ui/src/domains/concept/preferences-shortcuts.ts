// Read-only shortcut rows for the Preferences > Shortcuts page.
//
// The rows mirror the one real concept key table (`CONCEPT_SHORTCUTS` plus the
// Spacebar Select state and the Shift+Z Zoom Extents chord in `shortcuts.ts`)
// in the official default-shortcut order. Nothing here is editable or
// dispatchable; the page only displays what the keyboard table already binds.
import { CONCEPT_SHORTCUTS } from './shortcuts.ts';

export interface ConceptPreferencesShortcut {
  readonly id: string;
  /** Literal key chord text for letters and chords (universal on keyboards). */
  readonly keys: string;
  /** Catalog key for a localized key name (Spacebar); absent for letters. */
  readonly keysKey?: string;
  /** Catalog key for the function's name. */
  readonly labelKey: string;
  /** The real command token the key resolves to, or `null` for Select. */
  readonly command: string | null;
}

const LETTER_ORDER: readonly { readonly key: string; readonly labelKey: string }[] = Object.freeze([
  { key: 'b', labelKey: 'concept.tool.paint_bucket' },
  { key: 'e', labelKey: 'draw.kind.erase' },
  { key: 'l', labelKey: 'draw.kind.line' },
  { key: 'r', labelKey: 'draw.kind.rectang' },
  { key: 'c', labelKey: 'draw.kind.circle' },
  { key: 'a', labelKey: 'concept.tool.arc_2point' },
  { key: 'm', labelKey: 'draw.kind.move' },
  { key: 'p', labelKey: 'concept.tool.push_pull' },
  { key: 'q', labelKey: 'draw.kind.rotate' },
  { key: 's', labelKey: 'draw.kind.scale' },
  { key: 'f', labelKey: 'draw.kind.offset' },
  { key: 't', labelKey: 'concept.tool.tape_measure' },
  { key: 'o', labelKey: 'view.orbit_label' },
  { key: 'h', labelKey: 'toolbar.pan' },
  { key: 'z', labelKey: 'toolbar.zoom_in' },
  { key: 'g', labelKey: 'concept.preferences.shortcuts.make_component' },
]);

const SELECT_ROW: ConceptPreferencesShortcut = Object.freeze({
  id: 'select',
  keys: '',
  keysKey: 'concept.preferences.shortcuts.key_space',
  labelKey: 'concept.tool.select',
  command: null,
});

const ZOOM_EXTENTS_ROW: ConceptPreferencesShortcut = Object.freeze({
  id: 'fit',
  keys: 'Shift+Z',
  labelKey: 'toolbar.zoom_extents',
  command: 'FIT',
});

/** The read-only rows the Shortcuts page lists, in the official table order. */
export const CONCEPT_PREFERENCES_SHORTCUTS: readonly ConceptPreferencesShortcut[] = Object.freeze([
  SELECT_ROW,
  ...LETTER_ORDER.slice(0, 14).map(entry => Object.freeze({
    id: entry.key,
    keys: entry.key.toUpperCase(),
    labelKey: entry.labelKey,
    command: CONCEPT_SHORTCUTS[entry.key] ?? null,
  })),
  ...LETTER_ORDER.slice(14, 15).map(entry => Object.freeze({
    id: entry.key,
    keys: entry.key.toUpperCase(),
    labelKey: entry.labelKey,
    command: CONCEPT_SHORTCUTS[entry.key] ?? null,
  })),
  ZOOM_EXTENTS_ROW,
  ...LETTER_ORDER.slice(15).map(entry => Object.freeze({
    id: entry.key,
    keys: entry.key.toUpperCase(),
    labelKey: entry.labelKey,
    command: CONCEPT_SHORTCUTS[entry.key] ?? null,
  })),
]);
