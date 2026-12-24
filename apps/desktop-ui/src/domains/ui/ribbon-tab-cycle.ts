// Ctrl+Page Up / Ctrl+Page Down cycle the CommandManager tabs.
//
// SolidWorks 2026's CommandManager help records the shortcut verbatim: "Use
// Ctrl+Page Up and Ctrl+Page Down to scroll through the CommandManager tabs."
// The band's tab set is presentation state owned by `DomainRibbonBand`; this
// module keeps the two pure facts behind that shortcut (which chord, which
// next tab) free of React and of any dispatch path, so both are testable
// without a DOM.
//
// The cycle is over the **real** tabs the band was given: no synthetic File or
// accent tab is added, and no command, IPC or storage state is touched.

export type RibbonTabCycleDirection = 'next' | 'prev';

/** The only fields the chord needs; a DOM `KeyboardEvent` satisfies this. */
export interface RibbonTabCycleKeyEvent {
  readonly key?: string;
  readonly ctrlKey?: boolean;
  readonly altKey?: boolean;
  readonly metaKey?: boolean;
  readonly shiftKey?: boolean;
}

export interface RibbonTabId {
  readonly id: string;
}

/**
 * The CommandManager direction for a key event, or `null` for every other
 * chord. Only the bare Ctrl+PageDown / Ctrl+PageUp chords are ours: Alt, Meta
 * and Shift are different platform shortcuts and no other key is claimed.
 */
export function ribbonTabCycleKey(
  event: RibbonTabCycleKeyEvent | null | undefined,
): RibbonTabCycleDirection | null {
  if (!event || event.ctrlKey !== true) return null;
  if (event.altKey === true || event.metaKey === true || event.shiftKey === true) return null;
  if (event.key === 'PageDown') return 'next';
  if (event.key === 'PageUp') return 'prev';
  return null;
}

/**
 * The id reached by one step from `activeId`, cycling through `tabs` in their
 * rendered order. An unknown `activeId` starts from the band's fallback (the
 * first tab), an empty list has no next id, and a one-tab list stays on that
 * tab. The input is never modified.
 */
export function nextRibbonTabId(
  tabs: readonly RibbonTabId[],
  activeId: string,
  direction: RibbonTabCycleDirection,
): string {
  if (tabs.length === 0) return '';
  const current = tabs.findIndex(entry => entry.id === activeId);
  const index = current >= 0 ? current : 0;
  const step = direction === 'next' ? 1 : -1;
  const next = (index + step + tabs.length) % tabs.length;
  return tabs[next].id;
}
