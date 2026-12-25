// Mechanical Task Pane tab visibility and order: one versioned localStorage
// preference.
//
// The official Task Pane lets a right-click on a tab or its title open a
// Customize dialog that shows or hides tabs, and the help says those settings
// persist across restart. This build keeps that choice as a hidden set and an
// order over the eight real entries in `taskpane.ts`: every entry starts
// visible in table order, the rail renders only the visible entries in the
// stored order, and the drawer closes when its own content is hidden. Only the
// hidden ids and the entry order are persisted: the open drawer content and the
// collapsed flag stay session-only in `taskpane-ui-store.ts` and return to
// their defaults when the app closes. Not a document property, not a command,
// never sent over IPC and never written to another browser storage.
//
// One versioned key `yacr.mechanical.taskPaneTabs` holds
// `{ "version": 2, "hidden": ["..."], "order": ["..."] }`. The module hydrates
// that key safely at load: absent or blocked storage (private mode), malformed
// JSON, a mismatched version and a wrong shape all fall back to the default
// all-visible table order. A legacy version 1 payload (`{ "version": 1,
// "hidden": [...] }`) is still read: its hidden set is kept and the order
// defaults to the real table order. Unknown ids are dropped and only real
// `MECHANICAL_TASKPANE_ENTRIES` ids are written or kept. A stored order is
// accepted only when it names every real entry exactly once; a missing,
// unknown, duplicated or otherwise malformed order falls back to the real
// default order (and never discards the hidden set). A value that would hide
// every entry falls back to the default all-visible hidden set. Every storage
// access is wrapped, so a blocked or full store leaves the in-memory session
// behaviour intact and never throws.
//
// Hidden tabs never become an empty rail: hiding the last visible entry is a
// no-op that returns `false` and publishes nothing. Reordering is also a no-op
// for an unknown id, an unknown `before` target, or a move that would not change
// the order. Publication is immutable: every change publishes a new frozen
// snapshot with copied hidden and order values, so a previous snapshot keeps
// the state it published. The stored order always contains all eight real
// entries, hidden ones included, so hiding and showing a tab never loses its
// place.

import { MECHANICAL_TASKPANE_ENTRIES } from './taskpane.ts';
import type { TaskPaneEntryId } from './taskpane.ts';
import { setOpenContent, taskPaneUiSnapshot } from './taskpane-ui-store.ts';

/** The single browser-storage key for the Task Pane tab preference. */
export const TASK_PANE_TABS_STORAGE_KEY = 'yacr.mechanical.taskPaneTabs';

/** The persisted schema version written by this module. */
export const TASK_PANE_TABS_STORAGE_VERSION = 2;

/** The legacy hidden-only schema version still accepted on hydrate. */
const TASK_PANE_TABS_LEGACY_STORAGE_VERSION = 1;

/** The `Storage` surface this module needs. */
interface TaskPaneTabsStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

interface PersistedTaskPaneTabs {
  readonly version: typeof TASK_PANE_TABS_STORAGE_VERSION;
  readonly hidden: TaskPaneEntryId[];
  readonly order: TaskPaneEntryId[];
}

/** The published Task Pane tab visibility and order state. */
export interface TaskPaneTabsSnapshot {
  /** Real entry ids hidden from the rail by the customize dialog. */
  readonly hiddenIds: ReadonlySet<TaskPaneEntryId>;
  /** All eight real entry ids in the persisted rail/dialog order. */
  readonly orderIds: readonly TaskPaneEntryId[];
}

const DEFAULT_ORDER: readonly TaskPaneEntryId[] = Object.freeze(
  MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id),
);

const DEFAULT_SNAPSHOT: TaskPaneTabsSnapshot = Object.freeze({
  hiddenIds: new Set<TaskPaneEntryId>(),
  orderIds: DEFAULT_ORDER,
});

/** The values read and validated from one persisted payload. */
interface HydratedTabs {
  readonly hiddenIds: TaskPaneEntryId[];
  readonly orderIds: readonly TaskPaneEntryId[];
}

const DEFAULT_HYDRATED: HydratedTabs = {
  hiddenIds: [],
  orderIds: DEFAULT_ORDER,
};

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

function freezeOrder(order: readonly TaskPaneEntryId[]): readonly TaskPaneEntryId[] {
  return Object.freeze([...order]);
}

function isDefaultOrder(order: readonly TaskPaneEntryId[]): boolean {
  return order.length === DEFAULT_ORDER.length
    && order.every((id, index) => id === DEFAULT_ORDER[index]);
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

function parseHiddenIds(value: unknown): TaskPaneEntryId[] | null {
  if (!Array.isArray(value)) return null;
  const hiddenIds = new Set<TaskPaneEntryId>();
  for (const candidate of value) {
    if (typeof candidate === 'string' && isEntryId(candidate)) hiddenIds.add(candidate);
  }
  if (visibleEntryCount(hiddenIds) < 1) return [];
  return entryOrder(hiddenIds);
}

function parseOrderIds(value: unknown): readonly TaskPaneEntryId[] {
  if (!Array.isArray(value)) return DEFAULT_ORDER;
  const seen = new Set<TaskPaneEntryId>();
  const orderIds: TaskPaneEntryId[] = [];
  for (const candidate of value) {
    if (
      typeof candidate !== 'string'
      || !isEntryId(candidate)
      || seen.has(candidate)
    ) {
      return DEFAULT_ORDER;
    }
    seen.add(candidate);
    orderIds.push(candidate);
  }
  if (orderIds.length !== DEFAULT_ORDER.length) return DEFAULT_ORDER;
  return freezeOrder(orderIds);
}

function parsePersisted(raw: string | null): HydratedTabs {
  if (raw === null) return DEFAULT_HYDRATED;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return DEFAULT_HYDRATED;
  }
  if (typeof parsed !== 'object' || parsed === null) return DEFAULT_HYDRATED;
  const record = parsed as {
    readonly version?: unknown;
    readonly hidden?: unknown;
    readonly order?: unknown;
  };
  if (
    record.version !== TASK_PANE_TABS_STORAGE_VERSION
    && record.version !== TASK_PANE_TABS_LEGACY_STORAGE_VERSION
  ) {
    return DEFAULT_HYDRATED;
  }
  const hiddenIds = parseHiddenIds(record.hidden);
  if (hiddenIds === null) return DEFAULT_HYDRATED;
  const orderIds = record.version === TASK_PANE_TABS_STORAGE_VERSION
    ? parseOrderIds(record.order)
    : DEFAULT_ORDER;
  return { hiddenIds, orderIds };
}

function readPersistedTabs(storage: TaskPaneTabsStorage | null): HydratedTabs {
  if (storage === null) return DEFAULT_HYDRATED;
  try {
    return parsePersisted(storage.getItem(TASK_PANE_TABS_STORAGE_KEY));
  } catch {
    return DEFAULT_HYDRATED;
  }
}

function snapshotFrom(hiddenIds: readonly TaskPaneEntryId[], orderIds: readonly TaskPaneEntryId[]): TaskPaneTabsSnapshot {
  const frozenOrder = isDefaultOrder(orderIds) ? DEFAULT_ORDER : freezeOrder(orderIds);
  if (hiddenIds.length === 0 && frozenOrder === DEFAULT_ORDER) return DEFAULT_SNAPSHOT;
  return Object.freeze({ hiddenIds: new Set(hiddenIds), orderIds: frozenOrder });
}

function sameSnapshot(a: TaskPaneTabsSnapshot, b: TaskPaneTabsSnapshot): boolean {
  if (a.hiddenIds.size !== b.hiddenIds.size) return false;
  for (const id of a.hiddenIds) {
    if (!b.hiddenIds.has(id)) return false;
  }
  return a.orderIds.length === b.orderIds.length
    && a.orderIds.every((id, index) => id === b.orderIds[index]);
}

function persistState(
  hiddenIds: ReadonlySet<TaskPaneEntryId>,
  orderIds: readonly TaskPaneEntryId[],
): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    const payload: PersistedTaskPaneTabs = {
      version: TASK_PANE_TABS_STORAGE_VERSION,
      hidden: entryOrder(hiddenIds),
      order: [...orderIds],
    };
    storage.setItem(TASK_PANE_TABS_STORAGE_KEY, JSON.stringify(payload));
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedTabs(): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    storage.removeItem(TASK_PANE_TABS_STORAGE_KEY);
  } catch {
    // Same as persist: a blocked store is not an error the user must see.
  }
}

/** The current tab visibility and order state (referentially stable until a change). */
export function taskPaneTabsSnapshot(): TaskPaneTabsSnapshot {
  return snapshot;
}

/** The current full tab order (hidden entries included). */
export function taskPaneTabOrderSnapshot(): readonly TaskPaneEntryId[] {
  return snapshot.orderIds;
}

/** Subscribe to tab visibility/order changes; returns the unsubscribe function. */
export function subscribeTaskPaneTabs(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Whether one real entry is currently visible in the rail. */
export function taskPaneTabVisible(id: TaskPaneEntryId): boolean {
  return !snapshot.hiddenIds.has(id);
}

/**
 * Load the persisted hidden ids and order into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with an injected `localStorage`. Any unreadable or invalid value
 * restores the default all-visible table order; a legacy hidden-only payload
 * keeps its hidden set with the default order.
 */
export function hydrateTaskPaneTabs(): void {
  const persisted = readPersistedTabs(defaultStorage());
  const next = snapshotFrom(persisted.hiddenIds, persisted.orderIds);
  if (sameSnapshot(snapshot, next)) return;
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
 * publication, so the previous snapshot is never mutated. The stored order is
 * preserved. A real change writes the versioned preference; a blocked or full
 * store is silently ignored.
 */
export function setTaskPaneTabVisible(id: TaskPaneEntryId, visible: boolean): boolean {
  if (!isEntryId(id)) return false;
  const currentlyVisible = !snapshot.hiddenIds.has(id);
  if (currentlyVisible === visible) return false;
  if (!visible && visibleEntryCount(snapshot.hiddenIds) <= 1) return false;

  const hiddenIds = new Set(snapshot.hiddenIds);
  if (visible) hiddenIds.delete(id);
  else hiddenIds.add(id);
  persistState(hiddenIds, snapshot.orderIds);
  publish({ hiddenIds, orderIds: snapshot.orderIds });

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
 * Move one real entry before another real entry, or to the end when
 * `beforeId` is `null`.
 *
 * Returns `true` only when the order changed. An unknown id, an unknown
 * `beforeId`, `beforeId === id` and a move that leaves the order untouched all
 * return `false` and publish or write nothing. Hidden ids keep their place in
 * the stored order, and the hidden set is never changed here. The new order is
 * copied and frozen before publication, so the previous snapshot is untouched.
 */
export function moveTaskPaneTab(id: TaskPaneEntryId, beforeId: TaskPaneEntryId | null): boolean {
  if (!isEntryId(id)) return false;
  if (beforeId !== null && !isEntryId(beforeId)) return false;
  if (beforeId === id) return false;
  const current = snapshot.orderIds;
  if (!current.includes(id)) return false;

  const without = current.filter(candidate => candidate !== id);
  let insertIndex: number;
  if (beforeId === null) {
    insertIndex = without.length;
  } else {
    insertIndex = without.indexOf(beforeId);
    if (insertIndex < 0) return false;
  }
  const orderIds = [
    ...without.slice(0, insertIndex),
    id,
    ...without.slice(insertIndex),
  ];
  if (orderIds.every((candidate, index) => candidate === current[index])) return false;

  const nextOrder = freezeOrder(orderIds);
  persistState(snapshot.hiddenIds, nextOrder);
  publish({ hiddenIds: new Set(snapshot.hiddenIds), orderIds: nextOrder });
  return true;
}

/**
 * Restore all eight entries to visible in table order and clear the persisted
 * preference (test/reset seam; not called by the UI).
 */
export function resetTaskPaneTabsState(): void {
  clearPersistedTabs();
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

hydrateTaskPaneTabs();
