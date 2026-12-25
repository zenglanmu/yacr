// Visibility and order of the mechanical left Manager Pane tabs.
//
// The Customize Manager Pane Tabs dialog edits which of the four real primary
// managers the left strip shows, and dragging a primary tab in the strip moves
// it before another primary (or to the end). Both are chrome-local presentation
// state: not a document property, not a command and never sent over IPC. The
// hidden primary ids and the full primary order are remembered in one
// versioned `localStorage` entry (`yacr.mechanical.managerPaneTabs`, JSON
// `{version:2, hidden:[...], order:[...]}`); the active manager has its own
// entry in `manager-store.ts` and is never written to this one. The snapshot is
// published and frozen so the tray and the dialog stay in sync through
// `useSyncExternalStore`.
//
// Two invariants keep the strip usable:
//
//   * at least one primary manager stays visible — hiding the last one is
//     refused (`false`, no publish), and the dialog disables that checkbox;
//   * hiding the active primary manager immediately selects the first visible
//     primary in the current order through `setMechanicalManager`, so the
//     strip never points at a tab that is gone. Secondary managers
//     (mates/drawing) and the Instructor section are not part of this set and
//     are never touched here.
//
// A legacy version 1 payload (`{version:1, hidden:[...]}`) is still read: its
// hidden set is kept and the order defaults to the registered strip order.
// Stored data is untrusted input: unreadable JSON, another version, a missing
// or non-array `hidden` field, unknown/non-primary ids, duplicates and a
// payload that hides all four primaries all degrade safely. Unknown, duplicate
// and missing order ids are filtered/completed, and a non-array order falls
// back to the registered order; the hidden set is never discarded only because
// the order was repaired. Order includes the hidden primaries so hiding and
// showing a tab keeps its place. A blocked or throwing storage never breaks
// the session; the in-memory state still works and simply is not persisted. No
// DOM, IPC or React is referenced here; the only host surface touched is
// `localStorage`.
import {
  MECHANICAL_MANAGER_TABS,
  isPrimaryManagerTab,
  visibleManagerTabs,
  visibleManagerTabsInOrder,
} from './manager-tabs.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
} from './manager-store.ts';

/** The single storage key owned by the Manager Pane tab visibility. */
export const MANAGER_PANE_TABS_STORAGE_KEY = 'yacr.mechanical.managerPaneTabs';

/** Bump when the stored shape changes; legacy version 1 still hydrates. */
export const MANAGER_PANE_TABS_STORAGE_VERSION = 2;

/** The legacy hidden-only schema still accepted on hydrate. */
const MANAGER_PANE_TABS_LEGACY_VERSION = 1;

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

/** The published Manager Pane tab visibility and order. */
export interface MechanicalManagerTabsSnapshot {
  /** Primary manager ids hidden from the left strip; empty means all shown. */
  readonly hidden: ReadonlySet<string>;
  /** All four real primary manager ids in the persisted strip order. */
  readonly order: readonly string[];
}

const DEFAULT_ORDER: readonly string[] = Object.freeze(
  MECHANICAL_MANAGER_TABS.map(tab => tab.id),
);

const DEFAULT_SNAPSHOT: MechanicalManagerTabsSnapshot = Object.freeze({
  hidden: new Set<string>(),
  order: DEFAULT_ORDER,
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

function isDefaultOrder(order: readonly string[]): boolean {
  return order.length === DEFAULT_ORDER.length
    && order.every((id, index) => id === DEFAULT_ORDER[index]);
}

function freezeOrder(order: readonly string[]): readonly string[] {
  return isDefaultOrder(order) ? DEFAULT_ORDER : Object.freeze([...order]);
}

function snapshotFrom(
  hidden: ReadonlySet<string>,
  order: readonly string[],
): MechanicalManagerTabsSnapshot {
  const nextHidden = new Set(hidden);
  const nextOrder = freezeOrder(order);
  if (nextHidden.size === 0 && nextOrder === DEFAULT_ORDER) return DEFAULT_SNAPSHOT;
  return Object.freeze({ hidden: nextHidden, order: nextOrder });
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
  const parsed = parseManagerTabsPayload(raw);
  return parsed === null ? null : parsed.hidden;
}

interface ParsedManagerTabs {
  readonly hidden: ReadonlySet<string>;
  readonly order: readonly string[];
}

/**
 * Parse the stored order: keep each real primary once, drop unknown,
 * duplicate and non-string entries, then complete missing primaries in the
 * registered order. A non-array order falls back to the default order.
 */
function parseManagerTabOrder(value: unknown): readonly string[] {
  if (!Array.isArray(value)) return DEFAULT_ORDER;
  const seen = new Set<string>();
  const order: string[] = [];
  for (const entry of value) {
    if (typeof entry !== 'string' || !isPrimaryManagerTab(entry) || seen.has(entry)) continue;
    seen.add(entry);
    order.push(entry);
  }
  for (const id of DEFAULT_ORDER) {
    if (!seen.has(id)) order.push(id);
  }
  return order.length === DEFAULT_ORDER.length ? freezeOrder(order) : DEFAULT_ORDER;
}

function parseManagerTabsPayload(raw: unknown): ParsedManagerTabs | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (
    parsed.version !== MANAGER_PANE_TABS_STORAGE_VERSION
    && parsed.version !== MANAGER_PANE_TABS_LEGACY_VERSION
  ) {
    return null;
  }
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
  const order = parsed.version === MANAGER_PANE_TABS_STORAGE_VERSION
    ? parseManagerTabOrder(parsed.order)
    : DEFAULT_ORDER;
  return { hidden, order };
}

function readStoredTabs(storage: MechanicalManagerTabsStorage | null): ParsedManagerTabs | null {
  if (storage === null) return null;
  try {
    return parseManagerTabsPayload(storage.getItem(MANAGER_PANE_TABS_STORAGE_KEY));
  } catch {
    return null;
  }
}

/** Serialize only the real hidden/order primary ids and the version. */
function serializeTabs(hidden: ReadonlySet<string>, order: readonly string[]): string {
  const hiddenIds = MECHANICAL_MANAGER_TABS.map(tab => tab.id).filter(id => hidden.has(id));
  const orderIds = freezeOrder(order);
  return JSON.stringify({
    version: MANAGER_PANE_TABS_STORAGE_VERSION,
    hidden: hiddenIds,
    order: [...orderIds],
  });
}

function persistTabs(hidden: ReadonlySet<string>, order: readonly string[]): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(MANAGER_PANE_TABS_STORAGE_KEY, serializeTabs(hidden, order));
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

/** Read the stored hidden set and order once per launch. */
function ensureLoaded(): void {
  if (loaded) return;
  loaded = true;
  const stored = readStoredTabs(activeStorage());
  if (stored !== null) {
    snapshot = snapshotFrom(stored.hidden, stored.order);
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

/** The current full primary-tab order (hidden primaries keep their slots). */
export function managerTabOrderSnapshot(): readonly string[] {
  ensureLoaded();
  return snapshot.order;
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
 * still-visible primary manager in the current order, so the active selection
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
  const order = snapshot.order;
  const nextSnapshot = snapshotFrom(nextHidden, order);
  const activeWasHidden = !visible && mechanicalManagerSnapshot().active === id;
  publish(nextSnapshot);
  persistTabs(nextHidden, nextSnapshot.order);
  if (activeWasHidden) {
    const next = visibleManagerTabsInOrder(nextHidden, nextSnapshot.order)[0];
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
 * Move one real primary manager tab before another real primary tab, or to
 * the end when `beforeId` is `null`.
 *
 * Returns `true` only when the order changed. An unknown id, an unknown
 * `beforeId`, `beforeId === id` and a move that leaves the order untouched all
 * return `false` and publish or write nothing. Hidden primaries keep their
 * place in the stored order and the hidden set is never changed here; the
 * active manager is not touched either, so dragging never switches tabs. The
 * new order is copied and frozen before publication.
 */
export function moveManagerTab(id: string, beforeId: string | null): boolean {
  ensureLoaded();
  if (!isPrimaryManagerTab(id)) return false;
  if (beforeId !== null && !isPrimaryManagerTab(beforeId)) return false;
  if (beforeId === id) return false;
  const current = snapshot.order;
  if (!current.includes(id)) return false;

  const without = current.filter(candidate => candidate !== id);
  let insertIndex: number;
  if (beforeId === null) {
    insertIndex = without.length;
  } else {
    insertIndex = without.indexOf(beforeId);
    if (insertIndex < 0) return false;
  }
  const order = [
    ...without.slice(0, insertIndex),
    id,
    ...without.slice(insertIndex),
  ];
  if (order.every((candidate, index) => candidate === current[index])) return false;

  const nextHidden = new Set(snapshot.hidden);
  const nextOrder = freezeOrder(order);
  const nextSnapshot = snapshotFrom(nextHidden, nextOrder);
  publish(nextSnapshot);
  persistTabs(nextHidden, nextSnapshot.order);
  return true;
}

/**
 * Restore the default: every primary manager shown in registered order and the
 * stored entry removed. Active selection stays. Publishing happens only when
 * visibility or order actually changed; clearing the key happens either way.
 */
export function resetManagerTabs(): void {
  ensureLoaded();
  clearPersisted();
  if (snapshot.hidden.size === 0 && isDefaultOrder(snapshot.order)) return;
  publish(DEFAULT_SNAPSHOT);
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
