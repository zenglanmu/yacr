// Open/closed flag for the concept profile's Model Info window.
//
// Plain module state with no React dependency: the status-bar entry, the window
// component and the tests all read and change the same flag. Opening an already
// open window (and closing an already closed one) does not notify.

const LISTENERS = new Set<() => void>();
let windowOpen = false;

function publish(next: boolean): void {
  if (windowOpen === next) return;
  windowOpen = next;
  for (const listener of [...LISTENERS]) listener();
}

/** Whether the Model Info window is currently shown. */
export function conceptModelInfoDialogOpen(): boolean {
  return windowOpen;
}

/** Subscribe to open/close changes; returns the unsubscribe function. */
export function subscribeConceptModelInfoDialog(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Open the Model Info window; already open is a no-op. */
export function openConceptModelInfoDialog(): void {
  publish(true);
}

/** Close the Model Info window; already closed is a no-op. */
export function closeConceptModelInfoDialog(): void {
  publish(false);
}
