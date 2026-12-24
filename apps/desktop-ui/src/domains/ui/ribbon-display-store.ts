// CommandManager display preferences: chrome-local session state.
//
// The mechanical CommandManager's right-click menu and its Customize dialog
// own four session-only choices: whether the CommandManager band is enabled,
// which tabs are hidden, the order of the tab strip and whether large buttons
// show their text. All are
// presentation state: not a document property, not a command, never persisted
// to browser storage and never sent over IPC. The band used to keep them in
// component state, so switching domain or remounting the band reset them
// mid-session. This module is the one shared store the band reads through
// `useSyncExternalStore`; closing the app drops the state and the defaults
// return.
//
// Publication is immutable: every change publishes a new frozen snapshot, and
// `setHiddenIds`/`setTabOrder` copy their inputs so a caller cannot mutate the
// published set or order. No storage, DOM or IPC is referenced here.

/** The published CommandManager display state. */
export interface RibbonDisplaySnapshot {
  /** Whether the mechanical CommandManager band is shown (default true). */
  readonly enabled: boolean;
  /** Tabs hidden from the strip by the session Tabs menu. */
  readonly hiddenIds: ReadonlySet<string>;
  /**
   * Real tab ids in the session's chosen order. An empty list means the
   * registration order; unknown/duplicate ids are ignored by the order helper.
   */
  readonly order: readonly string[];
  /** Whether large buttons show their label under the glyph (default true). */
  readonly largeButtonsWithText: boolean;
}

const EMPTY_ORDER: readonly string[] = Object.freeze([]);

const DEFAULT_SNAPSHOT: RibbonDisplaySnapshot = Object.freeze({
  enabled: true,
  hiddenIds: new Set<string>(),
  order: EMPTY_ORDER,
  largeButtonsWithText: true,
});

let snapshot: RibbonDisplaySnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: RibbonDisplaySnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current display state (referentially stable until something changes). */
export function ribbonDisplaySnapshot(): RibbonDisplaySnapshot {
  return snapshot;
}

/** Subscribe to display-state changes; returns the unsubscribe function. */
export function subscribeRibbonDisplay(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Replace the hidden-tab set.
 *
 * The input is copied, so the store owns its set; the previous snapshot keeps
 * the set it published. Unknown ids are kept as given and simply ignored by
 * `visibleRibbonTabs`.
 */
export function setHiddenIds(next: ReadonlySet<string>): void {
  publish({ ...snapshot, hiddenIds: new Set(next) });
}

/**
 * Replace the tab-strip order with a complete list of real tab ids.
 *
 * The input is copied and frozen, so the store owns its order; the previous
 * snapshot keeps the order it published. The helper ignores unknown/duplicate
 * ids and appends unlisted real tabs in registration order.
 */
export function setTabOrder(next: readonly string[]): void {
  publish({ ...snapshot, order: Object.freeze([...next]) });
}

/** Flip the large-buttons-with-text mode; the hidden set is carried over. */
export function toggleLargeButtons(): void {
  publish({ ...snapshot, largeButtonsWithText: !snapshot.largeButtonsWithText });
}

/**
 * Show or hide the CommandManager band explicitly.
 *
 * The Customize dialog's "Enable CommandManager" checkbox sets the state from
 * its checked value so it can hide the band and show it again without losing
 * the dialog. Repeating the current state publishes nothing. The tab layout
 * choices carry over unchanged, as in `toggleCommandManager`.
 */
export function setCommandManagerEnabled(enabled: boolean): void {
  if (snapshot.enabled === enabled) return;
  publish({ ...snapshot, enabled });
}

/**
 * Flip the CommandManager band visibility.
 *
 * The tab layout choices carry over unchanged, so showing the band again
 * restores the same hidden tabs, saved order and compact/large mode. This is a
 * chrome-local transition like the other display controls: no command and no
 * host payload.
 */
export function toggleCommandManager(): void {
  publish({ ...snapshot, enabled: !snapshot.enabled });
}

/** Restore the session defaults; the CommandManager reset row calls this. */
export function resetRibbonDisplayState(): void {
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
