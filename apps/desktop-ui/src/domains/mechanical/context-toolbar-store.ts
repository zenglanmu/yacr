// Mechanical context toolbar preferences: chrome-local session state.
//
// The mechanical context toolbars (the selection toolbar beside the
// breadcrumbs and the selected FeatureManager row's floating toolbar) honor
// one real preference, the reference's `Show on selection` option: whether
// those toolbars are shown while an object/feature is selected. The
// CommandManager Customize dialog reads and writes this store through its
// `Context Toolbar` section.
//
// This is presentation state only: not a document property, not a command,
// never persisted to browser storage and never sent over IPC. Closing the app
// drops the state and the default (`true`) returns. Publication is immutable:
// every change publishes a new frozen snapshot, and the default snapshot is
// frozen too. No storage, DOM, IPC, command or React code is referenced here.

/** The published context toolbar preference. */
export interface ContextToolbarSnapshot {
  /** Whether both mechanical context toolbars are shown on selection (default true). */
  readonly showOnSelection: boolean;
}

const DEFAULT_SNAPSHOT: ContextToolbarSnapshot = Object.freeze({ showOnSelection: true });

let snapshot: ContextToolbarSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: ContextToolbarSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current preference state (referentially stable until something changes). */
export function contextToolbarSnapshot(): ContextToolbarSnapshot {
  return snapshot;
}

/** Subscribe to preference changes; returns the unsubscribe function. */
export function subscribeContextToolbar(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Show or hide the mechanical context toolbars on selection.
 *
 * The Customize dialog's `Show context toolbar on selection` checkbox sets the
 * state from its checked value. Repeating the current state publishes nothing.
 * A hidden context toolbar leaves the breadcrumbs trail, the FeatureManager
 * tree selection, its right-click menu and the More menu untouched.
 */
export function setShowOnSelection(showOnSelection: boolean): void {
  if (snapshot.showOnSelection === showOnSelection) return;
  publish({ showOnSelection });
}

/** Restore the session default (`true`); only tests reset this store. */
export function resetContextToolbar(): void {
  if (snapshot.showOnSelection === DEFAULT_SNAPSHOT.showOnSelection) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
