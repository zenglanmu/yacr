// Visibility of the mechanical left Manager Pane tabs.
//
// The Customize Manager Pane Tabs dialog edits chrome-local presentation
// state: which of the four real primary managers the left strip shows. It is
// not a document property, not a command and never sent over IPC. Only the
// hidden primary ids are remembered in one versioned `localStorage` entry
// (`yacr.mechanical.managerPaneTabs`, JSON `{version:1, hidden:[...]}`); the
// active manager has its own entry in `manager-store.ts` and is never written
// to this one. The hidden set is published as an immutable snapshot so the tray
// and the dialog stay in sync through `useSyncExternalStore`.
//
// Two invariants keep the strip usable:
//
//   * at least one primary manager stays visible — hiding the last one is
//     refused (`false`, no publish), and the dialog disables that checkbox;
//   * hiding the active primary manager immediately selects the first visible
//     primary through `setMechanicalManager`, so the strip never points at a
//     tab that is gone. Secondary managers (mates/drawing) and the Instructor
//     section are not part of this set and are never touched here.
//
// Stored data is untrusted input: unreadable JSON, another version, a missing
// or non-array `hidden` field, unknown/non-primary ids, duplicates and a
// payload that hides all four primaries all degrade safely (unknown ids are
// dropped; everything else falls back to the default of all tabs visible). A
// blocked or throwing storage never breaks the session; the in-memory state
// still works and simply is not persisted. No DOM, IPC or React is referenced
// here; the only host surface touched is `localStorage`.
import {
  MECHANICAL_MANAGER_TABS,
  isPrimaryManagerTab,
  visibleManagerTabs,
} from './manager-tabs.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
} from './manager-store.ts';

/** The single storage key owned by the Manager Pane tab visibility. */
export const MANAGER_PANE_TABS_STORAGE_KEY = 'yacr.mechanical.managerPaneTabs';

/** Bump when the stored shape changes incompatibly; other versions default. */
export const MANAGER_PANE_TABS_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface MechanicalManagerTabsStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: MechanicalManagerTabsStorage | null | undefined;

/** The published Manager Pane tab visibility. */
export interface MechanicalManagerTabsSnapshot {
  /** Primary manager ids hidden from the left strip; empty means all shown. */
  readonly hidden: ReadonlySet<string>;
}

const DEFAULT_SNAPSHOT: MechanicalManagerTabsSnapshot = Object.freeze({
  hidden: new Set<string>(),
});

let snapshot: MechanicalManagerTabsSnapshot = DEFAULT_SNAPSHOT;
let loaded = false;
const LISTENERS = new Set<() => void>();

/** The page's `localStorage`, or `null` when it is absent or blocked. */
function activeStorage(): MechanicalManagerTabsStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const storage = (globalThis as { readonly localStorage?: MechanicalManagerTabsStorage }).localStorage;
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
 * Parse a raw stored payload into the primary ids worth hiding.
 *
 * Returns `null` when the payload is absent, unreadable, another version, of
 * the wrong shape, or would hide every primary manager (the store then keeps
 * the default of all four visible). Unknown ids, secondary manager ids,
 * duplicates and non-string entries are ignored; the surviving ids come back
 * in registered strip order.
 */
export function parseManagerTabsStorage(raw: unknown): ReadonlySet<string> | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== MANAGER_PANE_TABS_STORAGE_VERSION) return null;
  if (!Array.isArray(parsed.hidden)) return null;
  const stored = new Set<string>();
  for (const entry of parsed.hidden) {
    if (typeof entry === 'string' && isPrimaryManagerTab(entry)) stored.add(entry);
  }
  const hidden = new Set(
    MECHANICAL_MANAGER_TABS.map(tab => tab.id).filter(id => stored.has(id)),
  );
  // A stored payload hiding all four is repaired to the all-visible default.
  if (hidden.size >= MECHANICAL_MANAGER_TABS.length) return null;
  return hidden;
}

function readStoredHidden(storage: MechanicalManagerTabsStorage | null): ReadonlySet<string> | null {
  if (storage === null) return null;
  try {
    return parseManagerTabsStorage(storage.getItem(MANAGER_PANE_TABS_STORAGE_KEY));
  } catch {
    return null;
  }
}

/** Serialize only the real hidden primary ids and the version. */
function serializeHidden(hidden: ReadonlySet<string>): string {
  const ids = MECHANICAL_MANAGER_TABS.map(tab => tab.id).filter(id => hidden.has(id));
  return JSON.stringify({ version: MANAGER_PANE_TABS_STORAGE_VERSION, hidden: ids });
}

function persistHidden(hidden: ReadonlySet<string>): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(MANAGER_PANE_TABS_STORAGE_KEY, serializeHidden(hidden));
  } catch {
    // Quota/private mode: keep the in-memory state, skip persistence.
  }
}

function clearPersisted(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(MANAGER_PANE_TABS_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/** Read the stored hidden set once per launch, before any caller observes it. */
function ensureLoaded(): void {
  if (loaded) return;
  loaded = true;
  const stored = readStoredHidden(activeStorage());
  if (stored !== null && stored.size > 0) {
    snapshot = Object.freeze({ hidden: stored });
  }
}

function publish(next: MechanicalManagerTabsSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current visibility snapshot (stable until it changes). */
export function managerTabsSnapshot(): MechanicalManagerTabsSnapshot {
  ensureLoaded();
  return snapshot;
}

/** Subscribe to visibility changes; returns the unsubscribe function. */
export function subscribeManagerTabs(listener: () => void): () => void {
  ensureLoaded();
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Whether one real primary manager tab is currently shown.
 *
 * Unknown ids (secondary managers, panel ids) are never customizable here and
 * therefore report `false`.
 */
export function managerTabVisible(id: string): boolean {
  ensureLoaded();
  return isPrimaryManagerTab(id) && !snapshot.hidden.has(id);
}

/**
 * Show or hide one real primary manager tab.
 *
 * Returns `true` only when the visibility changed. An unknown id, a request
 * that matches the current state and hiding the last visible tab are all
 * refused no-ops returning `false` without publishing, notifying listeners or
 * writing storage.
 *
 * Hiding the currently active primary manager switches the strip to the first
 * still-visible primary manager in registered order, so the active selection
 * never names a hidden tab. That switch goes through `setMechanicalManager`, so
 * the active store persists the new selection in its own entry.
 */
export function setManagerTabVisible(id: string, visible: boolean): boolean {
  ensureLoaded();
  if (!isPrimaryManagerTab(id)) return false;
  const hidden = snapshot.hidden;
  const visibleNow = !hidden.has(id);
  if (visibleNow === visible) return false;
  if (!visible && visibleManagerTabs(hidden).length <= 1) return false;
  const nextHidden = new Set(hidden);
  if (visible) nextHidden.delete(id);
  else nextHidden.add(id);
  const activeWasHidden = !visible && mechanicalManagerSnapshot().active === id;
  publish({ hidden: nextHidden });
  persistHidden(nextHidden);
  if (activeWasHidden) {
    const next = visibleManagerTabs(nextHidden)[0];
    if (next !== undefined) setMechanicalManager(next.id);
  }
  return true;
}

/**
 * Flip one primary manager tab's visibility.
 *
 * Delegates the last-visible guard to `setManagerTabVisible`, so toggling the
 * only visible tab returns `false` and changes nothing.
 */
export function toggleManagerTab(id: string): boolean {
  return setManagerTabVisible(id, !managerTabVisible(id));
}

/**
 * Restore the default: every primary manager shown and the stored entry
 * removed. Active selection stays. Publishing happens only when the hidden
 * set actually changed; clearing the key happens either way.
 */
export function resetManagerTabs(): void {
  ensureLoaded();
  clearPersisted();
  if (snapshot.hidden.size === 0) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/** The four real primary manager ids, in strip order (for callers/tests). */
export function primaryManagerTabIds(): readonly string[] {
  return MECHANICAL_MANAGER_TABS.map(tab => tab.id);
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setManagerTabsStorageForTests(
  storage: MechanicalManagerTabsStorage | null | undefined,
): void {
  storageOverride = storage;
  loaded = false;
  snapshot = DEFAULT_SNAPSHOT;
}

/** Test hook: re-read the active storage as a fresh launch would (no notification). */
export function reloadManagerTabsForTests(): void {
  loaded = false;
  snapshot = DEFAULT_SNAPSHOT;
  ensureLoaded();
}
