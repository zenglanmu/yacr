// Local focus movement between the Components panel's focusable row <li>s.
//
// The panel keeps the React key binding and the DOM scope lookup; this module
// turns the currently rendered rows into the pure `componentsRowNavigation`
// target and focuses it. It never clicks, inserts, replaces, selects, submits
// a command or writes state.
import { componentsRowNavigation } from './components.ts';
import type { ComponentRowKeyModifiers } from './components.ts';

/** One rendered Components row: its render position and current tab index. */
export interface ComponentRowFocusItem {
  readonly dataset: { readonly [name: string]: string | undefined };
  readonly tabIndex: number;
  focus(): void;
}

/** The outcome of one row focus key over the rendered rows. */
export interface ComponentRowFocusResult {
  /** `false` for an unhandled key or an IME/modifier event. */
  readonly handled: boolean;
  /** The focused row position, or `null` when focus stays put. */
  readonly target: number | null;
}

/**
 * Consume one row focus key over the currently rendered component rows.
 *
 * Rows without `tabIndex === 0` are not focusable (an unnamed or otherwise
 * unavailable row renders without a tab index), so they are excluded before
 * the pure helper runs and are skipped by ArrowUp/ArrowDown/Home/End. Focus
 * moves only to an existing focusable row and never activates it. Returns
 * `handled: false` for unhandled, IME or modifier keys so the caller leaves the
 * browser behavior alone.
 */
export function componentRowFocusByKey(
  rows: readonly ComponentRowFocusItem[],
  current: number,
  key: string,
  composing: boolean,
  modifiers: ComponentRowKeyModifiers,
): ComponentRowFocusResult {
  const focusable = rows.filter(row => {
    const position = Number(row.dataset.componentRow);
    return row.tabIndex === 0 && Number.isInteger(position);
  });
  const positions = focusable.map(row => Number(row.dataset.componentRow));
  const navigation = componentsRowNavigation(positions, current, key, composing, modifiers);
  if (!navigation.handled) return { handled: false, target: null };
  if (navigation.target === null) return { handled: true, target: null };
  const next = focusable.find(row => Number(row.dataset.componentRow) === navigation.target);
  if (next === undefined) return { handled: true, target: null };
  next.focus();
  return { handled: true, target: navigation.target };
}
