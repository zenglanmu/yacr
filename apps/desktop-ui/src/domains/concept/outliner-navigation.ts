// The Outliner row name keyboard navigation helpers.
//
// A focused row name moves focus between the painted name buttons with Arrow
// Up/Down and Home/End, clamping at the edges; activation (Enter/Space) and the
// row F2/Delete keys stay with the browser and the row handlers. The helpers
// are pure: the caller reads the rendered row keys from the DOM and owns all
// focus changes.

/** The modifier state of a row name key event: any held modifier keeps the key inert. */
export interface OutlinerRowNameKeyModifiers {
  readonly ctrl: boolean;
  readonly alt: boolean;
  readonly meta: boolean;
  readonly shift: boolean;
}

/** What is already open in the panel when a row name key arrives. */
export interface OutlinerRowNameKeyGuards {
  readonly renaming: boolean;
  readonly rowMenu: boolean;
}

/** The keys a focused row name uses to move focus between the painted rows. */
export const OUTLINER_ROW_NAME_NAVIGATION_KEYS = Object.freeze([
  'ArrowUp',
  'ArrowDown',
  'Home',
  'End',
] as const);

/** One handled row name focus navigation key. */
export type OutlinerRowNameNavigationKey = (typeof OUTLINER_ROW_NAME_NAVIGATION_KEYS)[number];

/** Whether a key moves focus between row name controls (never activation). */
export function isOutlinerRowNameNavigationKey(
  key: string,
): key is OutlinerRowNameNavigationKey {
  return (OUTLINER_ROW_NAME_NAVIGATION_KEYS as readonly string[]).includes(key);
}

/** The outcome of one row name focus key: handled and where focus goes. */
export interface OutlinerRowNameNavigation {
  /** `false` for an unhandled key or a guarded/IME/modifier event. */
  readonly handled: boolean;
  /** The row key to focus, or `null` when focus stays on the current row. */
  readonly target: string | null;
}

/**
 * Move focus between the currently painted Outliner row name controls.
 *
 * `keys` is the row keys of the enabled name buttons in paint order (the
 * caller reads them from the DOM, so search filtering, a rename field that
 * replaced one name button, collapsed children and disabled rows are already
 * reflected). Arrow Up/Down move one row and clamp at the ends, Home/End go to
 * the first/last row; focus never wraps. An unknown current row, an empty list,
 * a single row or an edge already at the target stays put (`target: null`).
 * Enter, Space, F2 and Delete are not navigation keys, so native activation
 * and the row rename/delete keys stay untouched; IME composition, any modifier
 * or an open rename editor/row menu leaves the key to the browser
 * (`handled: false`).
 */
export function outlinerRowNameNavigation(
  keys: readonly string[],
  current: string,
  key: string,
  composing: boolean,
  modifiers: OutlinerRowNameKeyModifiers,
  guards: OutlinerRowNameKeyGuards,
): OutlinerRowNameNavigation {
  if (!isOutlinerRowNameNavigationKey(key)) return { handled: false, target: null };
  if (composing) return { handled: false, target: null };
  if (modifiers.ctrl || modifiers.alt || modifiers.meta || modifiers.shift) {
    return { handled: false, target: null };
  }
  if (guards.renaming || guards.rowMenu) return { handled: false, target: null };
  const count = keys.length;
  const index = keys.indexOf(current);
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
  return { handled: true, target: next === index ? null : keys[next] };
}
