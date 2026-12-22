// Open/closed flags for the concept profile's chrome-local dialogs.
//
// `shell-value.ts` routes a shell action through `PANEL_ACTIONS`, which calls
// these setters; `ConceptDialogs` subscribes and renders the matching window.
// Keeping the flags here (plain module state, no React) lets a menu row and a
// test open the same dialog without a DOM.

const LISTENERS = new Set<() => void>();
let toolbarsOpen = false;

function publish(next: boolean): void {
  if (toolbarsOpen === next) return;
  toolbarsOpen = next;
  for (const listener of [...LISTENERS]) listener();
}

/** Whether the Toolbars window is currently shown. */
export function conceptToolbarsDialogOpen(): boolean {
  return toolbarsOpen;
}

/** Subscribe to open/close changes; returns the unsubscribe function. */
export function subscribeConceptToolbarsDialog(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Open the Toolbars window; already open is a no-op. */
export function openConceptToolbarsDialog(): void {
  publish(true);
}

/** Close the Toolbars window; already closed is a success without a notify. */
export function closeConceptToolbarsDialog(): void {
  publish(false);
}
