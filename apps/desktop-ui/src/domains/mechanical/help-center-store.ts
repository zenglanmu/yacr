// Mechanical Help Center open state: chrome-local session state.
//
// The Help menu row, the shell's `helpCenter` action, the window and the tests
// all read and change the same flag. It is presentation state only: not a
// document property, not a command, never persisted to browser storage and
// never sent over IPC. Closing the app drops the state and the default
// (`false`) returns. Publication is immutable: every change publishes a new
// frozen snapshot. No storage, DOM, IPC, command or React is referenced here.

/** The published Help Center presentation state. */
export interface HelpCenterSnapshot {
  /** Whether the mechanical Help Center window is open. */
  readonly open: boolean;
}

const DEFAULT_SNAPSHOT: HelpCenterSnapshot = Object.freeze({ open: false });

let snapshot: HelpCenterSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: HelpCenterSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current Help Center state (referentially stable until something changes). */
export function helpCenterSnapshot(): HelpCenterSnapshot {
  return snapshot;
}

/** Subscribe to open-state changes; returns the unsubscribe function. */
export function subscribeHelpCenter(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Open the Help Center; repeating the open does not notify. */
export function openHelpCenter(): void {
  if (snapshot.open) return;
  publish({ open: true });
}

/** Close the Help Center; closing an already closed window does not notify. */
export function closeHelpCenter(): void {
  if (!snapshot.open) return;
  publish({ open: false });
}

/** Flip the Help Center open state. */
export function toggleHelpCenter(): void {
  publish({ open: !snapshot.open });
}

/** Restore the session default (`false`); only tests reset this store. */
export function resetHelpCenter(): void {
  if (!snapshot.open) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
