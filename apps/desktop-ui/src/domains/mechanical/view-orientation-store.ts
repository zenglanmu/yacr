// Mechanical View Orientation dialog open state: chrome-local session state.
//
// The View menu row, the shell's `viewOrientation` action, the dialog and the
// tests read and change the same flag. It is presentation state only: not a
// document property, not a standard-view request, never persisted to browser
// storage and never sent over IPC. Closing the app drops the state and the
// default (`false`) returns. Publication is immutable: every change publishes a
// new frozen snapshot. No storage, DOM, IPC, command or React is referenced here.

/** The published View Orientation dialog presentation state. */
export interface ViewOrientationSnapshot {
  /** Whether the mechanical View Orientation dialog is open. */
  readonly open: boolean;
}

const DEFAULT_SNAPSHOT: ViewOrientationSnapshot = Object.freeze({ open: false });

let snapshot: ViewOrientationSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: ViewOrientationSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current dialog state (referentially stable until something changes). */
export function viewOrientationSnapshot(): ViewOrientationSnapshot {
  return snapshot;
}

/** Subscribe to open-state changes; returns the unsubscribe function. */
export function subscribeViewOrientation(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Open the View Orientation dialog; repeating the open does not notify. */
export function openViewOrientation(): void {
  if (snapshot.open) return;
  publish({ open: true });
}

/** Close the View Orientation dialog; closing it again does not notify. */
export function closeViewOrientation(): void {
  if (!snapshot.open) return;
  publish({ open: false });
}

/** Flip the dialog open state. */
export function toggleViewOrientation(): void {
  publish({ open: !snapshot.open });
}

/** Restore the session default (`false`); only tests reset this store. */
export function resetViewOrientation(): void {
  if (!snapshot.open) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
