// Session-only placement of the options bar.
//
// "Dock at Bottom" is a chrome preference of the running session, not a document
// property and not a disk setting: the store is one in-memory value with
// subscribers (the two mount points read it through `useSyncExternalStore`).
// Reloading the application returns to the default `belowRibbon` position. No
// IPC, storage or document write exists here.
import { nextOptionsBarPlacement } from './options-bar-model.ts';
import type { OptionsBarPlacement } from './options-bar-model.ts';

let placement: OptionsBarPlacement = 'belowRibbon';
const listeners = new Set<() => void>();

/** The current placement (the `useSyncExternalStore` snapshot). */
export function optionsBarPlacement(): OptionsBarPlacement {
  return placement;
}

/** Subscribe to placement changes; returns the unsubscribe function. */
export function subscribeOptionsBarPlacement(listener: () => void): () => void {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

/** Move the strip to one placement (a no-op when it is already there). */
export function setOptionsBarPlacement(next: OptionsBarPlacement): void {
  if (next === placement) return;
  placement = next;
  for (const listener of [...listeners]) listener();
}

/** Flip between below the ribbon and above the status bar. */
export function toggleOptionsBarPlacement(): OptionsBarPlacement {
  setOptionsBarPlacement(nextOptionsBarPlacement(placement));
  return placement;
}

/** Test seam: return the session preference to its default. */
export function resetOptionsBarPlacement(): void {
  setOptionsBarPlacement('belowRibbon');
}
