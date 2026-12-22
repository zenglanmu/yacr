// Open/closed flag for the concept profile's Preferences window.
//
// `panel-actions.ts` maps the Window > Preferences action token to
// `openConceptPreferencesDialog`; `ConceptPreferencesDialog` subscribes and
// renders the window itself. Plain module state (no React) so a menu row and a
// store test can drive the same transition without a DOM.

const LISTENERS = new Set<() => void>();
let preferencesOpen = false;

function publish(next: boolean): void {
  if (preferencesOpen === next) return;
  preferencesOpen = next;
  for (const listener of [...LISTENERS]) listener();
}

/** Whether the Preferences window is currently shown. */
export function conceptPreferencesDialogOpen(): boolean {
  return preferencesOpen;
}

/** Subscribe to open/close changes; returns the unsubscribe function. */
export function subscribeConceptPreferencesDialog(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Open the Preferences window; already open is a no-op. */
export function openConceptPreferencesDialog(): void {
  publish(true);
}

/** Close the Preferences window; already closed is a no-op. */
export function closeConceptPreferencesDialog(): void {
  publish(false);
}
