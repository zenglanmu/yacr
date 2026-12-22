// Open/closed flag for the concept Help Center window.
//
// Plain module state with no React dependency: the Help menu row, the window
// and the tests all read and change the same flag. Opening an open window and
// closing a closed one are no-ops that do not notify.
const LISTENERS = new Set<() => void>();
let windowOpen = false;

function publish(next: boolean): void {
  if (windowOpen === next) return;
  windowOpen = next;
  for (const listener of [...LISTENERS]) listener();
}

/** Whether the Help Center window is currently shown. */
export function conceptHelpDialogOpen(): boolean {
  return windowOpen;
}

/** Subscribe to open/close changes; returns the unsubscribe function. */
export function subscribeConceptHelpDialog(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Open the Help Center window; already open is a no-op. */
export function openConceptHelpDialog(): void {
  publish(true);
}

/** Close the Help Center window; already closed is a no-op. */
export function closeConceptHelpDialog(): void {
  publish(false);
}
