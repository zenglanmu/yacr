// CommandManager display preferences: chrome-local session state.
//
// The mechanical CommandManager's right-click menu owns two session-only
// choices: which tabs are hidden and whether large buttons show their text.
// Both are presentation state: not a document property, not a command, never
// persisted to browser storage and never sent over IPC. The band used to keep
// them in component state, so switching domain or remounting the band reset
// them mid-session. This module is the one shared store the band reads through
// `useSyncExternalStore`; closing the app drops the state and the defaults
// return.
//
// Publication is immutable: every change publishes a new frozen snapshot, and
// `setHiddenIds` copies its input so a caller cannot mutate the published set.
// No storage, DOM or IPC is referenced here.

/** The published CommandManager display state. */
export interface RibbonDisplaySnapshot {
  /** Tabs hidden from the strip by the session Tabs menu. */
  readonly hiddenIds: ReadonlySet<string>;
  /** Whether large buttons show their label under the glyph (default true). */
  readonly largeButtonsWithText: boolean;
}

const DEFAULT_SNAPSHOT: RibbonDisplaySnapshot = Object.freeze({
  hiddenIds: new Set<string>(),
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

/** Flip the large-buttons-with-text mode; the hidden set is carried over. */
export function toggleLargeButtons(): void {
  publish({ ...snapshot, largeButtonsWithText: !snapshot.largeButtonsWithText });
}

/** Restore the session defaults (test/reset seam; not called by the UI). */
export function resetRibbonDisplayState(): void {
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
