// Mechanical Task Pane tab visibility: one versioned localStorage preference.
//
// The official Task Pane lets a right-click on a tab or its title open a
// Customize dialog that shows or hides tabs, and the help says those settings
// persist across restart. This build keeps that choice as a hidden set over the
// eight real entries in `taskpane.ts`: every entry starts visible, the rail
// renders only the visible entries, and the drawer closes when its own content
// is hidden. Only the hidden ids are persisted: the open drawer content and the
// collapsed flag stay session-only in `taskpane-ui-store.ts` and return to
// their defaults when the app closes. Not a document property, not a command,
// never sent over IPC and never written to another browser storage.
//
// One versioned key `yacr.mechanical.taskPaneTabs` holds
// `{ "version": 1, "hidden": ["…"] }`. The module hydrates that key safely at
// load: absent or blocked storage (private mode), malformed JSON, a mismatched
// version, a wrong shape, unknown ids and a value that would hide every entry
// all fall back to the default all-visible state; unknown ids are dropped and
// only real `MECHANICAL_TASKPANE_ENTRIES` ids are written or kept. Every storage
// access is wrapped, so a blocked or full store leaves the in-memory session
// behaviour intact and never throws.
//
// Hidden tabs never become an empty rail: hiding the last visible entry is a
// no-op that returns `false` and publishes nothing. Publication is immutable:
// every change publishes a new frozen snapshot with a copied hidden set, so a
// previous snapshot keeps the state it published.

import { MECHANICAL_TASKPANE_ENTRIES } from './taskpane.ts';
import type { TaskPaneEntryId } from './taskpane.ts';
import { setOpenContent, taskPaneUiSnapshot } from './taskpane-ui-store.ts';

/** The single browser-storage key for the Task Pane tab visibility preference. */
export const TASK_PANE_TABS_STORAGE_KEY = 'yacr.mechanical.taskPaneTabs';

/** The persisted schema version; any other version is ignored on hydrate. */
export const TASK_PANE_TABS_STORAGE_VERSION = 1;

/** The `Storage` surface this module needs. */
interface TaskPaneTabsStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

interface PersistedTaskPaneTabs {
  readonly version: typeof TASK_PANE_TABS_STORAGE_VERSION;
  readonly hidden: TaskPaneEntryId[];
}

/** The published Task Pane tab visibility state. */
export interface TaskPaneTabsSnapshot {
  /** Real entry ids hidden from the rail by the customize dialog. */
  readonly hiddenIds: ReadonlySet<TaskPaneEntryId>;
}

const DEFAULT_SNAPSHOT: TaskPaneTabsSnapshot = Object.freeze({
  hiddenIds: new Set<TaskPaneEntryId>(),
});

let snapshot: TaskPaneTabsSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: TaskPaneTabsSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

function isEntryId(id: string): id is TaskPaneEntryId {
  return MECHANICAL_TASKPANE_ENTRIES.some(entry => entry.id === id);
}

function visibleEntryCount(hiddenIds: ReadonlySet<TaskPaneEntryId>): number {
  return MECHANICAL_TASKPANE_ENTRIES.filter(entry => !hiddenIds.has(entry.id)).length;
}

function entryOrder(hiddenIds: ReadonlySet<TaskPaneEntryId>): TaskPaneEntryId[] {
  return MECHANICAL_TASKPANE_ENTRIES.filter(entry => hiddenIds.has(entry.id)).map(entry => entry.id);
}

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function defaultStorage(): TaskPaneTabsStorage | null {
  try {
    const storage = (globalThis as { readonly localStorage?: TaskPaneTabsStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

function parseHiddenIds(raw: string | null): TaskPaneEntryId[] {
  if (raw === null) return [];
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return [];
  }
  if (typeof parsed !== 'object' || parsed === null) return [];
  const record = parsed as { readonly version?: unknown; readonly hidden?: unknown };
  if (record.version !== TASK_PANE_TABS_STORAGE_VERSION) return [];
  if (!Array.isArray(record.hidden)) return [];
  const hiddenIds = new Set<TaskPaneEntryId>();
  for (const candidate of record.hidden) {
    if (typeof candidate === 'string' && isEntryId(candidate)) hiddenIds.add(candidate);
  }
  if (visibleEntryCount(hiddenIds) < 1) return [];
  return entryOrder(hiddenIds);
}

function readHiddenIds(storage: TaskPaneTabsStorage | null): TaskPaneEntryId[] {
  if (storage === null) return [];
  try {
    return parseHiddenIds(storage.getItem(TASK_PANE_TABS_STORAGE_KEY));
  } catch {
    return [];
  }
}

function snapshotFrom(hiddenIds: readonly TaskPaneEntryId[]): TaskPaneTabsSnapshot {
  if (hiddenIds.length === 0) return DEFAULT_SNAPSHOT;
  return Object.freeze({ hiddenIds: new Set(hiddenIds) });
}

function persistHiddenIds(hiddenIds: ReadonlySet<TaskPaneEntryId>): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    const payload: PersistedTaskPaneTabs = {
      version: TASK_PANE_TABS_STORAGE_VERSION,
      hidden: entryOrder(hiddenIds),
    };
    storage.setItem(TASK_PANE_TABS_STORAGE_KEY, JSON.stringify(payload));
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedHiddenIds(): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    storage.removeItem(TASK_PANE_TABS_STORAGE_KEY);
  } catch {
    // Same as persist: a blocked store is not an error the user must see.
  }
}

/** The current tab visibility state (referentially stable until a change). */
export function taskPaneTabsSnapshot(): TaskPaneTabsSnapshot {
  return snapshot;
}

/** Subscribe to tab visibility changes; returns the unsubscribe function. */
export function subscribeTaskPaneTabs(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Whether one real entry is currently visible in the rail. */
export function taskPaneTabVisible(id: TaskPaneEntryId): boolean {
  return !snapshot.hiddenIds.has(id);
}

/**
 * Load the persisted hidden ids into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with an injected `localStorage`. Any unreadable or invalid value
 * restores the default all-visible state.
 */
export function hydrateTaskPaneTabs(): void {
  const next = snapshotFrom(readHiddenIds(defaultStorage()));
  if (next === snapshot) return;
  publish(next);
}

/**
 * Show or hide one real entry.
 *
 * Returns `true` only when the state changed. An unknown id, a repeat of the
 * current visibility and hiding the last visible entry all return `false` and
 * publish nothing; the rail can never become empty. Hiding a content entry
 * that is currently open in the drawer closes the drawer through the existing
 * `setOpenContent(null)` session transition. The hidden set is copied before
 * publication, so the previous snapshot is never mutated. A real change writes
 * the versioned preference; a blocked or full store is silently ignored.
 */
export function setTaskPaneTabVisible(id: TaskPaneEntryId, visible: boolean): boolean {
  if (!isEntryId(id)) return false;
  const currentlyVisible = !snapshot.hiddenIds.has(id);
  if (currentlyVisible === visible) return false;
  if (!visible && visibleEntryCount(snapshot.hiddenIds) <= 1) return false;

  const hiddenIds = new Set(snapshot.hiddenIds);
  if (visible) hiddenIds.delete(id);
  else hiddenIds.add(id);
  persistHiddenIds(hiddenIds);
  publish({ hiddenIds });

  if (!visible) {
    const entry = MECHANICAL_TASKPANE_ENTRIES.find(candidate => candidate.id === id);
    if (
      entry !== undefined
      && entry.kind === 'content'
      && taskPaneUiSnapshot().openContent === entry.content
    ) {
      setOpenContent(null);
    }
  }
  return true;
}

/** Flip one real entry's visibility; the last-visible guard still applies. */
export function toggleTaskPaneTabVisible(id: TaskPaneEntryId): boolean {
  return setTaskPaneTabVisible(id, !taskPaneTabVisible(id));
}

/**
 * Restore all eight entries to visible and clear the persisted preference
 * (test/reset seam; not called by the UI).
 */
export function resetTaskPaneTabsState(): void {
  clearPersistedHiddenIds();
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

hydrateTaskPaneTabs();
