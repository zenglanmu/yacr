// The mechanical DisplayManager's selected page: chrome-local persisted UI state.
//
// Which page (Appearances, Decals, Lights, Cameras, Scenes, Shadows or Fog) the
// left DisplayManager shows is presentation state only: never sent over IPC
// and never written to the document. It is remembered in one versioned
// `localStorage` entry
// (`yacr.mechanical.displayPage`, JSON `{version:1,tab:'...'}`) so a restart
// reopens the same DisplayManager page, mirroring the other mechanical manager
// preferences. The active manager tab has its own entry in `manager-store.ts`;
// this key never carries it and that store never writes this one. The heads-up
// Scenes row switches the left strip to the DisplayManager and selects the
// Scenes page through this store, so the selection has to outlive a remount of
// the manager body.
//
// The module hydrates that key safely at load: absent or blocked storage, bad
// JSON, another version, a non-string or unknown `tab` value all fall back to
// `appearance` without writing storage. Hiding the manager, switching the
// domain or having no document never clears the entry — only a real `reset`
// removes it. `useSyncExternalStore` reads the referentially stable snapshot.
// No DOM, IPC, command or React is referenced here; the only host surface
// touched is `localStorage`.

import {
  DISPLAY_MANAGER_DEFAULT_TAB,
  DISPLAY_MANAGER_TABS,
} from './display-manager.ts';
import type { DisplayManagerTab } from './display-manager.ts';

/** The single storage key owned by the DisplayManager page selection. */
export const DISPLAY_MANAGER_PAGE_STORAGE_KEY = 'yacr.mechanical.displayPage';

/** Bump when the stored shape changes; other versions default to appearance. */
export const DISPLAY_MANAGER_PAGE_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface DisplayManagerTabStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: DisplayManagerTabStorage | null | undefined;

/** The published DisplayManager page state. */
export interface DisplayManagerTabSnapshot {
  /** The active DisplayManager page (`appearance` by default). */
  readonly tab: DisplayManagerTab;
}

const DEFAULT_SNAPSHOT: DisplayManagerTabSnapshot = Object.freeze({ tab: DISPLAY_MANAGER_DEFAULT_TAB });

let snapshot: DisplayManagerTabSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

/** The page's `localStorage`, or `null` when it is absent or blocked. */
function activeStorage(): DisplayManagerTabStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const storage = (globalThis as { readonly localStorage?: DisplayManagerTabStorage }).localStorage;
    return storage ?? null;
  } catch {
    // Private modes may throw on property access: no persisted state.
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * Parse a raw stored payload into a real DisplayManager page id.
 *
 * Returns `null` when the payload is absent, unreadable, another version, of
 * the wrong shape or names a page no display manager can select (the store
 * then keeps the default `appearance`). Hydration never writes back.
 */
export function parseDisplayManagerTabStorage(raw: unknown): DisplayManagerTab | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== DISPLAY_MANAGER_PAGE_STORAGE_VERSION) return null;
  const tab = parsed.tab;
  if (typeof tab !== 'string') return null;
  const known = DISPLAY_MANAGER_TABS.find(entry => entry.id === tab);
  return known === undefined ? null : known.id;
}

function readStoredTab(storage: DisplayManagerTabStorage | null): DisplayManagerTab | null {
  if (storage === null) return null;
  try {
    return parseDisplayManagerTabStorage(storage.getItem(DISPLAY_MANAGER_PAGE_STORAGE_KEY));
  } catch {
    return null;
  }
}

/** Serialize only the version and the selected page id. */
function serializeTab(tab: DisplayManagerTab): string {
  return JSON.stringify({ version: DISPLAY_MANAGER_PAGE_STORAGE_VERSION, tab });
}

function persistTab(tab: DisplayManagerTab): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(DISPLAY_MANAGER_PAGE_STORAGE_KEY, serializeTab(tab));
  } catch {
    // Quota/private mode: keep the in-memory state, skip persistence.
  }
}

function clearPersisted(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(DISPLAY_MANAGER_PAGE_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/**
 * Load the persisted page into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. An absent or invalid value falls back to
 * `appearance` without writing or removing storage.
 */
export function hydrateDisplayManagerTab(): void {
  const stored = readStoredTab(activeStorage());
  const tab = stored === null ? DISPLAY_MANAGER_DEFAULT_TAB : stored;
  if (tab === snapshot.tab) return;
  snapshot = Object.freeze({ tab });
}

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
 * An unknown page id is ignored: the strip always shows one of the seven
 * declared pages. Selecting the already-active page is a no-op so subscribers
 * are not woken needlessly and storage is not written again. A real change
 * writes the single versioned entry and then notifies subscribers; a blocked
 * or full storage keeps the in-memory change.
 */
export function setDisplayManagerTab(tab: DisplayManagerTab): void {
  if (!DISPLAY_MANAGER_TABS.some(entry => entry.id === tab)) return;
  if (tab === snapshot.tab) return;
  persistTab(tab);
  publish({ tab });
}

/**
 * Restore the default page (Appearances) and remove the stored entry.
 *
 * Clearing happens even when the session is already at the default (stale
 * entries are removed); listeners are notified only when the page changed.
 */
export function resetDisplayManagerTab(): void {
  clearPersisted();
  if (snapshot.tab === DEFAULT_SNAPSHOT.tab) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setDisplayManagerTabStorageForTests(
  storage: DisplayManagerTabStorage | null | undefined,
): void {
  storageOverride = storage;
  snapshot = DEFAULT_SNAPSHOT;
  hydrateDisplayManagerTab();
}

/** Test hook: re-read the active storage as a fresh launch would (no notification). */
export function reloadDisplayManagerTabForTests(): void {
  snapshot = DEFAULT_SNAPSHOT;
  hydrateDisplayManagerTab();
}

hydrateDisplayManagerTab();
