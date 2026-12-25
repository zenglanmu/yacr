// Mechanical Task Pane pin state: chrome-local session state.
//
// The official Task Pane is pinned by default: it stays open (and clicking the
// graphics area does not collapse it). Unpinning lets a click on the drawing
// background collapse the pane through the existing collapsed transition. The
// pin itself is presentation state: not a document property, not a command,
// never persisted to browser storage and never sent over IPC. Closing the app
// drops the state and the default pinned=true returns.
//
// Publication is immutable: every change publishes a new frozen snapshot. No
// storage, DOM, IPC, command or React is referenced here.

/** The published Task Pane pin state. */
export interface TaskPanePinSnapshot {
  /** Whether the Task Pane stays open regardless of clicks on the canvas. */
  readonly pinned: boolean;
}

const DEFAULT_SNAPSHOT: TaskPanePinSnapshot = Object.freeze({
  pinned: true,
});

let snapshot: TaskPanePinSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: TaskPanePinSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current Task Pane pin state (referentially stable until a change). */
export function taskPanePinSnapshot(): TaskPanePinSnapshot {
  return snapshot;
}

/** Subscribe to pin-state changes; returns the unsubscribe function. */
export function subscribeTaskPanePin(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Set the pinned state.
 *
 * Returns `true` only when the state changed; a repeated value publishes
 * nothing and notifies nobody.
 */
export function setPinned(pinned: boolean): boolean {
  if (snapshot.pinned === pinned) return false;
  publish({ pinned });
  return true;
}

/** Flip the pinned state; returns `true` when it changed. */
export function togglePinned(): boolean {
  return setPinned(!snapshot.pinned);
}

/** Restore the session default pinned=true (test/reset seam; not called by the UI). */
export function resetTaskPanePinState(): void {
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
