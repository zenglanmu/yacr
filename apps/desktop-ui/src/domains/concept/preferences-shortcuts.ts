// Rows for the Preferences > Shortcuts page: the default shortcut table in the
// official order, followed by the other real concept commands the editor can
// bind. The page reads the live custom/default key from the shortcut store;
// these rows are the stable function catalog and default-key fallback.
import { CONCEPT_SHORTCUTS, defaultKeyForCommand } from './shortcut-defaults.ts';
import { CONCEPT_SHORTCUT_COMMANDS } from './shortcut-commands.ts';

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

/** The default-table rows in the official shortcut order. */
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

/** One function in the Shortcuts page catalog. */
export interface ConceptShortcutFunction {
  readonly id: string;
  /** Catalog key for the function's name. */
  readonly labelKey: string;
  /** The real command the function dispatches, or `null` for Select. */
  readonly command: string | null;
  /** The default canonical key (`"b"`, `"Shift+Z"`), or `null` when unbound. */
  readonly defaultKey: string | null;
  /** Catalog key for a named default key (Spacebar) with no letter form. */
  readonly defaultKeysKey?: string;
}

const DEFAULT_FUNCTIONS: readonly ConceptShortcutFunction[] = Object.freeze(
  CONCEPT_PREFERENCES_SHORTCUTS.map(row => Object.freeze({
    id: row.id,
    labelKey: row.labelKey,
    command: row.command,
    defaultKey: row.command === null ? null : defaultKeyForCommand(row.command),
    ...(row.keysKey === undefined ? {} : { defaultKeysKey: row.keysKey }),
  })),
);

const DEFAULT_COMMANDS: ReadonlySet<string> = new Set(
  CONCEPT_PREFERENCES_SHORTCUTS.flatMap(row => (row.command === null ? [] : [row.command])),
);

/**
 * Every function the Shortcuts page lists: the default shortcut functions in
 * the official order, then the remaining real concept commands in toolbar/menu
 * order. Each function still resolves through the shared command admission at
 * dispatch time; this list only chooses what the editor may bind.
 */
export const CONCEPT_SHORTCUT_FUNCTIONS: readonly ConceptShortcutFunction[] = Object.freeze([
  ...DEFAULT_FUNCTIONS,
  ...CONCEPT_SHORTCUT_COMMANDS
    .filter(entry => !DEFAULT_COMMANDS.has(entry.command))
    .map(entry => Object.freeze({
      id: `cmd:${entry.command}`,
      labelKey: entry.labelKey,
      command: entry.command,
      defaultKey: null,
    })),
]);

/** The keys a focused command row uses to move focus between the visible rows. */
export const SHORTCUT_LIST_NAVIGATION_KEYS = Object.freeze([
  'ArrowUp',
  'ArrowDown',
  'Home',
  'End',
] as const);

/** One handled command-list focus navigation key. */
export type ShortcutListNavigationKey = (typeof SHORTCUT_LIST_NAVIGATION_KEYS)[number];

/** Whether a key moves focus between command row buttons (never activation). */
export function isShortcutListNavigationKey(key: string): key is ShortcutListNavigationKey {
  return (SHORTCUT_LIST_NAVIGATION_KEYS as readonly string[]).includes(key);
}

/** The modifier keys that turn a row keystroke into a chord, not navigation. */
export interface ShortcutListKeyModifiers {
  readonly ctrl: boolean;
  readonly alt: boolean;
  readonly meta: boolean;
  readonly shift: boolean;
}

/** The event flags that keep a row keystroke away from focus navigation. */
export interface ShortcutListNavigationOptions {
  readonly composing?: boolean;
  readonly modifiers?: Partial<ShortcutListKeyModifiers>;
  readonly capturing?: boolean;
}

/** The outcome of one command-row focus key: handled and where focus goes. */
export interface ShortcutListNavigation {
  /** `false` for an unhandled key or an IME/modifier/capture event. */
  readonly handled: boolean;
  /** The row id to focus, or `null` when focus stays on the current row. */
  readonly target: string | null;
}

/**
 * Move focus between the currently painted command row buttons.
 *
 * `ids` is the row ids of the visible, enabled buttons in paint order (the
 * caller reads them from the DOM, so filtered-out and disabled rows are already
 * reflected). Arrow Up/Down move one row and clamp at the ends, Home/End go to
 * the first/last row; focus never wraps. An unknown current id, an empty list,
 * a single row or an edge already at the target stays put (`target: null`).
 * Enter, Space and other keys are not navigation keys, so native activation is
 * untouched; IME composition, any modifier or an active key capture leaves the
 * key to the caller (`handled: false`).
 */
export function shortcutListNavigation(
  ids: readonly string[],
  current: string,
  key: string,
  options: ShortcutListNavigationOptions = {},
): ShortcutListNavigation {
  if (!isShortcutListNavigationKey(key)) return { handled: false, target: null };
  if (options.composing === true) return { handled: false, target: null };
  if (options.capturing === true) return { handled: false, target: null };
  const modifiers = options.modifiers;
  if (
    modifiers !== undefined
    && (modifiers.ctrl || modifiers.alt || modifiers.meta || modifiers.shift)
  ) {
    return { handled: false, target: null };
  }
  const count = ids.length;
  const index = ids.indexOf(current);
  if (count === 0 || index < 0) return { handled: true, target: null };
  let next = index;
  if (key === 'ArrowUp') {
    if (index > 0) next = index - 1;
  } else if (key === 'ArrowDown') {
    if (index + 1 < count) next = index + 1;
  } else if (key === 'Home') {
    next = 0;
  } else if (key === 'End') {
    next = count - 1;
  }
  return { handled: true, target: next === index ? null : ids[next] };
}
