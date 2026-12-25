// Mechanical heads-up view toolbar visibility: chrome-local session state.
//
// The View menu's Show/Hide View Toolbar row — the official "View (Heads-Up)"
// overall switch — owns one session-only choice: whether the floating heads-up
// view toolbar is shown. It is presentation state: not a document property, not
// a command, never persisted to browser storage and never sent over IPC.
// Closing the app drops the state and the default (visible) returns. This is
// the one shared store the floating toolbar and the View menu read through
// `useSyncExternalStore`; the internal rows, dropdown menus, open-menu
// suppression and the Confirmation Corner keep their own state and are
// untouched by this flag.
//
// Publication is immutable: every change publishes a new frozen snapshot. No
// storage, DOM, IPC, command or React is referenced here.

/** The published heads-up toolbar visibility state. */
export interface HeadsUpVisibleSnapshot {
  /** Whether the mechanical heads-up view toolbar is shown (default true). */
  readonly visible: boolean;
}

const DEFAULT_SNAPSHOT: HeadsUpVisibleSnapshot = Object.freeze({ visible: true });

let snapshot: HeadsUpVisibleSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: HeadsUpVisibleSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current heads-up toolbar visibility state (stable until it changes). */
export function headsupVisibleSnapshot(): HeadsUpVisibleSnapshot {
  return snapshot;
}

/**
 * The toolbar visibility as a bare boolean for `useSyncExternalStore`.
 *
 * The published snapshot is an object (`{ visible }`), so passing the snapshot
 * itself into a truthiness gate stays true when `visible` is false. This
 * selector returns the primitive instead; the floating toolbar reads the
 * boolean, while the menu's checkmark still reads
 * `headsupVisibleSnapshot().visible`.
 */
export function headsupToolbarVisible(): boolean {
  return snapshot.visible;
}

/** Subscribe to heads-up toolbar visibility changes; returns the unsubscribe function. */
export function subscribeHeadsUpVisible(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Show or hide the heads-up view toolbar explicitly.
 *
 * Repeating the current state publishes nothing. Showing the toolbar again
 * restores the same 13 rows; hiding it changes no row, menu or layout.
 */
export function setHeadsUpVisible(visible: boolean): void {
  if (snapshot.visible === visible) return;
  publish({ visible });
}

/**
 * Flip the heads-up view toolbar visibility.
 *
 * Chrome-local like the Task Pane and CommandManager toggles: no CAD command,
 * no IPC payload and no storage.
 */
export function toggleHeadsUpVisible(): void {
  publish({ visible: !snapshot.visible });
}

/** Restore the session default (visible); test/reset seam, not called by the UI. */
export function resetHeadsUpVisibleState(): void {
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
