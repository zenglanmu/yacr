// Mechanical context toolbar preferences: chrome-local session state.
//
// The mechanical context toolbars (the selection toolbar beside the
// breadcrumbs and the selected FeatureManager row's floating toolbar) honor
// one real preference, the reference's `Show on selection` option: whether
// those toolbars are shown while an object/feature is selected. The selection
// toolbar's Quick Configurations control honors a second real preference,
// `Show quick configurations`: whether that control (and its menu) is shown
// inside the selection context toolbar. The CommandManager Customize dialog
// reads and writes both through its `Context Toolbar` section.
//
// This is presentation state only: not a document property, not a command,
// never persisted to browser storage and never sent over IPC. Closing the app
// drops the state and both defaults (`true`) return. Publication is immutable:
// every change publishes a new frozen snapshot, and the default snapshot is
// frozen too. No storage, DOM, IPC, command or React code is referenced here.

/** The published context toolbar preferences. */
export interface ContextToolbarSnapshot {
  /** Whether both mechanical context toolbars are shown on selection (default true). */
  readonly showOnSelection: boolean;
  /** Whether the selection toolbar shows the Quick Configurations control (default true). */
  readonly showQuickConfigurations: boolean;
}

const DEFAULT_SNAPSHOT: ContextToolbarSnapshot = Object.freeze({
  showOnSelection: true,
  showQuickConfigurations: true,
});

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
 * tree selection, its right-click menu and the More menu untouched. The Quick
 * Configurations preference is preserved.
 */
export function setShowOnSelection(showOnSelection: boolean): void {
  if (snapshot.showOnSelection === showOnSelection) return;
  publish({ ...snapshot, showOnSelection });
}

/**
 * Show or hide the selection toolbar's Quick Configurations control.
 *
 * The Customize dialog's `Show quick configurations` checkbox sets the state
 * from its checked value. Repeating the current state publishes nothing. A
 * hidden control keeps the rest of the selection toolbar intact, and the
 * `Show on selection` preference is preserved.
 */
export function setShowQuickConfigurations(showQuickConfigurations: boolean): void {
  if (snapshot.showQuickConfigurations === showQuickConfigurations) return;
  publish({ ...snapshot, showQuickConfigurations });
}

/** Restore both session defaults (`true`); only tests reset this store. */
export function resetContextToolbar(): void {
  if (
    snapshot.showOnSelection === DEFAULT_SNAPSHOT.showOnSelection
    && snapshot.showQuickConfigurations === DEFAULT_SNAPSHOT.showQuickConfigurations
  ) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
