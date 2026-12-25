// The mechanical DisplayManager's selected page: chrome-local session state.
//
// Which page (Appearances, Scenes, Shadows or Fog) the left DisplayManager
// shows is presentation state only: never stored, never sent over IPC and
// never written to the document. The heads-up Scenes row switches the left
// strip to the DisplayManager and selects the Scenes page through this store,
// so the selection has to outlive a remount of the manager body.
// `useSyncExternalStore` reads the referentially stable snapshot. No storage,
// DOM, IPC, command or React is referenced here.

import {
  DISPLAY_MANAGER_DEFAULT_TAB,
  DISPLAY_MANAGER_TABS,
} from './display-manager.ts';
import type { DisplayManagerTab } from './display-manager.ts';

/** The published DisplayManager page state. */
export interface DisplayManagerTabSnapshot {
  /** The active DisplayManager page (`appearance` by default). */
  readonly tab: DisplayManagerTab;
}

const DEFAULT_SNAPSHOT: DisplayManagerTabSnapshot = Object.freeze({ tab: DISPLAY_MANAGER_DEFAULT_TAB });

let snapshot: DisplayManagerTabSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: DisplayManagerTabSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current DisplayManager page (referentially stable until something changes). */
export function displayManagerTabSnapshot(): DisplayManagerTabSnapshot {
  return snapshot;
}

/** Subscribe to page changes; returns the unsubscribe function. */
export function subscribeDisplayManagerTab(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Select one DisplayManager page.
 *
 * An unknown page id is ignored: the strip always shows one of the four
 * declared pages. Selecting the already-active page is a no-op so subscribers
 * are not woken needlessly.
 */
export function setDisplayManagerTab(tab: DisplayManagerTab): void {
  if (!DISPLAY_MANAGER_TABS.some(entry => entry.id === tab)) return;
  if (tab === snapshot.tab) return;
  publish({ tab });
}

/** Restore the default page (Appearances); only tests reset this store. */
export function resetDisplayManagerTab(): void {
  if (snapshot.tab === DEFAULT_SNAPSHOT.tab) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
